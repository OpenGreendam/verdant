//! Native pointer capture, coordinate mapping and accessible presentation for
//! the generated `VerdantGraphPoint` interaction protocol.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, AppContext as _, Bounds, Context, ElementId, Entity,
    FocusHandle, HitboxBehavior, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Render, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder,
};
use verdant_graph_point::{VerdantGraphPoint, VerdantGraphPointProps, VerdantGraphPointSignal};

use crate::editor::Editor;
use crate::ui::{
    MoveGestureBinding, MoveGestureCancelReason, MoveGestureInput, MoveGestureLease,
    MoveGestureSample, UiAuthority,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GraphAxis {
    X,
    Y,
}

impl GraphAxis {
    fn from_wire(axis: &str) -> Option<Self> {
        match axis {
            "x" => Some(Self::X),
            "y" => Some(Self::Y),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GraphPointPhase {
    Idle,
    Pressed,
    Dragging,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GraphPointProps {
    pub x: f64,
    pub y: f64,
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    pub has_x: bool,
    pub has_y: bool,
    pub label: SharedString,
    pub x_label: SharedString,
    pub y_label: SharedString,
    pub travel_x: f64,
    pub travel_y: f64,
    pub disabled: bool,
    pub authority: UiAuthority,
}

impl Default for GraphPointProps {
    fn default() -> Self {
        Self {
            x: 0.5,
            y: 0.5,
            min_x: 0.0,
            max_x: 1.0,
            min_y: 0.0,
            max_y: 1.0,
            has_x: true,
            has_y: true,
            label: SharedString::default(),
            x_label: "横轴".into(),
            y_label: "纵轴".into(),
            travel_x: 240.0,
            travel_y: 140.0,
            disabled: false,
            authority: UiAuthority::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GraphPointProjection {
    pub phase: GraphPointPhase,
    pub x: f64,
    pub y: f64,
    pub axis: GraphAxis,
    pub focused: bool,
    pub focus_visible: bool,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GraphPointEvent {
    Selected {
        authority: UiAuthority,
    },
    ValuePreview {
        x: f64,
        y: f64,
        authority: UiAuthority,
    },
    ValueCommit {
        x: f64,
        y: f64,
        reset: bool,
        authority: UiAuthority,
    },
    InteractionCancel {
        authority: UiAuthority,
    },
    ContextMenu {
        authority: UiAuthority,
    },
    ExactEntry {
        axis: GraphAxis,
        authority: UiAuthority,
    },
}

pub(crate) type GraphPointCallback = Rc<dyn Fn(GraphPointEvent, &mut Window, &mut App)>;
pub(crate) type GraphPointDraw = Rc<dyn Fn(&GraphPointProjection) -> AnyElement>;

fn clamp_axis(value: f64, low: f64, high: f64) -> f64 {
    if !value.is_finite() {
        return low;
    }
    value.clamp(low, high)
}

impl GraphPointProps {
    fn proto_props(&self) -> VerdantGraphPointProps {
        VerdantGraphPointProps {
            label: self.label.to_string(),
            x: clamp_axis(self.x, self.min_x, self.max_x),
            y: clamp_axis(self.y, self.min_y, self.max_y),
            hasX: self.has_x,
            hasY: self.has_y,
            disabled: self.disabled,
            authority: self.authority.key(),
        }
    }
}

/// The editor owns this reservation from pointer admission until it releases
/// the drag. A delayed signal cannot reclaim a cancelled reservation.
pub(crate) struct GraphContact {
    window: gpui::AnyWindowHandle,
    contact: std::rc::Weak<super::knob::Contact>,
    generation: u64,
}

impl GraphContact {
    pub(crate) fn window(&self) -> gpui::AnyWindowHandle {
        self.window
    }

    pub(crate) fn cancel(&self) {
        let Some(contact) = self.contact.upgrade().filter(|c| c.is_current(self.generation)) else {
            return;
        };
        if let Some(lease) = contact.lease.borrow().as_ref().and_then(std::rc::Weak::upgrade) {
            lease.cancel_detached();
        }
        contact.input.set(None);
    }
}

#[derive(Clone)]
struct EditorBinding {
    editor: gpui::WeakEntity<Editor>,
    reserve: Rc<dyn Fn(Rc<GraphContact>, &mut Editor, &mut Context<Editor>) -> bool>,
}

struct PointControl {
    proto: Entity<VerdantGraphPoint>,
    authority: UiAuthority,
    wire_authority: String,
    callback: GraphPointCallback,
    // Pin the exact gesture callback across re-renders and queued delivery.
    reservation: Option<std::rc::Weak<GraphContact>>,
    selected: Option<GraphPointCallback>,
    _signals: gpui::Subscription,
    _changes: gpui::Subscription,
}

impl PointControl {
    fn new(
        props: &GraphPointProps,
        callback: GraphPointCallback,
        window: &Window,
        cx: &mut Context<GraphPointEntity>,
    ) -> Self {
        let initial = props.proto_props();
        let wire_authority = initial.authority.clone();
        let proto = cx.new(|_| VerdantGraphPoint::new(initial));
        let signals = cx.subscribe_in(&proto, window, GraphPointEntity::on_signal);
        let changes = cx.observe(&proto, |_, _, cx| cx.notify());
        Self {
            proto,
            authority: props.authority.clone(),
            wire_authority,
            callback,
            reservation: None,
            selected: None,
            _signals: signals,
            _changes: changes,
        }
    }

    fn revoked(&self) -> bool {
        self.reservation.as_ref().is_some_and(|owner| owner.strong_count() == 0)
    }

    fn event(&self, signal: &VerdantGraphPointSignal) -> Option<GraphPointEvent> {
        use VerdantGraphPointSignal as Signal;
        let authority = self.authority.clone();
        Some(match signal {
            Signal::selected(e) if e.authority == self.wire_authority => {
                GraphPointEvent::Selected { authority }
            }
            Signal::valuePreview(e) if e.authority == self.wire_authority => {
                GraphPointEvent::ValuePreview { x: e.x, y: e.y, authority }
            }
            Signal::valueCommit(e) if e.authority == self.wire_authority => {
                GraphPointEvent::ValueCommit { x: e.x, y: e.y, reset: e.reset, authority }
            }
            Signal::interactionCancel(e) if e.authority == self.wire_authority => {
                GraphPointEvent::InteractionCancel { authority }
            }
            Signal::contextMenu(e) if e.authority == self.wire_authority => {
                GraphPointEvent::ContextMenu { authority }
            }
            Signal::exactEntry(e) if e.authority == self.wire_authority => {
                GraphPointEvent::ExactEntry { axis: GraphAxis::from_wire(&e.axis)?, authority }
            }
            _ => return None,
        })
    }
}

struct PointState {
    props: GraphPointProps,
    control: PointControl,
    detached: bool,
    double_click: bool,
    last_preview: Option<(f64, f64)>,
    hitbox: Option<gpui::HitboxId>,
    capture: Option<crate::host_pointer::OwnedPointerCapture>,
    editor: Option<EditorBinding>,
    contact: Rc<super::knob::Contact>,
}

impl PointState {
    fn new(props: GraphPointProps, control: PointControl) -> Self {
        Self {
            props,
            control,
            detached: false,
            double_click: false,
            last_preview: None,
            hitbox: None,
            capture: None,
            editor: None,
            contact: Rc::new(super::knob::Contact::default()),
        }
    }

    fn axis(&self, cx: &App) -> GraphAxis {
        GraphAxis::from_wire(self.control.proto.read(cx).projection().axis())
            .expect("generated graph axis")
    }

    fn projection(&self, focused: bool, cx: &mut App) -> GraphPointProjection {
        let projection = self.control.proto.read(cx).projection();
        if projection.focused() != focused {
            self.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).setFocused(focused));
        }
        GraphPointProjection {
            phase: match projection.phase() {
                "idle" => GraphPointPhase::Idle,
                "pressed" => GraphPointPhase::Pressed,
                "dragging" => GraphPointPhase::Dragging,
                _ => unreachable!("generated graph phase"),
            },
            x: projection.previewX(),
            y: projection.previewY(),
            axis: GraphAxis::from_wire(projection.axis()).expect("generated graph axis"),
            focused,
            focus_visible: focused,
            disabled: self.detached || self.props.disabled || projection.disabled(),
        }
    }

    fn release(&mut self, window: &mut Window, cx: &mut App) {
        self.contact.input.set(None);
        if let Some(capture) = self.capture.take() {
            capture.release(window, cx);
        }
    }

    fn cancel(&mut self, reason: MoveGestureCancelReason, window: Option<(&mut Window, &mut App)>) {
        if !self.contact.is_active() {
            return;
        }
        let Some((window, cx)) = window else {
            // A detached lease has no App for dispatch. Discard its publisher
            // on the next mount, even if it reuses the same authority.
            self.detached = true;
            self.control.selected = None;
            self.control.reservation = None;
            self.contact.input.set(None);
            self.capture = None;
            return;
        };
        self.release(window, cx);
        self.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).cancel(format!("{reason:?}")));
    }

    fn propose(&mut self, next_x: f64, next_y: f64, reset: bool, window: &mut Window, cx: &mut App) -> bool {
        if self.detached || self.props.disabled {
            return false;
        }
        let px = clamp_axis(next_x, self.props.min_x, self.props.max_x);
        let py = clamp_axis(next_y, self.props.min_y, self.props.max_y);
        self.release(window, cx);
        self.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).propose(px, py, reset));
        true
    }

    fn adjust(&mut self, which: GraphAxis, amount: f64, endpoint: i8, window: &mut Window, cx: &mut App) -> bool {
        if self.detached || self.props.disabled
            || match which {
                GraphAxis::X => !self.props.has_x,
                GraphAxis::Y => !self.props.has_y,
            }
        {
            return false;
        }
        self.cancel(MoveGestureCancelReason::HostCancel, Some((window, cx)));
        let axis = match which { GraphAxis::X => "x", GraphAxis::Y => "y" };
        self.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).setAxis(axis.to_owned()));
        let accepted_x = clamp_axis(self.props.x, self.props.min_x, self.props.max_x);
        let accepted_y = clamp_axis(self.props.y, self.props.min_y, self.props.max_y);
        let (next_x, next_y) = match which {
            GraphAxis::X => (
                if endpoint < 0 {
                    self.props.min_x
                } else if endpoint > 0 {
                    self.props.max_x
                } else {
                    accepted_x + amount
                },
                accepted_y,
            ),
            GraphAxis::Y => (
                accepted_x,
                if endpoint < 0 {
                    self.props.min_y
                } else if endpoint > 0 {
                    self.props.max_y
                } else {
                    accepted_y + amount
                },
            ),
        };
        self.propose(next_x, next_y, false, window, cx)
    }

    fn switch_axis(&self, cx: &mut App) {
        if !self.detached {
            self.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).switchAxis());
        }
    }

    fn context_menu(&self, cx: &mut App) {
        if !self.detached {
            self.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).requestContextMenu());
        }
    }
}

