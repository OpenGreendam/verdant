//! Native GPUI rotary knob with Adwaita arc painting, Shift fine-step,
//! Alt/double-click reset, keyboard stepping, AccessKit Slider semantics,
//! a monotonic `MoveGestureLease`, and the generated normalized knob.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AccessibleAction, App, AppContext as _, Bounds, Context, CursorStyle, ElementId, Entity, FocusHandle, Focusable, HitboxBehavior,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, RenderOnce, Role, SharedString, WeakEntity, Window, canvas, div,
    prelude::*, px, quad,
};
use proto_ui_gpui_support::ActionOutcome;
use verdant_normalized_knob::{VerdantNormalizedKnob, VerdantNormalizedKnobProps, VerdantNormalizedKnobSignal};
use verdant_plugins::{InsertKey, ParamDesc};
use verdant_session::ControlGesturePlanner;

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

// Signals have no basisKey. Never retarget an emitter to another document or descriptor.
struct KnobControl {
    proto: Entity<VerdantNormalizedKnob>,
    basis: KnobBasis,
    _signals: gpui::Subscription,
}

struct PointerKnob {
    control: KnobControl,
    // A complete down/move/up can precede delivery of the generated preview.
    crossed_threshold: bool,
}

enum KnobRequest {
    Step(f64),
    Page(f64),
    Set(f64),
    Reset,
    Exact,
}

struct KnobState {
    focus: FocusHandle,
    target: Target,
    basis: Option<KnobBasis>,
    label: String,
    accepted_norm: f64,
    default_norm: f64,
    disabled: bool,
    pointer: Option<PointerKnob>,
    direct: Option<KnobControl>,
    double_click: Rc<Cell<bool>>,
    contact: Rc<Contact>,
    capture: Option<OwnedPointerCapture>,
    bounds: Option<Bounds<Pixels>>,
    hitbox: Option<gpui::HitboxId>,
    lease: Option<Rc<MoveGestureLease>>,
    _blur_sub: gpui::Subscription,
}

impl KnobState {
    fn control(&self, cx: &mut Context<Self>) -> Option<KnobControl> {
        if self.disabled {
            return None;
        }
        let basis = self.basis.clone()?;
        let proto = cx.new(|cx| {
            VerdantNormalizedKnob::new(VerdantNormalizedKnobProps {
                label: self.label.clone(),
                acceptedNorm: self.accepted_norm,
                defaultNorm: self.default_norm,
                stepNorm: keyboard_step_norm(self.target.desc.step_count),
                disabled: self.disabled,
                basisKey: format!("{:?}", cx.entity_id()),
            })
        });
        let signals = cx.subscribe(&proto, Self::on_signal);
        Some(KnobControl { proto, basis, _signals: signals })
    }

    fn display_norm(&self, cx: &App) -> f64 {
        if let Some(pointer) = &self.pointer && self.contact.is_active() {
            return pointer.control.proto.read(cx).projection().displayNorm();
        }
        self.accepted_norm
    }

    fn request(owner: &WeakEntity<Self>, request: KnobRequest, cx: &mut App) {
        let _ = owner.update(cx, |state, cx| {
            if state.direct.is_none() {
                state.direct = state.control(cx);
            }
            let Some(control) = &state.direct else { return };
            control.proto.update(cx, |knob, cx| {
                let p = knob.projection();
                let mut actions = knob.actions(cx);
                let value = match request {
                    KnobRequest::Exact => return actions.requestExactEntry(),
                    KnobRequest::Reset => return actions.commitDirect(p.defaultNorm(), true),
                    KnobRequest::Step(count) => p.acceptedNorm() + count * p.stepNorm(),
                    KnobRequest::Page(direction) => p.acceptedNorm() + direction * (p.stepNorm() * 10.0).min(0.25),
                    KnobRequest::Set(value) => value,
                };
                actions.commitDirect(value.clamp(0.0, 1.0), false)
            });
        });
    }

