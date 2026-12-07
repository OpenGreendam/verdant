//! Native Action -> native Collection -> actual editor acceptance.
use super::*;
use gpui::{AppContext, Entity, Render, Subscription, TestAppContext, WindowHandle, size};

struct Harness { editor: Entity<Editor>, parts: [String; 2], clock: bool, _changed: Subscription }
impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clock = self.clock;
        self.editor.update(cx, |ed, cx| {
            let menu = match ed.interaction.menu().cloned() {
                Some(menu) => context_menu_layer(ed, &menu, window, cx).into_any_element(),
                None => div().into_any_element(),
            };
            if clock { div().size_full().child(menu).child(ed.playback.driver.clone()).into_any_element() }
            else { menu }
        })
    }
}

fn items(ed: &Editor) -> Vec<MenuItem> {
    vec![
        MenuItem::boolean_command("Menu mute", AppCommand::MuteTrack(Some(ed.session.track.clone())), false),
        MenuItem::boolean("Menu follow", MenuBoolean::FollowPlayhead, false),
        MenuItem::boolean("Menu export click", MenuBoolean::ExportClick, false),
        MenuItem::action("Menu pencil", AppCommand::SetTool(crate::editor::Tool::Pencil)).checked(ed.tool == crate::editor::Tool::Pencil),
        MenuItem::boolean("Disabled follow", MenuBoolean::FollowPlayhead, false).enabled(false),
    ]
}

fn fixture(cx: &mut TestAppContext) -> WindowHandle<Harness> {
    let window = cx.open_window(size(px(600.), px(500.)), |window, cx| {
        let mut project = verdant_domain::Project::new_empty();
        let track = project.tracks[0].id.clone();
        let mut parts = verdant_domain::parts::Parts::default();
        let first = parts.create_empty(&project, &track, 0, 960, "First".into()).unwrap();
        let second = parts.create_empty(&project, &track, 1920, 960, "Second".into()).unwrap();
        project.extensions.insert(verdant_domain::parts::KEY.into(), serde_json::to_value(parts).unwrap());
        let editor = cx.new(|cx| Editor::for_native_test(project, window, cx));
        let changed = cx.observe(&editor, |_, _, cx| cx.notify());
        editor.update(cx, |ed, cx| {
            ed.session.follow_playhead = false;
            ed.show_menu(gpui::point(px(80.), px(40.)), items(ed), window, cx);
        });
        Harness { editor, parts: [first, second], clock: false, _changed: changed }
    });
    window.update(cx, |_, window, _| window.activate_window()).unwrap();
    crate::native_test_support::frames(window, cx);
    window
}

fn reopen(window: WindowHandle<Harness>, cx: &mut TestAppContext) {
    window.update(cx, |host, window, cx| host.editor.update(cx, |ed, cx| {
        ed.show_menu(gpui::point(px(80.), px(40.)), items(ed), window, cx);
    })).unwrap();
    crate::native_test_support::frames(window, cx);
}

fn click_row(window: &mut Window, label: &str, cx: &mut App) {
    let bounds = crate::ui::controls::test_action_bounds(window, label, cx)
        .unwrap_or_else(|| panic!("menu row {label} is mounted"));
    let pos = bounds.center();
    window.dispatch_event(gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
        position: pos, button: gpui::MouseButton::Left, click_count: 1, ..Default::default()
    }), cx);
    window.dispatch_event(gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
        position: pos, button: gpui::MouseButton::Left, click_count: 1, ..Default::default()
    }), cx);
}

#[gpui::test]
fn checked_menu_preserves_child_proposals_and_closes_duplicate_events_once(cx: &mut TestAppContext) {
    let window = fixture(cx);
    window.update(cx, |host, window, cx| {
        let ed = host.editor.read(cx);
        let menu = ed.interaction.menu().unwrap();
        let handle = menu.handle.borrow().clone().unwrap();
        let auth = menu_authority(ed, menu, menu.branch_revision);
        // Proposing the current accepted false must not invert to true.
        handle.choose_selection(0, false, &auth, window, cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        let ed = host.editor.read(cx);
        assert!(!ed.active_track().unwrap().muted, "accepted false survives both native bridges");
        assert_eq!(ed.revision().get(), 0);
        assert!(ed.interaction.menu().is_none());
    }).unwrap();
    reopen(window, cx);
    window.update(cx, |host, window, cx| {
        let ed = host.editor.read(cx);
        let menu = ed.interaction.menu().unwrap();
        let handle = menu.handle.borrow().clone().unwrap();
        let auth = menu_authority(ed, menu, menu.branch_revision);
        handle.choose_selection(0, true, &auth, window, cx);
        handle.choose_selection(0, true, &auth, window, cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        let ed = host.editor.read(cx);
        assert!(ed.active_track().unwrap().muted);
        assert_eq!(ed.revision().get(), 1);
        assert!(ed.interaction.menu().is_none());
    }).unwrap();
}

#[gpui::test]
fn menu_keyboard_uses_source_checkbox_facts_and_radio_choices_remain_commands(cx: &mut TestAppContext) {
    let window = fixture(cx);
    cx.simulate_keystrokes(window.into(), "enter");
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        let ed = host.editor.read(cx);
        assert!(ed.active_track().unwrap().muted, "Enter on unchecked checkbox proposes true");
        assert_eq!(ed.revision().get(), 1);
        assert!(ed.interaction.menu().is_none());
    }).unwrap();
    for _ in 0..2 {
        reopen(window, cx);
        window.update(cx, |_, window, cx| {
            let props = crate::ui::controls::test_action_props(window, "Menu pencil", cx).unwrap();
            assert_eq!(props.role, gpui::Role::MenuItemRadio);
        }).unwrap();
        cx.simulate_keystrokes(window.into(), "down down down enter");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, cx| {
            let ed = host.editor.read(cx);
            assert_eq!(ed.tool, crate::editor::Tool::Pencil);
            assert_eq!(ed.revision().get(), 1);
            assert!(ed.interaction.menu().is_none());
        }).unwrap();
    }
}

