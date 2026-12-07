//! In-process built-in DSP execution and lock-free RT bridge.
//!
//! Built-in effects (`verdant.builtin.gain` and the 12 mixing processors) run
//! directly inside `verdant-audio`'s RT callback and offline renderer with zero
//! child process, zero shared-memory ring, and zero 197 ms transport latency.
//!
//! Control-thread edits (`set_param`, `set_state`, `midi_events`, `reset_meters`)
//! synchronize to the RT processor through preallocated lock-free primitives
//! (a SeqLock parameter bank, an `rtrb` SPSC MIDI ring, and atomic meter reset
//! epochs). The RT callback never allocates, locks, or touches I/O.

use crate::builtin_dsp::{
    self as dsp, CompProcessor, DeesserProcessor, DelayProcessor, EqParams, EqProcessor,
    FilterProcessor, GateProcessor, LimiterProcessor, MicroProcessor, MultibandProcessor,
    ReverbProcessor, SaturationProcessor, SimplonProcessor, TableEffect,
};
use crate::params::{
    decode_midi, decode_note, valid_note_event, validate_event_quanta, AutomationParam,
    MidiEvent, NoteEvent, ParamDesc, ParamEvent, ParamTarget, BUILTIN_GAIN_ID, MAX_PARAM_EVENTS,
    MIDI_EVENT, NOTE_EVENT,
};
use crate::telemetry::{LiveTelemetry, TelemetryCapture, TelemetryFrame};
use crate::{MAX_BLOCK, Processor};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const DSP_QUANTUM_FRAMES: usize = 256;
const MIDI_RING_CAPACITY: usize = 4096;

/// Trait implemented by every built-in effect DSP processor.
pub trait Effect: Send {
    /// Automation indices and bounds remain fixed for the effect's lifetime.
    fn descs(&self) -> Vec<ParamDesc>;
    fn index_of(id: &str) -> Option<usize>;
    fn set_index(&mut self, index: usize, value: f64) -> Result<(), String>;
    fn run(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        key: Option<(&[f32], &[f32])>,
        out_l: &mut [f32],
        out_r: &mut [f32],
    );
    fn begin_audio(&mut self) {}
    fn set_sample_rate(&mut self, sample_rate: f64);
    fn uses_transport_tempo() -> bool {
        false
    }
    fn set_transport_tempo(&mut self, _bpm: f64) {}
    fn trigger_note(&mut self, _velocity: f64) {}
    fn gain_reduction_db(&self) -> Option<f64> {
        None
    }
    fn meter_control(&self) -> (bool, u64) {
        (false, 0)
    }
    fn reset_meters(&mut self) {}
    fn latency(&self) -> u32 {
        0
    }
    /// Latency-defining parameters are not offered for automation.
    fn automatable(&self, _index: usize) -> bool {
        true
    }
}

impl Effect for EqProcessor {
    fn descs(&self) -> Vec<ParamDesc> {
        self.params.descs()
    }
    fn index_of(id: &str) -> Option<usize> {
        EqParams::index_of(id)
    }
    fn set_index(&mut self, index: usize, value: f64) -> Result<(), String> {
        EqProcessor::set_index(self, index, value)
    }
    fn run(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        key: Option<(&[f32], &[f32])>,
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        self.process_with_sidechain(in_l, in_r, key, out_l, out_r)
    }
    fn begin_audio(&mut self) {
        EqProcessor::begin_audio(self)
    }
    fn set_sample_rate(&mut self, sample_rate: f64) {
        EqProcessor::set_sample_rate(self, sample_rate)
    }
    fn latency(&self) -> u32 {
        EqProcessor::latency(self)
    }
    fn automatable(&self, index: usize) -> bool {
        self.params
            .descs()
            .get(index)
            .and_then(|d| dsp::eq_spec(&d.id))
            .is_some_and(|s| s.automatable)
    }
}

/// Adapter for every table-driven built-in effect.
pub struct Table<T: TableEffect>(pub T);

impl<T: TableEffect + Send> Effect for Table<T> {
    fn descs(&self) -> Vec<ParamDesc> {
        self.0.descs()
    }
    fn index_of(id: &str) -> Option<usize> {
        dsp::table_index(T::SPECS, id)
    }
    fn set_index(&mut self, index: usize, value: f64) -> Result<(), String> {
        self.0.set_index(index, value)
    }
    fn run(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        key: Option<(&[f32], &[f32])>,
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        self.0.process(in_l, in_r, key, out_l, out_r)
    }
    fn begin_audio(&mut self) {
        self.0.begin_audio()
    }
    fn set_sample_rate(&mut self, sample_rate: f64) {
        self.0.set_sample_rate(sample_rate)
    }
    fn uses_transport_tempo() -> bool {
        T::uses_transport_tempo()
    }
    fn set_transport_tempo(&mut self, bpm: f64) {
        self.0.set_transport_tempo(bpm)
    }
    fn trigger_note(&mut self, velocity: f64) {
        self.0.trigger_note(velocity)
    }
    fn gain_reduction_db(&self) -> Option<f64> {
        self.0.gain_reduction_db()
    }
    fn meter_control(&self) -> (bool, u64) {
        self.0.meter_control()
    }
    fn reset_meters(&mut self) {
        self.0.reset_meters();
    }
    fn latency(&self) -> u32 {
        self.0.latency()
    }
    fn automatable(&self, index: usize) -> bool {
        T::SPECS.get(index).is_some_and(|s| s.automatable)
    }
}

/// Real in-process diagnostic gain (`verdant.builtin.gain`).
pub struct GainEffect {
    gain: f32,
    gain_db: f64,
    sample_rate: f64,
}

impl GainEffect {
    pub fn new(sample_rate: f64) -> Self {
        Self { gain: 1.0, gain_db: 0.0, sample_rate }
    }

    fn db_to_lin(db: f64) -> f32 {
        (10.0f64.powf(db / 20.0)) as f32
    }

