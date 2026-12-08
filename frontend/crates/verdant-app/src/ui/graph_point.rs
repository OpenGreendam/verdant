//! Double-axis interactive graph handle for EQ bands, compressor/gate
//! thresholds, and transfer curves replacing `verdant-graph-point`.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, AnyElement, App, AppContext as _, Bounds, Context, ElementId, Entity,
    FocusHandle, HitboxBehavior, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Render, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, prelude::FluentBuilder,
};
use verdant_graph_point::{VerdantGraphPoint, VerdantGraphPointProps};

use crate::ui::{
    MoveGestureBinding, MoveGestureCancelReason, MoveGestureInput, MoveGestureLease,
    MoveGestureSample, UiAuthority,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GraphAxis {
    X,
    Y,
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

fn to_proto_props(props: &GraphPointProps) -> VerdantGraphPointProps {
    VerdantGraphPointProps {
        label: props.label.to_string(),
        x: clamp_axis(props.x, props.min_x, props.max_x),
        y: clamp_axis(props.y, props.min_y, props.max_y),
        hasX: props.has_x,
        hasY: props.has_y,
        disabled: props.disabled,
        authority: props.authority.key(),
    }
}

#[derive(Clone)]
struct PointState {
    props: GraphPointProps,
    phase: GraphPointPhase,
    preview_x: f64,
    preview_y: f64,
    axis: GraphAxis,
    double_click: bool,
    active_input: Option<MoveGestureInput>,
    hitbox: Option<gpui::HitboxId>,
    capture: Rc<RefCell<Option<crate::host_pointer::OwnedPointerCapture>>>,
    callback: Option<GraphPointCallback>,
    editor: Option<gpui::WeakEntity<crate::editor::Editor>>,
    contact: Rc<super::knob::Contact>,
    proto: Option<Entity<VerdantGraphPoint>>,
}

impl PointState {
    fn new(props: GraphPointProps, proto: Entity<VerdantGraphPoint>) -> Self {
        let axis = if !props.has_y { GraphAxis::X } else { GraphAxis::Y };
        let preview_x = clamp_axis(props.x, props.min_x, props.max_x);
        let preview_y = clamp_axis(props.y, props.min_y, props.max_y);
        Self {
            props,
            phase: GraphPointPhase::Idle,
            preview_x,
            preview_y,
            axis,
            double_click: false,
            active_input: None,
            hitbox: None,
            capture: Rc::new(RefCell::new(None)),
            callback: None,
            editor: None,
            contact: Rc::new(super::knob::Contact::default()),
            proto: Some(proto),
        }
    }

    fn projection(&self, focused: bool) -> GraphPointProjection {
        GraphPointProjection {
            phase: self.phase,
            x: self.preview_x,
            y: self.preview_y,
            axis: self.axis,
            focused,
            focus_visible: focused,
            disabled: self.props.disabled,
        }
    }

    fn emit(&self, event: GraphPointEvent, window: &mut Window, cx: &mut App) {
        if let Some(cb) = &self.callback {
            cb(event, window, cx);
        }
    }

    fn cancel(&mut self, window: Option<(&mut Window, &mut App)>) {
        let was_active = self.phase != GraphPointPhase::Idle;
        self.phase = GraphPointPhase::Idle;
        self.active_input = None;
        self.contact.input.set(None);
        self.preview_x = clamp_axis(self.props.x, self.props.min_x, self.props.max_x);
        self.preview_y = clamp_axis(self.props.y, self.props.min_y, self.props.max_y);
        let capture = self.capture.borrow_mut().take();
        if let Some((w, cx)) = window {
            if let Some(proto) = self.proto.clone() {
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).cancel("host-cancel".to_owned());
                });
            }
            if let Some(cap) = capture {
                cap.release(w, cx);
            }
            if was_active {
                self.emit(
                    GraphPointEvent::InteractionCancel {
                        authority: self.props.authority.clone(),
                    },
                    w,
                    cx,
                );
            }
        }
    }

    fn propose(&mut self, next_x: f64, next_y: f64, reset: bool, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled {
            return false;
        }
        let px = clamp_axis(next_x, self.props.min_x, self.props.max_x);
        let py = clamp_axis(next_y, self.props.min_y, self.props.max_y);
        self.phase = GraphPointPhase::Idle;
        self.active_input = None;
        self.contact.input.set(None);
        if let Some(cap) = self.capture.borrow_mut().take() {
            cap.release(window, cx);
        }
        self.preview_x = clamp_axis(self.props.x, self.props.min_x, self.props.max_x);
        self.preview_y = clamp_axis(self.props.y, self.props.min_y, self.props.max_y);
        if let Some(proto) = self.proto.clone() {
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).propose(px, py, reset);
            });
        }
        self.emit(
            GraphPointEvent::ValueCommit {
                x: px,
                y: py,
                reset,
                authority: self.props.authority.clone(),
            },
            window,
            cx,
        );
        true
    }

    fn adjust(&mut self, which: GraphAxis, amount: f64, endpoint: i8, window: &mut Window, cx: &mut App) -> bool {
        if self.props.disabled
            || match which {
                GraphAxis::X => !self.props.has_x,
                GraphAxis::Y => !self.props.has_y,
            }
        {
            return false;
        }
        self.cancel(Some((window, cx)));
        self.axis = which;
        if let Some(proto) = self.proto.clone() {
            let axis_name = match which {
                GraphAxis::X => "x",
                GraphAxis::Y => "y",
            }
            .to_owned();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).setAxis(axis_name);
            });
        }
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

    fn switch_axis(&mut self, cx: &mut App) {
        if self.props.disabled || !self.props.has_x || !self.props.has_y {
            return;
        }
        self.axis = match self.axis {
            GraphAxis::X => GraphAxis::Y,
            GraphAxis::Y => GraphAxis::X,
        };
        if let Some(proto) = self.proto.clone() {
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).switchAxis();
            });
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
            (state.props.disabled, state.phase == GraphPointPhase::Idle, state.editor.clone(), state.contact.clone())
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
        let (editor, contact, reset, x, y, authority, hitbox) = {
            let mut state = self.state.borrow_mut();
            if state.props.disabled {
                return;
            }
            let authority = state.props.authority.clone();
            let reset = sample.modifiers.alt || state.double_click;
            state.double_click = false;
            let x = state.props.x;
            let y = state.props.y;
            let editor = state.editor.clone();
            let contact = state.contact.clone();
            if !reset {
                contact.begin(sample.input);
                contact.window.set(Some(window.window_handle()));
                state.phase = GraphPointPhase::Pressed;
                state.active_input = Some(sample.input);
            }
            (editor, contact, reset, x, y, authority, state.hitbox)
        };
        if !reset {
            if let Some(ed_ent) = editor.and_then(|w| w.upgrade()) {
                let _ = ed_ent.update(cx, |ed, _| ed.set_control_contact(&contact));
            }
        }
        if let Some(proto) = self.state.borrow().proto.clone() {
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).begin(reset);
            });
        }
        self.state.borrow().emit(GraphPointEvent::Selected { authority }, window, cx);
        if reset {
            self.state.borrow_mut().propose(x, y, true, window, cx);
            return;
        }
        if sample.input == MoveGestureInput::Mouse {
            if let Some(hitbox) = hitbox {
                *self.state.borrow().capture.borrow_mut() = Some(crate::host_pointer::OwnedPointerCapture::acquire(
                    hitbox, window, cx,
                ));
            }
        }
    }

    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let (disabled, phase, capture_ok) = {
            let state = self.state.borrow();
            let cap_ok = sample.input != MoveGestureInput::Mouse
                || state
                    .capture
                    .borrow()
                    .as_ref()
                    .is_some_and(|c| c.is_current(window, cx));
            (state.props.disabled, state.phase, cap_ok)
        };
        if disabled || phase == GraphPointPhase::Idle {
            return;
        }
        if !capture_ok {
            self.state.borrow_mut().cancel(Some((window, cx)));
            return;
        }
        let mut state = self.state.borrow_mut();
        let dx = sample.total_delta.x;
        let dy = sample.total_delta.y;
        if !dx.is_finite() || !dy.is_finite() {
            state.cancel(Some((window, cx)));
            return;
        }
        if state.phase == GraphPointPhase::Pressed && dx * dx + dy * dy < 9.0 {
            return;
        }
        state.phase = GraphPointPhase::Dragging;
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
        state.preview_x = next_x;
        state.preview_y = next_y;
        let authority = state.props.authority.clone();
        if let Some(proto) = state.proto.clone() {
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).preview(next_x, next_y, true);
            });
        }
        state.emit(
            GraphPointEvent::ValuePreview {
                x: next_x,
                y: next_y,
                authority,
            },
            window,
            cx,
        );
    }

    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        self.on_move(sample, window, cx);
        let mut state = self.state.borrow_mut();
        if state.phase == GraphPointPhase::Dragging {
            let x = state.preview_x;
            let y = state.preview_y;
            state.propose(x, y, false, window, cx);
        } else {
            state.cancel(Some((window, cx)));
        }
    }

    fn on_cancel(&self, _reason: MoveGestureCancelReason, window: Option<(&mut Window, &mut App)>) {
        self.state.borrow_mut().cancel(window);
    }
}