struct GraphPointBinding {
    state: Rc<RefCell<PointState>>,
    focus: FocusHandle,
    guard: Rc<RefCell<Rc<dyn Fn(&App) -> bool>>>,
}

impl MoveGestureBinding for GraphPointBinding {
    fn should_start(&self, _sample: &MoveGestureSample, _window: &mut Window, cx: &mut App) -> bool {
        let (disabled, idle, editor, contact) = {
            let state = self.state.borrow();
            (
                state.detached || state.props.disabled,
                !state.contact.is_active() && state.control.reservation.is_none(),
                state.editor.as_ref().map(|binding| binding.editor.clone()),
                state.contact.clone(),
            )
        };
        if disabled || !idle || !(self.guard.borrow())(cx) {
            return false;
        }
        if let Some(ed_ent) = editor.and_then(|w| w.upgrade()) {
            let ed = ed_ent.read(cx);
            if super::gesture_surface::has_contact(ed_ent.entity_id(), cx) {
                return false;
            }
            if ed.active_control_contact().is_some_and(|c| c.is_active() && !Rc::ptr_eq(&c, &contact)) {
                return false;
            }
        }
        true
    }

    fn on_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus, cx);
        let mut state = self.state.borrow_mut();
        if state.detached || state.props.disabled {
            return;
        }
        let reset = sample.modifiers.alt || state.double_click;
        state.double_click = false;
        if !reset {
            state.last_preview = None;
            let generation = state.contact.begin(sample.input);
            state.contact.window.set(Some(window.window_handle()));
            if let Some(binding) = &state.editor {
                let source = Rc::new(GraphContact {
                    window: window.window_handle(),
                    contact: Rc::downgrade(&state.contact),
                    generation,
                });
                let reservation = Rc::downgrade(&source);
                let registered = binding.editor.update(cx, |ed, cx| {
                    if !(binding.reserve)(source, ed, cx) {
                        return false;
                    }
                    ed.set_control_contact(&state.contact);
                    true
                });
                if !matches!(registered, Ok(true)) {
                    state.contact.input.set(None);
                    return;
                }
                state.control.reservation = Some(reservation);
                state.control.selected = Some(state.control.callback.clone());
            }
            if sample.input == MoveGestureInput::Mouse && let Some(hitbox) = state.hitbox {
                state.capture = Some(crate::host_pointer::OwnedPointerCapture::acquire(
                    hitbox, window, cx,
                ));
            }
        }
        // begin(true) publishes both selection and the sole reset commit.
        state.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).begin(reset));
    }

    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        self.sample(sample, false, window, cx);
    }

    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        self.sample(sample, true, window, cx);
    }

    fn on_cancel(&self, reason: MoveGestureCancelReason, window: Option<(&mut Window, &mut App)>) {
        self.state.borrow_mut().cancel(reason, window);
    }
}