    fn valid_value(value: f64) -> bool {
        value.is_finite() && (-60.0..=24.0).contains(&value)
    }

    fn descs(&self) -> Vec<ParamDesc> {
        vec![ParamDesc {
            id: "gain_db".into(),
            name: "Gain (dB)".into(),
            value: self.gain_db,
            min: -60.0,
            max: 24.0,
            unit: "dB".into(),
            step_count: 0,
            default_value: Some(0.0),
        }]
    }

    fn set_index(&mut self, index: usize, value: f64) -> Result<(), String> {
        if index != 0 {
            return Err("unknown builtin parameter".into());
        }
        if !Self::valid_value(value) {
            return Err("builtin parameter outside finite native bounds".into());
        }
        self.gain_db = value;
        self.gain = Self::db_to_lin(value);
        Ok(())
    }

    fn set_param(&mut self, id: &str, value: f64) -> Result<(), String> {
        match id {
            "gain_db" => self.set_index(0, value),
            _ => Err(format!("unknown param {id}")),
        }
    }

    fn valid_events(&self, frames: usize, events: &[ParamEvent]) -> bool {
        if events.len() > MAX_PARAM_EVENTS {
            return false;
        }
        let mut previous = 0;
        for &(id, offset, value) in events {
            if id != 0 || offset as usize >= frames || offset < previous || !Self::valid_value(value) {
                return false;
            }
            previous = offset;
        }
        true
    }

    fn process_with_rt(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
        events: &[ParamEvent],
    ) -> bool {
        if in_l.len() != in_r.len() || in_l.len() != out_l.len() || in_l.len() != out_r.len() {
            return false;
        }
        if !self.valid_events(in_l.len(), events) {
            return false;
        }
        if events.is_empty() {
            let g = self.gain;
            for i in 0..in_l.len() {
                out_l[i] = in_l[i] * g;
                out_r[i] = in_r[i] * g;
            }
            return true;
        }
        let mut next = 0;
        for i in 0..in_l.len() {
            while next < events.len() && events[next].1 as usize == i {
                self.gain_db = events[next].2;
                self.gain = Self::db_to_lin(self.gain_db);
                next += 1;
            }
            out_l[i] = in_l[i] * self.gain;
            out_r[i] = in_r[i] * self.gain;
        }
        true
    }
}

/// Generic built-in effect wrapper with bounded modulation and MIDI learn.
pub struct Builtin<E: Effect> {
    fx: E,
    validation_descs: Vec<ParamDesc>,
    base_values: Vec<f64>,
    automatable: Vec<bool>,
    modulation_phase: usize,
    modulation_dirty: bool,
    modulation: dsp::modulation::Modulator,
}

impl<E: Effect> Builtin<E> {
    pub fn new(fx: E, sample_rate: f64) -> Self {
        let validation_descs = fx.descs();
        let base_values = validation_descs.iter().map(|d| d.value).collect();
        let automatable = (0..validation_descs.len()).map(|i| fx.automatable(i)).collect();
        Self {
            fx,
            validation_descs,
            base_values,
            automatable,
            modulation_phase: 0,
            modulation_dirty: true,
            modulation: dsp::modulation::Modulator::new(sample_rate),
        }
    }

    fn param_count(&self) -> usize {
        self.base_values.len() + dsp::MOD_SPECS.len()
    }

    fn value_at(&self, index: usize) -> f64 {
        if index < self.base_values.len() {
            self.base_values[index]
        } else {
            self.modulation.params.values[index - self.base_values.len()]
        }
    }

    fn index_of(&self, id: &str) -> Option<usize> {
        E::index_of(id)
            .or_else(|| dsp::MOD_SPECS.iter().position(|s| s.id == id).map(|i| i + self.base_values.len()))
    }

    fn descriptors(&self) -> Vec<ParamDesc> {
        let mut descs = self.validation_descs.clone();
        for (d, v) in descs.iter_mut().zip(&self.base_values) {
            d.value = *v;
        }
        descs.extend(self.modulation.params.descs(descs.len()));
        descs
    }

    fn validate_one_rt(&self, index: usize, value: f64) -> bool {
        if index == dsp::TRANSPORT_TEMPO_EVENT as usize {
            return value.is_finite() && (20.0..=1000.0).contains(&value);
        }
        if index >= self.base_values.len() {
            let Some(s) = dsp::MOD_SPECS.get(index - self.base_values.len()) else {
                return false;
            };
            if !s.accepts(value) {
                return false;
            }
            if s.id.ends_with("_target")
                && (value.fract() != 0.0
                    || value < 0.0
                    || value as usize >= self.base_values.len()
                    || !self.automatable[value as usize])
            {
                return false;
            }
            true
        } else {
            let d = &self.validation_descs[index];
            ParamTarget::from_desc(index as u32, d)
                .and_then(|target| target.event(0, value))
                .is_ok()
        }
    }

    fn validate(&self, writes: impl IntoIterator<Item = (usize, f64)>) -> Result<(), String> {
        for (index, value) in writes {
            if index == dsp::TRANSPORT_TEMPO_EVENT as usize {
                if !value.is_finite() || !(20.0..=1000.0).contains(&value) {
                    return Err("invalid transport tempo".into());
                }
                continue;
            }
            if index >= self.base_values.len() {
                let s = dsp::MOD_SPECS
                    .get(index - self.base_values.len())
                    .ok_or("unknown builtin parameter")?;
                s.check(value)?;
                if s.id.ends_with("_target")
                    && (value.fract() != 0.0
                        || value < 0.0
                        || value as usize >= self.base_values.len()
                        || !self.automatable[value as usize])
                {
                    return Err("modulation target must be an automatable parameter".into());
                }
            } else {
                let d = &self.validation_descs[index];
                ParamTarget::from_desc(index as u32, d)
                    .and_then(|target| target.event(0, value))
                    .map_err(|error| error.to_string())?;
            }
        }
        Ok(())
    }

