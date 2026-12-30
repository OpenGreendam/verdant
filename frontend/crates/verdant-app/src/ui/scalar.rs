//! The compiled control owns the scalar transaction. GPUI owns contact,
//! capture, coordinate mapping, focus, accessibility and the editor boundary.

use std::{
    cell::Cell,
    collections::VecDeque,
    rc::Rc,
};

use gpui::{
    AccessibleAction, App, AppContext as _, Bounds, Context, Entity, FocusHandle, Focusable, HitboxBehavior,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, RenderOnce, Role,
    SharedString, WeakEntity, Window, canvas, div, prelude::*,
};
use proto_ui_gpui_support::ActionOutcome;
use verdant_continuous_control::{
    VerdantContinuousControl as Control, VerdantContinuousControlProps as Props,
    VerdantContinuousControlSignal as Signal,
};

use super::{
    MoveGestureBinding, MoveGestureCancelReason, MoveGestureInput, MoveGestureLease,
    MoveGestureSample, UiAuthority,
    knob::Contact,
};
use crate::{
    commands::{CommandArg, NumericId},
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
    let projection = s.control.proto.read(cx).projection();
    let phase = match projection.phase() {
        "idle" => "idle",
        "armed" => "armed",
        "dragging" => "dragging",
        phase => panic!("unexpected scalar phase {phase}"),
    };
    Some(TestScalarSnapshot {
        bounds: *bounds,
        value: projection.liveValue(),
        initial_value: projection.initialValue(),
        drag_origin: projection.dragOrigin(),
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
            if disabled && s.contact.is_active() {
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

#[derive(Clone, Debug, PartialEq)]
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
    fn props(&self, authority: &UiAuthority) -> Props {
        Props {
            label: self.label.clone(),
            value: self.value,
            min: self.min,
            max: self.max,
            defaultValue: self.default_value,
            step: self.step,
            fineStep: self.fine_step,
            dragMode: self.drag_mode.into(),
            trackPress: self.track_press.into(),
            doubleAction: self.double_action.into(),
            tapAction: self.tap_action.into(),
            keyMode: self.key_mode.into(),
            previewEcho: self.preview_echo,
            disabled: self.disabled,
            authority: authority.key(),
        }
    }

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

#[derive(Clone, Copy, Debug, PartialEq)]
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
    numeric_target: Option<(NumericId, CommandArg)>,
    revision_num: u64,
    window: gpui::AnyWindowHandle,
    callback: Callback,
    valid: Validator,
    dialog: Option<std::mem::Discriminant<crate::dialogs::ModalDialog>>,
    mixer_preview: bool,
}

impl Target {
    fn same_owner(&self, next: &Self) -> bool {
        self.editor.entity_id() == next.editor.entity_id()
            && self.window == next.window
            && self.authority == next.authority
            && self.numeric_target == next.numeric_target
            && self.revision_num == next.revision_num
            && self.dialog == next.dialog
            && self.mixer_preview == next.mixer_preview
    }

    fn valid(&self, editor: &Editor) -> bool {
        self.authority.matches_editor(editor)
            && editor.revision().get() == self.revision_num
            && editor.active_modal_discriminant() == self.dialog
            && editor.allows_scalar_edit(self.mixer_preview)
            && (self.valid)(editor)
    }

    fn dispatch(&self, contact: &Rc<Contact>, delivery: Delivery, event: Event, window: &mut Window, cx: &mut App) -> bool {
        if self.window != window.window_handle() { return false; }
        self.editor.update(cx, |editor, cx| {
            // A later press may already have ended before this signal runs. The
            // editor retains its weak contact after release and clears it on Escape.
            let current = match delivery {
                Delivery::Direct => !editor.has_control_contact(),
                Delivery::Pointer | Delivery::Canceling => editor.proto_pointer_contact.as_ref()
                    .map_or(event.kind == EventKind::Cancel, |latest| latest.as_ptr() == Rc::as_ptr(contact)),
            };
            if !current || !self.valid(editor) { return false; }
            // Selection changes retire numeric pills. Their outgoing contact
            // still owns cleanup of its preview, never a write to the new selection.
            let retiring_numeric = event.kind == EventKind::Cancel && self.numeric_target.is_some()
                && delivery != Delivery::Direct && editor.proto_pointer_contact.is_some();
            if !retiring_numeric
                && UiAuthority::for_editor(editor).with_scope(self.authority.scope.clone()) != self.authority
            {
                return false;
            }
            (self.callback)(editor, event, window, cx);
            true
        }).unwrap_or(false)
    }
}

fn emit_to_editor(
    state: &Entity<ScalarState>,
    emitter: gpui::EntityId,
    event: Event,
    window: &mut Window,
    cx: &mut App,
) {
    let owner = state.read(cx);
    if owner.control.proto.entity_id() != emitter || !event.value.is_finite() { return; }
    let projection = owner.control.proto.read(cx).projection();
    let delivery = owner.control.delivery;
    if projection.authority() != owner.target.authority.key()
        || ((owner.spec.disabled || projection.disabled() || delivery == Delivery::Canceling)
            && event.kind != EventKind::Cancel)
        || (event.kind == EventKind::Cancel && owner.control.rollback.is_none())
    {
        return;
    }
    let target = owner.target.clone();
    let contact = owner.contact.clone();
    if !target.dispatch(&contact, delivery, event, window, cx) || event.kind == EventKind::Preview { return; }
    state.update(cx, |owner, _| {
        if owner.control.proto.entity_id() == emitter && Rc::ptr_eq(&owner.contact, &contact) {
            owner.control.rollback = (event.kind == EventKind::Start).then_some(event.value);
        }
    });
}

// The pointer's delivery lifetime extends through its queued terminal signal.
#[derive(Clone, Copy, PartialEq)]
enum Delivery { Direct, Pointer, Canceling }

// Signals carry values but no authority. A changed owner gets a new publisher
// and subscription, including when it subsequently returns to an earlier key.
struct ScalarControl {
    proto: Entity<Control>,
    _signals: gpui::Subscription,
    _changes: gpui::Subscription,
    delivery: Delivery,
    // Value published to the editor by started, retained until its terminal
    // callback. A disappearing owner cannot receive a queued cancellation.
    rollback: Option<f64>,
    delivered: VecDeque<Event>,
}

impl ScalarControl {
    fn new(props: Props, window: &Window, cx: &mut Context<ScalarState>) -> Self {
        let proto = cx.new(|_| Control::new(props));
        let changes = cx.observe(&proto, |state, emitter, cx| {
            if state.control.proto.entity_id() == emitter.entity_id() {
                cx.notify();
            }
        });
        let signals = cx.subscribe_in(&proto, window, |state, emitter, signal: &Signal, window, cx| {
            let id = emitter.entity_id();
            if state.control.proto.entity_id() != id {
                return;
            }
            let (kind, value) = match signal {
                Signal::started(event) => (EventKind::Start, event.value),
                Signal::previewed(event) => (EventKind::Preview, event.value),
                Signal::committed(event) => (EventKind::Commit, event.value),
                Signal::canceled(event) if event.reason == "tap-cancel"
                    && state.control.delivery == Delivery::Pointer && state.spec.tap_action == "activate" => {
                    // Only finish can identify a tap. The requested activation
                    // supplies its one terminal editor callback.
                    emitter.update(cx, |control, cx| control.actions(cx).requestActivate());
                    return;
                }
                Signal::canceled(event) => (EventKind::Cancel, event.value),
                Signal::activated(event) => (EventKind::Activate, event.value),
                Signal::editRequested(event) => (EventKind::Edit, event.value),
            };
            let event = Event { kind, value };
            // A native press can already have acquired its editor preview from
            // the committed projection. Consume only that exact publication.
            let delivered = state.control.delivered.front() == Some(&event);
            if delivered {
                state.control.delivered.pop_front();
                if kind != EventKind::Cancel { return; }
            }
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if let Some(owner) = owner.upgrade() {
                    if !delivered {
                        emit_to_editor(&owner, id, event, window, cx);
                    }
                    if !matches!(kind, EventKind::Start | EventKind::Preview) {
                        owner.update(cx, |state, _| {
                            if state.control.proto.entity_id() == id {
                                state.control.delivery = Delivery::Direct;
                            }
                        });
                    }
                }
            });
        });
        Self { proto, _signals: signals, _changes: changes, delivery: Delivery::Direct, rollback: None, delivered: VecDeque::new() }
    }
}

#[derive(Clone)]
pub(crate) struct Actions {
    state: WeakEntity<ScalarState>,
    owner: Rc<()>,
}

impl Actions {
    fn current(&self, window: &Window, cx: &App) -> Option<Entity<ScalarState>> {
        let entity = self.state.upgrade()?;
        let state = entity.read(cx);
        (Rc::ptr_eq(&state.owner, &self.owner)
            && state.target.window == window.window_handle()
            && !state.spec.disabled)
            .then_some(entity)
    }

    fn commit(&self, value: f64, window: &Window, cx: &mut App) {
        let Some(entity) = self.current(window, cx) else { return };
        let state = entity.read(cx);
        if !value.is_finite() || state.contact.is_active() { return; }
        let proto = state.control.proto.clone();
        proto.update(cx, |control, cx| control.actions(cx).commitDirect(value));
    }

    pub fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let Some(ent) = self.current(window, cx) else { return false };
        let mods = event.keystroke.modifiers;
        let fine = mods.shift;
        let key = event.keystroke.key.as_str();
        let state = ent.read(cx);
        if state.contact.is_active() {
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
        let spec = &state.spec;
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
            "enter" | "space" => {
                let proto = state.control.proto.clone();
                proto.update(cx, |control, cx| {
                    if key == "enter" {
                        control.actions(cx).requestEdit()
                    } else {
                        control.actions(cx).requestActivate()
                    }
                });
                window.prevent_default();
                cx.stop_propagation();
                return true;
            }
            "backspace" | "delete" if spec.double_action == "reset" => Some(spec.default_value),
            _ => None,
        };
        if let Some(val) = next {
            self.commit(val, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }
        false
    }

    pub fn adjust(&self, direction: f64, fine: bool, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.current(window, cx) else { return };
        if !direction.is_finite() { return; }
        let spec = &ent.read(cx).spec;
        let step = if fine { spec.fine_step } else { spec.step };
        let next = (spec.value + direction * step).clamp(spec.min, spec.max);
        self.commit(next, window, cx);
    }

    pub fn reset(&self, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.current(window, cx) else { return };
        let value = ent.read(cx).spec.default_value;
        self.commit(value, window, cx);
    }
}

struct ScalarState {
    focus: FocusHandle,
    owner: Rc<()>,
    target: Target,
    spec: Spec,
    control: ScalarControl,
    geometry: Geometry,
    track_geometry: Option<TrackGeometry>,
    // Native deltas can arrive before a queued begin publishes its projection.
    mapping_origin: Option<f64>,
    double_click: Rc<Cell<bool>>,
    contact: Rc<Contact>,
    capture: Option<OwnedPointerCapture>,
    bounds: Option<Bounds<Pixels>>,
    hitbox: Option<gpui::HitboxId>,
    lease: Option<Rc<MoveGestureLease>>,
}

impl ScalarState {
    fn retire_pointer(&mut self, window: &mut Window, cx: &mut App) {
        if self.contact.is_active() {
            self.release_pointer(window, cx);
            self.control.proto.update(cx, |control, cx| control.actions(cx).cancel("Detached".into()));
        }
        if let Some(value) = self.control.rollback
            && self.target.dispatch(&self.contact, Delivery::Canceling, Event { kind: EventKind::Cancel, value }, window, cx)
        {
            self.control.rollback = None;
        }
    }

    fn release_pointer(&mut self, window: &mut Window, cx: &mut App) {
        self.contact.input.set(None);
        self.mapping_origin = None;
        if let Some(capture) = self.capture.take() {
            capture.release(window, cx);
        }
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
    fn pointer_value(
        state: &ScalarState,
        sample: &MoveGestureSample,
        window: &Window,
        cx: &App,
    ) -> Option<f64> {
        if state.spec.disabled || state.target.window != window.window_handle()
            // Escape retires editor ownership before its deferred lease cancel.
            // A final native sample in the same update must roll back too.
            || state.target.editor.upgrade()?.read(cx).active_control_contact()
                .is_none_or(|current| !Rc::ptr_eq(&current, &state.contact))
            || (sample.input == MoveGestureInput::Mouse
                && !state.capture.as_ref().is_some_and(|c| c.is_current(window, cx)))
        {
            return None;
        }
        let mapped = Self::sample_value(state, sample, window)?;
        let value = if sample.modifiers.shift { mapped.fine } else { mapped.value };
        value.is_finite().then(|| value.clamp(state.spec.min, state.spec.max))
    }

    fn sample_value(
        state: &ScalarState,
        sample: &MoveGestureSample,
        window: &Window,
    ) -> Option<Sample> {
        let bounds = state.bounds?;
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
        let initial = state.mapping_origin.unwrap_or(state.spec.value);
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
        let mapped = (state.geometry)(sample, bounds, initial);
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
        let target = &state.target;
        if target.window != window.window_handle() { return false; }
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
        let Some(ent) = self.state.upgrade() else { return };
        let state = ent.read(cx);
        let double = sample.input == MoveGestureInput::Mouse && state.double_click.replace(false);
        let focus = state.focus.clone();
        let spec = &state.spec;
        let edit = double && spec.double_action == "edit";
        if edit || ((double || sample.modifiers.alt) && spec.double_action == "reset") {
            window.focus(&focus, cx);
            ent.update(cx, |state, cx| {
                state.retire_pointer(window, cx);
                state.control = ScalarControl::new(state.spec.props(&state.target.authority), window, cx);
                let spec = &state.spec;
                state.control.proto.update(cx, |control, cx| {
                    if edit {
                        control.actions(cx).requestEdit()
                    } else {
                        control.actions(cx).commitDirect(spec.default_value.clamp(spec.min, spec.max))
                    }
                });
            });
            return;
        }

        let (candidate, jump) = if let (Some(track), Some(bounds)) = (&state.track_geometry, state.bounds) {
            let hit = track(sample, bounds, spec.value);
            (hit.value, !hit.thumb_hit)
        } else {
            let Some(mapped) = Self::sample_value(state, sample, window) else { return };
            (mapped.value, mapped.jump)
        };
        if !candidate.is_finite() { return; }
        let immediate = jump && spec.track_press == "jump";
        let origin = if immediate { candidate.clamp(spec.min, spec.max) } else { spec.value };
        let mapping_origin = if state.track_geometry.is_some() { origin } else { spec.value };
        window.focus(&focus, cx);
        let (emitter, published) = ent.update(cx, |state, cx| {
            // The GPUI window may still have a queued release or Escape from a
            // previous contact, even on the same keyed element and authority.
            state.retire_pointer(window, cx);
            state.control = ScalarControl::new(state.spec.props(&state.target.authority), window, cx);
            let proto = &state.control.proto;
            let outcome = proto.update(cx, |control, cx| control.actions(cx).begin(origin, immediate));
            let mut published = [None, None];
            match outcome {
                ActionOutcome::Committed => {
                    let p = proto.read(cx).projection();
                    if p.disabled() || !p.active() { return (proto.entity_id(), published); }
                    // The editor uses these facts synchronously for competing
                    // gesture admission and for the jump's native preview.
                    published[0] = Some(Event { kind: EventKind::Start, value: p.initialValue() });
                    if p.dragging() {
                        published[1] = Some(Event { kind: EventKind::Preview, value: p.liveValue() });
                    }
                    state.control.delivered.extend(published.into_iter().flatten());
                }
                ActionOutcome::Queued => {}
                ActionOutcome::Disposed | ActionOutcome::Failed(_) => return (proto.entity_id(), published),
            }
            let contact = Rc::new(Contact::default());
            contact.generation.set(state.contact.generation.get());
            contact.window.set(Some(window.window_handle()));
            *contact.lease.borrow_mut() = state.lease.as_ref().map(Rc::downgrade);
            contact.begin(sample.input);
            state.contact = contact;
            state.control.delivery = Delivery::Pointer;
            state.mapping_origin = Some(mapping_origin);
            let _ = state.target.editor.update(cx, |editor, _| editor.set_control_contact(&state.contact));
            if sample.input == MoveGestureInput::Mouse && let Some(hitbox) = state.hitbox {
                state.capture = Some(OwnedPointerCapture::acquire(hitbox, window, cx));
            }
            cx.notify();
            (proto.entity_id(), published)
        });
        for event in published.into_iter().flatten() {
            emit_to_editor(&ent, emitter, event, window, cx);
        }
    }

    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else { return };
        let state = ent.read(cx);
        if state.contact.input.get() != Some(sample.input) { return; }
        let Some(value) = Self::pointer_value(state, sample, window, cx) else {
            if let Some(lease) = state.lease.clone() {
                lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
            }
            return;
        };
        let threshold = sample.total_delta.x.hypot(sample.total_delta.y) >= 3.0;
        let proto = state.control.proto.clone();
        proto.update(cx, |control, cx| control.actions(cx).preview(value, threshold));
    }

    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) {
        let Some(ent) = self.state.upgrade() else { return };
        let state = ent.read(cx);
        if state.contact.input.get() != Some(sample.input) { return; }
        let Some(value) = Self::pointer_value(state, sample, window, cx) else {
            self.on_cancel(MoveGestureCancelReason::HostCancel, Some((window, cx)));
            return;
        };
        let threshold = sample.total_delta.x.hypot(sample.total_delta.y) >= 3.0;
        ent.update(cx, |state, cx| {
            state.release_pointer(window, cx);
            // The final projection is idle for commit, edit and tap-cancel.
            // Only the generated signal distinguishes those outcomes.
            state.control.proto.update(cx, |control, cx| control.actions(cx).finish(value, threshold));
        });
    }

    fn on_cancel(&self, reason: MoveGestureCancelReason, context: Option<(&mut Window, &mut App)>) {
        let Some((window, cx)) = context else { return };
        let Some(ent) = self.state.upgrade() else { return };
        let restored = ent.update(cx, |state, cx| {
            if !state.contact.is_active() { return None; }
            state.release_pointer(window, cx);
            state.control.delivery = Delivery::Canceling;
            let proto = &state.control.proto;
            let active = proto.read(cx).projection().active();
            let outcome = proto.update(cx, |control, cx| control.actions(cx).cancel(format!("{reason:?}")));
            if !active || outcome != ActionOutcome::Committed { return None; }
            let p = proto.read(cx).projection();
            if p.active() || p.liveValue() != p.initialValue() { return None; }
            let rollback = Event { kind: EventKind::Cancel, value: p.liveValue() };
            state.control.delivered.push_back(rollback);
            Some((proto.entity_id(), rollback))
        });
        if let Some((id, event)) = restored {
            emit_to_editor(&ent, id, event, window, cx);
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct Scalar {
    editor: Entity<Editor>,
    key: SharedString,
    numeric_target: Option<(NumericId, CommandArg)>,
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
        numeric_target: None,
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
    pub(crate) fn numeric_target(mut self, id: NumericId, arg: CommandArg) -> Self {
        self.numeric_target = Some((id, arg));
        self
    }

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
            numeric_target: self.numeric_target,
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
            cx.on_release_in(window, |state: &mut ScalarState, window, cx| {
                state.retire_pointer(window, cx);
            }).detach();
            let weak = cx.entity().downgrade();
            let contact = Rc::new(Contact::default());
            contact.window.set(Some(window.window_handle()));
            let lease = MoveGestureLease::new(Box::new(ScalarBinding { state: weak }));
            *contact.lease.borrow_mut() = Some(Rc::downgrade(&lease));
            ScalarState {
                focus: cx.focus_handle(),
                owner: Rc::new(()),
                target: target.clone(),
                spec: spec.clone(),
                control: ScalarControl::new(spec.props(&authority), window, cx),
                geometry: self.geometry.clone(),
                track_geometry: self.track_geometry.clone(),
                mapping_origin: None,
                double_click: Rc::new(Cell::new(false)),
                contact,
                capture: None,
                bounds: None,
                hitbox: None,
                lease: Some(lease),
            }
        });

        let old = state.read(cx);
        let replace = !old.target.same_owner(&target) || old.spec.disabled != spec.disabled;
        if replace && old.contact.is_active() && let Some(lease) = old.lease.clone() {
            // Roll back only the outgoing owner's capture and preview.
            lease.cancel(MoveGestureCancelReason::HostCancel, window, cx);
        }

        state.update(cx, |s, cx| {
            let focused = s.focus.is_focused(window);
            if replace {
                s.retire_pointer(window, cx);
                s.owner = Rc::new(());
                s.control = ScalarControl::new(spec.props(&authority), window, cx);
            }
            let changed = s.spec != spec;
            let force = !spec.preview_echo && (s.spec.value - spec.value).abs() > 1e-12;
            s.control.proto.update(cx, |control, cx| {
                if !replace && changed {
                    control.set_props(spec.props(&authority), cx);
                }
                let p = control.projection();
                if p.liveValue() != spec.value {
                    control.actions(cx).syncExternalValue(spec.value, force);
                }
                if p.focused() != focused {
                    control.actions(cx).setFocused(focused);
                }
            });
            s.target = target;
            s.geometry = self.geometry;
            s.track_geometry = self.track_geometry;
            s.spec = spec.clone();
        });

        let (focus, display, lease, double_click, state_weak) = {
            let s = state.read(cx);
            let projection = s.control.proto.read(cx).projection();
            (
                s.focus.clone(),
                Display {
                    value: projection.liveValue(),
                    initial: projection.initialValue(),
                    active: projection.active(),
                    focus_visible: projection.focused(),
                },
                s.lease.clone(),
                s.double_click.clone(),
                state.downgrade(),
            )
        };

        if let Some(bind) = self.focus_binding {
            bind(&focus, window, cx);
        }

        let actions = Actions {
            state: state_weak.clone(),
            owner: state.read(cx).owner.clone(),
        };
        let visual = (self.visual)(display, actions.clone(), window, cx);
        let kb_actions = actions.clone();
        let a11y_inc = actions.clone();
        let a11y_dec = actions.clone();
        let a11y_set = actions;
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
                if let Some(ent) = a11y_set.current(window, cx) {
                    let spec = &ent.read(cx).spec;
                    if v.is_finite() {
                        a11y_set.commit(v.clamp(spec.min, spec.max), window, cx);
                    }
                }
            })
            // Under the visual, so a button inside it takes its own press before a drag can start.
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |bounds, hitbox, window, cx| {
                        if let Some(ent) = canvas_state.upgrade() {
                            ent.update(cx, |s, _| {
                                s.bounds = Some(bounds);
                                s.hitbox = Some(hitbox.id);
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
            .child(visual)
    }
}
