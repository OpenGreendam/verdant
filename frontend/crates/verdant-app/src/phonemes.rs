//! Duration controls expose the frontend allocation budget. Vowel-anchored
//! scheduling separately shows the materialized plan, including adjacent tails.
use super::*;
use verdant_backend::adapter::{Diagnostic, NoteSupport, minimum_segment_seconds, note_support};
use verdant_backend::phoneme_timing::{PhonemeBudget, minimum_permille, note_budget};

pub struct PhonemeTiming {
    pub labels: Vec<String>,
    pub weights: Vec<u32>,
    pub seconds: f64,
    pub minimum_segment_seconds: f64,
    #[allow(dead_code)]
    pub initial_seconds: f64,
    #[allow(dead_code)]
    pub durations: Vec<f64>,
    #[allow(dead_code)]
    pub explicit: bool,
    pub editable: bool,
}

pub struct ScheduledPhonemeTiming {
    pub prefix_seconds: f64,
    pub tail_trim_seconds: f64,
    pub durations: Vec<f64>,
}

type ScheduledNote = (usize, usize, usize);

#[derive(Default)]
pub(crate) struct ScheduledPhonemes(HashMap<TrackId, HashMap<String, ScheduledNote>>);

impl ScheduledPhonemes {
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn rebuild(&mut self, plans: &[PhrasePlan]) {
        self.clear();
        for (plan_index, plan) in plans.iter().enumerate() {
            for (phrase_index, phrase) in plan.phrases.iter().enumerate() {
                let Some(trace) = &phrase.score.phoneme_timing else { continue };
                let track = self.0.entry(plan.track.clone()).or_default();
                for (note_index, note) in trace.notes.iter().enumerate() {
                    track.entry(note.note_id.clone()).or_insert((plan_index, phrase_index, note_index));
                }
            }
        }
    }
}

impl Editor {
    fn with_resolved_note<R>(&self, note: &Note, read: impl FnOnce(&Note) -> R) -> R {
        let mut readings = self.resolved_readings.borrow_mut();
        let readings = readings.get_or_insert_with(|| {
            let Some(track) = self.active_track() else { return Default::default() };
            let Ok(settings) = verdant_backend::phonemizer::settings_from_project(self.project()) else { return Default::default() };
            verdant_backend::phonemizer::resolve_track(track, &settings)
        });
        match readings.notes.get(&note.id) {
            Some(reading) if note.pronunciation != reading.pronunciation => {
                let mut resolved = note.clone();
                resolved.pronunciation = reading.pronunciation.clone();
                read(&resolved)
            }
            _ => read(note),
        }
    }

    pub(crate) fn resolved_note(&self, note: &Note) -> Note {
        self.with_resolved_note(note, Note::clone)
    }

    pub fn resolved_note_support(&self, note: &Note) -> Option<Result<NoteSupport, Diagnostic>> {
        let caps = self.scheduler.capabilities.as_ref()?;
        Some(self.with_resolved_note(note, |note| note_support(note, caps)))
    }