    fn set_index(&mut self, index: usize, value: f64) -> Result<(), String> {
        if index >= self.base_values.len() {
            let mod_idx = index - self.base_values.len();
            if mod_idx >= self.modulation.params.values.len() {
                return Err("unknown builtin parameter".into());
            }
            self.restore();
            self.modulation.params.values[mod_idx] = value;
            self.modulation_dirty = true;
            Ok(())
        } else {
            self.fx.set_index(index, value)?;
            self.base_values[index] = value;
            self.modulation_dirty = true;
            Ok(())
        }
    }

    /// Allocation-free variant for the RT thread (caller already validated `index`/`value`).
    fn set_index_rt(&mut self, index: usize, value: f64) -> bool {
        if index >= self.base_values.len() {
            let mod_idx = index - self.base_values.len();
            if mod_idx >= self.modulation.params.values.len() {
                return false;
            }
            self.restore();
            self.modulation.params.values[mod_idx] = value;
            self.modulation_dirty = true;
            true
        } else if self.fx.set_index(index, value).is_ok() {
            self.base_values[index] = value;
            self.modulation_dirty = true;
            true
        } else {
            false
        }
    }

    fn restore(&mut self) {
        for slot in 0..dsp::modulation::MOD_SLOTS {
            let target = self.modulation.params.values[slot * 4 + 1] as usize;
            if self.modulation.params.values[slot * 4] > 0.0 && target < self.base_values.len() {
                let _ = self.fx.set_index(target, self.base_values[target]);
            }
        }
    }

    fn run(
        &mut self,
        il: &[f32],
        ir: &[f32],
        key: Option<(&[f32], &[f32])>,
        ol: &mut [f32],
        orr: &mut [f32],
    ) {
        if !self.modulation.params.active() {
            let (kl, kr) = key.unwrap_or((il, ir));
            let peak = kl.iter().chain(kr).map(|v| v.abs()).fold(0f32, f32::max);
            self.modulation.sources(il.len(), peak as f64);
            self.fx.run(il, ir, key, ol, orr);
            return;
        }
        let mut offset = 0;
        let (kl, kr) = key.unwrap_or((il, ir));
        while offset < il.len() {
            let end = (offset + 32 - self.modulation_phase).min(il.len());
            let sources = self.modulation.sources(1, kl[offset].abs().max(kr[offset].abs()) as f64);
            if self.modulation_phase == 0 || self.modulation_dirty {
                let mut writes = [(0, 0.0); 8];
                let n = self.modulation.apply(&sources, &self.base_values, &self.validation_descs, &mut writes);
                for &(i, v) in &writes[..n] {
                    if self.automatable[i] {
                        let _ = self.fx.set_index(i, v);
                    }
                }
                self.modulation_dirty = false;
            }
            self.fx.run(
                &il[offset..end],
                &ir[offset..end],
                key.map(|(l, r)| (&l[offset..end], &r[offset..end])),
                &mut ol[offset..end],
                &mut orr[offset..end],
            );
            for i in offset + 1..end {
                self.modulation.sources(1, kl[i].abs().max(kr[i].abs()) as f64);
            }
            self.modulation_phase = (self.modulation_phase + end - offset) % 32;
            offset = end;
        }
    }

    fn apply_event_rt(&mut self, id: u32, value: f64) -> bool {
        if id == dsp::TRANSPORT_TEMPO_EVENT {
            self.modulation.tempo = value;
            self.fx.set_transport_tempo(value);
            true
        } else if let Some(note) = decode_note(id, value) {
            match note {
                NoteEvent::On { key, velocity } => {
                    self.fx.trigger_note(velocity);
                    self.modulation.note_on_channel(((id >> 16) & 15) as u8, key, velocity);
                }
                NoteEvent::Off { key } => {
                    self.modulation.note_off_channel(((id >> 16) & 15) as u8, key);
                }
            }
            true
        } else if let Some(event) = decode_midi(id, value) {
            match event {
                MidiEvent::Control { channel, controller, value } => {
                    let mut writes = [(0, 0.0); 8];
                    let n = self.modulation.control(channel, controller, value, &mut writes);
                    for &(index, normalized) in &writes[..n] {
                        if let Some(d) = self.validation_descs.get(index) {
                            if self.automatable[index] {
                                let v = dsp::modulation::denormalize(d, normalized);
                                if !self.set_index_rt(index, v) {
                                    return false;
                                }
                            }
                        }
                    }
                }
                MidiEvent::PitchBend { value, .. } => self.modulation.bend = value,
                MidiEvent::Pressure { value, .. } | MidiEvent::PolyPressure { value, .. } => {
                    self.modulation.pressure = value
                }
            }
            true
        } else {
            self.set_index_rt(id as usize, value)
        }
    }

    fn valid_events(&self, frames: usize, key: Option<(&[f32], &[f32])>, events: &[ParamEvent]) -> bool {
        if key.is_some_and(|(kl, kr)| kl.len() != frames || kr.len() != frames) {
            return false;
        }
        if events.len() > MAX_PARAM_EVENTS {
            return false;
        }
        let mut previous = 0;
        for &(id, offset, value) in events {
            if offset as usize >= frames || offset < previous {
                return false;
            }
            previous = offset;
            if id & NOTE_EVENT != 0 {
                if !valid_note_event(id, value) {
                    return false;
                }
            } else if id & MIDI_EVENT != 0 && id != dsp::TRANSPORT_TEMPO_EVENT {
                if decode_midi(id, value).is_none() {
                    return false;
                }
            } else {
                if !self.validate_one_rt(id as usize, value) {
                    return false;
                }
            }
        }
        true
    }