#[gpui::test]
fn menu_rejects_retired_ui_only_acceptance_and_reconciles_the_next_render(cx: &mut TestAppContext) {
    let window = fixture(cx);
    window.update(cx, |host, window, cx| {
        let stale_auth = {
            let ed = host.editor.read(cx);
            let menu = ed.interaction.menu().unwrap();
            menu_authority(ed, menu, menu.branch_revision)
        };
        host.editor.update(cx, |ed, _| ed.session.follow_playhead = true);
        let handle = host.editor.read(cx).interaction.menu().unwrap().handle.borrow().clone().unwrap();
        // Calling with stale authority after editor state flipped is ignored.
        handle.choose_selection(1, false, &stale_auth, window, cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        let ed = host.editor.read(cx);
        assert!(ed.session.follow_playhead, "a queued old false cannot overwrite the new accepted true");
        assert_eq!(ed.revision().get(), 0);
        assert!(ed.interaction.menu().is_some());
        let props = crate::ui::controls::test_action_props(window, "Menu follow", cx).unwrap();
        assert!(props.selected);
        click_row(window, "Menu follow", cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        let ed = host.editor.read(cx);
        assert!(!ed.session.follow_playhead);
        assert_eq!(ed.revision().get(), 0);
        assert!(ed.interaction.menu().is_none());
    }).unwrap();
}

#[gpui::test]
fn menu_follow_starts_the_idle_clock_driver_and_moves_both_viewports(cx: &mut TestAppContext) {
    let window = fixture(cx);
    window.update(cx, |host, _, cx| {
        host.clock = true;
        host.editor.update(cx, |ed, _| {
            assert_ne!(ed.audio.transport(), verdant_audio::Transport::Playing);
            ed.session.viewport.start_tick = 12000.0;
            ed.arrange.start_tick = 12000.0;
        });
        cx.notify();
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        let ed = host.editor.read(cx);
        assert_eq!(ed.session.viewport.start_tick, 12000.0);
        assert_eq!(ed.arrange.start_tick, 12000.0);
        assert!(!ed.session.follow_playhead);
        click_row(window, "Menu follow", cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        let ed = host.editor.read(cx);
        assert!(ed.session.follow_playhead);
        assert_ne!(ed.audio.transport(), verdant_audio::Transport::Playing);
        assert!(ed.session.viewport.start_tick < 12000.0, "the idle piano-roll viewport follows after the source menu enables follow");
        assert!(ed.arrange.start_tick < 12000.0, "the idle arrangement viewport follows through the same clock driver");
        assert_eq!(ed.revision().get(), 0);
    }).unwrap();
}

#[gpui::test]
fn menu_part_mute_keeps_its_target_and_cached_plugin_parameters_cannot_enable_a_removed_slot(cx: &mut TestAppContext) {
    let window = fixture(cx);
    window.update(cx, |host, window, cx| host.editor.update(cx, |ed, cx| {
        ed.selected_part = Some(host.parts[1].clone());
        ed.show_menu(gpui::point(px(80.), px(40.)), vec![
            MenuItem::boolean("Part mute", MenuBoolean::PartMuted(host.parts[0].clone()), false),
        ], window, cx);
    })).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |_, window, cx| {
        click_row(window, "Part mute", cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        let parts = verdant_domain::parts::Parts::load(host.editor.read(cx).project()).unwrap();
        assert!(parts.instance(&host.parts[0]).unwrap().muted);
        assert!(!parts.instance(&host.parts[1]).unwrap().muted);
        assert_eq!(host.editor.read(cx).revision().get(), 1);
        host.editor.update(cx, |ed, cx| {
            let key = verdant_plugins::InsertKey(424242);
            ed.plugin_params.insert(key, verdant_plugins::builtin_dsp::EqParams::default().descs());
            ed.show_menu(gpui::point(px(80.), px(40.)), vec![MenuItem::boolean("Removed EQ", MenuBoolean::DeviceParameter {
                target: crate::devices::DeviceTarget::Master, slot: 0, key,
                parameter: verdant_plugins::builtin_dsp::eq_param_id(0, "slope_continuous"),
            }, false)], window, cx);
        });
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        let (handle, auth) = {
            let ed = host.editor.read(cx);
            let menu = ed.interaction.menu().unwrap();
            let handle = menu.handle.borrow().clone().unwrap();
            let auth = menu_authority(ed, menu, menu.branch_revision);
            (handle, auth)
        };
        handle.choose_selection(0, true, &auth, window, cx);
        let props = crate::ui::controls::test_action_props(window, "Removed EQ", cx).unwrap();
        assert!(props.disabled);
        assert_eq!(host.editor.read(cx).revision().get(), 1);
    }).unwrap();
}
