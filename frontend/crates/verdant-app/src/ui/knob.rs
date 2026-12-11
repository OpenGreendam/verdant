//! Native GPUI rotary knob with Adwaita arc painting, Shift fine-step,
//! Alt/double-click reset, keyboard stepping, AccessKit Slider semantics,
//! monotonic `MoveGestureLease`, and `ControlGesturePlanner` FSM.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AccessibleAction, App, AppContext as _, Bounds, CursorStyle, ElementId, Entity, FocusHandle, Focusable, HitboxBehavior, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, Pixels, RenderOnce, Role, SharedString, WeakEntity, Window, canvas, div, prelude::*, px, quad,
};
use verdant_normalized_knob::{VerdantNormalizedKnob, VerdantNormalizedKnobProps, VerdantNormalizedKnobSignal};
use verdant_plugins::{InsertKey, ParamDesc};
use verdant_session::{ControlEffect, ControlGesturePlanner, ControlGuards, GestureEvent, GesturePhase};

use super::{MoveGestureBinding, MoveGestureCancelReason, MoveGestureInput, MoveGestureLease, MoveGestureSample, UiAuthority};
use crate::{
    devices::{DeviceScope, DeviceTarget, format_value, from_norm, to_norm},
    editor::Editor,
    host_pointer::OwnedPointerCapture,
    paint::{b, polyline},
    theme::Theme,
};

/// Full-range drag distance for the normalized knob. The gain control exposes
/// 30 dB, so this preserves the public 180 px / 30 dB interaction contract.
const KNOB_DRAG_TRAVEL: f64 = 180.0;

fn keyboard_step_norm(step_count: i64) -> f64 {
    if step_count > 0 { 1.0 / step_count as f64 } else { 0.01 }
}

fn accessible_step_norm(step_count: i64) -> f64 {
    // Continuous parameters accept arbitrary pointer and AT-SPI values. Do
    // not advertise the keyboard's default increment as an accessibility floor.
    if step_count > 0 { keyboard_step_norm(step_count) } else { 0.0 }
}

#[cfg(test)]
#[derive(Default)]
struct TestKnobBounds(std::collections::HashMap<(gpui::WindowId, String), Bounds<Pixels>>);

#[cfg(test)]
impl gpui::Global for TestKnobBounds {}