    fn process_with_rt(
        &mut self,
        il: &[f32],
        ir: &[f32],
        key: Option<(&[f32], &[f32])>,
        ol: &mut [f32],
        orr: &mut [f32],
        events: &[ParamEvent],
    ) -> bool {
        if il.len() != ir.len() || il.len() != ol.len() || il.len() != orr.len() {
            return false;
        }
        if !self.valid_events(il.len(), key, events) {
            return false;
        }
        if !il.is_empty() {
            self.fx.begin_audio();
        }
        let (mut start, mut next) = (0, 0);
        while start < il.len() {
            while next < events.len() && events[next].1 as usize == start {
                let (id, _, value) = events[next];
                if !self.apply_event_rt(id, value) {
                    return false;
                }
                next += 1;
            }
            let end = events.get(next).map_or(il.len(), |e| e.1 as usize);
            self.run(
                &il[start..end],
                &ir[start..end],
                key.map(|(l, r)| (&l[start..end], &r[start..end])),
                &mut ol[start..end],
                &mut orr[start..end],
            );
            start = end;
        }
        true
    }
}

trait BuiltinInner: Send {
    fn param_count(&self) -> usize;
    fn value_at(&self, index: usize) -> f64;
    fn descriptors(&self) -> Vec<ParamDesc>;
    fn automation_params(&self) -> Result<Vec<AutomationParam>, String>;
    fn set_param(&mut self, id: &str, value: f64) -> Result<(), String>;
    fn set_index_rt(&mut self, index: usize, value: f64) -> bool;
    fn state(&self) -> Vec<u8>;
    fn set_state(&mut self, data: &[u8]) -> Result<(), String>;
    fn midi_events(&mut self, events: &[(u32, f64)]) -> Result<(), String>;
    fn apply_midi_rt(&mut self, id: u32, value: f64);
    fn valid_events(&self, frames: usize, key: Option<(&[f32], &[f32])>, events: &[ParamEvent]) -> bool;
    fn process_rt(
        &mut self,
        il: &[f32],
        ir: &[f32],
        key: Option<(&[f32], &[f32])>,
        ol: &mut [f32],
        orr: &mut [f32],
        events: &[ParamEvent],
    ) -> bool;
    fn gain_reduction_db(&self) -> Option<f64>;
    fn meter_control(&self) -> (bool, u64);
    fn reset_meters(&mut self);
    fn latency(&self) -> u32;
    fn reconfigure(&mut self, sample_rate: f64);
}

impl BuiltinInner for GainEffect {
    fn param_count(&self) -> usize {
        1
    }
    fn value_at(&self, index: usize) -> f64 {
        if index == 0 { self.gain_db } else { 0.0 }
    }
    fn descriptors(&self) -> Vec<ParamDesc> {
        self.descs()
    }
    fn automation_params(&self) -> Result<Vec<AutomationParam>, String> {
        let desc = self.descs().remove(0);
        let target = ParamTarget::from_desc(0, &desc).map_err(|e| e.to_string())?;
        Ok(vec![AutomationParam { id: desc.id, target }])
    }
    fn set_param(&mut self, id: &str, value: f64) -> Result<(), String> {
        GainEffect::set_param(self, id, value)
    }
    fn set_index_rt(&mut self, index: usize, value: f64) -> bool {
        GainEffect::set_index(self, index, value).is_ok()
    }
    fn state(&self) -> Vec<u8> {
        format!("{}", self.gain_db).into_bytes()
    }
    fn set_state(&mut self, data: &[u8]) -> Result<(), String> {
        let s = std::str::from_utf8(data).map_err(|e| e.to_string())?;
        let db: f64 = s.trim().parse().map_err(|e| format!("bad state: {e}"))?;
        self.set_param("gain_db", db)
    }
    fn midi_events(&mut self, _events: &[(u32, f64)]) -> Result<(), String> {
        Err("native MIDI unavailable".into())
    }
    fn apply_midi_rt(&mut self, _id: u32, _value: f64) {}
    fn valid_events(&self, frames: usize, key: Option<(&[f32], &[f32])>, events: &[ParamEvent]) -> bool {
        key.is_none_or(|(kl, kr)| kl.len() == frames && kr.len() == frames)
            && GainEffect::valid_events(self, frames, events)
    }
    fn process_rt(
        &mut self,
        il: &[f32],
        ir: &[f32],
        key: Option<(&[f32], &[f32])>,
        ol: &mut [f32],
        orr: &mut [f32],
        events: &[ParamEvent],
    ) -> bool {
        if key.is_some_and(|(kl, kr)| kl.len() != il.len() || kr.len() != il.len()) {
            return false;
        }
        GainEffect::process_with_rt(self, il, ir, ol, orr, events)
    }
    fn gain_reduction_db(&self) -> Option<f64> {
        None
    }
    fn meter_control(&self) -> (bool, u64) {
        (false, 0)
    }
    fn reset_meters(&mut self) {}
    fn latency(&self) -> u32 {
        0
    }
    fn reconfigure(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
    }
}