impl GraphPointBinding {
    fn sample(&self, sample: &MoveGestureSample, terminal: bool, window: &mut Window, cx: &mut App) {
        let mut state = self.state.borrow_mut();
        if state.contact.input.get() != Some(sample.input) {
            return;
        }
        let dx = sample.total_delta.x;
        let dy = sample.total_delta.y;
        if !dx.is_finite() || !dy.is_finite()
            || (sample.input == MoveGestureInput::Mouse
                && !state.capture.as_ref().is_some_and(|c| c.is_current(window, cx)))
        {
            state.cancel(MoveGestureCancelReason::HostCancel, Some((window, cx)));
            return;
        }
        // Input can run ahead of signal delivery. Compare against the last
        // submitted coordinates, including clamping and fine-mode scaling.
        let crossed = state.last_preview.is_some() || dx * dx + dy * dy >= 9.0;
        let scale = if sample.modifiers.shift { 0.1 } else { 1.0 };
        let tx = state.props.travel_x.max(1.0);
        let ty = state.props.travel_y.max(1.0);
        let next_x = if state.props.has_x {
            clamp_axis(
                state.props.x + dx / tx * scale,
                state.props.min_x,
                state.props.max_x,
            )
        } else {
            state.props.x
        };
        let next_y = if state.props.has_y {
            clamp_axis(
                state.props.y - dy / ty * scale,
                state.props.min_y,
                state.props.max_y,
            )
        } else {
            state.props.y
        };
        if !terminal || (crossed && state.last_preview != Some((next_x, next_y))) {
            state.control.proto.update(cx, |ctrl, cx| {
                ctrl.actions(cx).preview(next_x, next_y, crossed)
            });
            if crossed {
                state.last_preview = Some((next_x, next_y));
            }
        }
        if terminal {
            if crossed {
                state.propose(next_x, next_y, false, window, cx);
            } else {
                state.cancel(MoveGestureCancelReason::ButtonReleased, Some((window, cx)));
            }
        }
    }
}