#[cfg(test)]
pub(crate) fn test_knob_bounds(window: &Window, label: &str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<TestKnobBounds>().and_then(|g| g.0.get(&(window.window_handle().window_id(), label.to_owned())).copied())
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ContinuousProps {
    pub id: ElementId,
    pub label: SharedString,
    pub value: f64,
    pub default_value: f64,
    pub min: f64,
    pub max: f64,
    pub step_count: u32,
    pub disabled: bool,
    pub unit: SharedString,
    pub authority: UiAuthority,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ContinuousProjection {
    pub normalized: f64,
    pub dragging: bool,
    pub focused: bool,
    pub disabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ContinuousEvent {
    Preview(f64),
    Commit { value: f64, origin_value: f64 },
    Cancel { restore: f64 },
}

/// Shared monotonic contact token for continuous controls & graph handles so
/// editor-wide commands, blur, and page switches cancel in-flight drags cleanly.
#[derive(Default)]
pub(crate) struct Contact {
    pub(crate) generation: Cell<u64>,
    pub(crate) input: Cell<Option<MoveGestureInput>>,
    pub(crate) window: Cell<Option<gpui::AnyWindowHandle>>,
    pub(crate) lease: RefCell<Option<std::rc::Weak<MoveGestureLease>>>,
}

impl Contact {
    pub(crate) fn is_active(&self) -> bool {
        self.input.get().is_some()
    }

    pub(crate) fn cancel_in_window(&self, window: &mut Window, cx: &mut App) -> bool {
        if self.window.get() != Some(window.window_handle()) || !self.is_active() {
            return false;
        }
        let lease = self.lease.borrow().as_ref().and_then(std::rc::Weak::upgrade);
        let Some(lease) = lease.filter(|l| l.is_active()) else {
            return false;
        };
        lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
        true
    }

    pub(crate) fn begin(&self, input: MoveGestureInput) -> u64 {
        let next = self.generation.get().checked_add(1).expect("knob contact generation exhausted");
        self.generation.set(next);
        self.input.set(Some(input));
        next
    }

    pub(crate) fn is_current(&self, generation: u64) -> bool {
        self.generation.get() == generation
    }
}

#[derive(Clone, PartialEq)]
struct KnobBasis {
    project: String,
    generation: u64,
    revision: String,
    track: DeviceTarget,
    slot: usize,
    key: InsertKey,
    param_id: String,
    value: f64,
    min: f64,
    max: f64,
    step_count: i64,
    default_value: Option<f64>,
}

#[derive(Clone)]
struct Target {
    editor: WeakEntity<Editor>,
    track: DeviceTarget,
    scope: DeviceScope,
    generation: u64,
    slot: usize,
    key: InsertKey,
    desc: ParamDesc,
}

impl Target {
    fn current_desc(&self, editor: &Editor) -> Option<ParamDesc> {
        if editor.document_generation != self.generation || !self.scope.allows(&self.track, editor) {
            return None;
        }
        editor.current_device_parameters(&self.track, self.slot, self.key)?.into_iter().find(|desc| desc.id == self.desc.id)
    }

    fn effective_desc(&self, current: &ParamDesc) -> Option<ParamDesc> {
        let mut desc = current.clone();
        desc.min = current.min.max(self.desc.min);
        desc.max = current.max.min(self.desc.max);
        if !desc.min.is_finite() || !desc.max.is_finite() || desc.max <= desc.min {
            return None;
        }
        if current.step_count > 0 {
            let step = (current.max - current.min) / current.step_count as f64;
            let first = ((desc.min - current.min) / step).ceil();
            let last = ((desc.max - current.min) / step).floor();
            if !step.is_finite() || step <= 0.0 || last <= first {
                return None;
            }
            desc.min = current.min + first * step;
            desc.max = current.min + last * step;
            desc.step_count = (last - first) as i64;
        }
        desc.value = current.value.clamp(desc.min, desc.max);
        desc.default_value = current.default_value.map(|value| value.clamp(desc.min, desc.max));
        Some(desc)
    }

    fn host_allows_edit(&self, editor: &Editor) -> bool {
        self.scope.allows(&self.track, editor)
            && editor.document_generation == self.generation
            && !editor.plugin_busy.contains(&self.key)
            && (self.slot == crate::instrument::INSTRUMENT_SLOT || !editor.inserts_loading)
            && editor.allows_device_input()
    }

    fn basis(&self, editor: &Editor, desc: &ParamDesc) -> KnobBasis {
        KnobBasis {
            project: editor.project().project_id.clone(),
            generation: editor.document_generation,
            revision: editor.revision().to_string(),
            track: self.track.clone(),
            slot: self.slot,
            key: self.key,
            param_id: desc.id.clone(),
            value: desc.value,
            min: desc.min,
            max: desc.max,
            step_count: desc.step_count,
            default_value: desc.default_value,
        }
    }
}

struct KnobState {
    focus: FocusHandle,
    target: Rc<RefCell<Target>>,
    basis: Rc<RefCell<Option<KnobBasis>>>,
    proto: Entity<VerdantNormalizedKnob>,
    label: String,
    step_count: i64,
    accepted_norm: Cell<f64>,
    default_norm: Cell<f64>,
    live_norm: Cell<f64>,
    initial_norm: Cell<f64>,
    phase: Cell<GesturePhase>,
    disabled: Cell<bool>,
    drag_basis: RefCell<Option<KnobBasis>>,
    double_click: Rc<Cell<bool>>,
    contact: Rc<Contact>,
    capture: RefCell<Option<OwnedPointerCapture>>,
    bounds: RefCell<Option<Bounds<Pixels>>>,
    hitbox: RefCell<Option<gpui::HitboxId>>,
    lease: Option<Rc<MoveGestureLease>>,
    _blur_sub: gpui::Subscription,
    _signal_sub: gpui::Subscription,
}

/// Stable textual identity of the current drag basis, so the generated state
/// machine can reject a gesture that outlived the parameter it started on.
fn basis_key(basis: Option<&KnobBasis>) -> String {
    match basis {
        Some(b) => format!(
            "{}|{}|{}|{}|{}|{}|{}",
            b.project, b.generation, b.revision, b.slot, b.key.0, b.param_id, b.value
        ),
        None => String::new(),
    }
}

fn input_kind_name(input: MoveGestureInput) -> String {
    match input {
        MoveGestureInput::Mouse => "mouse",
        MoveGestureInput::Touch => "touch",
    }
    .to_owned()
}

/// Value the generated state machine considers authoritative without the host
/// pushing a redundant props write on every frame.
fn proto_props(
    label: &str,
    accepted_norm: f64,
    default_norm: f64,
    step_norm: f64,
    disabled: bool,
    basis: Option<&KnobBasis>,
) -> VerdantNormalizedKnobProps {
    VerdantNormalizedKnobProps {
        label: label.to_owned(),
        acceptedNorm: accepted_norm,
        defaultNorm: default_norm,
        stepNorm: step_norm,
        disabled,
        basisKey: basis_key(basis),
    }
}

impl Focusable for KnobState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for KnobState {
    fn drop(&mut self) {
        if let Some(lease) = self.lease.take() {
            lease.retire();
        }
    }
}

fn commit_normalized(target: &Target, expected: &KnobBasis, normalized: f64, cx: &mut App) -> bool {
    if !normalized.is_finite() || !(0.0..=1.0).contains(&normalized) {
        return false;
    }
    let accepted = target.editor.update(cx, |editor, cx| {
        if !target.host_allows_edit(editor) {
            editor.notice("当前操作暂不允许修改此参数；已取消这次旋钮修改");
            cx.notify();
            return false;
        }
        let current = target.current_desc(editor);
        if current.as_ref().is_none_or(|desc| target.basis(editor, desc) != *expected) {
            editor.notice("工程或参数已改变；已取消这次旋钮修改");
            cx.notify();
            return false;
        }
        let desc = current.expect("validated parameter");
        let Some(visible) = target.effective_desc(&desc) else {
            editor.notice("参数范围已改变；已取消这次旋钮修改");
            cx.notify();
            return false;
        };
        let value = from_norm(&visible, normalized);
        editor.set_device_params(target.track.clone(), target.slot, vec![(target.desc.id.clone(), value)], cx)
    });
    matches!(accepted, Ok(true))
}

fn open_exact_value(target: &Target, expected: Option<&KnobBasis>, cx: &mut App) {
    let Some(editor) = target.editor.upgrade() else {
        return;
    };
    let valid = {
        let ed = editor.read(cx);
        target.host_allows_edit(ed) && target.current_desc(ed).is_some_and(|desc| expected.is_none_or(|b| target.basis(ed, &desc) == *b))
    };
    if valid {
        crate::devices::open_parameter_value(&editor, target.track.clone(), target.slot, target.key, target.desc.clone(), cx);
    }
}

struct KnobBinding {
    state: WeakEntity<KnobState>,
}

impl MoveGestureBinding for KnobBinding {
    fn should_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) -> bool {
        if !matches!(sample.input, MoveGestureInput::Mouse | MoveGestureInput::Touch) {
            return false;
        }
        let Some(entity) = self.state.upgrade() else {
            return false;
        };
        let state = entity.read(cx);
        if state.disabled.get() {
            return false;
        }
        let Some(bounds) = *state.bounds.borrow() else {
            return false;
        };
        let wx = f64::from(bounds.origin.x) + sample.position.x;
        let wy = f64::from(bounds.origin.y) + sample.position.y;
        if !crate::host_pointer::contains_window_point(window, (wx, wy)) {
            return false;
        }
        let target = state.target.borrow();
        if super::gesture_surface::has_contact(target.editor.entity_id(), cx) {
            return false;
        }
        target.editor.upgrade().is_some_and(|ed_ent| {
            let editor = ed_ent.read(cx);
            let competing = editor.active_control_contact().is_some_and(|c| c.is_active() && !Rc::ptr_eq(&c, &state.contact));
            !competing && target.host_allows_edit(editor) && target.current_desc(editor).is_some()
        })
    }

    fn on_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(entity) = self.state.upgrade() else {
            return;
        };
        let (target, contact, focus, hitbox_id, current_basis, double, accepted_norm, default_norm) = entity.update(cx, |state, cx| {
            let focus = state.focus.clone();
            let target = state.target.borrow().clone();
            let double = sample.input == MoveGestureInput::Mouse && state.double_click.replace(false);
            state.contact.begin(sample.input);
            let _ = target.editor.update(cx, |editor, _| editor.set_control_contact(&state.contact));
            (
                target,
                state.contact.clone(),
                focus,
                *state.hitbox.borrow(),
                state.basis.borrow().clone(),
                double,
                state.accepted_norm.get(),
                state.default_norm.get(),
            )
        });

        window.focus(&focus, cx);
        let plan = ControlGesturePlanner::plan(
            GesturePhase::Idle,
            GestureEvent::Down,
            ControlGuards { hit_control: true, threshold_crossed: false, reset_modifier: sample.modifiers.alt, double_click: double },
        );

        let mut captured = false;
        for effect in plan.effects {
            match effect {
                ControlEffect::Select => {}
                ControlEffect::Reset => {
                    let (proto, label, step_norm, disabled) = {
                        let s = entity.read(cx);
                        (s.proto.clone(), s.label.to_owned(), keyboard_step_norm(s.step_count), s.disabled.get())
                    };
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.set_props(
                            proto_props(&label, accepted_norm, default_norm, step_norm, disabled, current_basis.as_ref()),
                            cx,
                        );
                        let _ = ctrl.actions(cx).begin(input_kind_name(sample.input), true);
                    });
                    if let Some(basis) = current_basis.as_ref() {
                        commit_normalized(&target, basis, default_norm, cx);
                    }
                    contact.input.set(None);
                }
                ControlEffect::Begin => {
                    let (proto, label, step_norm, disabled) = {
                        let s = entity.read(cx);
                        (s.proto.clone(), s.label.to_owned(), keyboard_step_norm(s.step_count), s.disabled.get())
                    };
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.set_props(
                            proto_props(&label, accepted_norm, default_norm, step_norm, disabled, current_basis.as_ref()),
                            cx,
                        );
                        let _ = ctrl.actions(cx).begin(input_kind_name(sample.input), false);
                    });
                    entity.update(cx, |state, cx| {
                        state.phase.set(plan.next_phase);
                        state.initial_norm.set(accepted_norm);
                        state.live_norm.set(accepted_norm);
                        *state.drag_basis.borrow_mut() = current_basis.clone();
                        cx.notify();
                    });
                }
                ControlEffect::Capture => {
                    captured = true;
                }
                _ => {}
            }
        }

        if plan.next_phase == GesturePhase::Idle {
            contact.input.set(None);
        } else if captured && sample.input == MoveGestureInput::Mouse {
            if let Some(hb) = hitbox_id {
                let cap = OwnedPointerCapture::acquire(hb, window, cx);
                entity.update(cx, |state, _| {
                    *state.capture.borrow_mut() = Some(cap);
                });
            }
        }
    }

    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(entity) = self.state.upgrade() else {
            return;
        };
        let (target, bounds_opt, phase, start_norm, capture_ok) = entity.update(cx, |state, ent_cx| {
            if state.contact.input.get() != Some(sample.input) {
                return (None, None, GesturePhase::Idle, 0.0, false);
            }
            let cap_ok =
                sample.input != MoveGestureInput::Mouse || state.capture.borrow().as_ref().is_some_and(|c| c.is_current(window, ent_cx));
            (Some(state.target.borrow().clone()), *state.bounds.borrow(), state.phase.get(), state.initial_norm.get(), cap_ok)
        });
        let Some(target) = target else {
            return;
        };
        if !capture_ok {
            self.on_cancel(MoveGestureCancelReason::HostCancel, Some((window, cx)));
            return;
        }
        let in_win = bounds_opt.is_some_and(|b| {
            crate::host_pointer::contains_window_point(
                window,
                (f64::from(b.origin.x) + sample.position.x, f64::from(b.origin.y) + sample.position.y),
            )
        });
        if !in_win || !sample.total_delta.x.is_finite() || !sample.total_delta.y.is_finite() {
            self.on_cancel(MoveGestureCancelReason::PointerExited, Some((window, cx)));
            return;
        }
        let threshold = sample.total_delta.x.hypot(sample.total_delta.y) >= 3.0;
        let plan = ControlGesturePlanner::plan(
            phase,
            GestureEvent::Move,
            ControlGuards { hit_control: true, threshold_crossed: threshold, ..Default::default() },
        );
        let preview_norm = entity.update(cx, |state, cx| {
            state.phase.set(plan.next_phase);
            let mut preview = None;
            if plan.effects.contains(&ControlEffect::Preview) {
                if let Ok(next) =
                    ControlGesturePlanner::drag_normalized(start_norm, -sample.total_delta.y, KNOB_DRAG_TRAVEL, sample.modifiers.shift)
                {
                    state.live_norm.set(next);
                    preview = Some(next);
                }
            }
            cx.notify();
            preview
        });
        if let Some(next) = preview_norm {
            let proto = entity.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).preview(next, threshold);
            });
        }
        let _ = target;
    }

    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(entity) = self.state.upgrade() else {
            return;
        };
        let (target, bounds_opt, phase, start_norm, accepted_norm, drag_basis, capture) = entity.update(cx, |state, _| {
            if state.contact.input.get() != Some(sample.input) {
                return (None, None, GesturePhase::Idle, 0.0, 0.0, None, None);
            }
            state.contact.input.set(None);
            (
                Some(state.target.borrow().clone()),
                *state.bounds.borrow(),
                state.phase.get(),
                state.initial_norm.get(),
                state.accepted_norm.get(),
                state.drag_basis.borrow_mut().take(),
                state.capture.borrow_mut().take(),
            )
        });
        let Some(target) = target else {
            return;
        };
        if let Some(cap) = capture {
            cap.release(window, cx);
        }
        let in_win = bounds_opt.is_some_and(|b| {
            crate::host_pointer::contains_window_point(
                window,
                (f64::from(b.origin.x) + sample.position.x, f64::from(b.origin.y) + sample.position.y),
            )
        });
        if !in_win || !sample.total_delta.x.is_finite() || !sample.total_delta.y.is_finite() {
            entity.update(cx, |state, cx| {
                state.phase.set(GesturePhase::Idle);
                state.live_norm.set(accepted_norm);
                cx.notify();
            });
            let proto = entity.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).cancel("pointer-exited".to_owned());
            });
            return;
        }
        let plan = ControlGesturePlanner::plan(phase, GestureEvent::Up, ControlGuards::default());
        let final_norm = if plan.effects.contains(&ControlEffect::Commit) {
            ControlGesturePlanner::drag_normalized(start_norm, -sample.total_delta.y, KNOB_DRAG_TRAVEL, sample.modifiers.shift).ok()
        } else {
            None
        };
        entity.update(cx, |state, cx| {
            state.phase.set(GesturePhase::Idle);
            state.live_norm.set(accepted_norm);
            cx.notify();
        });
        {
            let proto = entity.read(cx).proto.clone();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).finish(final_norm.unwrap_or(accepted_norm), final_norm.is_some());
            });
        }
        if let (Some(norm), Some(basis)) = (final_norm, drag_basis.as_ref()) {
            commit_normalized(&target, basis, norm, cx);
        }
    }

    fn on_cancel(&self, _: MoveGestureCancelReason, context: Option<(&mut Window, &mut App)>) {
        let Some(entity) = self.state.upgrade() else {
            return;
        };
        let Some((window, cx)) = context else {
            return;
        };
        let (capture, accepted_norm) = entity.update(cx, |state, cx| {
            state.contact.input.set(None);
            state.phase.set(GesturePhase::Idle);
            state.drag_basis.borrow_mut().take();
            let accepted = state.accepted_norm.get();
            state.live_norm.set(accepted);
            cx.notify();
            (state.capture.borrow_mut().take(), accepted)
        });
        if let Some(cap) = capture {
            cap.release(window, cx);
        }
        let proto = entity.read(cx).proto.clone();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).cancel("host-cancel".to_owned());
        });
        let _ = accepted_norm;
    }
}