pub(crate) struct GraphPointEntity {
    state: Rc<RefCell<PointState>>,
    guard: Rc<RefCell<Rc<dyn Fn(&App) -> bool>>>,
    lease: Rc<MoveGestureLease>,
    focus: FocusHandle,
    _blur_sub: gpui::Subscription,
    draw: GraphPointDraw,
    key_id: SharedString,
}

impl Drop for GraphPointEntity {
    fn drop(&mut self) {
        self.lease.retire();
    }
}

impl Render for GraphPointEntity {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let proj = self.state.borrow().projection(focused);
        let (label, active_val, min_val, max_val) = {
            let state = self.state.borrow();
            let axis_label = match state.axis {
                GraphAxis::X => state.props.x_label.as_ref(),
                GraphAxis::Y => state.props.y_label.as_ref(),
            };
            let full = SharedString::from(format!(
                "{}，{}归一化值；方向键调整，空格切换坐标轴",
                state.props.label, axis_label
            ));
            let (val, min, max) = match state.axis {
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
        let lease_kbd = self.lease.clone();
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
                    lease_kbd.cancel(MoveGestureCancelReason::HostCancel, window, cx);
                    state_kbd.borrow_mut().cancel(Some((window, cx)));
                    cx.stop_propagation();
                    return;
                }
                if ks.modifiers.control || ks.modifiers.platform || ks.modifiers.alt {
                    return;
                }
                let amount = if ks.modifiers.shift { 0.001 } else { 0.01 };
                let accepted = {
                    let mut st = state_kbd.borrow_mut();
                    let has_x = st.props.has_x;
                    let has_y = st.props.has_y;
                    let active_axis = st.axis;
                    if key.eq_ignore_ascii_case("left") {
                        st.adjust(if has_x { GraphAxis::X } else { GraphAxis::Y }, -amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("right") {
                        st.adjust(if has_x { GraphAxis::X } else { GraphAxis::Y }, amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("up") {
                        st.adjust(if has_y { GraphAxis::Y } else { GraphAxis::X }, amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("down") {
                        st.adjust(if has_y { GraphAxis::Y } else { GraphAxis::X }, -amount, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("home") {
                        st.adjust(active_axis, 0.0, -1, window, cx)
                    } else if key.eq_ignore_ascii_case("end") {
                        st.adjust(active_axis, 0.0, 1, window, cx)
                    } else if key.eq_ignore_ascii_case("pageup") {
                        st.adjust(active_axis, amount * 10.0, 0, window, cx)
                    } else if key.eq_ignore_ascii_case("pagedown") {
                        st.adjust(active_axis, -amount * 10.0, 0, window, cx)
                    } else if key == " " || key.eq_ignore_ascii_case("space") {
                        st.switch_axis(cx);
                        true
                    } else if key.eq_ignore_ascii_case("contextmenu")
                        || (key.eq_ignore_ascii_case("f10") && ks.modifiers.shift)
                    {
                        if let Some(proto) = st.proto.clone() {
                            proto.update(cx, |ctrl, cx| {
                                let _ = ctrl.actions(cx).requestContextMenu();
                            });
                        }
                        let auth = st.props.authority.clone();
                        st.emit(GraphPointEvent::ContextMenu { authority: auth }, window, cx);
                        true
                    } else if key.eq_ignore_ascii_case("backspace") {
                        let (x, y) = (st.props.x, st.props.y);
                        st.propose(x, y, true, window, cx)
                    } else if key.eq_ignore_ascii_case("enter") {
                        if let Some(proto) = st.proto.clone() {
                            proto.update(cx, |ctrl, cx| {
                                let _ = ctrl.actions(cx).requestExactEntry();
                            });
                        }
                        let auth = st.props.authority.clone();
                        st.emit(
                            GraphPointEvent::ExactEntry {
                                axis: active_axis,
                                authority: auth,
                            },
                            window,
                            cx,
                        );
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
                state_axis.borrow_mut().switch_axis(cx);
                let _ = ent_axis.update(cx, |_, cx| cx.notify());
            })
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                let mut st = state_inc.borrow_mut();
                let ax = st.axis;
                st.adjust(ax, 0.01, 0, window, cx);
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                let mut st = state_dec.borrow_mut();
                let ax = st.axis;
                st.adjust(ax, -0.01, 0, window, cx);
            })
            .on_a11y_action(AccessibleAction::SetValue, move |payload, window, cx| {
                if let Some(gpui::accesskit::ActionData::NumericValue(next)) = payload {
                    let mut st = state_set.borrow_mut();
                    let ax = st.axis;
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
                                if !st.props.disabled {
                                    st.emit(
                                        GraphPointEvent::ContextMenu {
                                            authority: st.props.authority.clone(),
                                        },
                                        window,
                                        cx,
                                    );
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
    editor: Option<gpui::WeakEntity<crate::editor::Editor>>,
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
    pub(crate) fn editor(mut self, editor: gpui::WeakEntity<crate::editor::Editor>) -> Self {
        self.editor = Some(editor);
        self
    }
}

impl RenderOnce for GraphPoint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_key = SharedString::from(format!("ui-graph-point-{}", self.key_id));
        let host = window.use_keyed_state(state_key, cx, |window, cx| {
            let focus = cx.focus_handle();
            let proto = cx.new(|_| VerdantGraphPoint::new(to_proto_props(&self.props)));
            let mut initial = PointState::new(self.props.clone(), proto);
            initial.callback = Some(self.on_event.clone());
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
                guard,
                lease,
                focus,
                _blur_sub,
                draw: self.draw.clone(),
                key_id: self.key_id.clone(),
            }
        });

        let next_proto_props = to_proto_props(&self.props);
        let (proto_opt, idle_xy) = host.update(cx, |host, cx| {
            let mut st = host.state.borrow_mut();
            let cancel = st.phase != GraphPointPhase::Idle
                && (st.props.authority != self.props.authority || self.props.disabled);
            st.props = self.props;
            st.callback = Some(self.on_event);
            st.editor = self.editor;
            st.contact.window.set(Some(window.window_handle()));
            let idle_xy = if st.phase == GraphPointPhase::Idle {
                st.preview_x = clamp_axis(st.props.x, st.props.min_x, st.props.max_x);
                st.preview_y = clamp_axis(st.props.y, st.props.min_y, st.props.max_y);
                Some((st.preview_x, st.preview_y))
            } else {
                None
            };
            let proto_opt = st.proto.clone();
            drop(st);
            *host.guard.borrow_mut() = self.guard;
            host.draw = self.draw;
            if cancel {
                let lease = host.lease.clone();
                let st_cancel = host.state.clone();
                let wh = window.window_handle();
                cx.defer(move |cx| {
                    let _ = wh.update(cx, |_, window, cx| {
                        lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
                        st_cancel.borrow_mut().cancel(Some((window, cx)));
                    });
                });
            }
            cx.notify();
            (proto_opt, idle_xy)
        });
        if let Some(proto) = proto_opt {
            let props_changed = {
                let p = proto.read(cx).projection();
                p.label() != next_proto_props.label.as_str()
                    || p.x().to_bits() != next_proto_props.x.to_bits()
                    || p.y().to_bits() != next_proto_props.y.to_bits()
                    || p.hasX() != next_proto_props.hasX
                    || p.hasY() != next_proto_props.hasY
                    || p.disabled() != next_proto_props.disabled
                    || p.authority() != next_proto_props.authority.as_str()
            };
            if props_changed {
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.set_props(next_proto_props, cx);
                    if let Some((bx, by)) = idle_xy {
                        let _ = ctrl.actions(cx).syncIdle(bx, by);
                    }
                });
            }
        }
        host
    }
}
