//! Native GPUI scalar continuous control (faders, pan, splitters, timeline
//! scrollbars, dialog sliders) backed by `ControlGesturePlanner` and
//! `MoveGestureLease` with monotonic `UiAuthority` validation.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AccessibleAction, App, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable, HitboxBehavior,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, RenderOnce, Role,
    SharedString, WeakEntity, Window, canvas, div, prelude::*,
};
use verdant_continuous_control::{VerdantContinuousControl, VerdantContinuousControlProps};
use verdant_session::{ControlEffect, ControlGesturePlanner, ControlGuards, GestureEvent, GesturePhase};

use super::{
    MoveGestureBinding, MoveGestureCancelReason, MoveGestureInput, MoveGestureLease,
    MoveGestureSample, UiAuthority,
    knob::Contact,
};
use crate::{
    editor::Editor,
    host_pointer::OwnedPointerCapture,
};

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct TestScalarSnapshot {
    pub bounds: Bounds<Pixels>,
    pub value: f64,
    pub initial_value: f64,
    pub drag_origin: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub phase: &'static str,
}

#[cfg(test)]
#[derive(Default)]
struct TestScalarInfo(
    std::collections::HashMap<
        (gpui::WindowId, String),
        (
            Bounds<Pixels>,
            f64,
            f64,
            bool,
            bool,
            gpui::WeakEntity<ScalarState>,
            crate::host_pointer::SurfaceToken,
        ),
    >,
);

#[cfg(test)]
impl gpui::Global for TestScalarInfo {}

#[cfg(test)]
pub(crate) fn test_scalar_info(window: &Window, key: &str, cx: &App) -> Option<(Bounds<Pixels>, f64, f64, bool, bool)> {
    cx.try_global::<TestScalarInfo>().and_then(|g| {
        g.0.get(&(window.window_handle().window_id(), key.to_owned()))
            .filter(|(.., mount)| mount.is_live())
            .map(|(b, min, max, active, focused, ..)| (*b, *min, *max, *active, *focused))
    })
}

#[cfg(test)]
pub(crate) fn test_scalar_snapshot(window: &Window, key: &str, cx: &App) -> Option<TestScalarSnapshot> {
    let (bounds, _, _, _, _, weak, mount) = cx
        .try_global::<TestScalarInfo>()
        .and_then(|g| g.0.get(&(window.window_handle().window_id(), key.to_owned())))?;
    if !mount.is_live() {
        return None;
    }
    let ent = weak.upgrade()?;
    let s = ent.read(cx);
    let phase = match s.phase.get() {
        GesturePhase::Idle => "idle",
        GesturePhase::Armed => "armed",
        GesturePhase::Dragging => "dragging",
    };
    Some(TestScalarSnapshot {
        bounds: *bounds,
        value: s.live_value.get(),
        initial_value: s.initial_value.get(),
        drag_origin: s.drag_origin.get(),
        min: s.spec.min,
        max: s.spec.max,
        step: s.spec.step,
        disabled: s.spec.disabled,
        phase,
    })
}

#[cfg(test)]
pub(crate) fn test_scalar_set_track_press(window: &Window, key: &str, policy: &'static str, cx: &mut App) {
    let weak = cx
        .try_global::<TestScalarInfo>()
        .and_then(|g| g.0.get(&(window.window_handle().window_id(), key.to_owned())))
        .map(|v| v.5.clone());
    if let Some(ent) = weak.and_then(|w| w.upgrade()) {
        ent.update(cx, |s, _| s.spec.track_press = policy);
    }
}