#[derive(IntoElement)]
pub(crate) struct Knob {
    editor: Entity<Editor>,
    track: DeviceTarget,
    slot: usize,
    key: InsertKey,
    desc: ParamDesc,
    label: String,
    theme: Theme,
    size: f32,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn knob(
    editor: Entity<Editor>,
    track: impl Into<DeviceTarget>,
    slot: usize,
    key: InsertKey,
    desc: ParamDesc,
    label: &str,
    theme: Theme,
    size: f32,
) -> Knob {
    Knob { editor, track: track.into(), slot, key, desc, label: label.into(), theme, size }
}

fn arc(cx: f64, cy: f64, radius: f64, from: f64, to: f64) -> Vec<Option<(f64, f64)>> {
    let steps = ((to - from).abs() / 4.0).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|index| {
            let angle = (from + (to - from) * index as f64 / steps as f64).to_radians();
            Some((cx + radius * angle.cos(), cy + radius * angle.sin()))
        })
        .collect()
}

impl RenderOnce for Knob {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = self.editor.read(cx);
        let mut target = Target {
            editor: self.editor.downgrade(),
            track: self.track,
            scope: DeviceScope::for_window(window),
            generation: editor.document_generation,
            slot: self.slot,
            key: self.key,
            desc: self.desc.clone(),
        };
        let current = target.current_desc(editor);
        let visible = current.as_ref().and_then(|c| target.effective_desc(c));
        let disabled = visible.is_none() || !target.host_allows_edit(editor);
        let desc = visible.unwrap_or(self.desc);
        target.desc = desc.clone();
        let basis = current.as_ref().map(|c| target.basis(editor, c));
        let norm = to_norm(&desc, desc.value).clamp(0.0, 1.0);
        let default_norm = to_norm(&desc, desc.default_value.unwrap_or(desc.value)).clamp(0.0, 1.0);
        let key = SharedString::from(format!("ui-knob-{:?}-{}-{}-{}", target.track, self.key.0, self.slot, desc.id));