impl<E: Effect + 'static> BuiltinInner for Builtin<E> {
    fn param_count(&self) -> usize {
        Builtin::param_count(self)
    }
    fn value_at(&self, index: usize) -> f64 {
        Builtin::value_at(self, index)
    }
    fn descriptors(&self) -> Vec<ParamDesc> {
        Builtin::descriptors(self)
    }
    fn automation_params(&self) -> Result<Vec<AutomationParam>, String> {
        self.descriptors()
            .into_iter()
            .enumerate()
            .filter(|(i, _)| *i >= self.base_values.len() || self.automatable[*i])
            .map(|(i, d)| {
                let target = ParamTarget::from_desc(i as u32, &d).map_err(|e| e.to_string())?;
                Ok(AutomationParam { id: d.id, target })
            })
            .collect()
    }
    fn set_param(&mut self, id: &str, value: f64) -> Result<(), String> {
        let i = self.index_of(id).ok_or_else(|| format!("unknown param {id}"))?;
        self.validate([(i, value)])?;
        self.set_index(i, value)
    }
    fn set_index_rt(&mut self, index: usize, value: f64) -> bool {
        if !self.validate_one_rt(index, value) {
            return false;
        }
        Builtin::set_index_rt(self, index, value)
    }
    fn state(&self) -> Vec<u8> {
        dsp::state_json(&self.descriptors())
    }
    fn set_state(&mut self, data: &[u8]) -> Result<(), String> {
        let writes = dsp::parse_state(data)?
            .into_iter()
            .map(|(id, v)| {
                self.index_of(&id)
                    .map(|i| (i, v))
                    .ok_or_else(|| format!("unknown param {id} in state"))
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.validate(writes.iter().copied())?;
        for (i, v) in writes {
            self.set_index(i, v)?;
        }
        Ok(())
    }
    fn midi_events(&mut self, events: &[(u32, f64)]) -> Result<(), String> {
        if events.len() > 1024
            || events
                .iter()
                .any(|&(id, v)| !valid_note_event(id, v) && decode_midi(id, v).is_none())
        {
            return Err("invalid MIDI batch".into());
        }
        for &(id, v) in events {
            let _ = self.apply_event_rt(id, v);
        }
        Ok(())
    }
    fn apply_midi_rt(&mut self, id: u32, value: f64) {
        let _ = self.apply_event_rt(id, value);
    }
    fn valid_events(&self, frames: usize, key: Option<(&[f32], &[f32])>, events: &[ParamEvent]) -> bool {
        Builtin::valid_events(self, frames, key, events)
    }
    fn process_rt(
        &mut self,
        il: &[f32],
        ir: &[f32],
        key: Option<(&[f32], &[f32])>,
        ol: &mut [f32],
        orr: &mut [f32],
        events: &[ParamEvent],
    ) -> bool {
        Builtin::process_with_rt(self, il, ir, key, ol, orr, events)
    }
    fn gain_reduction_db(&self) -> Option<f64> {
        self.fx.gain_reduction_db()
    }
    fn meter_control(&self) -> (bool, u64) {
        self.fx.meter_control()
    }
    fn reset_meters(&mut self) {
        self.fx.reset_meters();
    }
    fn latency(&self) -> u32 {
        self.fx.latency()
    }
    fn reconfigure(&mut self, sample_rate: f64) {
        self.fx.set_sample_rate(sample_rate);
        self.modulation.set_sample_rate(sample_rate);
    }
}

fn build_dsp(id: &str, sample_rate: f64) -> Option<Box<dyn BuiltinInner>> {
    fn wrap<E: Effect + 'static>(rate: f64, f: fn(f64) -> E) -> Box<dyn BuiltinInner> {
        Box::new(Builtin::new(f(rate), rate))
    }
    Some(match id {
        BUILTIN_GAIN_ID => Box::new(GainEffect::new(sample_rate)),
        dsp::EQ_ID => wrap(sample_rate, EqProcessor::new),
        dsp::COMPRESSOR_ID => wrap(sample_rate, |r| Table(CompProcessor::new(r))),
        dsp::GATE_ID => wrap(sample_rate, |r| Table(GateProcessor::new(r))),
        dsp::DEESSER_ID => wrap(sample_rate, |r| Table(DeesserProcessor::new(r))),
        dsp::LIMITER_ID => wrap(sample_rate, |r| Table(LimiterProcessor::new(r))),
        dsp::REVERB_ID => wrap(sample_rate, |r| Table(ReverbProcessor::new(r))),
        dsp::DELAY_ID => wrap(sample_rate, |r| Table(DelayProcessor::new(r))),
        dsp::SATURATION_ID => wrap(sample_rate, |r| Table(SaturationProcessor::new(r))),
        dsp::MULTIBAND_ID => wrap(sample_rate, |r| Table(MultibandProcessor::new(r))),
        dsp::FILTER_ID => wrap(sample_rate, |r| Table(FilterProcessor::new(r))),
        dsp::SIMPLON_ID => wrap(sample_rate, |r| Table(SimplonProcessor::new(r))),
        dsp::MICRO_ID => wrap(sample_rate, |r| Table(MicroProcessor::new(r))),
        _ => return None,
    })
}

/// Lock-free SeqLock parameter snapshot shared from control thread to RT callback.
struct SharedParamBank {
    epoch: AtomicU64,
    values: Vec<AtomicU64>,
}

impl SharedParamBank {
    fn from_dsp(dsp: &dyn BuiltinInner) -> Self {
        let count = dsp.param_count();
        let values = (0..count)
            .map(|i| AtomicU64::new(dsp.value_at(i).to_bits()))
            .collect();
        Self { epoch: AtomicU64::new(0), values }
    }

    fn publish_from(&self, dsp: &dyn BuiltinInner) {
        let prev = self.epoch.load(Ordering::Relaxed);
        self.epoch.store(prev.wrapping_add(1), Ordering::Release);
        for (i, slot) in self.values.iter().enumerate() {
            slot.store(dsp.value_at(i).to_bits(), Ordering::Relaxed);
        }
        self.epoch.store(prev.wrapping_add(2), Ordering::Release);
    }
}

struct ControlState {
    mirror: Box<dyn BuiltinInner>,
    capture: Option<TelemetryCapture>,
    last_meter_epoch: u64,
    last_telemetry_reset_epoch: u64,
    scratch_in: [Vec<f32>; 2],
    midi_tx: Option<rtrb::Producer<(u32, f64)>>,
}

/// Control-thread handle for one in-process built-in effect instance.
pub struct BuiltinHandle {
    id: String,
    name: String,
    sample_rate: f64,
    offline: bool,
    bypass: Arc<AtomicBool>,
    latency: AtomicU32,
    automation_fault: Arc<AtomicBool>,
    telemetry: Arc<LiveTelemetry>,
    bank: Arc<SharedParamBank>,
    processor_taken: AtomicBool,
    control: Mutex<ControlState>,
}

impl BuiltinHandle {
    pub fn new(plugin_id: &str, sample_rate: f64, offline: bool) -> Option<Arc<Self>> {
        Self::create(plugin_id, sample_rate, offline, offline)
    }