#[cfg(test)]
pub(crate) fn test_scalar_set_disabled(window: &mut Window, key: &str, disabled: bool, cx: &mut App) {
    let weak = cx
        .try_global::<TestScalarInfo>()
        .and_then(|g| g.0.get(&(window.window_handle().window_id(), key.to_owned())))
        .map(|v| v.5.clone());
    if let Some(ent) = weak.and_then(|w| w.upgrade()) {
        let lease = ent.update(cx, |s, _| {
            s.spec.disabled = disabled;
            if disabled && s.phase.get() != GesturePhase::Idle {
                s.lease.clone()
            } else {
                None
            }
        });
        if let Some(lease) = lease {
            lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Spec {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub fine_step: f64,
    pub default_value: f64,
    pub label: String,
    pub role: Role,
    pub drag_mode: &'static str,
    pub track_press: &'static str,
    pub double_action: &'static str,
    pub tap_action: &'static str,
    pub key_mode: &'static str,
    pub preview_echo: bool,
    pub disabled: bool,
    pub mixer_preview: bool,
}

impl Spec {
    pub fn slider(value: f64, min: f64, max: f64, label: impl Into<String>) -> Self {
        Self {
            value,
            min,
            max,
            step: (max - min) / 100.0,
            fine_step: (max - min) / 1000.0,
            default_value: value,
            label: label.into(),
            role: Role::Slider,
            drag_mode: "absolute",
            track_press: "jump",
            double_action: "reset",
            tap_action: "none",
            key_mode: "scalar",
            preview_echo: false,
            disabled: false,
            mixer_preview: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EventKind {
    Start,
    Preview,
    Commit,
    Cancel,
    Activate,
    Edit,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Event {
    pub kind: EventKind,
    pub value: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Display {
    pub value: f64,
    pub initial: f64,
    pub active: bool,
    pub focus_visible: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub value: f64,
    pub fine: f64,
    pub jump: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TrackPress {
    pub value: f64,
    pub thumb_hit: bool,
}

type FocusBinding = Rc<dyn Fn(&FocusHandle, &mut Window, &mut App)>;
type Geometry = Rc<dyn Fn(&MoveGestureSample, Bounds<Pixels>, f64) -> Sample>;
type TrackGeometry = Rc<dyn Fn(&MoveGestureSample, Bounds<Pixels>, f64) -> TrackPress>;
type Callback = Rc<dyn Fn(&mut Editor, Event, &mut Window, &mut Context<Editor>)>;
type Validator = Rc<dyn Fn(&Editor) -> bool>;
type Visual = Rc<dyn Fn(Display, Actions, &mut Window, &mut App) -> gpui::AnyElement>;

#[derive(Clone)]
struct Target {
    editor: WeakEntity<Editor>,
    authority: UiAuthority,
    revision_num: u64,
    window: gpui::AnyWindowHandle,
    callback: Callback,
    valid: Validator,
    dialog: Option<std::mem::Discriminant<crate::dialogs::ModalDialog>>,
    mixer_preview: bool,
}

impl Target {
    fn valid(&self, editor: &Editor) -> bool {
        self.authority.matches_editor(editor)
            && editor.revision().get() == self.revision_num
            && editor.active_modal_discriminant() == self.dialog
            && editor.allows_scalar_edit(self.mixer_preview)
            && (self.valid)(editor)
    }
}

fn emit_to_editor(target: &Target, event: Event, window: &mut Window, cx: &mut App) {
    if window.window_handle() != target.window || !event.value.is_finite() {
        return;
    }
    let callback = target.callback.clone();
    let _ = target.editor.update(cx, |editor, cx| {
        if target.valid(editor) {
            callback(editor, event, window, cx);
        }
    });
}

#[derive(Clone)]
pub(crate) struct Actions {
    state: WeakEntity<ScalarState>,
}

impl Actions {
    pub fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let Some(ent) = self.state.upgrade() else {
            return false;
        };
        if ent.read(cx).spec.disabled {
            return false;
        }
        let mods = event.keystroke.modifiers;
        let fine = mods.shift;
        let key = event.keystroke.key.as_str();
        let (target, spec, phase) = {
            let s = ent.read(cx);
            (s.target.borrow().clone(), s.spec.clone(), s.phase.get())
        };
        if phase != GesturePhase::Idle {
            if key == "escape" {
                if let Some(lease) = ent.read(cx).lease.clone() {
                    lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
                return true;
            }
            return false;
        }
        let step = if fine { spec.fine_step } else { spec.step };
        let table_point = spec.key_mode == "table-point";
        let next = match key {
            "up" => Some((spec.value + step).clamp(spec.min, spec.max)),
            "down" => Some((spec.value - step).clamp(spec.min, spec.max)),
            "right" if !table_point => Some((spec.value + step).clamp(spec.min, spec.max)),
            "left" if !table_point => Some((spec.value - step).clamp(spec.min, spec.max)),
            "pageup" if !table_point => Some((spec.value + step * 10.0).clamp(spec.min, spec.max)),
            "pagedown" if !table_point => Some((spec.value - step * 10.0).clamp(spec.min, spec.max)),
            "home" if !table_point => Some(spec.min),
            "end" if !table_point => Some(spec.max),
            "enter" => {
                {
                    let proto = ent.read(cx).proto.clone();
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).requestEdit();
                    });
                }
                emit_to_editor(
                    &target,
                    Event {
                        kind: EventKind::Edit,
                        value: spec.value,
                    },
                    window,
                    cx,
                );
                window.prevent_default();
                cx.stop_propagation();
                return true;
            }
            "space" => {
                {
                    let proto = ent.read(cx).proto.clone();
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).requestActivate();
                    });
                }
                emit_to_editor(
                    &target,
                    Event {
                        kind: EventKind::Activate,
                        value: spec.value,
                    },
                    window,
                    cx,
                );
                window.prevent_default();
                cx.stop_propagation();
                return true;
            }
            "backspace" | "delete" if spec.double_action == "reset" => Some(spec.default_value),
            _ => None,
        };
        if let Some(val) = next {
            {
                let proto = ent.read(cx).proto.clone();
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).commitDirect(val);
                });
            }
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Commit,
                    value: val,
                },
                window,
                cx,
            );
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }
        false
    }

    pub fn adjust(&self, direction: f64, fine: bool, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else {
            return;
        };
        let (target, spec) = {
            let s = ent.read(cx);
            (s.target.borrow().clone(), s.spec.clone())
        };
        if spec.disabled || !direction.is_finite() {
            return;
        }
        let step = if fine { spec.fine_step } else { spec.step };
        let next = (spec.value + direction * step).clamp(spec.min, spec.max);
        {
            let proto = ent.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).commitDirect(next);
            });
        }
        emit_to_editor(
            &target,
            Event {
                kind: EventKind::Commit,
                value: next,
            },
            window,
            cx,
        );
    }

    pub fn reset(&self, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else {
            return;
        };
        let (target, spec) = {
            let s = ent.read(cx);
            (s.target.borrow().clone(), s.spec.clone())
        };
        if spec.disabled {
            return;
        }
        {
            let proto = ent.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).commitDirect(spec.default_value);
            });
        }
        emit_to_editor(
            &target,
            Event {
                kind: EventKind::Commit,
                value: spec.default_value,
            },
            window,
            cx,
        );
    }
}

