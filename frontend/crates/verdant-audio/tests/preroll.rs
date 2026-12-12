use verdant_audio::{ChannelSettings, Clip, Processor, StereoClip, Timeline};
use verdant_audio::automation_clock::{ChannelAutomation, NativeParameterLane, NativePluginSchedule, SampleCurve, SampleInterpolation, SamplePoint};
use verdant_audio::engine::{GainProcessor, channel};

struct AutomatedGain(f32);
impl Processor for AutomatedGain {
    fn name(&self) -> &str { "pre-roll gain fixture" }
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        for sample in left.iter_mut().chain(right) { *sample *= self.0; }
    }
    fn process_automated(&mut self, left: &mut [f32], right: &mut [f32], events: &[(u32, u32, f64)]) -> bool {
        let mut next = 0;
        for index in 0..left.len() {
            while let Some(&(_, _, value)) = events.get(next).filter(|event| event.1 as usize == index) {
                self.0 = value as f32;
                next += 1;
            }
            left[index] *= self.0;
            right[index] *= self.0;
        }
        true
    }
}

fn curve(values: [(u64, f64); 2]) -> SampleCurve {
    SampleCurve::new(values.into_iter().map(|(sample, value)| SamplePoint {
        sample, value, interpolation: SampleInterpolation::Step,
    }).collect()).unwrap()
}

fn fixture() -> (Timeline, Timeline) {
    let mut timeline = Timeline::new(48_000, vec![Clip {
        start: 0, samples: vec![0.4; 9].into(), gain: 1., track: 0,
    }]);
    timeline.automation.tracks = vec![ChannelAutomation {
        pan: curve([(0, -1000.), (1, 1000.)]), ..Default::default()
    }, ChannelAutomation::default()];
    timeline.native_automation = vec![vec![Some(NativePluginSchedule {
        instance_id: "gain".into(), parameters: vec![NativeParameterLane {
            native_id: 0, fallback: 1., curve: curve([(0, 1.), (1, 2.)]),
        }],
    })]];
    let preroll = Timeline::with_stereo(48_000, vec![Clip {
        start: 0, samples: vec![0.2; 11].into(), gain: 1., track: 0,
    }], vec![StereoClip {
        start: 0, samples: vec![0.8; 22].into(), gain: 1., pan: 0., track: 1,
    }]);
    (timeline, preroll)
}

#[test]
fn consonants_and_count_in_share_zero_without_advancing_mixer_or_plugin_automation() {
    for block in [1, 7, 64] {
        for count_in in [0, 19] {
            let (timeline, preroll) = fixture();
            let (mut control, mut rt) = channel(48_000, block);
            control.set_channel(0, ChannelSettings { gain: 0.5, pan: 0., mute: false, solo: false });
            control.set_channel(1, ChannelSettings { gain: 1., pan: 0., mute: true, solo: false });
            assert!(control.set_chain(0, vec![Box::new(AutomatedGain(1.))]));
            assert!(control.set_master_chain(vec![Box::new(GainProcessor(0.5))]));
            control.set_timeline(timeline);
            assert!(control.play_with_preroll(preroll, (count_in > 0).then(|| vec![0.01; count_in].into())));
            let prefix = count_in.max(11);
            let mut position = 0;
            while position < prefix + 9 {
                let frames = block.min(prefix + 9 - position);
                let mut pcm = vec![0.; frames * 2];
                rt.process(&mut pcm, 2);
                for (offset, stereo) in pcm.chunks_exact(2).enumerate() {
                    let at = position + offset;
                    let expected = if at < prefix {
                        let click = if count_in > 0 { 0.01 } else { 0. };
                        [click + if at >= prefix - 11 { 0.05 } else { 0. }, click]
                    } else if at == prefix { [0.1, 0.] } else { [0., 0.2] };
                    for (actual, expected) in stereo.iter().zip(expected) {
                        assert!((actual - expected).abs() < 1e-7, "block={block}, count-in={count_in}, frame={at}: {stereo:?}");
                    }
                }
                position += frames;
                assert_eq!(control.position(), position.saturating_sub(prefix) as u64);
                assert_eq!(control.preroll_remaining_frames(), prefix.saturating_sub(position) as u64);
                control.maintain();
            }
        }
    }
}

#[test]
fn paused_preroll_resumes_and_a_seek_discards_its_remaining_consonants() {
    let (timeline, preroll) = fixture();
    let (mut control, mut rt) = channel(48_000, 64);
    control.set_timeline(timeline);
    assert!(control.play_with_preroll(preroll, None));
    rt.process(&mut [0.; 8], 2);
    assert_eq!(control.position(), 0);
    assert_eq!(control.preroll_remaining_frames(), 7);
    control.pause();
    rt.process(&mut [0.; 8], 2);
    assert_eq!(control.preroll_remaining_frames(), 7);
    assert!(control.play_with_preroll(Timeline::new(48_000, Vec::new()), None));
    rt.process(&mut [0.; 8], 2);
    assert_eq!(control.position(), 0);
    assert_eq!(control.preroll_remaining_frames(), 3);
    control.seek(2);
    let mut pcm = [0.; 4];
    rt.process(&mut pcm, 2);
    assert_eq!(control.preroll_remaining_frames(), 0);
    assert_eq!(control.position(), 4);
    assert_eq!(pcm, [0., 0.4, 0., 0.4]);
}

#[test]
fn pausing_exactly_after_the_prefix_does_not_replay_it_but_seek_zero_rearms_it() {
    let (timeline, preroll) = fixture();
    let (mut control, mut rt) = channel(48_000, 64);
    control.set_timeline(timeline);
    assert!(control.play_with_preroll(preroll.clone(), None));
    rt.process(&mut [0.; 22], 2);
    assert_eq!(control.position(), 0);
    assert_eq!(control.preroll_remaining_frames(), 0);
    assert!(control.preroll_completed());
    control.pause();
    rt.process(&mut [0.; 2], 2);
    assert!(control.preroll_completed(), "pausing at the exact boundary retains the emitted prefix");
    // This is the GUI's resume decision: a completed prefix is not queued again.
    let next = if !control.preroll_completed() { preroll.clone() } else { Timeline::new(48_000, Vec::new()) };
    assert!(control.play_with_preroll(next, None));
    let mut vowel = [0.; 2];
    rt.process(&mut vowel, 2);
    assert_eq!(vowel, [0.4, 0.]);
    assert_eq!(control.position(), 1);
    control.seek(0);
    assert!(!control.preroll_completed(), "an explicit seek to zero starts a new onset");
    assert!(control.play_with_preroll(preroll, None));
    rt.process(&mut [0.; 2], 2);
    assert_eq!(control.position(), 0);
    assert_eq!(control.preroll_remaining_frames(), 10);
}