    pub fn note_phone_budget(&self, note: &Note, tempo: &TempoMap) -> std::cell::Ref<'_, Result<PhonemeBudget, String>> {
        if let Ok(hit) = std::cell::Ref::filter_map(self.phone_budgets.borrow(), |budgets| budgets.get(&note.id)) {
            return hit;
        }
        let budget = self.scheduler.capabilities.as_ref().ok_or_else(|| "等待后端音素能力声明".to_string())
            .and_then(|caps| self.with_resolved_note(note, |note| note_budget(note, tempo, caps, self.route())));
        self.phone_budgets.borrow_mut().insert(note.id.clone(), budget);
        std::cell::Ref::map(self.phone_budgets.borrow(), |budgets| &budgets[&note.id])
    }

    fn scheduled_phoneme_note(&self, id: &NoteId) -> Option<(&verdant_backend::wire::PhonemeTimingNote, &verdant_backend::wire::NativeScore)> {
        let &(plan, phrase, note) = self.scheduled_phonemes.0.get(&self.session.track)?.get(id.as_str())?;
        let score = &self.plans[plan].phrases[phrase].score;
        Some((&score.phoneme_timing.as_ref()?.notes[note], score))
    }

    pub fn scheduled_phoneme_prefix(&self, id: &NoteId) -> Option<f64> {
        self.scheduled_phoneme_note(id).map(|(note, _)| note.prefix_seconds)
    }

    pub fn scheduled_phoneme_timing(&self, id: &NoteId) -> Option<ScheduledPhonemeTiming> {
        let (note, score) = self.scheduled_phoneme_note(id)?;
        let phones = score.segments.get(note.first_segment_index..note.end_segment_index)?;
        Some(ScheduledPhonemeTiming {
            prefix_seconds: note.prefix_seconds,
            tail_trim_seconds: note.tail_trim_seconds,
            durations: phones.iter().map(|phone| phone.duration_seconds).collect(),
        })
    }
    pub fn phoneme_timing(&self, note: &Note) -> Option<PhonemeTiming> {
        let caps = self.scheduler.capabilities.as_ref()?;
        self.with_resolved_note(note, |note| phoneme_timing(note, &self.tempo(), caps, self.route()))
    }

    pub(crate) fn consonant_velocity_value(&self, note: &Note) -> f64 {
        self.with_resolved_note(note, |note| f64::from(note.pronunciation.consonant_velocity.unwrap_or(64)))
    }

    pub(crate) fn consonant_velocity_disabled_reason(&self, note: &Note) -> Option<&'static str> {
        let Some(caps) = self.scheduler.capabilities.as_ref() else {
            return Some("等待后端音素时长能力声明");
        };
        self.with_resolved_note(note, |note| consonant_velocity_disabled_reason(note, caps))
    }

    pub fn phoneme_timing_text(&self) -> String {
        let Some(caps) = self.scheduler.capabilities.as_ref() else { return "等待后端音素时长能力声明".into() };
        if !caps.native_score.as_ref().is_some_and(|ns| ns.phoneme_duration_control) {
            return "当前后端仅提供只读音素时长。".into();
        }
        let ms = minimum_segment_seconds(self.route(), caps) * 1000.0;
        format!("下方为手工音素时长预算，占比合计 100%，每段至少 {ms:.0} ms。VEL 仅调整拍前辅音；元音保持对拍，实际时序见计划与波形。")
    }
}

fn phoneme_timing(note: &Note, tempo: &TempoMap, caps: &verdant_backend::Capabilities, route: Route) -> Option<PhonemeTiming> {
    let budget = note_budget(note, tempo, caps, route).ok()?;
    Some(PhonemeTiming {
        explicit: note.pronunciation.alphabet.is_some(),
        initial_seconds: if budget.labels.len() > 1 { budget.durations_seconds[0] } else { 0.0 },
        seconds: budget.total_seconds,
        minimum_segment_seconds: budget.minimum_segment_seconds,
        labels: budget.labels,
        weights: budget.weights_permille.unwrap_or_default(),
        durations: budget.durations_seconds,
        editable: budget.editable,
    })
}

fn consonant_velocity_disabled_reason(note: &Note, caps: &verdant_backend::Capabilities) -> Option<&'static str> {
    if note.is_continuation() { return Some("延音沿用前一元音，不产生新的字头"); }
    if note.pronunciation.phoneme_durations_permille.is_some() {
        return Some("当前以手工音素时长为准；恢复自动切分后 VEL 生效");
    }
    if !caps.native_score.as_ref().is_some_and(|ns| ns.phoneme_duration_control) {
        return Some("当前后端未声明音素时长控制能力");
    }
    let has_onset = match note_support(note, caps) {
        Ok(NoteSupport::Pinyin(token)) => !token.initial.is_empty(),
        Ok(NoteSupport::Phonemes(reading)) => reading.phones.first().is_some_and(|first| reading.phones.iter()
            .take_while(|phone| phone.canonical.syllable_index == first.canonical.syllable_index)
            .position(|phone| phone.native.role == "nucleus").is_some_and(|index| index > 0)),
        Ok(NoteSupport::VowelProxy { .. }) => false,
        _ => return Some("请先设置可用读音"),
    };
    (!has_onset).then_some("此读音没有可调整的起始辅音和元音组合")
}

