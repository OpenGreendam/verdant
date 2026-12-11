use serde_json::json;
use verdant_domain::{Command, CommandBatch, Note, Project, ProjectPersistence, ProjectStore, Pronunciation, PronunciationSource};

fn project() -> Project {
    let mut project = Project::new_empty();
    let mut note = Note::new(960, 960, 60);
    note.lyric = "海".into();
    note.pronunciation = Pronunciation { pinyin: "hai3".into(), source: PronunciationSource::Manual, ..Default::default() };
    project.tracks[0].notes.push(note);
    project.tracks[0].refresh_index();
    project
}

fn velocity_batch(project: &Project, velocity: u8) -> CommandBatch {
    let note = &project.tracks[0].notes[0];
    let mut pronunciation = note.pronunciation.clone();
    pronunciation.consonant_velocity = Some(velocity);
    CommandBatch::single("VEL 字头速度", Command::SetPronunciation {
        track: project.tracks[0].id.clone(), note_id: note.id.clone(), pronunciation,
    })
}

#[test]
fn optional_velocity_round_trips_without_rewriting_older_projects() {
    let mut p = project();
    let old = serde_json::to_value(&p).unwrap();
    assert!(old["tracks"][0]["notes"][0]["pronunciation"].get("consonant_velocity").is_none());
    let (restored, report) = verdant_domain::io::parse_project(&old.to_string()).unwrap();
    assert_eq!(restored, p);
    assert!(report.preserved_unknown_keys.is_empty());
    for velocity in [0, 64, 127] {
        p.tracks[0].notes[0].pronunciation.consonant_velocity = Some(velocity);
        let wire = serde_json::to_value(&p).unwrap();
        assert_eq!(wire["tracks"][0]["notes"][0]["pronunciation"]["consonant_velocity"], json!(velocity));
        let (restored, report) = verdant_domain::io::parse_project(&wire.to_string()).unwrap();
        assert_eq!(restored, p);
        assert!(report.preserved_unknown_keys.is_empty(), "the field is recognized, not opaque extension data");
    }
}

#[test]
fn velocity_edits_survive_storage_undo_redo_and_recovery() {
    struct Sandbox(std::path::PathBuf);
    impl Drop for Sandbox { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let sandbox = Sandbox(std::env::temp_dir().join(format!("verdant-velocity-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir(&sandbox.0).unwrap();
    let path = sandbox.0.join("song.verp");
    let p = project();
    let original = p.tracks[0].notes[0].clone();
    let batch = velocity_batch(&p, 96);
    let mut persistent = ProjectPersistence::create(&path, p).unwrap();
    persistent.commit(persistent.revision(), batch).unwrap().unwrap();
    let changed = persistent.project().tracks[0].notes[0].clone();
    assert_eq!(changed.pronunciation.consonant_velocity, Some(96));
    assert_eq!(persistent.undo_depth(), 1);
    persistent.undo().unwrap().unwrap();
    assert_eq!(persistent.project().tracks[0].notes[0], original);
    persistent.autosave().unwrap();
    drop(persistent);
    let (mut persistent, _) = ProjectPersistence::open(&path).unwrap();
    assert_eq!(persistent.project().tracks[0].notes[0], original);
    persistent.redo().unwrap().unwrap();
    assert_eq!(persistent.project().tracks[0].notes[0], changed);
    drop(persistent);
    let (persistent, _) = ProjectPersistence::open(&path).unwrap();
    assert_eq!(persistent.project().tracks[0].notes[0], changed);
}

#[test]
fn invalid_velocity_rejects_the_whole_edit_batch_without_history_or_content_changes() {
    let p = project();
    let mut batch = velocity_batch(&p, 128);
    batch.commands.insert(0, Command::SetLyric {
        track: p.tracks[0].id.clone(), note_id: p.tracks[0].notes[0].id.clone(), text: "must roll back".into(),
    });
    let mut store = ProjectStore::new(p);
    let original = store.project().clone();
    let revision = store.revision();
    let error = store.apply(revision, batch).unwrap_err();
    assert!(error.to_string().contains("consonant_velocity"), "{error}");
    assert_eq!(store.project(), &original);
    assert_eq!(store.revision(), revision);
    assert_eq!((store.undo_depth(), store.redo_depth()), (0, 0));
}

#[test]
fn changing_lyrics_keeps_velocity_when_readings_and_explicit_durations_are_replaced() {
    let mut original = project().tracks[0].notes[0].pronunciation.clone();
    original.consonant_velocity = Some(96);
    original.phoneme_durations_permille = Some(vec![400, 600]);
    for (lyric, manual) in [("马", Some(("ma3", "manual"))), ("你", None), ("🙂", None)] {
        let changed = verdant_domain::pronunciation_for_lyric(&original, "海", lyric, manual).unwrap();
        assert_eq!(changed.consonant_velocity, Some(96));
        assert!(changed.phoneme_durations_permille.is_none());
        assert_ne!(changed.pinyin, original.pinyin);
    }
}
