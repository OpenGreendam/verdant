//! Exercise the public in-process built-in DSP contract across `verdant-plugins`
//! and `verdant-audio` (descriptors, state round-trips, automation offsets,
//! sidechain keys, latency, modulation, MIDI, and zero RT heap allocations).

use base64::Engine;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::Arc;
use verdant_audio::Processor;
use verdant_plugins::builtin_dsp as dsp;
use verdant_plugins::{
    InsertHandle, InsertSpec, ParamDesc, PluginClient, PluginClientOpts, PluginFormat, SAMPLE_RATE,
};

thread_local! {
    static MEASURING_AUDIO: Cell<bool> = const { Cell::new(false) };
    static AUDIO_ALLOCATIONS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

struct AudioAllocator;

unsafe impl GlobalAlloc for AudioAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if MEASURING_AUDIO.try_with(Cell::get).unwrap_or(false) {
            let _ = AUDIO_ALLOCATIONS.try_with(|counter| {
                let (allocations, frees) = counter.get();
                counter.set((allocations + 1, frees));
            });
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if MEASURING_AUDIO.try_with(Cell::get).unwrap_or(false) {
            let _ = AUDIO_ALLOCATIONS.try_with(|counter| {
                let (allocations, frees) = counter.get();
                counter.set((allocations, frees + 1));
            });
        }
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: AudioAllocator = AudioAllocator;

fn measured_audio<T>(call: impl FnOnce() -> T) -> (T, (usize, usize)) {
    struct EndMeasurement;
    impl Drop for EndMeasurement {
        fn drop(&mut self) {
            MEASURING_AUDIO.with(|active| active.set(false));
        }
    }
    AUDIO_ALLOCATIONS.with(|counter| counter.set((0, 0)));
    MEASURING_AUDIO.with(|active| active.set(true));
    let guard = EndMeasurement;
    let result = call();
    drop(guard);
    (result, AUDIO_ALLOCATIONS.with(Cell::get))
}

fn client() -> Arc<PluginClient> {
    PluginClient::builtin_only(PluginClientOpts {
        plughost_path: None,
        cache_dir: std::env::temp_dir().join(format!("vp-suite-{}", uuid::Uuid::new_v4())),
        sample_rate: SAMPLE_RATE,
        max_frames: 8192,
    })
    .unwrap()
}

fn offline_fx(client: &PluginClient, id: &str) -> InsertHandle {
    let fx = client
        .offline_insert(InsertSpec::new("builtin", id, dsp::display_name(id).unwrap_or(id), ""))
        .unwrap();
    assert_eq!(fx.spec().id, id);
    fx
}

fn live_fx(client: &Arc<PluginClient>, id: &str) -> (Arc<InsertHandle>, Box<dyn Processor>) {
    let handle = client
        .insert(InsertSpec::new("builtin", id, dsp::display_name(id).unwrap_or(id), ""))
        .unwrap();
    let proc = handle.processor().unwrap();
    (handle, proc)
}

fn parameter(plugin: &InsertHandle, id: &str) -> ParamDesc {
    plugin
        .params()
        .unwrap()
        .into_iter()
        .find(|parameter| parameter.id == id)
        .unwrap()
}

fn set_state_bytes(plugin: &InsertHandle, json: &[u8]) -> Result<(), verdant_plugins::PluginError> {
    plugin.set_state_b64(&base64::engine::general_purpose::STANDARD.encode(json))
}

fn state_bytes(plugin: &InsertHandle) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(plugin.get_state_b64().unwrap())
        .unwrap()
}

fn process_offline(plugin: &mut InsertHandle, input: &[f32], key: Option<&[f32]>) -> Vec<f32> {
    let mut output_l = input.to_vec();
    let mut output_r = input.to_vec();
    for start in (0..input.len()).step_by(256) {
        let end = (start + 256).min(input.len());
        match key {
            Some(key) => plugin.process_offline_keyed(
                &mut output_l[start..end],
                &mut output_r[start..end],
                Some((&key[start..end], &key[start..end])),
                &[],
            ),
            None => plugin.process_offline(&mut output_l[start..end], &mut output_r[start..end]),
        }
        .unwrap();
    }
    assert!(output_l.iter().chain(&output_r).all(|sample| sample.is_finite()));
    output_l
}

#[test]
fn complete_catalog_instantiates_and_restores_real_parameter_state() {
    let c = client();
    let catalog: Vec<_> = c
        .catalog()
        .into_iter()
        .filter(|d| d.format == PluginFormat::Builtin && d.id != verdant_plugins::BUILTIN_GAIN_ID)
        .collect();
    let expected: BTreeSet<_> = dsp::EFFECT_IDS.into_iter().collect();
    let actual: BTreeSet<_> = catalog.iter().map(|descriptor| descriptor.id.as_str()).collect();
    assert_eq!(actual, expected);
    assert_eq!(catalog.len(), expected.len(), "duplicate browser entries");

    for descriptor in catalog {
        let plugin = offline_fx(&c, &descriptor.id);
        assert!(!descriptor.has_editor);
        assert!(!plugin.has_editor());
        assert_eq!(dsp::preferred_editor("builtin", &descriptor.id, false), dsp::EditorKind::Builtin);
        assert_eq!(dsp::preferred_editor("clap", &descriptor.id, false), dsp::EditorKind::Parameters);

        let defaults = plugin.params().unwrap();
        let ids: BTreeSet<_> = defaults.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids.len(), defaults.len(), "duplicate parameters for {}", descriptor.id);
        let changed = defaults.iter().find(|p| p.max > p.min).unwrap();
        let value = if changed.value == changed.min { changed.max } else { changed.min };
        plugin.set_param(&changed.id, value).unwrap();
        let snapshot = plugin.get_state_b64().unwrap();
        let mut restored = offline_fx(&c, &descriptor.id);
        restored.set_state_b64(&snapshot).unwrap();
        assert_eq!(restored.params().unwrap(), plugin.params().unwrap(), "{}", descriptor.id);

        restored.reconfigure(SAMPLE_RATE, 256).unwrap();
        let input: Vec<f32> = (0..513).map(|n| (n as f32 * 0.17).sin() * 0.1).collect();
        let output = process_offline(&mut restored, &input, None);
        assert_eq!(output.len(), 513, "short tail remains a real block");
    }
}

