//! Registry-level acceptance: real GPUI key/context parsing, installed action
//! listeners, and the exact row model consumed by the shortcut window.
use super::*;
use gpui::{KeyContext, Keystroke, OperatingSystem};

fn keys(source: &str, mac: bool) -> Vec<Keystroke> {
    let os = if mac { OperatingSystem::Mac } else { OperatingSystem::Linux };
    source.split_whitespace().map(|stroke| {
        Keystroke::parse_with_os(stroke, os)
            .unwrap_or_else(|error| panic!("invalid binding {source}: {error}"))
    }).collect()
}

fn compact(source: &str) -> String { source.chars().filter(|c| !c.is_whitespace()).collect() }

#[test]
fn shortcut_table_is_conflict_free_dispatchable_and_exactly_rendered() {
    // Enter, Space, arrows and clipboard keys intentionally mean different
    // things in mutually exclusive panes. Check actual predicate overlap,
    // rather than rejecting legitimate text-field bindings by key alone.
    let focus_paths = [
        vec!["Verdant"],
        vec!["Verdant", "Arrange"],
        vec!["Verdant", "PianoRoll"],
        vec!["Verdant", "EditorLane"],
        vec!["Verdant", "WorkspaceSplitter"],
        vec!["Verdant", "Mixer"],
        vec!["Verdant", "NoteTable"],
        vec!["Verdant", "NoteTable", "NoteTablePoint"],
        vec!["Verdant", "LyricEditor"],
        vec!["Verdant", "TextPrompt"],
        vec!["Verdant", "PianoRoll", "LyricEditor"],
        vec!["Verdant", "PianoRoll", "TextPrompt"],
        vec!["Verdant", "Arrange", "TextPrompt"],
        vec!["Verdant", "NoteTable", "LyricEditor"],
    ];
    let contexts: Vec<Vec<KeyContext>> = focus_paths.iter().map(|path| {
        path.iter().map(|context| KeyContext::parse(context).expect("fixture key context")).collect()
    }).collect();
    let predicates: Vec<_> = SHORTCUTS.iter().map(|s| {
        KeyBindingContextPredicate::parse(s.scope.predicate()).expect("shortcut predicate")
    }).collect();

    for mac in [false, true] {
        let parsed: Vec<_> = SHORTCUTS.iter().map(|s| keys(s.keys, mac)).collect();
        for (i, a) in SHORTCUTS.iter().enumerate() {
            assert!(!parsed[i].is_empty(), "empty shortcut for {}", a.label);
            assert!(contexts.iter().any(|path| predicates[i].depth_of(path).is_some()), "unreachable shortcut: {}", a.label);
            for j in 0..i {
                let b = &SHORTCUTS[j];
                if parsed[i].starts_with(&parsed[j]) || parsed[j].starts_with(&parsed[i]) {
                    for (path, names) in contexts.iter().zip(&focus_paths) {
                        assert!(predicates[i].depth_of(path).is_none() || predicates[j].depth_of(path).is_none(),
                            "duplicate/prefix conflict on {names:?}, mac={mac}: {} ({}) vs {} ({})",
                            a.keys, a.label, b.keys, b.label);
                    }
                }
            }
        }

        // These are the actual rows stored in Shortcuts and rendered without
        // filtering. Identity proves no omitted action or compiled-input rows;
        // the displayed platform modifiers and chord delimiters are also exact.
        let rows = cheat_sheet(mac);
        assert_eq!(rows.len(), SHORTCUTS.len());
        for (row, binding) in rows.iter().zip(SHORTCUTS) {
            assert!(std::ptr::eq(row.shortcut, binding));
            assert_eq!(row.keys.as_ref(), display_keys(binding.keys, mac));
            assert!(!row.keys.contains("secondary-"));
            assert!(!binding.label.is_empty());
            assert!(!binding.group.is_empty());
            assert!(!binding.scope.label().is_empty());
        }
    }
    assert_eq!(display_keys("secondary-shift-z", false), "Ctrl+Shift+z");
    assert_eq!(display_keys("secondary-shift-z", true), "⌘+Shift+z");
    assert_eq!(mac_keys("Ctrl+Alt+E"), "⌘+⌥+E");
    assert_eq!(display_keys("secondary-k p n", false), "Ctrl+k → p → n");

    let view = compact(include_str!("view.rs"));
    assert!(
        view.contains("on_action(cx.listener(Editor::on_app_command))"),
        "Editor root must install the unified AppCommand dispatcher"
    );
    for shortcut in SHORTCUTS {
        match shortcut.target {
            ShortcutTarget::Application(command) => {
                let _ = command();
            }
            ShortcutTarget::NativeText(command) => {
                assert!(matches!(shortcut.scope, Scope::Text | Scope::Lyric));
                let expected: &[&str] = match command {
                    TextCommand::Submit => &["enter"],
                    TextCommand::Advance => &["tab"],
                    TextCommand::Retreat => &["shift-tab"],
                    TextCommand::Cancel => &["escape"],
                    TextCommand::Undo => &["secondary-z"],
                    TextCommand::Redo => &["secondary-shift-z", "secondary-y"],
                    TextCommand::Space => &["space"],
                    TextCommand::Backspace => &["backspace"],
                    TextCommand::Delete => &["delete"],
                    TextCommand::Left => &["left"],
                    TextCommand::Right => &["right"],
                    TextCommand::SelectLeft => &["shift-left"],
                    TextCommand::SelectRight => &["shift-right"],
                    TextCommand::Home => &["home"],
                    TextCommand::End => &["end"],
                    TextCommand::SelectAll => &["secondary-a"],
                    TextCommand::Paste => &["secondary-v"],
                };
                assert!(
                    expected.contains(&shortcut.keys),
                    "native text command must describe its actual key: {:?} {}",
                    command,
                    shortcut.keys
                );
            }
        }
    }
}

#[test]
fn unified_app_command_shortcuts_preserve_part_linking_playhead_and_exchange_format() {
    use crate::editor::integrations::IntegrationAction;
    use verdant_domain::editing::Interpolation;
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => cmd() == AppCommand::DuplicatePart(true),
        ShortcutTarget::NativeText(_) => false,
    }));
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => cmd() == AppCommand::DuplicatePart(false),
        ShortcutTarget::NativeText(_) => false,
    }));
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => cmd() == AppCommand::SplitPart(None),
        ShortcutTarget::NativeText(_) => false,
    }));
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => cmd() == AppCommand::LoopEnd(None),
        ShortcutTarget::NativeText(_) => false,
    }));
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => cmd() == AppCommand::MoveTrack(None, -1),
        ShortcutTarget::NativeText(_) => false,
    }));
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => {
            cmd() == AppCommand::Integration(IntegrationAction::ScoreExport(verdant_exchange::Format::Svp))
        }
        ShortcutTarget::NativeText(_) => false,
    }));
    assert!(SHORTCUTS.iter().any(|s| match s.target {
        ShortcutTarget::Application(cmd) => cmd() == AppCommand::SetInterpolation(Interpolation::Hold),
        ShortcutTarget::NativeText(_) => false,
    }));
}