        let state = window.use_keyed_state(key.clone(), cx, |window, cx| {
            let weak = cx.entity().downgrade();
            let contact = Rc::new(Contact::default());
            contact.window.set(Some(window.window_handle()));
            let focus = cx.focus_handle().tab_stop(!disabled).tab_index(0);
            let lease = MoveGestureLease::new(Box::new(KnobBinding { state: weak.clone() }));
            *contact.lease.borrow_mut() = Some(Rc::downgrade(&lease));
            let blur_lease = lease.clone();
            let blur_contact = contact.clone();
            let blur_sub = cx.on_blur(&focus, window, move |_, window, cx| {
                let generation = blur_contact.generation.get();
                let blur_lease = blur_lease.clone();
                let blur_contact = blur_contact.clone();
                window.defer(cx, move |window, cx| {
                    // Focus changes can be delivered from inside an entity update.
                    // Cancel after that update unwinds, without retiring a newer drag.
                    if blur_contact.generation.get() == generation && blur_contact.is_active() {
                        blur_lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
                    }
                });
            });
            let proto = cx.new(|_| {
                VerdantNormalizedKnob::new(proto_props(
                    &self.label,
                    norm,
                    default_norm,
                    keyboard_step_norm(desc.step_count),
                    disabled,
                    basis.as_ref(),
                ))
            });
            // The compiled state machine owns the typed transition; host domain
            // writes (and the exact-entry dialog) are dispatched from its typed
            // signals so the authority/basis checks stay on the generated side.
            let signal_weak = weak.clone();
            let subscription = cx.subscribe(
                &proto,
                move |_state: &mut KnobState,
                      _emitter: Entity<VerdantNormalizedKnob>,
                      signal: &VerdantNormalizedKnobSignal,
                      cx: &mut gpui::Context<KnobState>| {
                    let Some(entity) = signal_weak.upgrade() else {
                        return;
                    };
                    match signal {
                        VerdantNormalizedKnobSignal::valueCommit(event) => {
                            let (target, basis) = {
                                let s = entity.read(cx);
                                (s.target.borrow().clone(), s.basis.borrow().clone())
                            };
                            if let Some(basis) = basis.as_ref() {
                                commit_normalized(&target, basis, event.normalized, cx);
                            }
                        }
                        VerdantNormalizedKnobSignal::exactEntryRequested(_) => {
                            let (target, basis) = {
                                let s = entity.read(cx);
                                (s.target.borrow().clone(), s.basis.borrow().clone())
                            };
                            open_exact_value(&target, basis.as_ref(), cx);
                        }
                        _ => {}
                    }
                },
            );
            KnobState {
                focus,
                target: Rc::new(RefCell::new(target.clone())),
                basis: Rc::new(RefCell::new(basis.clone())),
                proto,
                label: self.label.clone(),
                step_count: desc.step_count,
                accepted_norm: Cell::new(norm),
                default_norm: Cell::new(default_norm),
                live_norm: Cell::new(norm),
                initial_norm: Cell::new(norm),
                phase: Cell::new(GesturePhase::Idle),
                disabled: Cell::new(disabled),
                drag_basis: RefCell::new(None),
                double_click: Rc::new(Cell::new(false)),
                contact,
                capture: RefCell::new(None),
                bounds: RefCell::new(None),
                hitbox: RefCell::new(None),
                lease: Some(lease),
                _blur_sub: blur_sub,
                _signal_sub: subscription,
            }
        });