#[test]
fn all_effects_reject_invalid_state_and_event_batches_before_mutation() {
    let c = client();
    for id in dsp::EFFECT_IDS {
        let mut plugin = offline_fx(&c, id);
        let before = plugin.params().unwrap();
        let first = &before[0];
        let valid = if first.value == first.min { first.max } else { first.min };
        let bad_state = serde_json::json!({(first.id.clone()): valid, "unknown.parameter": 1.0});
        assert!(set_state_bytes(&plugin, &serde_json::to_vec(&bad_state).unwrap()).is_err(), "{id}");
        assert_eq!(plugin.params().unwrap(), before, "rejected state mutated {id}");

        for invalid in [(u32::MAX, 4, 0.0), (0, 4, first.max + 1.0), (0, 4, f64::NAN), (0, 8, valid)] {
            let mut output_l = [7.0; 8];
            let mut output_r = [8.0; 8];
            assert!(
                plugin
                    .process_offline_events(&mut output_l, &mut output_r, &[(0, 0, valid), invalid])
                    .is_err(),
                "{id}"
            );
            assert_eq!(plugin.params().unwrap(), before, "rejected events mutated {id}");
            assert_eq!(output_l, [7.0; 8]);
            assert_eq!(output_r, [8.0; 8]);
        }
        let mut output_l = [7.0; 8];
        let mut output_r = [8.0; 8];
        assert!(
            plugin
                .process_offline_keyed(&mut output_l, &mut output_r, Some((&[0.5; 7], &[0.5; 8])), &[])
                .is_err(),
            "{id}"
        );
        assert_eq!(output_l, [7.0; 8]);
        assert_eq!(output_r, [8.0; 8]);
    }
}