    fn on_signal(&mut self, source: Entity<VerdantNormalizedKnob>, signal: &VerdantNormalizedKnobSignal, cx: &mut Context<Self>) {
        use VerdantNormalizedKnobSignal as Signal;
        let emitter = source.entity_id();
        if self.pointer.as_ref().is_some_and(|p| p.control.proto.entity_id() == emitter) {
            match signal {
                Signal::valuePreview(_) if self.contact.is_active() => cx.notify(),
                // Pointer release/reset has already settled inside the native input stack.
                Signal::interactionCancel(_) | Signal::valueCommit(_) if !self.contact.is_active() => self.pointer = None,
                _ => {}
            }
            return;
        }
        if self.direct.as_ref().is_none_or(|control| control.proto.entity_id() != emitter) {
            return;
        }
        let value = match signal {
            Signal::valueCommit(event) if event.origin == self.accepted_norm => Some(event.normalized),
            Signal::exactEntryRequested(event) if event.label == self.label => None,
            _ => return,
        };
        // Leave the knob borrow before updating the editor. A render or cancellation can
        // retire this publisher between signal dispatch and delivery.
        let owner = cx.weak_entity();
        cx.defer(move |cx| {
            let Some(entity) = owner.upgrade() else { return };
            let state = entity.read(cx);
            let Some(control) = &state.direct else { return };
            if state.disabled || control.proto.entity_id() != emitter || state.basis.as_ref() != Some(&control.basis) {
                return;
            }
            let target = state.target.clone();
            let basis = control.basis.clone();
            if let Some(norm) = value {
                commit_normalized(&target, &basis, norm, cx);
            } else {
                open_exact_value(&target, &basis, cx);
            }
        });
    }

    fn cancel_pointer(&mut self, reason: MoveGestureCancelReason, cx: &mut Context<Self>) {
        if self.contact.input.take().is_some() && let Some(pointer) = &self.pointer {
            pointer.control.proto.update(cx, |knob, cx| knob.actions(cx).cancel(format!("{reason:?}")));
        }
        cx.notify();
    }
}

