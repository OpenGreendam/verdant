use super::*;
use gpui::{FocusHandle, Focusable, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, TestAppContext, WindowHandle, point, size};
use std::cell::{Cell, RefCell};

struct Harness {
    x: f64,
    y: f64,
    authority: UiAuthority,
    show: bool,
    outside: FocusHandle,
    focus_captured: Rc<Cell<bool>>,
    events: Rc<RefCell<Vec<GraphPointEvent>>>,
}

impl Focusable for Harness {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.outside.clone()
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let authority = self.authority.clone();
        let events = self.events.clone();
        let focus_captured = self.focus_captured.clone();
        let (x, y) = (self.x, self.y);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .when(self.show, |body| {
                body.child(div().size(px(80.)).child(graph_point(
                    "graph-control-test",
                    GraphPointProps {
                        x,
                        y,
                        has_x: true,
                        has_y: true,
                        travel_x: 100.0,
                        travel_y: 100.0,
                        label: "EQ band".into(),
                        x_label: "Frequency".into(),
                        y_label: "Gain".into(),
                        authority,
                        ..Default::default()
                    },
                    |_| true,
                    move |proj| {
                        focus_captured.set(proj.focused);
                        div().size(px(80.)).into_any_element()
                    },
                    move |ev, _, _| events.borrow_mut().push(ev),
                )))
            })
            .child(div().id("outside-point").track_focus(&self.outside).size(px(20.)))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, _| {}))
    }
}

fn open(cx: &mut TestAppContext) -> WindowHandle<Harness> {
    let window = cx.open_window(size(px(300.), px(240.)), |_, cx| Harness {
        x: 0.5,
        y: 0.5,
        authority: UiAuthority::new("proj", 1, "r1"),
        show: true,
        outside: cx.focus_handle(),
        focus_captured: Rc::new(Cell::new(false)),
        events: Rc::new(RefCell::new(Vec::new())),
    });
    window.update(cx, |_, window, _| window.activate_window()).unwrap();
    crate::native_test_support::frames(window, cx);
    window
}

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
}

#[gpui::test]
fn graph_keyboard_and_axis_switch_share_controlled_axes(cx: &mut TestAppContext) {
    let window = open(cx);
    window.update(cx, |_, window, cx| {
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: point(px(40.), px(40.)),
            button: MouseButton::Left,
            ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: point(px(40.), px(40.)),
            button: MouseButton::Left,
            ..Default::default()
        }), cx);
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, _, _| {
        assert!(host.focus_captured.get());
        host.events.borrow_mut().clear();
    }).unwrap();

    cx.simulate_keystrokes(window.into(), "right");
    window.update(cx, |host, _, cx| {
        let evs: Vec<_> = host.events.borrow_mut().drain(..).collect();
        let commit = evs.iter().find_map(|e| match e {
            GraphPointEvent::ValueCommit { x, y, .. } => Some((*x, *y)),
            _ => None,
        }).expect("right arrow commits X step");
        near(commit.0, 0.51);
        near(commit.1, 0.5);
        host.x = 0.51;
        host.authority = UiAuthority::new("proj", 1, "r2");
        cx.notify();
    }).unwrap();
    crate::native_test_support::frames(window, cx);

    cx.simulate_keystrokes(window.into(), "shift-up");
    window.update(cx, |host, _, _| {
        let evs: Vec<_> = host.events.borrow_mut().drain(..).collect();
        let commit = evs.iter().find_map(|e| match e {
            GraphPointEvent::ValueCommit { x, y, .. } => Some((*x, *y)),
            _ => None,
        }).expect("shift-up commits fine Y step");
        near(commit.0, 0.51);
        near(commit.1, 0.501);
    }).unwrap();
}

#[gpui::test]
fn graph_native_pointer_uses_terminal_sample_and_detach_rejects_late_release(cx: &mut TestAppContext) {
    let window = open(cx);
    let start = point(px(40.), px(40.));
    window.update(cx, |host, window, cx| {
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: start, button: MouseButton::Left, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseMove(MouseMoveEvent {
            position: start + point(px(10.), px(-10.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: start + point(px(20.), px(-30.)),
            button: MouseButton::Left,
            ..Default::default()
        }), cx);
        // GPUI drains emitted signals after the outermost update.
        assert!(host.events.borrow().is_empty());
    }).unwrap();
    window.update(cx, |host, window, cx| {
        assert!(matches!(host.events.borrow().first(), Some(GraphPointEvent::Selected { .. })));
        assert!(host.events.borrow().iter().any(|e| matches!(e, GraphPointEvent::ValuePreview { x, .. } if (*x - 0.6).abs() < 1e-9)));
        let commit = host.events.borrow().iter().rev().find_map(|e| match e {
            GraphPointEvent::ValueCommit { x, y, .. } => Some((*x, *y)),
            _ => None,
        }).expect("mouse up commits terminal sample");
        near(commit.0, 0.7);
        near(commit.1, 0.8);

        host.events.borrow_mut().clear();
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: start, button: MouseButton::Left, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseMove(MouseMoveEvent {
            position: start + point(px(10.), px(-10.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }), cx);
        host.show = false;
        cx.notify();
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        host.events.borrow_mut().clear();
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: point(px(60.), px(10.)), button: MouseButton::Left, ..Default::default()
        }), cx);
    }).unwrap();
    window.update(cx, |host, _, _| {
        assert!(host.events.borrow().iter().all(|e| !matches!(e, GraphPointEvent::ValueCommit { .. })));
    }).unwrap();
}

#[gpui::test]
fn graph_authority_change_cancels_the_retired_revision(cx: &mut TestAppContext) {
    let window = open(cx);
    window.update(cx, |host, window, cx| {
        let start = point(px(40.), px(40.));
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: start, button: MouseButton::Left, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseMove(MouseMoveEvent {
            position: start + point(px(20.), px(-30.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }), cx);
        host.events.borrow_mut().clear();
        host.x = 0.2;
        host.y = 0.3;
        host.authority = UiAuthority::new("proj", 1, "r2");
        cx.notify();
    }).unwrap();
    crate::native_test_support::frames(window, cx);
    window.update(cx, |host, window, cx| {
        assert!(host.events.borrow().iter().any(|e| matches!(e,
            GraphPointEvent::InteractionCancel { authority } if authority == &UiAuthority::new("proj", 1, "r1")
        )));
        host.events.borrow_mut().clear();
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: point(px(60.), px(10.)), button: MouseButton::Left, ..Default::default()
        }), cx);
    }).unwrap();
    window.update(cx, |host, _, _| {
        assert!(host.events.borrow().iter().all(|e| !matches!(e, GraphPointEvent::ValueCommit { .. })));
        let _ = (MouseExitEvent::default(), <Harness as Focusable>::focus_handle);
    }).unwrap();
}