#[test]
fn new_effects_apply_admitted_automation_at_exact_offsets() {
    let c = client();
    for id in [dsp::MULTIBAND_ID, dsp::FILTER_ID, dsp::SIMPLON_ID, dsp::MICRO_ID] {
        let mut plugin = offline_fx(&c, id);
        plugin.set_param("mix", 0.0).unwrap();
        let target = plugin
            .automation_params()
            .unwrap()
            .into_iter()
            .find(|parameter| parameter.id == "output")
            .unwrap()
            .target;
        let events = [
            target.event(2, -12.0).unwrap(),
            target.event(5, 6.0).unwrap(),
            target.event(5, -6.0).unwrap(),
            target.event(7, 0.0).unwrap(),
        ];
        let mut output_l = [0.125; 8];
        let mut output_r = [-0.25; 8];
        let input_l = output_l;
        let input_r = output_r;
        plugin.process_offline_events(&mut output_l, &mut output_r, &events).unwrap();
        for sample in 0..8 {
            let db = if sample < 2 { 0.0 } else if sample < 5 { -12.0 } else if sample < 7 { -6.0 } else { 0.0 };
            let gain = dsp::db_to_lin(db);
            assert_eq!(output_l[sample], (input_l[sample] as f64 * gain) as f32, "{id}, sample {sample}");
            assert_eq!(output_r[sample], (input_r[sample] as f64 * gain) as f32, "{id}, sample {sample}");
        }
        assert_eq!(parameter(&plugin, "output").value, 0.0);
    }
}

#[test]
fn new_processors_receive_external_keys_without_leaking_key_audio() {
    let c = client();
    let input: Vec<f32> = (0..12_037)
        .map(|n| (std::f64::consts::TAU * 4000.0 * n as f64 / SAMPLE_RATE).sin() as f32 * 0.01)
        .collect();
    let key = vec![0.8; input.len()];
    let energy = |output: &[f32]| output[6000..].iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
    for id in [dsp::FILTER_ID, dsp::SIMPLON_ID, dsp::MICRO_ID] {
        let mut own_key = offline_fx(&c, id);
        let mut external_key = offline_fx(&c, id);
        for plugin in [&mut own_key, &mut external_key] {
            plugin.set_param("env_depth", 48.0).unwrap();
            plugin.set_param("env_attack", 0.1).unwrap();
            plugin
                .set_param(if id == dsp::MICRO_ID { "freq" } else { "f1.freq" }, 500.0)
                .unwrap();
            if id == dsp::SIMPLON_ID {
                plugin.set_param("f2.enabled", 0.0).unwrap();
            }
        }
        let baseline = process_offline(&mut own_key, &input, None);
        let modulated = process_offline(&mut external_key, &input, Some(&key));
        assert!(energy(&modulated) > energy(&baseline) * 8.0, "external key must open {id}'s filter");
        let mut silent = offline_fx(&c, id);
        silent.set_param("env_depth", 48.0).unwrap();
        assert!(
            process_offline(&mut silent, &vec![0.0; input.len()], Some(&key))
                .iter()
                .all(|x| *x == 0.0),
            "{id} leaked its key"
        );
    }

    let mut multiband = offline_fx(&c, dsp::MULTIBAND_ID);
    for (id, value) in [
        ("band_count", 1.0),
        ("b1.range", -24.0),
        ("b1.threshold", -24.0),
        ("b1.ratio", 20.0),
        ("b1.attack", 0.1),
    ] {
        multiband.set_param(id, value).unwrap();
    }
    let compressed = process_offline(&mut multiband, &input, Some(&key));
    assert!(energy(&compressed) < energy(&input) * 0.02, "multiband must follow the external detector");
    let mut silent = offline_fx(&c, dsp::MULTIBAND_ID);
    silent.set_param("b1.range", -24.0).unwrap();
    assert!(
        process_offline(&mut silent, &vec![0.0; input.len()], Some(&key))
            .iter()
            .all(|x| *x == 0.0)
    );
}