impl Focusable for KnobState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for KnobState {
    fn drop(&mut self) {
        self.contact.input.set(None);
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

fn open_exact_value(target: &Target, expected: &KnobBasis, cx: &mut App) {
    let Some(editor) = target.editor.upgrade() else {
        return;
    };
    let valid = {
        let ed = editor.read(cx);
        target.host_allows_edit(ed) && target.current_desc(ed).is_some_and(|desc| target.basis(ed, &desc) == *expected)
    };
    if valid {
        crate::devices::open_parameter_value(&editor, target.track.clone(), target.slot, target.key, target.desc.clone(), cx);
    }
}

struct KnobBinding {
    state: WeakEntity<KnobState>,
}

impl KnobBinding {
    fn current_contact(&self, input: MoveGestureInput, window: &mut Window, cx: &mut App) -> Option<Entity<KnobState>> {
        let entity = self.state.upgrade()?;
        let state = entity.read(cx);
        if state.contact.input.get() != Some(input) {
            return None;
        }
        // Escape clears editor ownership before its deferred cancellation. Even an up
        // with a queued preview must still own both the editor contact and mouse capture.
        let owned = state.contact.window.get() == Some(window.window_handle())
            && state.target.editor.upgrade().and_then(|editor| editor.read(cx).active_control_contact())
                .is_some_and(|active| Rc::ptr_eq(&active, &state.contact));
        if !owned || (input == MoveGestureInput::Mouse && !state.capture.as_ref().is_some_and(|c| c.is_current(window, cx))) {
            if let Some(lease) = state.lease.clone().filter(|lease| lease.is_active()) {
                lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            } else {
                // The lease clears its active input before dispatching on_end.
                self.on_cancel(MoveGestureCancelReason::HostCancel, Some((window, cx)));
            }
            return None;
        }
        Some(entity)
    }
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
        if state.disabled {
            return false;
        }
        let Some(bounds) = state.bounds else {
            return false;
        };
        let wx = f64::from(bounds.origin.x) + sample.position.x;
        let wy = f64::from(bounds.origin.y) + sample.position.y;
        if !crate::host_pointer::contains_window_point(window, (wx, wy)) {
            return false;
        }
        let target = &state.target;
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
        let Some((focus, generation, hitbox, reset)) = entity.update(cx, |state, cx| {
            let control = state.control(cx)?;
            let double = sample.input == MoveGestureInput::Mouse && state.double_click.replace(false);
            let reset = sample.modifiers.alt || double;
            let input = match sample.input {
                MoveGestureInput::Mouse => "mouse",
                MoveGestureInput::Touch => "touch",
            };
            let outcome = control.proto.update(cx, |knob, cx| knob.actions(cx).begin(input.into(), reset));
            if !matches!(outcome, ActionOutcome::Committed | ActionOutcome::Queued) {
                return None;
            }
            // A deferred Escape retains the old Rc. Reusing it would let that cancellation
            // reach a replacement drag on this same keyed knob.
            let contact = Rc::new(Contact::default());
            contact.generation.set(state.contact.generation.get());
            contact.window.set(Some(window.window_handle()));
            *contact.lease.borrow_mut() = state.lease.as_ref().map(Rc::downgrade);
            let generation = contact.begin(sample.input);
            state.contact.input.set(None);
            state.contact = contact;
            let _ = state.target.editor.update(cx, |editor, _| editor.set_control_contact(&state.contact));
            let reset = reset.then(|| {
                state.contact.input.set(None);
                (control.basis.clone(), control.proto.read(cx).projection().defaultNorm())
            });
            state.pointer = Some(PointerKnob { control, crossed_threshold: false });
            cx.notify();
            Some((state.focus.clone(), generation, state.hitbox, reset))
        }) else { return };

        window.focus(&focus, cx);
        let state = entity.read(cx);
        if !state.contact.is_current(generation) || state.disabled {
            return;
        }
        if let Some((basis, default)) = reset {
            if state.basis.as_ref() == Some(&basis) {
                let target = state.target.clone();
                commit_normalized(&target, &basis, default, cx);
            }
        } else if state.contact.is_active() && sample.input == MoveGestureInput::Mouse && let Some(hb) = hitbox {
            let capture = OwnedPointerCapture::acquire(hb, window, cx);
            entity.update(cx, |state, _| state.capture = Some(capture));
        }
    }

    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(entity) = self.current_contact(sample.input, window, cx) else {
            return;
        };
        let state = entity.read(cx);
        let in_win = state.bounds.is_some_and(|b| {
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
        entity.update(cx, |state, cx| {
            let Some(pointer) = &mut state.pointer else { return };
            let Ok(next) = ControlGesturePlanner::drag_normalized(
                state.accepted_norm, -sample.total_delta.y, KNOB_DRAG_TRAVEL, sample.modifiers.shift,
            ) else { return };
            let outcome = pointer.control.proto.update(cx, |knob, cx| knob.actions(cx).preview(next, threshold));
            if matches!(outcome, ActionOutcome::Committed | ActionOutcome::Queued) {
                pointer.crossed_threshold |= threshold;
            }
        });
    }

    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(entity) = self.current_contact(sample.input, window, cx) else {
            return;
        };
        let (generation, bounds_opt, capture) = entity.update(cx, |state, _| {
            (state.contact.generation.get(), state.bounds, state.capture.take())
        });
        if let Some(cap) = capture {
            cap.release(window, cx);
        }
        let in_win = bounds_opt.is_some_and(|b| {
            crate::host_pointer::contains_window_point(
                window,
                (f64::from(b.origin.x) + sample.position.x, f64::from(b.origin.y) + sample.position.y),
            )
        });
        let commit = entity.update(cx, |state, cx| {
            if !state.contact.is_current(generation) || state.contact.input.get() != Some(sample.input) {
                return None;
            }
            if !in_win || !sample.total_delta.x.is_finite() || !sample.total_delta.y.is_finite() {
                state.cancel_pointer(MoveGestureCancelReason::PointerExited, cx);
                return None;
            }
            state.contact.input.set(None);
            cx.notify();
            let pointer = state.pointer.as_ref()?;
            let norm = ControlGesturePlanner::drag_normalized(
                state.accepted_norm, -sample.total_delta.y, KNOB_DRAG_TRAVEL, sample.modifiers.shift,
            ).ok()?;
            let (dragging, outcome) = pointer.control.proto.update(cx, |knob, cx| {
                let dragging = knob.projection().dragging();
                (dragging, knob.actions(cx).finish(norm, true))
            });
            // The editor must see the revision before pointer-up returns, including when
            // down and move are still publishing. The pointer signal only retires its owner.
            let should_commit = match outcome {
                ActionOutcome::Committed => dragging,
                ActionOutcome::Queued => pointer.crossed_threshold,
                ActionOutcome::Disposed | ActionOutcome::Failed(_) => false,
            };
            should_commit.then(|| (state.target.clone(), pointer.control.basis.clone(), norm))
        });
        if let Some((target, basis, norm)) = commit {
            commit_normalized(&target, &basis, norm, cx);
        }
    }

    fn on_cancel(&self, reason: MoveGestureCancelReason, context: Option<(&mut Window, &mut App)>) {
        let Some(entity) = self.state.upgrade() else {
            return;
        };
        let Some((window, cx)) = context else {
            return;
        };
        let capture = entity.update(cx, |state, cx| {
            state.cancel_pointer(reason, cx);
            state.capture.take()
        });
        if let Some(cap) = capture {
            cap.release(window, cx);
        }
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
            let focus = cx.focus_handle().tab_stop(!disabled).tab_index(0);
            let lease = MoveGestureLease::new(Box::new(KnobBinding { state: weak }));
            let blur_sub = cx.on_blur(&focus, window, move |state, window, cx| {
                let blur_contact = state.contact.clone();
                window.defer(cx, move |window, cx| {
                    // Focus changes can be delivered from inside an entity update.
                    // Cancel after that update unwinds, without retiring a newer drag.
                    blur_contact.cancel_in_window(window, cx);
                });
            });
            KnobState {
                focus,
                target: target.clone(),
                basis: basis.clone(),
                label: self.label.clone(),
                accepted_norm: norm,
                default_norm,
                disabled,
                pointer: None,
                direct: None,
                double_click: Rc::new(Cell::new(false)),
                contact: Rc::new(Contact::default()),
                capture: None,
                bounds: None,
                hitbox: None,
                lease: Some(lease),
                _blur_sub: blur_sub,
            }
        });