pub(crate) struct GraphPointEntity {
    state: Rc<RefCell<PointState>>,
    retiring: Vec<PointControl>,
    guard: Rc<RefCell<Rc<dyn Fn(&App) -> bool>>>,
    lease: Rc<MoveGestureLease>,
    focus: FocusHandle,
    _blur_sub: gpui::Subscription,
    draw: GraphPointDraw,
    key_id: SharedString,
}

impl GraphPointEntity {
    fn on_signal(
        &mut self,
        emitter: &Entity<VerdantGraphPoint>,
        signal: &VerdantGraphPointSignal,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = self.retiring.iter().position(|old| old.proto.entity_id() == emitter.entity_id()) {
            // A queued release from a revoked publisher has lost write authority.
            // Both terminal signals can only dismiss its original native preview.
            let Some(GraphPointEvent::InteractionCancel { authority }
                | GraphPointEvent::ValueCommit { authority, .. }) = self.retiring[index].event(signal)
            else { return };
            let old = self.retiring.swap_remove(index);
            if old.revoked() {
                return;
            }
            let callback = old.selected.unwrap_or(old.callback);
            callback(GraphPointEvent::InteractionCancel { authority }, window, cx);
            return;
        }
        let mut state = self.state.borrow_mut();
        if state.detached || state.props.disabled || state.control.proto.entity_id() != emitter.entity_id() {
            return;
        }
        let Some(mut event) = state.control.event(signal) else { return };
        let revoked = state.control.revoked();
        if matches!(event, GraphPointEvent::InteractionCancel { .. } | GraphPointEvent::ValueCommit { .. }) {
            state.control.reservation = None;
            if revoked {
                state.control.selected = None;
            }
        }
        if revoked {
            return;
        }
        let displaced = state.editor.as_ref().is_some_and(|binding| {
            binding.editor.upgrade().is_none_or(|editor| {
                editor.read(cx).active_control_contact().is_some_and(|c| !Rc::ptr_eq(&c, &state.contact))
            })
        });
        let control = &mut state.control;
        let callback = match &event {
            GraphPointEvent::InteractionCancel { .. } => {
                let Some(owner) = control.selected.take() else { return };
                owner
            }
            GraphPointEvent::ValueCommit { authority, .. } if displaced => {
                let Some(owner) = control.selected.take() else { return };
                event = GraphPointEvent::InteractionCancel { authority: authority.clone() };
                owner
            }
            _ if displaced => return,
            GraphPointEvent::Selected { .. } => {
                control.selected.get_or_insert_with(|| control.callback.clone()).clone()
            }
            GraphPointEvent::ValuePreview { .. } => {
                let Some(owner) = &control.selected else { return };
                owner.clone()
            }
            GraphPointEvent::ValueCommit { .. } => {
                control.selected.take().unwrap_or_else(|| control.callback.clone())
            }
            _ => control.callback.clone(),
        };
        drop(state);
        callback(event, window, cx);
    }
}