    /// Instantiate an offline handle without per-sample `TelemetryCapture`
    /// overhead (for batch export or preset calibration sweeps).
    pub fn new_without_telemetry(plugin_id: &str, sample_rate: f64, offline: bool) -> Option<Arc<Self>> {
        Self::create(plugin_id, sample_rate, offline, false)
    }

    fn create(
        plugin_id: &str,
        sample_rate: f64,
        offline: bool,
        offline_telemetry: bool,
    ) -> Option<Arc<Self>> {
        let mirror = build_dsp(plugin_id, sample_rate)?;
        let name = if plugin_id == BUILTIN_GAIN_ID {
            "Verdant Gain (builtin)".to_string()
        } else {
            dsp::display_name(plugin_id).unwrap_or(plugin_id).to_string()
        };
        let latency = AtomicU32::new(mirror.latency());
        let bank = Arc::new(SharedParamBank::from_dsp(mirror.as_ref()));
        let capture = offline_telemetry
            .then(|| TelemetryCapture::new(sample_rate).ok())
            .flatten();
        let scratch_in = if offline {
            [vec![0.0; MAX_BLOCK], vec![0.0; MAX_BLOCK]]
        } else {
            [Vec::new(), Vec::new()]
        };
        Some(Arc::new(Self {
            id: plugin_id.to_string(),
            name,
            sample_rate,
            offline,
            bypass: Arc::new(AtomicBool::new(false)),
            latency,
            automation_fault: Arc::new(AtomicBool::new(false)),
            telemetry: Arc::new(LiveTelemetry::new()),
            bank,
            processor_taken: AtomicBool::new(false),
            control: Mutex::new(ControlState {
                mirror,
                capture,
                last_meter_epoch: 0,
                last_telemetry_reset_epoch: 0,
                scratch_in,
                midi_tx: None,
            }),
        }))
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_bypass(&self, on: bool) {
        self.bypass.store(on, Ordering::Release);
    }

    pub fn bypassed(&self) -> bool {
        self.bypass.load(Ordering::Acquire)
    }

    pub fn latency_samples(&self) -> u32 {
        self.latency.load(Ordering::Acquire)
    }

    pub fn automation_faulted(&self) -> bool {
        self.automation_fault.load(Ordering::Acquire)
    }

    pub fn params(&self) -> Vec<ParamDesc> {
        self.control.lock().unwrap().mirror.descriptors()
    }

    pub fn automation_params(&self) -> Result<Vec<AutomationParam>, String> {
        self.control.lock().unwrap().mirror.automation_params()
    }

    pub fn set_param(&self, param_id: &str, value: f64) -> Result<(), String> {
        if !value.is_finite() {
            return Err("parameter must be finite".into());
        }
        let mut ctrl = self.control.lock().unwrap();
        ctrl.mirror.set_param(param_id, value)?;
        self.latency.store(ctrl.mirror.latency(), Ordering::Release);
        let (_, epoch) = ctrl.mirror.meter_control();
        if epoch != ctrl.last_meter_epoch {
            ctrl.last_meter_epoch = epoch;
            self.telemetry.request_meter_reset();
            if let Some(cap) = ctrl.capture.as_mut() {
                cap.reset_meters();
                self.telemetry.publish(cap);
            }
        }
        self.bank.publish_from(ctrl.mirror.as_ref());
        Ok(())
    }

    pub fn state(&self) -> Vec<u8> {
        self.control.lock().unwrap().mirror.state()
    }

    pub fn set_state(&self, data: &[u8]) -> Result<(), String> {
        let mut ctrl = self.control.lock().unwrap();
        ctrl.mirror.set_state(data)?;
        self.latency.store(ctrl.mirror.latency(), Ordering::Release);
        let (_, epoch) = ctrl.mirror.meter_control();
        if epoch != ctrl.last_meter_epoch {
            ctrl.last_meter_epoch = epoch;
            self.telemetry.request_meter_reset();
            if let Some(cap) = ctrl.capture.as_mut() {
                cap.reset_meters();
                self.telemetry.publish(cap);
            }
        }
        self.bank.publish_from(ctrl.mirror.as_ref());
        Ok(())
    }

    pub fn midi_events(&self, events: &[(u32, f64)]) -> Result<(), String> {
        let mut ctrl = self.control.lock().unwrap();
        ctrl.mirror.midi_events(events)?;
        if let Some(tx) = ctrl.midi_tx.as_mut() {
            for &ev in events {
                let _ = tx.push(ev);
            }
        }
        Ok(())
    }

    pub fn reset_meters(&self) {
        self.telemetry.request_meter_reset();
        let mut ctrl = self.control.lock().unwrap();
        ctrl.mirror.reset_meters();
        ctrl.last_meter_epoch = ctrl.mirror.meter_control().1;
        if let Some(cap) = ctrl.capture.as_mut() {
            cap.reset_meters();
            self.telemetry.publish(cap);
        }
    }

    pub fn telemetry_frame(&self) -> Option<TelemetryFrame> {
        if self.offline {
            let mut ctrl = self.control.lock().unwrap();
            let reset_epoch = self.telemetry.meter_reset_epoch();
            let pending = reset_epoch != ctrl.last_telemetry_reset_epoch;
            if pending {
                ctrl.last_telemetry_reset_epoch = reset_epoch;
                if let Some(cap) = ctrl.capture.as_mut() {
                    cap.reset_meters();
                }
            }
            return ctrl.capture.as_ref().map(|cap| cap.frame());
        }
        self.telemetry.frame()
    }

    pub fn telemetry(&self) -> &Arc<LiveTelemetry> {
        &self.telemetry
    }

    pub fn reconfigure(&self, sample_rate: f64) {
        let mut ctrl = self.control.lock().unwrap();
        ctrl.mirror.reconfigure(sample_rate);
        self.latency.store(ctrl.mirror.latency(), Ordering::Release);
        self.bank.publish_from(ctrl.mirror.as_ref());
    }

    /// Take the single RT `Processor` for live playback. Preallocates all DSP
    /// state, scratch buffers, telemetry capture, and SPSC MIDI ring on the
    /// control thread. Returns `None` for offline handles or if already taken.
    pub fn take_processor(&self) -> Option<Box<dyn Processor>> {
        if self.offline || self.processor_taken.swap(true, Ordering::AcqRel) {
            return None;
        }
        let mut ctrl = self.control.lock().unwrap();
        let mut dsp = build_dsp(&self.id, self.sample_rate)?;
        let state = ctrl.mirror.state();
        let _ = dsp.set_state(&state);
        let count = dsp.param_count();
        let control_shadow: Vec<f64> = (0..count).map(|i| dsp.value_at(i)).collect();
        let pending_values = control_shadow.clone();
        let applied_epoch = self.bank.epoch.load(Ordering::Acquire);
        let (midi_tx, midi_rx) = rtrb::RingBuffer::new(MIDI_RING_CAPACITY);
        ctrl.midi_tx = Some(midi_tx);
        let capture = TelemetryCapture::new(self.sample_rate).ok()?;
        let mut proc = BuiltinProcessor {
            name: self.name.clone(),
            dsp,
            bypass: self.bypass.clone(),
            automation_fault: self.automation_fault.clone(),
            bank: self.bank.clone(),
            applied_epoch,
            control_shadow,
            pending_values,
            midi_rx,
            capture,
            telemetry: self.telemetry.clone(),
            last_meter_epoch: ctrl.last_meter_epoch,
            last_reset_epoch: self.telemetry.meter_reset_epoch(),
            scratch_in: [vec![0.0; MAX_BLOCK], vec![0.0; MAX_BLOCK]],
            scratch_out: [vec![0.0; MAX_BLOCK], vec![0.0; MAX_BLOCK]],
        };
        proc.sync_control_params();
        Some(Box::new(proc))
    }

    /// Synchronous offline processing for export. Rejects any invalid event
    /// slice atomically before mutating DSP state or audio buffers.
    pub fn process_offline_keyed(
        &self,
        l: &mut [f32],
        r: &mut [f32],
        key: Option<(&[f32], &[f32])>,
        events: &[ParamEvent],
    ) -> Result<(), String> {
        if !self.offline || self.processor_taken.load(Ordering::Acquire) {
            return Err("offline processing requires an export-owned host".into());
        }
        if l.len() != r.len() {
            return Err("offline stereo lengths differ".into());
        }
        if key.is_some_and(|(kl, kr)| kl.len() != l.len() || kr.len() != l.len()) {
            return Err("offline sidechain length differs".into());
        }
        validate_event_quanta(events, l.len(), DSP_QUANTUM_FRAMES, 0, 0)
            .map_err(|e| e.to_string())?;
        let mut ctrl = self.control.lock().unwrap();
        if !ctrl.mirror.valid_events(l.len(), key, events) {
            return Err("invalid builtin automation block".into());
        }
        if self.bypassed() {
            return Ok(());
        }
        let mut offset = 0;
        let mut next_event = 0;
        let total = l.len();
        let mut chunk_events = Vec::new();
        while offset < total {
            let n = (total - offset).min(MAX_BLOCK);
            chunk_events.clear();
            while next_event < events.len() && (events[next_event].1 as usize) < offset + n {
                let (id, sample_offset, val) = events[next_event];
                chunk_events.push((id, sample_offset - offset as u32, val));
                next_event += 1;
            }
            let ControlState { mirror, capture, last_meter_epoch, scratch_in, .. } = &mut *ctrl;
            scratch_in[0][..n].copy_from_slice(&l[offset..offset + n]);
            scratch_in[1][..n].copy_from_slice(&r[offset..offset + n]);
            let chunk_key = key.map(|(kl, kr)| (&kl[offset..offset + n], &kr[offset..offset + n]));
            if !mirror.process_rt(
                &scratch_in[0][..n],
                &scratch_in[1][..n],
                chunk_key,
                &mut l[offset..offset + n],
                &mut r[offset..offset + n],
                &chunk_events,
            ) {
                return Err("builtin offline processing failed".into());
            }
            if let Some(cap) = capture.as_mut() {
                let (paused, epoch) = mirror.meter_control();
                if epoch != *last_meter_epoch {
                    cap.reset_meters();
                    *last_meter_epoch = epoch;
                }
                cap.pause_meters(paused);
                if cap
                    .capture(
                        &scratch_in[0][..n],
                        &scratch_in[1][..n],
                        &l[offset..offset + n],
                        &r[offset..offset + n],
                    )
                    .is_ok()
                {
                    cap.record_gain_reduction(mirror.gain_reduction_db());
                }
            }
            offset += n;
        }
        Ok(())
    }
}

/// Real-time in-process built-in effect `Processor`.
/// Strictly zero-allocation, lock-free, and I/O-free on the audio callback.
pub struct BuiltinProcessor {
    name: String,
    dsp: Box<dyn BuiltinInner>,
    bypass: Arc<AtomicBool>,
    automation_fault: Arc<AtomicBool>,
    bank: Arc<SharedParamBank>,
    applied_epoch: u64,
    control_shadow: Vec<f64>,
    pending_values: Vec<f64>,
    midi_rx: rtrb::Consumer<(u32, f64)>,
    capture: TelemetryCapture,
    telemetry: Arc<LiveTelemetry>,
    last_meter_epoch: u64,
    last_reset_epoch: u64,
    scratch_in: [Vec<f32>; 2],
    scratch_out: [Vec<f32>; 2],
}

impl BuiltinProcessor {
    fn sync_control_params(&mut self) {
        let seq1 = self.bank.epoch.load(Ordering::Acquire);
        if seq1 != self.applied_epoch && (seq1 & 1) == 0 {
            for (dst, src) in self.pending_values.iter_mut().zip(&self.bank.values) {
                *dst = f64::from_bits(src.load(Ordering::Relaxed));
            }
            std::sync::atomic::fence(Ordering::Acquire);
            let seq2 = self.bank.epoch.load(Ordering::Acquire);
            if seq1 == seq2 {
                for i in 0..self.pending_values.len() {
                    let v = self.pending_values[i];
                    if v != self.control_shadow[i] {
                        let _ = self.dsp.set_index_rt(i, v);
                        self.control_shadow[i] = v;
                    }
                }
                self.applied_epoch = seq2;
            }
        }
        while let Ok((id, value)) = self.midi_rx.pop() {
            self.dsp.apply_midi_rt(id, value);
        }
        let reset_epoch = self.telemetry.meter_reset_epoch();
        if reset_epoch != self.last_reset_epoch {
            self.capture.reset_meters();
            self.last_reset_epoch = reset_epoch;
        }
    }