        let cancel_needed = state.update(cx, |s, _| {
            // The visible range can narrow even when the underlying parameter is unchanged.
            let changed = s.basis != basis
                || s.target.editor.entity_id() != target.editor.entity_id()
                || s.target.scope != target.scope
                || s.target.desc.min != desc.min
                || s.target.desc.max != desc.max
                || s.target.desc.step_count != desc.step_count;
            if disabled || changed || s.label != self.label {
                s.direct = None;
            }
            if s.label != self.label {
                s.label.clone_from(&self.label);
            }
            s.target = target.clone();
            s.basis = basis;
            s.accepted_norm = norm;
            s.default_norm = default_norm;
            s.disabled = disabled;
            (disabled || changed) && s.lease.as_ref().is_some_and(|l| l.is_active())
        });

        if cancel_needed {
            if let Some(lease) = state.read(cx).lease.clone() {
                lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            }
        }

        let (focus, display_norm, double_click, lease, state_weak) = {
            let s = state.read(cx);
            (
                s.focus.clone().tab_stop(!disabled).tab_index(0),
                s.display_norm(cx),
                s.double_click.clone(),
                s.lease.clone(),
                state.downgrade(),
            )
        };
        let focused = focus.is_focused(window);
        let th = self.theme;
        let size = self.size;
        let value_text = format_value(&desc, from_norm(&desc, display_norm));