impl Drop for GraphPointEntity {
    fn drop(&mut self) {
        self.lease.retire();
    }
}

impl Render for GraphPointEntity {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let proj = self.state.borrow().projection(focused, cx);
        let (label, active_val, min_val, max_val) = {
            let state = self.state.borrow();
            let axis_label = match proj.axis {
                GraphAxis::X => state.props.x_label.as_ref(),
                GraphAxis::Y => state.props.y_label.as_ref(),
            };
            let full = SharedString::from(format!(
                "{}，{}归一化值；方向键调整，空格切换坐标轴",
                state.props.label, axis_label
            ));
            let (val, min, max) = match proj.axis {
                GraphAxis::X => (proj.x, state.props.min_x, state.props.max_x),
                GraphAxis::Y => (proj.y, state.props.min_y, state.props.max_y),
            };
            (full, val, min, max)
        };

        let child = (self.draw)(&proj);
        let state = self.state.clone();
        let lease = self.lease.clone();
        let state_kbd = self.state.clone();
        let state_inc = self.state.clone();
        let state_dec = self.state.clone();
        let state_axis = self.state.clone();
        let state_set = self.state.clone();
        let ent_kbd = cx.entity().downgrade();
        let ent_axis = cx.entity().downgrade();

        div()
            .id(ElementId::from(self.key_id.clone()))
            .size_full()
            .rounded_full()
            .track_focus(&self.focus)
            .role(Role::Slider)
            .aria_label(label)
            .aria_numeric_value(active_val)
            .aria_min_numeric_value(min_val)
            .aria_max_numeric_value(max_val)
            .when(!proj.disabled, |el| el.tab_index(0).tab_stop(true))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let ks = &event.keystroke;
                let key = ks.key.as_str();
                if key.eq_ignore_ascii_case("escape") {
                    // After release the editor still owns the queued proposal. Let
                    // Escape reach it unless this point cancelled a live contact.
                    let contact = state_kbd.borrow().contact.clone();
                    if contact.cancel_in_window(window, cx) {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    return;
                }
                if ks.modifiers.control || ks.modifiers.platform || ks.modifiers.alt {
                    return;
                }
                let amount = if ks.modifiers.shift { 0.001 } else { 0.01 };
                let accepted = {
                    let mut st = state_kbd.borrow_mut();
                    if st.detached || st.props.disabled {
                        return;
                    }
                    let has_x = st.props.has_x;
                    let has_y = st.props.has_y;
                    if key.eq_ignore_ascii_case("left") {
                        st.adjust(if has_x { GraphAxis::X } else { GraphAxis::Y }, -amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("right") {
                        st.adjust(if has_x { GraphAxis::X } else { GraphAxis::Y }, amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("up") {
                        st.adjust(if has_y { GraphAxis::Y } else { GraphAxis::X }, amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("down") {
                        st.adjust(if has_y { GraphAxis::Y } else { GraphAxis::X }, -amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("home") {
                        let axis = st.axis(cx);
                        st.adjust(axis, 0.0, -1, window, cx)
                    } else if key.eq_ignore_ascii_case("end") {
                        let axis = st.axis(cx);
                        st.adjust(axis, 0.0, 1, window, cx)
                    } else if key.eq_ignore_ascii_case("pageup") {
                        let axis = st.axis(cx);
                        st.adjust(axis, amount * 10.0, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("pagedown") {
                        let axis = st.axis(cx);
                        st.adjust(axis, -amount * 10.0, 0, window, cx)
                    } else if key == " " || key.eq_ignore_ascii_case("space") {
                        st.switch_axis(cx);
                        true
                    } else if key.eq_ignore_ascii_case("contextmenu")
                        || (key.eq_ignore_ascii_case("f10") && ks.modifiers.shift)
                    {
                        st.context_menu(cx);
                        true
                    } else if key.eq_ignore_ascii_case("backspace") {
                        let (x, y) = (st.props.x, st.props.y);
                        st.propose(x, y, true, window, cx)
                    } else if key.eq_ignore_ascii_case("enter") {
                        st.control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).requestExactEntry());
                        true
                    } else {
                        false
                    }
                };
                if accepted {
                    cx.stop_propagation();
                    let _ = ent_kbd.update(cx, |_, cx| cx.notify());
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, _, cx| {
                state_axis.borrow().switch_axis(cx);
                let _ = ent_axis.update(cx, |_, cx| cx.notify());
            })
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                let mut st = state_inc.borrow_mut();
                let ax = st.axis(cx);
                st.adjust(ax, 0.01, 0, window, cx);
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                let mut st = state_dec.borrow_mut();
                let ax = st.axis(cx);
                st.adjust(ax, -0.01, 0, window, cx);
            })
            .on_a11y_action(AccessibleAction::SetValue, move |payload, window, cx| {
                if let Some(gpui::accesskit::ActionData::NumericValue(next)) = payload {
                    let mut st = state_set.borrow_mut();
                    let ax = st.axis(cx);
                    let cur = match ax {
                        GraphAxis::X => st.props.x,
                        GraphAxis::Y => st.props.y,
                    };
                    st.adjust(ax, *next - cur, 0, window, cx);
                }
            })
            .child(child)
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds: Bounds<Pixels>, hitbox, window, _cx| {
                        state.borrow_mut().hitbox = Some(hitbox.id);
                        lease.install(bounds, &hitbox, window);
                        let st_down = state.clone();
                        let hit_down = hitbox.clone();
                        window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                            if !hit_down.is_hovered(window) {
                                return;
                            }
                            if phase.capture() && ev.button == MouseButton::Left {
                                st_down.borrow_mut().double_click = ev.click_count >= 2;
                            }
                            if phase.bubble() && ev.button == MouseButton::Right {
                                let st = st_down.borrow();
                                if !st.detached && !st.props.disabled {
                                    st.context_menu(cx);
                                    cx.stop_propagation();
                                }
                            }
                        });
                    },
                )
                .size_full()
                .absolute()
                .top_0()
                .left_0(),
            )
    }
}

#[derive(IntoElement)]
pub(crate) struct GraphPoint {
    key_id: SharedString,
    props: GraphPointProps,
    guard: Rc<dyn Fn(&App) -> bool>,
    draw: GraphPointDraw,
    on_event: GraphPointCallback,
    editor: Option<EditorBinding>,
}

pub(crate) fn graph_point(
    key_id: impl Into<SharedString>,
    props: GraphPointProps,
    guard: impl Fn(&App) -> bool + 'static,
    draw: impl Fn(&GraphPointProjection) -> AnyElement + 'static,
    on_event: impl Fn(GraphPointEvent, &mut Window, &mut App) + 'static,
) -> GraphPoint {
    GraphPoint {
        key_id: key_id.into(),
        props,
        guard: Rc::new(guard),
        draw: Rc::new(draw),
        on_event: Rc::new(on_event),
        editor: None,
    }
}

impl GraphPoint {
    pub(crate) fn editor(
        mut self,
        editor: gpui::WeakEntity<Editor>,
        reserve: impl Fn(Rc<GraphContact>, &mut Editor, &mut Context<Editor>) -> bool + 'static,
    ) -> Self {
        self.editor = Some(EditorBinding { editor, reserve: Rc::new(reserve) });
        self
    }
}

impl RenderOnce for GraphPoint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_key = SharedString::from(format!("ui-graph-point-{}", self.key_id));
        let host = window.use_keyed_state(state_key, cx, |window, cx| {
            let focus = cx.focus_handle();
            let control = PointControl::new(&self.props, self.on_event.clone(), window, cx);
            let mut initial = PointState::new(self.props.clone(), control);
            initial.editor = self.editor.clone();
            let contact = initial.contact.clone();
            let state = Rc::new(RefCell::new(initial));
            let guard = Rc::new(RefCell::new(self.guard.clone()));
            let lease = MoveGestureLease::new(Box::new(GraphPointBinding {
                state: state.clone(),
                focus: focus.clone(),
                guard: guard.clone(),
            }));
            *contact.lease.borrow_mut() = Some(Rc::downgrade(&lease));
            let blur_lease = lease.clone();
            let _blur_sub = cx.on_blur(&focus, window, move |_, window, cx| {
                blur_lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            });
            GraphPointEntity {
                state,
                retiring: Vec::new(),
                guard,
                lease,
                focus,
                _blur_sub,
                draw: self.draw.clone(),
                key_id: self.key_id.clone(),
            }
        });

        host.update(cx, |host, cx| {
            let (replace, cancel) = {
                let st = host.state.borrow();
                let replace = st.detached || st.props.authority != self.props.authority
                    || st.props.disabled != self.props.disabled
                    || st.props.has_x != self.props.has_x || st.props.has_y != self.props.has_y;
                (replace, replace && st.contact.is_active())
            };
            if cancel {
                host.lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            }
            let mut st = host.state.borrow_mut();
            if replace {
                let control = PointControl::new(&self.props, self.on_event, window, cx);
                if self.props.has_x && self.props.has_y && st.axis(cx) == GraphAxis::X {
                    control.proto.update(cx, |ctrl, cx| ctrl.actions(cx).setAxis("x".into()));
                }
                let old = std::mem::replace(&mut st.control, control);
                if cancel || old.selected.is_some() {
                    host.retiring.push(old);
                }
                st.detached = false;
            } else {
                st.control.callback = self.on_event;
                if st.props != self.props {
                    let props = self.props.proto_props();
                    let (x, y) = (props.x, props.y);
                    st.control.proto.update(cx, |ctrl, cx| {
                        ctrl.set_props(props, cx);
                        ctrl.actions(cx).syncIdle(x, y);
                    });
                }
            }
            st.props = self.props;
            st.editor = self.editor;
            st.contact.window.set(Some(window.window_handle()));
            drop(st);
            *host.guard.borrow_mut() = self.guard;
            host.draw = self.draw;
            cx.notify();
        });
        host
    }
}