fn consonant_velocity_edit(note: &Note, track: &TrackId, value: Option<u8>) -> CommandBatch {
    let mut pronunciation = note.pronunciation.clone();
    pronunciation.consonant_velocity = value;
    CommandBatch::single("VEL 字头速度", Command::SetPronunciation {
        track: track.clone(), note_id: note.id.clone(), pronunciation,
    })
}

impl Editor {
    pub(crate) fn set_consonant_velocity(&mut self, id: &NoteId, value: Option<u8>, cx: &mut Context<Self>) {
        let Some(note) = self.active_track().and_then(|track| self.index.note(track, id)).cloned() else { return };
        if value.is_some_and(|value| value > 127) { return; }
        // Resetting a retained override is safe even while manual durations
        // own the result. New effective values require a live timing target.
        if value.is_some() && let Some(reason) = self.consonant_velocity_disabled_reason(&note) {
            self.notice(reason); cx.notify(); return;
        }
        self.commit(self.revision(), consonant_velocity_edit(&note, &self.session.track, value), cx);
    }

    pub fn set_phoneme_percent(&mut self, id: &NoteId, initial: bool, percent: f64, cx: &mut Context<Self>) {
        let Some(note) = self.active_track().and_then(|t| self.index.note(t, id)).cloned() else { return };
        let Some(timing) = self.phoneme_timing(&note) else { self.notice("请先设定后端支持的显式拼音"); cx.notify(); return };
        if !timing.editable { self.notice(self.phoneme_timing_text()); cx.notify(); return; }
        if timing.labels.len() == 1 { self.notice("此音节只有韵母，韵母占整音节的 100%"); cx.notify(); return; }
        if timing.labels.len() != 2 { self.notice("请使用各音素旁的时长控件"); cx.notify(); return; }
        let floor = if self.route() == Route::VerdantVoice { 2.0 * timing.minimum_segment_seconds }
            else { verdant_backend::pinyin::MIN_SYLLABLE_SECONDS };
        if timing.seconds < floor - 1e-12 || timing.seconds > verdant_backend::pinyin::MAX_SYLLABLE_SECONDS {
            self.notice(format!("拼音音节须介于 {:.0} ms 和 30 秒之间", floor * 1000.0));
            cx.notify();
            return;
        }
        if !percent.is_finite() { return; }
        let minimum = minimum_permille(timing.seconds, timing.minimum_segment_seconds);
        if minimum > 500 { self.notice("当前长度无法用千分比表示两个音素的最短时长"); cx.notify(); return; }
        let proposed = (percent * 10.0).round() as u32;
        let first = if initial { proposed } else { 1000u32.saturating_sub(proposed) }.clamp(minimum, 1000 - minimum);
        let mut pronunciation = note.pronunciation;
        if pronunciation.alphabet.is_none() { pronunciation.phonemes = timing.labels; }
        pronunciation.phoneme_durations_permille = Some(vec![first, 1000 - first]);
        self.commit(self.revision(), CommandBatch::single("音素时长", Command::SetPronunciation {
            track: self.session.track.clone(), note_id: id.clone(), pronunciation,
        }), cx);
    }