        let cancel_needed = state.update(cx, |s, _| {
            let old_basis = s.basis.borrow().clone();
            let basis_changed = old_basis != basis;
            *s.target.borrow_mut() = target.clone();
            *s.basis.borrow_mut() = basis.clone();
            s.accepted_norm.set(norm);
            s.default_norm.set(default_norm);
            s.disabled.set(disabled);
            s.step_count = desc.step_count;
            if s.phase.get() == GesturePhase::Idle {
                s.live_norm.set(norm);
            }
            (disabled || basis_changed) && s.lease.as_ref().is_some_and(|l| l.is_active())
        });

        if cancel_needed {
            if let Some(lease) = state.read(cx).lease.clone() {
                lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            }
        }

        // Sync the compiled state machine: typed props first, then focused, both
        // guarded by a change check so an idle re-render never stages a write.
        let proto = state.read(cx).proto.clone();
        {
            let (label, accepted, default, step, disabled_flag, key) = {
                let s = state.read(cx);
                (s.label.clone(), norm, default_norm, keyboard_step_norm(s.step_count), disabled, s.basis.borrow().clone())
            };
            let next = proto_props(&label, accepted, default, step, disabled_flag, key.as_ref());
            let current = proto.read(cx).projection();
            let unchanged = current.label() == next.label.as_str()
                && current.acceptedNorm().to_bits() == next.acceptedNorm.to_bits()
                && current.defaultNorm().to_bits() == next.defaultNorm.to_bits()
                && current.stepNorm().to_bits() == next.stepNorm.to_bits()
                && current.disabled() == next.disabled
                && current.basisKey() == next.basisKey.as_str();
            if !unchanged {
                let idle = state.read(cx).phase.get() == GesturePhase::Idle;
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.set_props(next, cx);
                    if idle {
                        let _ = ctrl.actions(cx).syncIdle(accepted);
                    }
                });
            }
        }

        let (focus, display_norm, double_click, lease, state_weak) = {
            let s = state.read(cx);
            (
                s.focus.clone().tab_stop(!disabled).tab_index(0),
                s.live_norm.get(),
                s.double_click.clone(),
                s.lease.clone(),
                state.downgrade(),
            )
        };
        let focused = focus.is_focused(window);
        {
            let p = proto.read(cx).projection();
            if p.focused() != focused {
                proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).setFocused(focused);
                });
            }
        }
        let th = self.theme;
        let size = self.size;
        let value_text = format_value(&desc, from_norm(&desc, display_norm));
        let step_norm = keyboard_step_norm(desc.step_count);

        let dial_state = state_weak.clone();
        let kb_state = state_weak.clone();
        let a11y_set_state = state_weak.clone();
        let a11y_inc_state = state_weak.clone();
        let a11y_dec_state = state_weak.clone();
        let a11y_click_state = state_weak.clone();
        let exact_state = state_weak;
        #[cfg(test)]
        let test_label = self.label.clone();

        let step_param = move |st: &WeakEntity<KnobState>, delta: f64, cx: &mut App| {
            let Some(ent) = st.upgrade() else {
                return;
            };
            let (tgt, b_opt, cur, dis) = {
                let s = ent.read(cx);
                (s.target.borrow().clone(), s.basis.borrow().clone(), s.accepted_norm.get(), s.disabled.get())
            };
            if dis {
                return;
            }
            if let Some(b) = b_opt.as_ref() {
                commit_normalized(&tgt, b, (cur + delta).clamp(0.0, 1.0), cx);
            }
        };

        let reset_param = move |st: &WeakEntity<KnobState>, cx: &mut App| {
            let Some(ent) = st.upgrade() else {
                return;
            };
            let (tgt, b_opt, def, dis) = {
                let s = ent.read(cx);
                (s.target.borrow().clone(), s.basis.borrow().clone(), s.default_norm.get(), s.disabled.get())
            };
            if !dis {
                if let Some(b) = b_opt.as_ref() {
                    commit_normalized(&tgt, b, def, cx);
                }
            }
        };

        let step_inc = step_param.clone();
        let step_dec = step_param.clone();
        let (exact_id, exact_name) = (desc.id.clone(), desc.name.clone());

        div()
            .id(key)
            .role(Role::Slider)
            .aria_label(self.label.clone())
            .aria_value(value_text.clone())
            .aria_numeric_value(display_norm)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(1.0)
            .aria_numeric_value_step(accessible_step_norm(desc.step_count))
            .track_focus(&focus)
            .when(!disabled, |d| d.tab_index(0))
            .flex()
            .flex_col()
            .items_center()
            .gap(gpui::rems(2.0 / 16.0))
            .w(gpui::rems((size + 26.0) / 16.0))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(ent) = kb_state.upgrade() else {
                    return;
                };
                if ent.read(cx).disabled.get() {
                    return;
                }
                let fine = if event.keystroke.modifiers.shift { 0.1 } else { 1.0 };
                let key = event.keystroke.key.as_str();
                match key {
                    "escape" => {
                        let contact = ent.read(cx).contact.clone();
                        if contact.cancel_in_window(window, cx) {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    }
                    "tab"
                        if !event.keystroke.modifiers.control && !event.keystroke.modifiers.alt && !event.keystroke.modifiers.platform =>
                    {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    "up" | "right" => {
                        step_param(&kb_state, step_norm * fine, cx);
                        cx.stop_propagation();
                    }
                    "down" | "left" => {
                        step_param(&kb_state, -step_norm * fine, cx);
                        cx.stop_propagation();
                    }
                    "pageup" => {
                        step_param(&kb_state, (step_norm * 10.0).min(0.25), cx);
                        cx.stop_propagation();
                    }
                    "pagedown" => {
                        step_param(&kb_state, -(step_norm * 10.0).min(0.25), cx);
                        cx.stop_propagation();
                    }
                    "home" => {
                        let (tgt, b_opt) = {
                            let s = ent.read(cx);
                            (s.target.borrow().clone(), s.basis.borrow().clone())
                        };
                        if let Some(b) = b_opt.as_ref() {
                            commit_normalized(&tgt, b, 0.0, cx);
                        }
                        cx.stop_propagation();
                    }
                    "end" => {
                        let (tgt, b_opt) = {
                            let s = ent.read(cx);
                            (s.target.borrow().clone(), s.basis.borrow().clone())
                        };
                        if let Some(b) = b_opt.as_ref() {
                            commit_normalized(&tgt, b, 1.0, cx);
                        }
                        cx.stop_propagation();
                    }
                    "backspace" | "delete" => {
                        reset_param(&kb_state, cx);
                        cx.stop_propagation();
                    }
                    "enter" | "space" | "e" => {
                        let (tgt, b_opt) = {
                            let s = ent.read(cx);
                            (s.target.borrow().clone(), s.basis.borrow().clone())
                        };
                        open_exact_value(&tgt, b_opt.as_ref(), cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            })
            .on_a11y_action(AccessibleAction::SetValue, move |data, _, cx| {
                let Some(gpui::accesskit::ActionData::NumericValue(v)) = data else {
                    return;
                };
                let Some(ent) = a11y_set_state.upgrade() else {
                    return;
                };
                let (tgt, b_opt, dis) = {
                    let s = ent.read(cx);
                    (s.target.borrow().clone(), s.basis.borrow().clone(), s.disabled.get())
                };
                if !dis && v.is_finite() {
                    if let Some(b) = b_opt.as_ref() {
                        commit_normalized(&tgt, b, v.clamp(0.0, 1.0), cx);
                    }
                }
            })
            .on_a11y_action(AccessibleAction::Increment, move |_, _, cx| {
                step_inc(&a11y_inc_state, step_norm, cx);
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, _, cx| {
                step_dec(&a11y_dec_state, -step_norm, cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, _, cx| {
                let Some(ent) = a11y_click_state.upgrade() else {
                    return;
                };
                let (tgt, b_opt, dis) = {
                    let s = ent.read(cx);
                    (s.target.borrow().clone(), s.basis.borrow().clone(), s.disabled.get())
                };
                if !dis {
                    open_exact_value(&tgt, b_opt.as_ref(), cx);
                }
            })
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        if let Some(ent) = dial_state.upgrade() {
                            ent.update(cx, |s, _| {
                                *s.bounds.borrow_mut() = Some(bounds);
                                *s.hitbox.borrow_mut() = Some(hitbox.id);
                            });
                        }
                        #[cfg(test)]
                        {
                            if cx.try_global::<TestKnobBounds>().is_none() {
                                cx.set_global(TestKnobBounds::default());
                            }
                            cx.global_mut::<TestKnobBounds>()
                                .0
                                .insert((window.window_handle().window_id(), test_label.to_string()), bounds);
                        }
                        if let Some(lease) = &lease {
                            lease.install(bounds, &hitbox, window);
                        }
                        let o = bounds.origin;
                        let side = f64::from(bounds.size.width.min(bounds.size.height));
                        let (c, r, start, sweep) = (side / 2.0, side / 2.0 - 3.0, 135.0, 270.0);
                        let zero = if desc.min < 0.0 && desc.max > 0.0 { to_norm(&desc, 0.0) } else { 0.0 };
                        polyline(window, o, arc(c, c, r, start, start + sweep), 3.5, th.control_pressed);
                        let (a, z) = if display_norm < zero { (display_norm, zero) } else { (zero, display_norm) };
                        if z - a > 0.002 {
                            polyline(window, o, arc(c, c, r, start + sweep * a, start + sweep * z), 3.5, th.accent);
                        }
                        let body = r - 7.0;
                        window.paint_quad(quad(
                            b(c - body, c - body, body * 2.0, body * 2.0, o),
                            px(body as f32),
                            th.control,
                            px(if focused { 2.0 } else { 1.0 }),
                            if focused { th.accent } else { th.shade },
                            gpui::BorderStyle::Solid,
                        ));
                        let angle = (start + sweep * display_norm).to_radians();
                        let (ix, iy) = (c + (body - 4.0) * angle.cos(), c + (body - 4.0) * angle.sin());
                        window.paint_quad(quad(
                            b(ix - 2.5, iy - 2.5, 5.0, 5.0, o),
                            px(2.5),
                            th.text,
                            px(0.0),
                            th.text,
                            gpui::BorderStyle::Solid,
                        ));
                        if hitbox.is_hovered(window) {
                            window.set_cursor_style(CursorStyle::ResizeUpDown, &hitbox);
                        }
                        let dc = double_click.clone();
                        let hb = hitbox.clone();
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
                            if phase.capture() && event.button == MouseButton::Left && hb.is_hovered(window) {
                                dc.set(event.click_count >= 2);
                            }
                        });
                    },
                )
                .size(gpui::rems(size / 16.0)),
            )
            .child(div().text_xs().text_color(th.text_secondary).child(self.label))
            .child(
                super::controls::action(
                    SharedString::from(format!("knob-value-{}-{}", target.slot, exact_id)),
                    format!("精确输入 {exact_name}"),
                )
                .tab_index(-1)
                .cursor_text()
                .text_sm()
                .text_color(th.text)
                .whitespace_nowrap()
                .rounded(gpui::rems(3.0 / 16.0))
                .px(gpui::rems(3.0 / 16.0))
                .hover(move |style| style.bg(th.control_pressed))
                .active(move |s| s.bg(crate::ui_controls::pressed_fill(th, th.control_pressed)))
                .child(value_text)
                .on_click(move |_, _, cx| {
                    let Some(ent) = exact_state.upgrade() else {
                        return;
                    };
                    let (tgt, b_opt) = {
                        let s = ent.read(cx);
                        (s.target.borrow().clone(), s.basis.borrow().clone())
                    };
                    open_exact_value(&tgt, b_opt.as_ref(), cx);
                }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_drag_preserves_180_pixels_for_the_full_30_db_range() {
        let initial = (-8.0 - (-24.0)) / 30.0;
        let dragged = ControlGesturePlanner::drag_normalized(initial, 54.0, KNOB_DRAG_TRAVEL, false).expect("finite knob drag");
        assert!((dragged - 5.0 / 6.0).abs() < 1e-12);

        let fine = ControlGesturePlanner::drag_normalized(initial, 54.0, KNOB_DRAG_TRAVEL, true).expect("finite fine knob drag");
        assert!(((-24.0 + fine * 30.0) - (-7.1)).abs() < 1e-12);
    }

    #[test]
    fn accessibility_step_is_continuous_without_changing_keyboard_steps() {
        assert_eq!(accessible_step_norm(0), 0.0);
        assert_eq!(keyboard_step_norm(0), 0.01);
        assert_eq!(accessible_step_norm(48), 1.0 / 48.0);
        assert_eq!(keyboard_step_norm(48), 1.0 / 48.0);
    }
}