struct ScalarState {
    focus: FocusHandle,
    target: RefCell<Target>,
    spec: Spec,
    proto: Entity<VerdantContinuousControl>,
    geometry: RefCell<Geometry>,
    track_geometry: RefCell<Option<TrackGeometry>>,
    phase: Cell<GesturePhase>,
    live_value: Cell<f64>,
    initial_value: Cell<f64>,
    drag_origin: Cell<f64>,
    double_click: Rc<Cell<bool>>,
    contact: Rc<Contact>,
    capture: RefCell<Option<OwnedPointerCapture>>,
    bounds: RefCell<Option<Bounds<Pixels>>>,
    hitbox: RefCell<Option<gpui::HitboxId>>,
    lease: Option<Rc<MoveGestureLease>>,
}

fn to_proto_props(spec: &Spec, authority: &UiAuthority) -> VerdantContinuousControlProps {
    VerdantContinuousControlProps {
        label: spec.label.clone(),
        value: spec.value,
        min: spec.min,
        max: spec.max,
        defaultValue: spec.default_value,
        step: spec.step,
        fineStep: spec.fine_step,
        dragMode: spec.drag_mode.to_owned(),
        trackPress: spec.track_press.to_owned(),
        doubleAction: spec.double_action.to_owned(),
        tapAction: spec.tap_action.to_owned(),
        keyMode: spec.key_mode.to_owned(),
        previewEcho: spec.preview_echo,
        disabled: spec.disabled,
        authority: authority.key(),
    }
}