    pub fn set_phone_percent(&mut self, id: &NoteId, index: usize, percent: f64, cx: &mut Context<Self>) {
        let Some(note) = self.active_track().and_then(|t| self.index.note(t, id)).cloned() else { return };
        let Some(timing) = self.phoneme_timing(&note) else { return };
        let count = timing.weights.len();
        if !timing.editable || count < 2 || index >= count { return; }
        let minimum = minimum_permille(timing.seconds, timing.minimum_segment_seconds);
        if minimum as usize * count > 1000 { self.notice("当前长度无法用千分比表示各音素的最短时长"); cx.notify(); return; }
        if !percent.is_finite() { return; }
        let chosen = ((percent * 10.0).round() as i32).clamp(minimum as i32, (1000 - minimum * (count as u32 - 1)) as i32) as u32;
        let others: Vec<_> = (0..count).filter(|&i| i != index).collect();
        let old_excess = others.iter().map(|&i| timing.weights[i].saturating_sub(minimum) as u64).sum::<u64>();
        let budget = 1000 - chosen - minimum * (count as u32 - 1);
        let mut weights = vec![minimum; count];
        weights[index] = chosen;
        for &i in &others {
            weights[i] += if old_excess == 0 { budget / others.len() as u32 }
                else { (budget as u64 * timing.weights[i].saturating_sub(minimum) as u64 / old_excess) as u32 };
        }
        let remainder = 1000 - weights.iter().sum::<u32>();
        for &i in others.iter().take(remainder as usize) { weights[i] += 1; }
        let mut pronunciation = note.pronunciation;
        if pronunciation.alphabet.is_none() { pronunciation.phonemes = timing.labels; }
        pronunciation.phoneme_durations_permille = Some(weights);
        self.commit(self.revision(), CommandBatch::single("音素时长", Command::SetPronunciation {
            track: self.session.track.clone(), note_id: id.clone(), pronunciation,
        }), cx);
    }

    pub fn toggle_phoneme_approximation(&mut self, id: &NoteId, cx: &mut Context<Self>) {
        let Some(note) = self.active_track().and_then(|t| self.index.note(t, id)) else { return };
        self.set_phoneme_approximation(id, !note.pronunciation.allow_approximation, cx);
    }

    pub(crate) fn set_phoneme_approximation(&mut self, id: &NoteId, selected: bool, cx: &mut Context<Self>) {
        let Some(note) = self.active_track().and_then(|t| self.index.note(t, id)).cloned() else { return };
        let mut pronunciation = note.pronunciation;
        if pronunciation.alphabet.is_none() || pronunciation.allow_approximation == selected { return; }
        pronunciation.allow_approximation = selected;
        self.commit(self.revision(), CommandBatch::single("切换音素近似映射", Command::SetPronunciation {
            track: self.session.track.clone(), note_id: id.clone(), pronunciation,
        }), cx);
    }