        let dial_state = state_weak.clone();
        let kb_state = state_weak.clone();
        let a11y_set_state = state_weak.clone();
        let a11y_inc_state = state_weak.clone();
        let a11y_dec_state = state_weak.clone();
        let a11y_click_state = state_weak.clone();
        let exact_state = state_weak;
        #[cfg(test)]
        let test_label = self.label.clone();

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
                if ent.read(cx).disabled {
                    return;
                }
                let fine = if event.keystroke.modifiers.shift { 0.1 } else { 1.0 };
                let key = event.keystroke.key.as_str();
                let request = match key {
                    "escape" => {
                        let contact = ent.read(cx).contact.clone();
                        if contact.cancel_in_window(window, cx) {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                        return;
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
                        return;
                    }
                    "up" | "right" => KnobRequest::Step(fine),
                    "down" | "left" => KnobRequest::Step(-fine),
                    "pageup" => KnobRequest::Page(1.0),
                    "pagedown" => KnobRequest::Page(-1.0),
                    "home" => KnobRequest::Set(0.0),
                    "end" => KnobRequest::Set(1.0),
                    "backspace" | "delete" => KnobRequest::Reset,
                    "enter" | "space" | "e" => KnobRequest::Exact,
                    _ => return,
                };
                KnobState::request(&kb_state, request, cx);
                cx.stop_propagation();
            })
            .on_a11y_action(AccessibleAction::SetValue, move |data, _, cx| {
                let Some(gpui::accesskit::ActionData::NumericValue(v)) = data else {
                    return;
                };
                if v.is_finite() {
                    KnobState::request(&a11y_set_state, KnobRequest::Set(*v), cx);
                }
            })
            .on_a11y_action(AccessibleAction::Increment, move |_, _, cx| {
                KnobState::request(&a11y_inc_state, KnobRequest::Step(1.0), cx);
            })
            .on_a11y_action(AccessibleAction::Decrement, move |_, _, cx| {
                KnobState::request(&a11y_dec_state, KnobRequest::Step(-1.0), cx);
            })
            .on_a11y_action(AccessibleAction::Click, move |_, _, cx| {
                KnobState::request(&a11y_click_state, KnobRequest::Exact, cx);
            })
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        if let Some(ent) = dial_state.upgrade() {
                            ent.update(cx, |s, _| {
                                s.bounds = Some(bounds);
                                s.hitbox = Some(hitbox.id);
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
                    KnobState::request(&exact_state, KnobRequest::Exact, cx);
                }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    struct DeviceKnob(Entity<Editor>);

    impl gpui::Render for DeviceKnob {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let editor = self.0.read(cx);
            let track = editor.session.track.clone();
            let key = crate::instrument::instrument_key_for_generation(
                &track, verdant_plugins::builtin_dsp::SYNTH_ID, editor.document_generation,
            );
            let target = DeviceTarget::Track(track);
            let slot = crate::instrument::INSTRUMENT_SLOT;
            let gain = editor.current_device_parameters(&target, slot, key).unwrap().into_iter().find(|d| d.id == "gain").unwrap();
            knob(self.0.clone(), target, slot, key, gain, "Gain", editor.theme, 64.0)
        }
    }

    #[gpui::test]
    fn escape_before_mouse_up_rejects_the_preview_and_spares_the_next_drag(cx: &mut TestAppContext) {
        use crate::native_test_support::{frames, instrument_project};
        use gpui::{MouseMoveEvent, MouseUpEvent, PlatformInput, point, size};

        let host = cx.open_window(size(px(240.0), px(180.0)), |window, cx| {
            DeviceKnob(cx.new(|cx| Editor::for_native_test(instrument_project(), window, cx)))
        });
        host.update(cx, |_, window, _| window.activate_window()).unwrap();
        frames(host, cx);
        let release = |position, window: &mut Window, cx: &mut App| {
            window.dispatch_event(PlatformInput::MouseUp(MouseUpEvent {
                position, button: MouseButton::Left, ..Default::default()
            }), cx);
        };
        let (next, end, before) = host.update(cx, |host, window, cx| {
            let before = host.0.read(cx).revision().get();
            let start = test_knob_bounds(window, "Gain", cx).unwrap().center();
            let end = start + point(px(0.0), px(18.0));
            let drag = |window: &mut Window, cx: &mut App| {
                window.dispatch_event(PlatformInput::MouseDown(MouseDownEvent {
                    position: start, button: MouseButton::Left, ..Default::default()
                }), cx);
                window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent {
                    position: end, pressed_button: Some(MouseButton::Left), ..Default::default()
                }), cx);
                host.0.read(cx).active_control_contact().expect("knob owns a drag")
            };
            let old = drag(window, cx);
            host.0.update(cx, |editor, cx| editor.run_command(crate::commands::AppCommand::Escape, window, cx));
            assert!(!host.0.read(cx).has_control_contact());
            assert!(old.is_active(), "the window has not delivered the deferred cancellation yet");
            release(end, window, cx);
            assert!(!old.is_active());
            assert_eq!(host.0.read(cx).revision().get(), before);
            (drag(window, cx), end, before)
        }).unwrap();

        cx.run_until_parked();
        host.update(cx, |host, window, cx| {
            assert!(next.is_active(), "the old Escape must not cancel the replacement");
            assert_eq!(host.0.read(cx).revision().get(), before);
            release(end, window, cx);
            assert_eq!(host.0.read(cx).revision().get(), before + 1);
        }).unwrap();
        cx.run_until_parked();
        host.update(cx, |host, _, cx| assert_eq!(host.0.read(cx).revision().get(), before + 1)).unwrap();
    }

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