impl Focusable for ScalarState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for ScalarState {
    fn drop(&mut self) {
        if let Some(lease) = self.lease.take() {
            lease.retire();
        }
    }
}

struct ScalarBinding {
    state: WeakEntity<ScalarState>,
}

impl ScalarBinding {
    fn sample_value(
        state: &ScalarState,
        sample: &MoveGestureSample,
        window: &Window,
    ) -> Option<Sample> {
        let bounds = (*state.bounds.borrow())?;
        if !sample.position.x.is_finite()
            || !sample.position.y.is_finite()
            || !sample.total_delta.x.is_finite()
            || !sample.total_delta.y.is_finite()
            || !crate::host_pointer::contains_window_point(
                window,
                (
                    f64::from(bounds.origin.x) + sample.position.x,
                    f64::from(bounds.origin.y) + sample.position.y,
                ),
            )
        {
            return None;
        }
        let initial = if state.phase.get() == GesturePhase::Idle {
            state.spec.value
        } else if state.track_geometry.borrow().is_some() {
            state.drag_origin.get()
        } else {
            state.initial_value.get()
        };
        if state.spec.drag_mode == "steps" {
            let dominant = if sample.total_delta.x.abs() >= sample.total_delta.y.abs() {
                sample.total_delta.x
            } else {
                -sample.total_delta.y
            };
            let steps = (dominant / 4.0).trunc();
            return Some(Sample {
                value: initial + steps * state.spec.step,
                fine: initial + steps * state.spec.fine_step,
                jump: false,
            });
        }
        let mapped = (state.geometry.borrow())(sample, bounds, initial);
        (mapped.value.is_finite() && mapped.fine.is_finite()).then_some(mapped)
    }
}