    fn process_inner(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        key: Option<(&[f32], &[f32])>,
        events: &[ParamEvent],
    ) -> bool {
        let frames = left.len();
        if frames != right.len() || frames > MAX_BLOCK {
            self.automation_fault.store(true, Ordering::Release);
            return false;
        }
        self.sync_control_params();
        if !self.dsp.valid_events(frames, key, events) {
            self.automation_fault.store(true, Ordering::Release);
            return false;
        }
        if frames == 0 {
            return true;
        }
        self.scratch_in[0][..frames].copy_from_slice(left);
        self.scratch_in[1][..frames].copy_from_slice(right);
        let bypassed = self.bypass.load(Ordering::Acquire);
        let ok = if bypassed {
            let [out_l_buf, out_r_buf] = &mut self.scratch_out;
            self.dsp.process_rt(
                &self.scratch_in[0][..frames],
                &self.scratch_in[1][..frames],
                key,
                &mut out_l_buf[..frames],
                &mut out_r_buf[..frames],
                events,
            )
        } else {
            self.dsp.process_rt(
                &self.scratch_in[0][..frames],
                &self.scratch_in[1][..frames],
                key,
                left,
                right,
                events,
            )
        };
        if !ok {
            self.automation_fault.store(true, Ordering::Release);
            return false;
        }
        let (out_l, out_r) = if bypassed {
            (&self.scratch_out[0][..frames], &self.scratch_out[1][..frames])
        } else {
            (&left[..], &right[..])
        };
        let (paused, epoch) = self.dsp.meter_control();
        if epoch != self.last_meter_epoch {
            self.capture.reset_meters();
            self.last_meter_epoch = epoch;
        }
        self.capture.pause_meters(paused);
        if self
            .capture
            .capture(
                &self.scratch_in[0][..frames],
                &self.scratch_in[1][..frames],
                out_l,
                out_r,
            )
            .is_ok()
        {
            self.capture.record_gain_reduction(self.dsp.gain_reduction_db());
            if self.telemetry.publish_if_due(&self.capture) {
                // published_reset_epoch updated inside publish_if_due -> publish
            }
        }
        true
    }
}

impl Processor for BuiltinProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        let _ = self.process_inner(left, right, None, &[]);
    }

    fn process_automated(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        events: &[(u32, u32, f64)],
    ) -> bool {
        self.process_inner(left, right, None, events)
    }

    fn process_keyed(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        key: (&[f32], &[f32]),
        events: &[(u32, u32, f64)],
    ) -> bool {
        self.process_inner(left, right, Some(key), events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin_dsp::EFFECT_IDS;

    #[test]
    fn in_process_builtin_gain_has_zero_transport_latency_and_updates_params() {
        let handle = BuiltinHandle::new(BUILTIN_GAIN_ID, 48_000.0, false).unwrap();
        assert_eq!(handle.latency_samples(), 0);
        handle.set_param("gain_db", -6.020599913279624).unwrap();
        let mut proc = handle.take_processor().unwrap();
        assert!(handle.take_processor().is_none());
        let mut l = [0.5f32; 64];
        let mut r = [-0.5f32; 64];
        proc.process(&mut l, &mut r);
        assert!((l[0] - 0.25).abs() < 1e-5);
        assert!((r[0] + 0.25).abs() < 1e-5);
        // Live param update from control thread arrives on next RT block without locks.
        handle.set_param("gain_db", 0.0).unwrap();
        let mut l2 = [0.5f32; 64];
        let mut r2 = [-0.5f32; 64];
        proc.process(&mut l2, &mut r2);
        assert!((l2[0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn all_twelve_builtin_effects_instantiate_and_process_in_process() {
        for id in EFFECT_IDS {
            let handle = BuiltinHandle::new(id, 48_000.0, false).unwrap();
            let mut proc = handle.take_processor().unwrap();
            let mut l = [0.1f32; 256];
            let mut r = [-0.1f32; 256];
            proc.process(&mut l, &mut r);
            assert!(l.iter().chain(&r).all(|v| v.is_finite()), "{id}");
        }
    }

    #[test]
    fn meter_reset_is_immediately_observable_even_when_paused() {
        let handle = BuiltinHandle::new(dsp::MICRO_ID, 48_000.0, false).unwrap();
        let mut proc = handle.take_processor().unwrap();
        for block in 0..80 {
            let mut l: [f32; 256] = std::array::from_fn(|i| {
                (0.25 * (std::f64::consts::TAU * 1000.0 * (block * 256 + i) as f64 / 48_000.0).sin()) as f32
            });
            let mut r = l;
            proc.process(&mut l, &mut r);
        }
        let before = handle.telemetry_frame().unwrap().analyze(std::time::Instant::now()).unwrap();
        assert!(before.loudness.unwrap().integrated_lufs > -100.0);
        handle.reset_meters();
        let after = handle.telemetry_frame().unwrap().analyze(std::time::Instant::now()).unwrap();
        assert_eq!(after.frames_total, before.frames_total);
        assert_eq!(after.loudness.unwrap().integrated_lufs, -120.0);
    }
}
