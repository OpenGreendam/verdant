//! Exercise the production 0/1 parameter switch with a real durable instrument
//! transaction. This does not start or simulate an external plug-in host.
use super::*;
use gpui::{AppContext, MouseButton, MouseDownEvent, MouseUpEvent, Render, Subscription, TestAppContext, WindowHandle, point, size};

const PARAMETER: &str = "filter2_enabled";
const LABEL: &str = "RCIP boolean parameter";

struct Harness {
    editor: Entity<Editor>,
    target: Target,
    _changed: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let target = self.target.clone();
        self.editor.update(cx, |ed, cx| {
            let params = current_params(ed, &target).expect("real instrument parameters");
            div().size_full().child(toggle(ed, &target.track, target.slot, &params, PARAMETER, LABEL, cx))
        })
    }
}

fn fixture(cx: &mut TestAppContext) -> WindowHandle<Harness> {
    let window = cx.open_window(size(px(320.), px(120.)), |window, cx| {
        let editor = cx.new(|cx| Editor::for_native_test(crate::native_test_support::instrument_project(), window, cx));
        let ed = editor.read(cx);
        let target = target_for(ed, &DeviceTarget::Track(ed.session.track.clone()), crate::instrument::INSTRUMENT_SLOT)
            .expect("real instrument target");
        let changed = cx.observe(&editor, |_, _, cx| cx.notify());
        Harness { editor, target, _changed: changed }
    });
    window.update(cx, |_, window, _| window.activate_window()).unwrap();
    crate::native_test_support::frames(window, cx);
    window
}

fn value(host: &Harness, cx: &gpui::App) -> f64 {
    param(&current_params(host.editor.read(cx), &host.target).unwrap(), PARAMETER).unwrap().value
}

#[gpui::test]
fn device_boolean_switch_preserves_source_value_and_duplicate_proposals(cx: &mut TestAppContext) {
    let window = fixture(cx);
    let pos = point(px(36.), px(14.));
    window.update(cx, |host, window, cx| {
        assert_eq!(value(host, cx), 0.0);
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: pos, button: MouseButton::Left, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: pos, button: MouseButton::Left, ..Default::default()
        }), cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        assert_eq!(value(host, cx), 1.0);
        assert_eq!(host.editor.read(cx).revision().get(), 1);
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: pos, button: MouseButton::Left, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: pos, button: MouseButton::Left, ..Default::default()
        }), cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        assert_eq!(value(host, cx), 0.0);
        assert_eq!(host.editor.read(cx).revision().get(), 2);
    }).unwrap();
}

#[gpui::test]
fn device_boolean_switch_rejects_an_old_revision_before_redraw(cx: &mut TestAppContext) {
    let window = fixture(cx);
    window.update(cx, |host, window, cx| {
        let pos = point(px(36.), px(14.));
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: pos, button: MouseButton::Left, ..Default::default()
        }), cx);
        // Revision changes between MouseDown and MouseUp while rendered control authority is stale.
        host.editor.update(cx, |ed, cx| {
            let track = ed.session.track.clone();
            assert!(ed.set_instrument_params(&track, vec![("gain".into(), -7.0)], cx));
        });
        assert_eq!(host.editor.read(cx).revision().get(), 1);
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: pos, button: MouseButton::Left, ..Default::default()
        }), cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, cx| {
        assert_eq!(value(host, cx), 0.0, "an old parameter proposal cannot cross a project revision");
        assert_eq!(host.editor.read(cx).revision().get(), 1, "only the intervening real edit reaches history");
    }).unwrap();
}