    pub fn reset_phoneme_durations(&mut self, id: &NoteId, cx: &mut Context<Self>) {
        let Some(note) = self.active_track().and_then(|t| self.index.note(t, id)).cloned() else { return };
        let mut pronunciation = note.pronunciation;
        pronunciation.phoneme_durations_permille = None;
        self.commit(self.revision(), CommandBatch::single("恢复音素自动切分", Command::SetPronunciation {
            track: self.session.track.clone(), note_id: id.clone(), pronunciation,
        }), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{CommandArg, NumericId, NumericPhase, NumericTarget};
    use gpui::{TestAppContext, px, size};
    use serde_json::json;

    fn capabilities() -> verdant_backend::Capabilities {
        serde_json::from_value(json!({
            "protocol":"ogd-worker/1", "test_double":true, "routes":["verdant-voice", "C0"],
            "native_score":{"inventory":["a", "ma"], "sub_syllable_timing":true,
                "phoneme_duration_control":true, "continuous_f0_control":true,
                "explicit_f0_hz_range":[35,2000],
                "phoneme_frontend":{"schema_version":"verdant-phonemes/2", "alphabets":["ipa"],
                    "languages":{"en":"native", "zh":"native"}}}
        })).unwrap()
    }

    fn note() -> Note {
        let mut note = Note::new(960, 960, 60);
        note.lyric = "妈".into();
        note.pronunciation = Pronunciation {
            pinyin: "ma1".into(), source: PronunciationSource::Manual, ..Default::default()
        };
        note
    }

    #[test]
    fn velocity_controls_disable_when_an_onset_cannot_be_edited() {
        let mut caps = capabilities();
        let mut note = note();
        assert_eq!(consonant_velocity_disabled_reason(&note, &caps), None);
        note.pronunciation.phonemes = vec!["m".into(), "a".into()];
        note.pronunciation.phoneme_durations_permille = Some(vec![200, 800]);
        assert!(consonant_velocity_disabled_reason(&note, &caps).unwrap().contains("手工"));
        note.pronunciation.phoneme_durations_permille = None;
        note.set_continuation(true);
        assert!(consonant_velocity_disabled_reason(&note, &caps).unwrap().contains("延音"));
        note.set_continuation(false);
        caps.native_score.as_mut().unwrap().phoneme_duration_control = false;
        assert!(consonant_velocity_disabled_reason(&note, &caps).unwrap().contains("后端"));
        caps.native_score.as_mut().unwrap().phoneme_duration_control = true;
        note.pronunciation.pinyin = "a1".into();
        assert!(consonant_velocity_disabled_reason(&note, &caps).unwrap().contains("起始辅音"));
    }

    #[test]
    fn velocity_controls_do_not_borrow_a_nucleus_from_a_later_syllable() {
        let caps = capabilities();
        let mut note = note();
        note.pronunciation = Pronunciation {
            language: Some("en".into()), alphabet: Some("ipa".into()),
            phonemes: vec!["s".into(), ".".into(), "ɑ".into()],
            source: PronunciationSource::Manual, ..Default::default()
        };
        let Ok(NoteSupport::Phonemes(reading)) = note_support(&note, &caps) else { panic!("valid explicit reading") };
        assert_eq!(reading.phones[0].canonical.syllable_index, 0);
        assert!(reading.phones.iter().any(|phone| phone.canonical.syllable_index == 1 && phone.native.role == "nucleus"));
        assert!(consonant_velocity_disabled_reason(&note, &caps).unwrap().contains("起始辅音"));
        note.pronunciation.phonemes.remove(1);
        assert_eq!(consonant_velocity_disabled_reason(&note, &caps), None);
    }

    #[test]
    fn velocity_inspector_preserves_shared_manual_phone_budget_on_both_routes() {
        let caps = capabilities();
        let project = Project::new_empty();
        let tempo = TempoMap::new(&project.tempo_map, project.ppq).unwrap();
        for route in [Route::VerdantVoice, Route::C0] {
            let baseline = phoneme_timing(&note(), &tempo, &caps, route).unwrap();
            for velocity in [None, Some(0), Some(64), Some(127)] {
                let mut note = note();
                note.pronunciation.consonant_velocity = velocity;
                let budget = note_budget(&note, &tempo, &caps, route).unwrap();
                let shown = phoneme_timing(&note, &tempo, &caps, route).unwrap();
                assert_eq!(shown.durations, budget.durations_seconds);
                assert_eq!(shown.weights, budget.weights_permille.unwrap());
                assert_eq!(shown.minimum_segment_seconds, budget.minimum_segment_seconds);
                assert_eq!(shown.durations, baseline.durations, "VEL changes the scheduled consonant prefix, not the manual budget");
                assert_eq!(shown.weights, baseline.weights);
            }
        }
    }

    #[test]
    fn velocity_edit_and_reset_are_single_undoable_pronunciation_transactions() {
        let mut project = Project::new_empty();
        let mut note = note();
        note.unknown.insert("midi_velocity".into(), json!(35));
        project.tracks[0].notes.push(note.clone());
        let track = project.tracks[0].id.clone();
        let mut store = ProjectStore::new(project);
        let edit = consonant_velocity_edit(&note, &track, Some(110));
        assert_eq!(edit.commands.len(), 1);
        store.apply(store.revision(), edit).unwrap();
        let written = store.project().tracks[0].notes[0].clone();
        assert_eq!(written.pronunciation.consonant_velocity, Some(110));
        let mut expected = note.clone(); expected.pronunciation.consonant_velocity = Some(110);
        assert_eq!(written, expected, "VEL must preserve the reading, MIDI intensity and score geometry");
        assert_eq!(store.undo_depth(), 1);
        store.apply(store.revision(), consonant_velocity_edit(&written, &track, None)).unwrap();
        assert_eq!(store.project().tracks[0].notes[0], note);
        store.undo().unwrap();
        assert_eq!(store.project().tracks[0].notes[0], written);
        store.undo().unwrap();
        assert_eq!(store.project().tracks[0].notes[0], note);
    }

    #[gpui::test]
    fn velocity_numeric_preview_commits_once_and_rechecks_manual_timing(cx: &mut TestAppContext) {
        let mut project = Project::new_empty();
        let note = note();
        let id = note.id.clone();
        project.tracks[0].notes.push(note);
        let window = cx.open_window(size(px(900.0), px(700.0)), move |window, cx| {
            Editor::for_native_test(project, window, cx)
        });
        window.update(cx, |ed, _, cx| {
            ed.scheduler.capabilities = Some(capabilities());
            ed.session.selection.insert(id.clone());
            let arg = CommandArg::Note(id.clone());
            ed.set_numeric(NumericId::ConsonantVelocity, arg.clone(), 100.0, NumericPhase::Preview, cx);
            assert_eq!(ed.store().undo_depth(), 0);
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.consonant_velocity, None);
            assert_eq!(ed.numeric_value(NumericId::ConsonantVelocity, arg.clone()), 100.0);
            ed.set_numeric(NumericId::ConsonantVelocity, arg.clone(), 100.0, NumericPhase::Commit, cx);
            assert_eq!(ed.store().undo_depth(), 1);
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.consonant_velocity, Some(100));
            let mut pronunciation = ed.project().tracks[0].notes[0].pronunciation.clone();
            pronunciation.phonemes = vec!["m".into(), "a".into()];
            pronunciation.phoneme_durations_permille = Some(vec![200, 800]);
            let track = ed.session.track.clone();
            assert!(ed.commit(ed.revision(), CommandBatch::single("手工音素时长", Command::SetPronunciation {
                track, note_id: id.clone(), pronunciation,
            }), cx));
            let revision = ed.revision();
            ed.set_numeric(NumericId::ConsonantVelocity, arg, 10.0, NumericPhase::Commit, cx);
            assert_eq!(ed.revision(), revision, "a stale numeric prompt must not bypass the disabled state");
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.consonant_velocity, Some(100));
            ed.set_consonant_velocity(&id, None, cx);
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.consonant_velocity, None);
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.phoneme_durations_permille, Some(vec![200, 800]));
        }).unwrap();
    }

    #[gpui::test]
    fn velocity_numeric_displays_dictionary_default_and_reset_restores_it(cx: &mut TestAppContext) {
        use verdant_backend::phonemizer::{EXTENSION_KEY, LyricEntry, PhonemizerSettings, settings_to_extension};
        let mut project = Project::new_empty();
        let mut note = note();
        let mut reading = note.pronunciation.clone();
        reading.consonant_velocity = Some(96);
        let mut settings = PhonemizerSettings::default();
        settings.dictionary.lyrics.insert(note.lyric.clone(), LyricEntry { reading, ..Default::default() });
        project.extensions.insert(EXTENSION_KEY.into(), settings_to_extension(&settings).unwrap());
        note.pronunciation = Pronunciation::default();
        let id = note.id.clone();
        project.tracks[0].notes.push(note);
        let window = cx.open_window(size(px(900.0), px(700.0)), move |window, cx| {
            Editor::for_native_test(project, window, cx)
        });
        window.update(cx, |ed, _, cx| {
            ed.scheduler.capabilities = Some(capabilities());
            let arg = CommandArg::Note(id.clone());
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.consonant_velocity, None);
            assert_eq!(ed.numeric_value(NumericId::ConsonantVelocity, arg.clone()), 96.0);
            ed.set_numeric(NumericId::ConsonantVelocity, arg.clone(), 110.0, NumericPhase::Commit, cx);
            assert_eq!(ed.numeric_value(NumericId::ConsonantVelocity, arg.clone()), 110.0);
            ed.set_consonant_velocity(&id, None, cx);
            assert_eq!(ed.project().tracks[0].notes[0].pronunciation.consonant_velocity, None);
            assert_eq!(ed.numeric_value(NumericId::ConsonantVelocity, arg), 96.0);
            assert_eq!(ed.project().extensions[EXTENSION_KEY], settings_to_extension(&settings).unwrap());
        }).unwrap();
    }
}