#[test]
fn legacy_eq_state_and_extended_band_state_share_the_stable_adapter() {
    let c = client();
    let eq = offline_fx(&c, dsp::EQ_ID);
    set_state_bytes(&eq, br#"{"b1_on":0,"b4_gain":3,"b6_freq":12000,"output":-2}"#).unwrap();
    assert_eq!(parameter(&eq, "b4_gain").value, 3.0);
    assert_eq!(parameter(&eq, "b24_on").value, 0.0);
    assert_eq!(parameter(&eq, "b24_dynamic").value, 0.0);
    for (id, value) in [
        ("b24_on", 1.0),
        ("b24_freq", 6000.0),
        ("b24_gain", -3.0),
        ("b24_dynamic", 1.0),
        ("b24_dyn_range", -4.0),
        ("solo", 24.0),
    ] {
        eq.set_param(id, value).unwrap();
    }
    let automation = eq.automation_params().unwrap();
    assert_eq!(automation.iter().find(|p| p.id == "output").unwrap().target.native_id(), 24);
    assert_eq!(automation.iter().find(|p| p.id == "b4_gain").unwrap().target.native_id(), 14);
    let restored = offline_fx(&c, dsp::EQ_ID);
    restored.set_state_b64(&eq.get_state_b64().unwrap()).unwrap();
    assert_eq!(restored.params().unwrap(), eq.params().unwrap());
}

#[test]
fn lookahead_remains_control_only_and_reports_real_processing_latency() {
    let c = client();
    for id in [dsp::COMPRESSOR_ID, dsp::GATE_ID, dsp::DEESSER_ID, dsp::LIMITER_ID] {
        let plugin = offline_fx(&c, id);
        assert!(!plugin.automation_params().unwrap().iter().any(|p| p.id == "lookahead"), "{id}");
        plugin.set_param("lookahead", 5.0).unwrap();
        assert_eq!(plugin.latency_samples(), 240, "{id}");
        let state = plugin.get_state_b64().unwrap();
        let restored = offline_fx(&c, id);
        restored.set_state_b64(&state).unwrap();
        assert_eq!(restored.latency_samples(), 240, "{id}");
    }
}

#[test]
fn legacy_effect_parameter_positions_and_partial_states_remain_compatible() {
    let c = client();
    let legacy: &[(&str, &[&str])] = &[
        (dsp::COMPRESSOR_ID, &["threshold", "ratio", "attack", "release", "knee", "makeup", "mix", "style", "lookahead", "range", "sc_hpf", "sc_listen"]),
        (dsp::GATE_ID, &["threshold", "range", "ratio", "attack", "hold", "release", "lookahead", "sc_hpf", "sc_lpf", "sc_listen", "mix"]),
        (dsp::DEESSER_ID, &["threshold", "range", "freq", "mode", "release", "sc_listen"]),
        (dsp::LIMITER_ID, &["gain", "ceiling", "release", "lookahead", "link"]),
        (dsp::REVERB_ID, &["predelay", "decay", "size", "damping", "diffusion", "width", "low_cut", "high_cut", "mix", "modulation"]),
        (dsp::DELAY_ID, &["time", "offset", "feedback", "pingpong", "low_cut", "high_cut", "drive", "width", "mix"]),
        (dsp::SATURATION_ID, &["drive", "style", "tone", "mix", "output"]),
    ];
    for &(id, ids) in legacy {
        let plugin = offline_fx(&c, id);
        let defaults = plugin.params().unwrap();
        let automation = plugin.automation_params().unwrap();
        let mut state = serde_json::Map::new();
        for (index, &name) in ids.iter().enumerate() {
            let parameter = &defaults[index];
            assert_eq!(parameter.id, name, "legacy ABI changed for {id}");
            if let Some(target) = automation.iter().find(|target| target.id == name) {
                assert_eq!(target.target.native_id() as usize, index, "legacy automation moved for {id}/{name}");
            }
            state.insert(name.into(), serde_json::json!(parameter.default_value.unwrap()));
        }
        set_state_bytes(&plugin, &serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(plugin.params().unwrap(), defaults, "old state must preserve neutral extension defaults for {id}");
    }
    let gate = offline_fx(&c, dsp::GATE_ID);
    assert_eq!(parameter(&gate, "hysteresis").value, 0.0);
    let delay = offline_fx(&c, dsp::DELAY_ID);
    assert_eq!(parameter(&delay, "sync").value, 0.0);
    assert_eq!(parameter(&delay, "tap15_on").value, 0.0);
    let saturation = offline_fx(&c, dsp::SATURATION_ID);
    assert_eq!(parameter(&saturation, "band_count").value, 1.0);
}

#[test]
fn admitted_dsp_and_parameter_automation_allocate_nothing_during_audio() {
    let c = client();
    let key = [0.8; 256];
    for id in dsp::EFFECT_IDS {
        let handle = c
            .insert(InsertSpec::new("builtin", id, id, ""))
            .unwrap();
        if id == dsp::EQ_ID {
            for band in 1..=24 {
                handle.set_param(&format!("b{band}_on"), 1.0).unwrap();
                handle.set_param(&format!("b{band}_dynamic"), 1.0).unwrap();
            }
            handle.set_param("auto_gain", 1.0).unwrap();
        } else if id == dsp::SATURATION_ID {
            for (name, value) in [("band_count", 6.0), ("feedback", 50.0), ("mod_depth", 6.0), ("dynamics", 50.0)] {
                handle.set_param(name, value).unwrap();
            }
        } else if id == dsp::DELAY_ID {
            for tap in 1..=15 {
                handle.set_param(&format!("tap{tap}_on"), 1.0).unwrap();
            }
            for (name, value) in [("time", 5.0), ("diffusion", 50.0), ("pitch", 7.0), ("lofi", 40.0)] {
                handle.set_param(name, value).unwrap();
            }
        }
        let targets = handle.automation_params().unwrap();
        let target = targets
            .iter()
            .find(|p| p.id == "output")
            .or_else(|| targets.iter().find(|p| p.id == "mix"))
            .or_else(|| targets.iter().find(|p| p.id == "gain"))
            .unwrap()
            .target;
        let events = [target.event(0, target.min()).unwrap(), target.event(128, target.default_value()).unwrap()];
        let mut proc = handle.processor().unwrap();
        let (mut output_l, mut output_r) = ([0.125; 256], [0.125; 256]);
        let (ok, counts) = measured_audio(|| {
            let mut all_ok = true;
            for _ in 0..4 {
                all_ok &= proc.process_keyed(&mut output_l, &mut output_r, (&key, &key), &events);
            }
            all_ok
        });
        assert!(ok, "{id}");
        assert_eq!(counts, (0, 0), "{id}: audio processing allocated/freed heap storage");
        assert!(output_l.iter().chain(&output_r).all(|sample| sample.is_finite()), "{id}");
        c.remove(handle.key());
    }
}

#[test]
fn advanced_modes_modulation_midi_and_instruments_keep_audio_allocation_free() {
    let c = client();
    for id in dsp::EFFECT_IDS {
        let handle = c
            .insert(InsertSpec::new("builtin", id, id, ""))
            .unwrap();
        let descs = handle.params().unwrap();
        for (name, value) in [
            ("phase", 2.0f64),
            ("oversampling", 3.0),
            ("quality", 3.0),
            ("true_peak", 1.0),
            ("layout", 1.0),
            ("feedback_quality", 3.0),
            ("b4_spectral", 1.0),
            ("b4_dynamic", 1.0),
        ] {
            if let Some(d) = descs.iter().find(|d| d.id == name) {
                handle.set_param(name, value.min(d.max).max(d.min)).unwrap();
            }
        }
        let admitted = handle.automation_params().unwrap();
        let target = descs
            .iter()
            .position(|d| matches!(d.id.as_str(), "output" | "makeup" | "gain") && admitted.iter().any(|p| p.id == d.id))
            .unwrap_or(0);
        for (name, value) in [
            ("mod1_target", target as f64),
            ("mod1_source", 1.0),
            ("mod1_amount", 1.0),
            ("midi1_target", target as f64),
            ("midi1_cc", 1.0),
        ] {
            handle.set_param(name, value).unwrap();
        }
        let mut proc = handle.processor().unwrap();
        let mut input = [0.0; 256];
        for (i, x) in input.iter_mut().enumerate() {
            *x = (i as f32 * 0.071).sin() * 0.1;
        }
        let (mut l, mut r) = (input, input);
        let events = [
            verdant_plugins::proto::note_on(60, 0, 0.8),
            verdant_plugins::proto::midi_control(2, 1, 64, 0.3),
            verdant_plugins::proto::midi_pitch_bend(2, 128, 0.2),
            (dsp::TRANSPORT_TEMPO_EVENT, 192, 90.0),
        ];
        let (ok, allocations) = measured_audio(|| proc.process_keyed(&mut l, &mut r, (&input, &input), &events));
        assert!(ok, "{id}");
        assert_eq!(allocations, (0, 0), "{id}: advanced processing allocated or freed");
        assert!(l.iter().chain(&r).all(|v| v.is_finite()), "{id}");
        c.remove(handle.key());
    }
    for id in [dsp::SYNTH_ID, dsp::ONE_SYNTH_ID] {
        let mut p = if id == dsp::ONE_SYNTH_ID { dsp::SynthParams::one_defaults() } else { dsp::SynthParams::default() };
        if id == dsp::SYNTH_ID {
            for (name, value) in [
                ("high_quality", 2.),
                ("arp_on", 1.),
                ("fx_drive", 20.),
                ("fx_reverb", 30.),
                ("filter3_enabled", 1.),
                ("filter4_enabled", 1.),
            ] {
                p.set(name, value).unwrap();
            }
        }
        p.set("mod1_source", 1.).unwrap();
        p.set("mod1_amount", 1.).unwrap();
        let mut synth = dsp::RealtimeSynth::for_instrument(id, &p, 48000.);
        let (mut l, mut r) = ([0.0; 256], [0.0; 256]);
        let events = [
            verdant_plugins::proto::note_on_channel(2, 60, 0, 0.8),
            verdant_plugins::proto::midi_pressure(2, 96, 0.5),
            verdant_plugins::proto::note_off_channel(2, 60, 192),
        ];
        let (ok, counts) = measured_audio(|| synth.process_events(&mut l, &mut r, &events));
        assert!(ok);
        assert_eq!(counts, (0, 0), "{id} realtime voice/modulation/telemetry");
        assert!(l.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn midi_and_modulation_change_sound_without_corrupting_base_state() {
    let c = client();
    let mut fx = offline_fx(&c, dsp::MICRO_ID);
    let params = fx.params().unwrap();
    let output = params.iter().position(|d| d.id == "output").unwrap();
    fx.set_param("mix", 0.0).unwrap();
    for (name, value) in [("mod1_source", 10.), ("mod1_target", output as f64), ("mod1_amount", 10.), ("mxy_x", 100.)] {
        fx.set_param(name, value).unwrap();
    }
    let before = state_bytes(&fx);
    let (mut l, mut r) = ([0.1; 128], [0.1; 128]);
    fx.process_offline(&mut l, &mut r).unwrap();
    assert!(l[100] > 0.1);
    assert_eq!(state_bytes(&fx), before);
    fx.set_param("mod1_amount", 0.).unwrap();
    fx.set_param("midi1_cc", 74.).unwrap();
    fx.set_param("midi1_target", output as f64).unwrap();
    fx.midi_events(&[(verdant_plugins::proto::midi_control(1, 74, 0, 0.5).0, 0.5)]).unwrap();
    assert_ne!(state_bytes(&fx), before);
    let saved = state_bytes(&fx);
    assert!(fx.midi_events(&[(verdant_plugins::proto::midi_control(1, 74, 0, 0.1).0, 0.1), (u32::MAX, 0.)]).is_err());
    assert_eq!(state_bytes(&fx), saved);
    assert!(fx.set_param("mod1_target", 9999.).is_err());
}

#[test]
fn modulation_is_invariant_to_audio_block_partitioning() {
    let c = client();
    let configured = || {
        let fx = offline_fx(&c, dsp::MICRO_ID);
        let descs = fx.params().unwrap();
        let freq = descs.iter().position(|d| d.id == "freq").unwrap();
        for (id, value) in [
            ("mod1_source", 1.),
            ("mod1_target", freq as f64),
            ("mod1_amount", 12.),
            ("mod2_source", 3.),
            ("mod2_target", freq as f64),
            ("mod2_amount", -10.),
            ("mlfo1_rate", 7.3),
            ("mfollower_attack", 2.),
        ] {
            fx.set_param(id, value).unwrap();
        }
        fx
    };
    let (mut whole, mut split) = (configured(), configured());
    let input: Vec<f32> = (0..4001)
        .map(|i| (i as f32 * 0.2).sin() * (0.1 + 0.1 * (i as f32 * 0.001).sin()))
        .collect();
    let (mut a, mut ar, mut b, mut br) = (input.clone(), input.clone(), input.clone(), input.clone());
    whole.process_offline(&mut a, &mut ar).unwrap();
    let mut at = 0;
    for n in [1, 17, 225, 3, 512, 29, 100, 128, 7, 2048, 931] {
        if at == input.len() {
            break;
        }
        let end = (at + n).min(input.len());
        split.process_offline(&mut b[at..end], &mut br[at..end]).unwrap();
        at = end;
    }
    if at < input.len() {
        split.process_offline(&mut b[at..], &mut br[at..]).unwrap();
    }
    assert_eq!(a, b);
    assert_eq!(ar, br);
    assert_eq!(state_bytes(&whole), state_bytes(&split));
}

#[test]
fn discrete_native_state_and_raw_events_reject_fractional_steps_atomically() {
    let c = client();
    let mut effect = offline_fx(&c, dsp::COMPRESSOR_ID);
    let state = state_bytes(&effect);
    for (id, value) in [("style", 0.5), ("mseq_length", 3.25), ("mseq_curve1", 0.25)] {
        assert!(effect.set_param(id, value).is_err());
        let parameter = effect.params().unwrap().iter().position(|p| p.id == id).unwrap() as u32;
        let mut l = [7.; 64];
        let mut r = [8.; 64];
        assert!(effect.process_offline_events(&mut l, &mut r, &[(parameter, 0, value)]).is_err());
        assert_eq!(l, [7.; 64]);
        assert_eq!(r, [8.; 64]);
    }
    assert!(set_state_bytes(&effect, br#"{"threshold":-40,"style":0.5}"#).is_err());
    assert_eq!(state_bytes(&effect), state);
}

#[test]
fn live_instrument_control_transactions_and_telemetry_are_allocation_free() {
    for id in [dsp::SYNTH_ID, dsp::ONE_SYNTH_ID] {
        let mut synth = dsp::RealtimeSynth::for_instrument(id, &dsp::SynthParams::default(), 48000.);
        let specs = dsp::instrument_specs(id);
        let cutoff = specs.iter().position(|s| s.id == "cutoff").unwrap() as u32;
        let control = dsp::SYNTH_CONTROL_EVENT | cutoff;
        let mut left = [0.; 256];
        let mut right = [0.; 256];
        synth.event(verdant_plugins::proto::note_on(60, 0, 0.8).0, 0.8);
        synth.process(&mut left, &mut right);
        let events = [(control, 0, 1000.), (control, 128, 5000.)];
        let (ok, heap) = measured_audio(|| synth.process_events(&mut left, &mut right, &events));
        assert!(ok);
        assert_eq!(heap, (0, 0), "{id}");
        assert!(left.iter().any(|v| v.abs() > 1e-6));
    }
}

#[test]
fn linear_filter_modulation_preserves_streaming_and_audio_heap_contracts() {
    let c = client();
    let configured = |id: &str| {
        let (h, proc) = live_fx(&c, id);
        h.set_param("phase", 2.).unwrap();
        let target = if id == dsp::EQ_ID {
            for (name, value) in [
                ("b1_on", 1.),
                ("b1_shape", 2.),
                ("b1_freq", 200.),
                ("b1_slope_continuous", 1.),
                ("b1_slope_db", 15.5),
                ("resolution", 2.),
            ] {
                h.set_param(name, value).unwrap();
            }
            "b1_freq"
        } else {
            for (name, value) in [("layout", 1.), ("b1.low", 100.), ("b1.high", 1800.), ("b1.range", -9.)] {
                h.set_param(name, value).unwrap();
            }
            "b1.high"
        };
        let index = h.params().unwrap().iter().position(|p| p.id == target).unwrap();
        for (name, value) in [("mod1_target", index as f64), ("mod1_source", 1.), ("mod1_amount", 10.), ("mlfo1_rate", 7.3)] {
            h.set_param(name, value).unwrap();
        }
        (h, proc)
    };
    let input: Vec<f32> = (0..24000).map(|i| ((i as f64 * 0.07).sin() * 0.2) as f32).collect();
    for id in [dsp::EQ_ID, dsp::MULTIBAND_ID] {
        let ((whole_h, mut whole), (split_h, mut split)) = (configured(id), configured(id));
        let (mut a, mut ar, mut b, mut br) = (input.clone(), input.clone(), input.clone(), input.clone());
        let ((), heap) = measured_audio(|| {
            for start in (0..input.len()).step_by(8192) {
                let end = (start + 8192).min(input.len());
                whole.process(&mut a[start..end], &mut ar[start..end]);
            }
        });
        assert_eq!(heap, (0, 0), "{id}: staged FIR setup or processing used the audio heap");
        let ((), heap) = measured_audio(|| {
            let (mut offset, mut chunk) = (0, 0);
            while offset < input.len() {
                let end = (offset + [1, 7, 113, 256, 31][chunk % 5]).min(input.len());
                split.process(&mut b[offset..end], &mut br[offset..end]);
                offset = end;
                chunk += 1;
            }
        });
        assert_eq!(heap, (0, 0), "{id}: partial blocks allocated or retired FIR storage");
        assert_eq!(a, b, "{id}: automation response depends on caller block sizes");
        assert_eq!(ar, br, "{id}: right channel depends on caller block sizes");
        assert!(a.iter().all(|v| v.is_finite()) && a.iter().any(|v| v.abs() > 1e-5), "{id}: finite audible output");
        c.remove(whole_h.key());
        c.remove(split_h.key());
    }
}