impl MoveGestureBinding for ScalarBinding {
    fn should_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) -> bool {
        if !matches!(sample.input, MoveGestureInput::Mouse | MoveGestureInput::Touch) {
            return false;
        }
        let Some(ent) = self.state.upgrade() else {
            return false;
        };
        let state = ent.read(cx);
        if state.spec.disabled || Self::sample_value(state, sample, window).is_none() {
            return false;
        }
        let target = state.target.borrow();
        if super::gesture_surface::has_contact(target.editor.entity_id(), cx) {
            return false;
        }
        target.editor.upgrade().is_some_and(|ed_ent| {
            let editor = ed_ent.read(cx);
            let competing = editor
                .active_control_contact()
                .is_some_and(|c| c.is_active() && !Rc::ptr_eq(&c, &state.contact));
            target.valid(editor) && !competing && editor.allows_control_start()
        })
    }

    fn on_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else {
            return;
        };
        let (target, contact, focus, hitbox_id, spec, bounds_opt, track_geom, double) =
            ent.update(cx, |state, cx| {
                let target = state.target.borrow().clone();
                let double =
                    sample.input == MoveGestureInput::Mouse && state.double_click.replace(false);
                state.contact.begin(sample.input);
                let _ = target
                    .editor
                    .update(cx, |editor, _| editor.set_control_contact(&state.contact));
                (
                    target,
                    state.contact.clone(),
                    state.focus.clone(),
                    *state.hitbox.borrow(),
                    state.spec.clone(),
                    *state.bounds.borrow(),
                    state.track_geometry.borrow().clone(),
                    double,
                )
            });

        window.focus(&focus, cx);

        if double && spec.double_action == "reset" || sample.modifiers.alt && spec.double_action == "reset" {
            let def = spec.default_value.clamp(spec.min, spec.max);
            contact.input.set(None);
            {
                let proto = ent.read(cx).proto.clone();
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).commitDirect(def);
                });
            }
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Commit,
                    value: def,
                },
                window,
                cx,
            );
            return;
        }

        let (origin_val, immediate_drag) = if let (Some(tg), Some(bounds)) = (track_geom, bounds_opt) {
            let facts = tg(sample, bounds, spec.value);
            if !facts.value.is_finite() {
                contact.input.set(None);
                return;
            }
            if !facts.thumb_hit && spec.track_press == "jump" {
                (facts.value.clamp(spec.min, spec.max), true)
            } else {
                (spec.value, false)
            }
        } else {
            let Some(mapped) = Self::sample_value(ent.read(cx), sample, window) else {
                contact.input.set(None);
                return;
            };
            if mapped.jump && spec.track_press == "jump" {
                (mapped.value.clamp(spec.min, spec.max), true)
            } else {
                (spec.value, false)
            }
        };

        let next_phase = if immediate_drag {
            GesturePhase::Dragging
        } else {
            GesturePhase::Armed
        };

        ent.update(cx, |state, cx| {
            state.phase.set(next_phase);
            state.initial_value.set(spec.value);
            state.drag_origin.set(origin_val);
            state.live_value.set(origin_val);
            if sample.input == MoveGestureInput::Mouse {
                if let Some(hb) = hitbox_id {
                    *state.capture.borrow_mut() = Some(OwnedPointerCapture::acquire(hb, window, cx));
                }
            }
            cx.notify();
        });

        {
            let proto = ent.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).begin(origin_val, immediate_drag);
            });
        }

        emit_to_editor(
            &target,
            Event {
                kind: EventKind::Start,
                value: spec.value,
            },
            window,
            cx,
        );
        if immediate_drag {
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Preview,
                    value: origin_val,
                },
                window,
                cx,
            );
        }
    }

    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else {
            return;
        };
        let (target, phase, cap_ok, mapped, spec) = ent.update(cx, |state, cx| {
            if state.contact.input.get() != Some(sample.input) {
                return (None, GesturePhase::Idle, false, None, state.spec.clone());
            }
            let cap_ok = sample.input != MoveGestureInput::Mouse
                || state
                    .capture
                    .borrow()
                    .as_ref()
                    .is_some_and(|c| c.is_current(window, cx));
            let mapped = Self::sample_value(state, sample, window);
            (
                Some(state.target.borrow().clone()),
                state.phase.get(),
                cap_ok,
                mapped,
                state.spec.clone(),
            )
        });
        let Some(target) = target else {
            return;
        };
        if !cap_ok || mapped.is_none() {
            self.on_cancel(MoveGestureCancelReason::HostCancel, Some((window, cx)));
            return;
        }
        let mapped = mapped.unwrap();
        let threshold = sample.total_delta.x.hypot(sample.total_delta.y) >= 3.0;
        let plan = ControlGesturePlanner::plan(
            phase,
            GestureEvent::Move,
            ControlGuards {
                hit_control: true,
                threshold_crossed: threshold,
                ..Default::default()
            },
        );
        let raw = if sample.modifiers.shift {
            mapped.fine
        } else {
            mapped.value
        };
        let val = raw.clamp(spec.min, spec.max);
        ent.update(cx, |state, cx| {
            state.phase.set(plan.next_phase);
            if plan.effects.contains(&ControlEffect::Preview) {
                state.live_value.set(val);
            }
            cx.notify();
        });
        if plan.effects.contains(&ControlEffect::Preview) {
            let proto = ent.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).preview(val, threshold);
            });
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Preview,
                    value: val,
                },
                window,
                cx,
            );
        }
    }

    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else {
            return;
        };
        let (target, phase, mapped, spec, initial, capture) = ent.update(cx, |state, _| {
            if state.contact.input.get() != Some(sample.input) {
                return (
                    None,
                    GesturePhase::Idle,
                    None,
                    state.spec.clone(),
                    0.0,
                    None,
                );
            }
            state.contact.input.set(None);
            let mapped = Self::sample_value(state, sample, window);
            (
                Some(state.target.borrow().clone()),
                state.phase.get(),
                mapped,
                state.spec.clone(),
                state.initial_value.get(),
                state.capture.borrow_mut().take(),
            )
        });
        let Some(target) = target else {
            return;
        };
        if let Some(cap) = capture {
            cap.release(window, cx);
        }
        let Some(mapped) = mapped else {
            ent.update(cx, |state, cx| {
                state.phase.set(GesturePhase::Idle);
                state.live_value.set(initial);
                cx.notify();
            });
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Cancel,
                    value: initial,
                },
                window,
                cx,
            );
            return;
        };
        let threshold = sample.total_delta.x.hypot(sample.total_delta.y) >= 3.0;
        let next_phase = if phase == GesturePhase::Armed && threshold {
            GesturePhase::Dragging
        } else {
            phase
        };
        let plan = ControlGesturePlanner::plan(next_phase, GestureEvent::Up, ControlGuards::default());
        let val = if sample.modifiers.shift {
            mapped.fine
        } else {
            mapped.value
        }
        .clamp(spec.min, spec.max);
        ent.update(cx, |state, cx| {
            state.phase.set(GesturePhase::Idle);
            state.live_value.set(val);
            cx.notify();
        });
        {
            let proto = ent.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).finish(val, plan.effects.contains(&ControlEffect::Commit));
            });
        }
        if plan.effects.contains(&ControlEffect::Commit) {
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Commit,
                    value: val,
                },
                window,
                cx,
            );
        } else {
            if spec.tap_action == "edit" {
                emit_to_editor(
                    &target,
                    Event {
                        kind: EventKind::Edit,
                        value: initial,
                    },
                    window,
                    cx,
                );
            } else {
                emit_to_editor(
                    &target,
                    Event {
                        kind: EventKind::Cancel,
                        value: initial,
                    },
                    window,
                    cx,
                );
            }
        }
    }

    fn on_cancel(&self, _: MoveGestureCancelReason, context: Option<(&mut Window, &mut App)>) {
        let Some(ent) = self.state.upgrade() else {
            return;
        };
        let Some((window, cx)) = context else {
            return;
        };
        let (target, initial, capture, was_active) = ent.update(cx, |state, cx| {
            let active = state.contact.input.replace(None).is_some()
                || state.phase.get() != GesturePhase::Idle;
            state.phase.set(GesturePhase::Idle);
            let initial = state.initial_value.get();
            state.live_value.set(initial);
            cx.notify();
            (
                state.target.borrow().clone(),
                initial,
                state.capture.borrow_mut().take(),
                active,
            )
        });
        if let Some(cap) = capture {
            cap.release(window, cx);
        }
        {
            let proto = ent.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).cancel("host-cancel".to_owned());
            });
        }
        if was_active {
            emit_to_editor(
                &target,
                Event {
                    kind: EventKind::Cancel,
                    value: initial,
                },
                window,
                cx,
            );
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct Scalar {
    editor: Entity<Editor>,
    key: SharedString,
    spec: Spec,
    geometry: Geometry,
    track_geometry: Option<TrackGeometry>,
    visual: Visual,
    callback: Callback,
    valid: Validator,
    focus_binding: Option<FocusBinding>,
}

pub(crate) fn scalar(
    editor: Entity<Editor>,
    key: impl Into<SharedString>,
    spec: Spec,
    geometry: impl Fn(&MoveGestureSample, Bounds<Pixels>, f64) -> Sample + 'static,
    visual: impl Fn(Display, Actions, &mut Window, &mut App) -> gpui::AnyElement + 'static,
    callback: impl Fn(&mut Editor, Event, &mut Window, &mut Context<Editor>) + 'static,
) -> Scalar {
    Scalar {
        editor,
        key: key.into(),
        spec,
        geometry: Rc::new(geometry),
        track_geometry: None,
        visual: Rc::new(visual),
        callback: Rc::new(callback),
        valid: Rc::new(|_| true),
        focus_binding: None,
    }
}

impl Scalar {
    pub fn track_begin(
        mut self,
        geometry: impl Fn(&MoveGestureSample, Bounds<Pixels>, f64) -> TrackPress + 'static,
    ) -> Self {
        self.track_geometry = Some(Rc::new(geometry));
        self
    }

    pub fn on_focus_handle(
        mut self,
        bind: impl Fn(&FocusHandle, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.focus_binding = Some(Rc::new(bind));
        self
    }

    pub fn valid_when(mut self, valid: impl Fn(&Editor) -> bool + 'static) -> Self {
        self.valid = Rc::new(valid);
        self
    }
}

impl RenderOnce for Scalar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = self.editor.read(cx);
        let authority = UiAuthority::for_editor(editor).with_scope(self.key.clone());
        let target = Target {
            editor: self.editor.downgrade(),
            authority: authority.clone(),
            revision_num: editor.revision().get(),
            window: window.window_handle(),
            callback: self.callback,
            valid: self.valid,
            dialog: editor.active_modal_discriminant(),
            mixer_preview: self.spec.mixer_preview,
        };
        let spec = self.spec;
        let key = SharedString::from(format!("ui-scalar-{}", self.key));

        let state = window.use_keyed_state(key.clone(), cx, |window, cx| {
            let weak = cx.entity().downgrade();
            let contact = Rc::new(Contact::default());
            contact.window.set(Some(window.window_handle()));
            let lease = MoveGestureLease::new(Box::new(ScalarBinding { state: weak }));
            *contact.lease.borrow_mut() = Some(Rc::downgrade(&lease));
            let proto = cx.new(|_| VerdantContinuousControl::new(to_proto_props(&spec, &authority)));
            ScalarState {
                focus: cx.focus_handle(),
                target: RefCell::new(target.clone()),
                spec: spec.clone(),
                proto,
                geometry: RefCell::new(self.geometry.clone()),
                track_geometry: RefCell::new(self.track_geometry.clone()),
                phase: Cell::new(GesturePhase::Idle),
                live_value: Cell::new(spec.value),
                initial_value: Cell::new(spec.value),
                drag_origin: Cell::new(spec.value),
                double_click: Rc::new(Cell::new(false)),
                contact,
                capture: RefCell::new(None),
                bounds: RefCell::new(None),
                hitbox: RefCell::new(None),
                lease: Some(lease),
            }
        });

        let cancel_needed = state.update(cx, |s, _| {
            let auth_changed = s.target.borrow().authority != authority
                || s.target.borrow().dialog != target.dialog;
            *s.target.borrow_mut() = target;
            *s.geometry.borrow_mut() = self.geometry;
            *s.track_geometry.borrow_mut() = self.track_geometry;
            let active = s.phase.get() != GesturePhase::Idle;
            if !active || (!spec.preview_echo && (s.spec.value - spec.value).abs() > 1e-12) {
                s.live_value.set(spec.value);
            }
            s.spec = spec.clone();
            (spec.disabled || auth_changed) && active
        });

        if cancel_needed {
            if let Some(lease) = state.read(cx).lease.clone() {
                lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            }
        }

        // Sync the compiled state machine with the same change-guarded contract
        // as the Action control: props only when something actually changed.
        let proto = state.read(cx).proto.clone();
        {
            let next = to_proto_props(&spec, &authority);
            let current = proto.read(cx).projection();
            let unchanged = current.label() == next.label.as_str()
                && current.value().to_bits() == next.value.to_bits()
                && current.min().to_bits() == next.min.to_bits()
                && current.max().to_bits() == next.max.to_bits()
                && current.defaultValue().to_bits() == next.defaultValue.to_bits()
                && current.step().to_bits() == next.step.to_bits()
                && current.fineStep().to_bits() == next.fineStep.to_bits()
                && current.disabled() == next.disabled
                && current.authority() == next.authority.as_str();
            if !unchanged {
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.set_props(next, cx);
                });
            }
        }

        let (focus, display, lease, double_click, state_weak) = {
            let s = state.read(cx);
            let focused = s.focus.is_focused(window);
            (
                s.focus.clone(),
                Display {
                    value: s.live_value.get(),
                    initial: s.initial_value.get(),
                    active: s.phase.get() != GesturePhase::Idle,
                    focus_visible: focused,
                },
                s.lease.clone(),
                s.double_click.clone(),
                state.downgrade(),
            )
        };

        if let Some(bind) = self.focus_binding {
            bind(&focus, window, cx);
        }

        {
            let focused = focus.is_focused(window);
            let p = proto.read(cx).projection();
            if p.focused() != focused {
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).setFocused(focused);
                });
            }
        }

        let actions = Actions {
            state: state_weak.clone(),
        };
        let visual = (self.visual)(display, actions.clone(), window, cx);
        let kb_actions = actions.clone();
        let a11y_inc = actions.clone();
        let a11y_dec = actions.clone();
        let a11y_set = state_weak.clone();
        let canvas_state = state_weak;
        #[cfg(test)]
        let test_key = self.key.clone();
        #[cfg(test)]
        let test_mount = crate::host_pointer::track_surface(
            SharedString::from(format!("scalar-mount-{}", self.key)),
            window,
            cx,
            |_, _| {},
        );
        #[cfg(test)]
        let (test_min, test_max, test_active, test_focused) = (spec.min, spec.max, display.active, display.focus_visible);

        div()
            .id(key)
            .relative()
            .size_full()
            .role(spec.role)
            .aria_label(spec.label.clone())
            .aria_numeric_value(display.value)
            .aria_min_numeric_value(spec.min)
            .aria_max_numeric_value(spec.max)
            .aria_numeric_value_step(spec.step)
            .track_focus(&focus)
            .when(!spec.disabled, |d| d.tab_index(0))
            .on_key_down(move |event, window, cx| {
                kb_actions.key(event, window, cx);
            })
            .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                a11y_inc.adjust(1.0, false, window, cx);
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                a11y_dec.adjust(-1.0, false, window, cx);
            })
            .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                let Some(gpui::accesskit::ActionData::NumericValue(v)) = data else {
                    return;
                };
                if let Some(ent) = a11y_set.upgrade() {
                    let (target, spec) = {
                        let s = ent.read(cx);
                        (s.target.borrow().clone(), s.spec.clone())
                    };
                    if !spec.disabled && v.is_finite() {
                        let next = v.clamp(spec.min, spec.max);
                        {
                            let proto = ent.read(cx).proto.clone();
                            proto.update(cx, |ctrl, cx| {
                                let _ = ctrl.actions(cx).commitDirect(next);
                            });
                        }
                        emit_to_editor(
                            &target,
                            Event {
                                kind: EventKind::Commit,
                                value: next,
                            },
                            window,
                            cx,
                        );
                    }
                }
            })
            .child(visual)
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        if let Some(ent) = canvas_state.upgrade() {
                            ent.update(cx, |s, _| {
                                *s.bounds.borrow_mut() = Some(bounds);
                                *s.hitbox.borrow_mut() = Some(hitbox.id);
                            });
                        }
                        #[cfg(test)]
                        {
                            if cx.try_global::<TestScalarInfo>().is_none() {
                                cx.set_global(TestScalarInfo::default());
                            }
                            cx.global_mut::<TestScalarInfo>().0.insert(
                                (window.window_handle().window_id(), test_key.to_string()),
                                (bounds, test_min, test_max, test_active, test_focused, canvas_state.clone(), test_mount.clone()),
                            );
                        }
                        if let Some(lease) = &lease {
                            lease.install(bounds, &hitbox, window);
                        }
                        let dc = double_click.clone();
                        let hb = hitbox.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
                            if phase.capture()
                                && event.button == MouseButton::Left
                                && hb.is_hovered(window)
                            {
                                dc.set(event.click_count >= 2);
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
    }
}
