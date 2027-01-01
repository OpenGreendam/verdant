//! Native GPUI UI seam modeled on Proto-UI 0.4's typed boundary
//! (`docs/PROTO-UI-04-MIGRATION-SEAM.md`).
//!
//! Every control family exposes plain Rust `Props`, `Projection`, and `Event`
//! structs with `UiAuthority` stale-callback validation. Looks come from the
//! compiled Adwaita family in `adw`.

#![allow(dead_code)]

pub(crate) mod adw;
pub(crate) mod collection;
pub(crate) mod drag;
pub(crate) mod gesture_surface;
pub(crate) mod graph_point;
pub(crate) mod knob;
pub(crate) mod overlay;
pub(crate) mod performance_key;
pub(crate) mod popover;
pub(crate) mod scalar;
pub(crate) mod scroll;
pub(crate) mod sheet;
#[cfg(test)]
pub(crate) mod test_press;
pub(crate) mod text_field;

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use gpui::{
    App, Bounds, Entity, IntoElement, Modifiers, MouseButton, Pixels, Point, RenderOnce, SharedString, Window,
    div, prelude::*,
};
use verdant_drag_region::{VerdantDragRegion, VerdantDragRegionData0, VerdantDragRegionProps, VerdantDragRegionSignal};

use crate::editor::Editor;

/// Monotonic document & selection authority checked before a UI event commits to domain state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct UiAuthority {
    pub project_id: SharedString,
    pub document_generation: u64,
    pub revision: SharedString,
    pub scope: SharedString,
}

impl UiAuthority {
    pub(crate) fn new(
        project_id: impl Into<SharedString>,
        document_generation: u64,
        revision: impl Into<SharedString>,
    ) -> Self {
        Self {
            project_id: project_id.into(),
            document_generation,
            revision: revision.into(),
            scope: SharedString::default(),
        }
    }

    pub(crate) fn for_editor(ed: &Editor) -> Self {
        Self {
            project_id: ed.project().project_id.clone().into(),
            document_generation: ed.document_generation,
            revision: format!(
                "{}:{}:{}:{:?}",
                ed.revision(),
                ed.session.track,
                ed.session.selection.len(),
                ed.integrations.selected_clip
            )
            .into(),
            scope: SharedString::default(),
        }
    }

    pub(crate) fn with_scope(mut self, scope: impl Into<SharedString>) -> Self {
        self.scope = scope.into();
        self
    }

    pub(crate) fn matches_editor(&self, ed: &Editor) -> bool {
        ed.project().project_id.as_str() == self.project_id.as_ref()
            && ed.document_generation == self.document_generation
    }

    pub(crate) fn key(&self) -> String {
        format!("{}|{}|{}|{}", self.project_id, self.document_generation, self.revision, self.scope)
    }
}

/// Origin metadata preserved for command routing and accessibility parity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActivationOrigin {
    Pointer,
    Keyboard,
    Assistive,
    Programmatic,
}

#[derive(Clone, Debug)]
pub(crate) struct Activation {
    pub origin: ActivationOrigin,
    pub selected: bool,
    pub position: Option<Point<Pixels>>,
    pub modifiers: Modifiers,
}

impl Activation {
    pub(crate) fn selected(&self) -> bool {
        self.selected
    }

    pub(crate) fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub(crate) fn is_mouse(&self) -> bool {
        self.origin == ActivationOrigin::Pointer
    }

    pub(crate) fn is_assistive(&self) -> bool {
        self.origin == ActivationOrigin::Assistive
    }

    pub(crate) fn position(&self) -> Point<Pixels> {
        self.position.unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Monotonic move-gesture lease for continuous knobs, faders, splitters, graphs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoveGestureInput {
    Mouse,
    Touch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoveGestureCancelReason {
    HostCancel,
    PointerExited,
    ButtonReleased,
    TouchCancelled,
    FocusLost,
    Detached,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct MoveGestureSample {
    pub input: MoveGestureInput,
    pub position: Point<f64>,
    pub total_delta: Point<f64>,
    pub modifiers: Modifiers,
    /// The second press in a row at this place.
    pub double: bool,
}

pub(crate) trait MoveGestureBinding: 'static {
    fn should_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App) -> bool;
    fn on_start(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App);
    fn on_move(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App);
    fn on_end(&self, sample: &MoveGestureSample, window: &mut Window, cx: &mut App);
    fn on_cancel(&self, reason: MoveGestureCancelReason, window: Option<(&mut Window, &mut App)>);
}

#[derive(Default)]
struct MoveGestureState {
    active_input: Option<MoveGestureInput>,
    /// Something over the region took the last press of the mouse.
    taken: bool,
    retired: bool,
}

pub(crate) struct MoveGestureLease {
    state: Rc<RefCell<MoveGestureState>>,
    binding: Rc<dyn MoveGestureBinding>,
}

pub(crate) fn sample_modifiers(sample: &VerdantDragRegionData0) -> Modifiers {
    Modifiers {
        alt: sample.altKey,
        control: sample.ctrlKey,
        platform: sample.metaKey,
        shift: sample.shiftKey,
        ..Default::default()
    }
}

impl MoveGestureLease {
    pub(crate) fn new(binding: Box<dyn MoveGestureBinding>) -> Rc<Self> {
        Rc::new(Self {
            state: Rc::new(RefCell::new(MoveGestureState::default())),
            binding: Rc::from(binding),
        })
    }

    pub(crate) fn is_active(&self) -> bool {
        let state = self.state.borrow();
        !state.retired && state.active_input.is_some()
    }

    pub(crate) fn cancel(&self, reason: MoveGestureCancelReason, window: &mut Window, cx: &mut App) {
        let was_active = {
            let mut state = self.state.borrow_mut();
            let active = state.active_input.take().is_some();
            active
        };
        if was_active {
            self.binding.on_cancel(reason, Some((window, cx)));
        }
    }

    pub(crate) fn retire(&self) {
        let was_active = {
            let mut state = self.state.borrow_mut();
            state.retired = true;
            let active = state.active_input.take().is_some();
            active
        };
        if was_active {
            self.binding.on_cancel(MoveGestureCancelReason::Detached, None);
        }
    }

    pub(crate) fn cancel_detached(&self) {
        let was_active = {
            let mut state = self.state.borrow_mut();
            let active = state.active_input.take().is_some();
            active
        };
        if was_active {
            self.binding.on_cancel(MoveGestureCancelReason::HostCancel, None);
        }
    }

    /// What the region says, for the control that owns it.
    fn follow(&self, sample: &VerdantDragRegionData0, window: &mut Window, cx: &mut App) {
        let input = if sample.pointerType == "touch" { MoveGestureInput::Touch } else { MoveGestureInput::Mouse };
        let facts = MoveGestureSample {
            input,
            position: Point::new(sample.x, sample.y),
            total_delta: Point::new(sample.distanceX, sample.distanceY),
            modifiers: sample_modifiers(sample),
            double: sample.pressCount >= 2.0,
        };
        if sample.phase == "start" {
            {
                let state = self.state.borrow();
                let taken = input == MoveGestureInput::Mouse && state.taken;
                if state.retired || state.active_input.is_some() || taken { return; }
            }
            if self.binding.should_start(&facts, window, cx) {
                self.state.borrow_mut().active_input = Some(input);
                self.binding.on_start(&facts, window, cx);
            }
            return;
        }
        // The control can end the contact before the hand does.
        {
            let state = self.state.borrow();
            if state.retired || state.active_input != Some(input) { return; }
        }
        let at = window.mouse_position();
        if sample.phase == "cancel" {
            let reason = match sample.reason.as_str() {
                "blur" => MoveGestureCancelReason::FocusLost,
                "pointercancel" if input == MoveGestureInput::Touch => MoveGestureCancelReason::TouchCancelled,
                "pointercancel" => MoveGestureCancelReason::ButtonReleased,
                _ => MoveGestureCancelReason::HostCancel,
            };
            self.cancel(reason, window, cx);
        } else if input == MoveGestureInput::Mouse
            && !crate::host_pointer::contains_window_point(window, (f64::from(at.x), f64::from(at.y)))
        {
            self.cancel(MoveGestureCancelReason::PointerExited, window, cx);
        } else if sample.phase == "end" {
            self.state.borrow_mut().active_input = None;
            self.binding.on_end(&facts, window, cx);
        } else {
            self.binding.on_move(&facts, window, cx);
        }
    }

    /// The compiled region by which a hand moves the control. It covers the box that it is put in.
    pub(crate) fn region(self: &Rc<Self>, disabled: bool) -> DragArea {
        DragArea { lease: self.clone(), disabled }
    }
}

#[derive(IntoElement)]
pub(crate) struct DragArea {
    lease: Rc<MoveGestureLease>,
    disabled: bool,
}

struct DragAreaState {
    region: Entity<VerdantDragRegion>,
    /// Weak, because GPUI drops the listener of a subscription while its list is borrowed. A control
    /// that ended there would drop its own subscriptions into that same list.
    lease: Rc<RefCell<Weak<MoveGestureLease>>>,
    _samples: gpui::Subscription,
}

impl RenderOnce for DragArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = VerdantDragRegionProps { disabled: self.disabled };
        let key = ("drag-area", Rc::as_ptr(&self.lease) as usize);
        let area = window.use_keyed_state(key, cx, |window, cx| {
            let region = cx.new(|_| VerdantDragRegion::new(props.clone(), adw::resolve));
            let lease = Rc::new(RefCell::new(Rc::downgrade(&self.lease)));
            let current = lease.clone();
            let samples = window.subscribe(&region, cx, move |_, signal: &VerdantDragRegionSignal, window, cx| {
                let VerdantDragRegionSignal::sampled(sample) = signal;
                let lease = current.borrow().upgrade();
                if let Some(lease) = lease { lease.follow(sample, window, cx); }
            });
            DragAreaState { region, lease, _samples: samples }
        });
        let area = area.read(cx);
        *area.lease.borrow_mut() = Rc::downgrade(&self.lease);
        let region = area.region.clone();
        region.update(cx, |region, cx| region.set_props(props, cx));
        let lease = self.lease;
        div().absolute().inset_0().child(region)
            // This runs after the region has heard the press and before its sample arrives. A button
            // that lies over the region has the press already; everything below goes without it.
            .when(!self.disabled, |area| area.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                lease.state.borrow_mut().taken = window.default_prevented();
                window.prevent_default();
                cx.stop_propagation();
            }))
    }
}

// ---------------------------------------------------------------------------
// Popup anchor / activation origin tracking
// ---------------------------------------------------------------------------

thread_local! {
    static ACTIVATION_ORIGIN: RefCell<Option<(gpui::AnyWindowHandle, Bounds<Pixels>, usize)>> = const { RefCell::new(None) };
    static POPUP_OWNER: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Records which Action key/handle anchors the open menu so it stays visually pressed.
pub(crate) fn set_popup_owner(owner: Option<usize>) {
    POPUP_OWNER.with(|current| current.set(owner));
}

/// The menu key, which GPUI calls `menu`, and Shift+F10.
pub(crate) fn asks_for_menu(stroke: &gpui::Keystroke) -> bool {
    stroke.key == "menu" || (stroke.key == "f10" && stroke.modifiers.shift)
}

pub(crate) fn is_popup_owner(owner_id: usize) -> bool {
    POPUP_OWNER.with(|current| current.get() == Some(owner_id))
}

pub(crate) fn activation_origin(window: &Window) -> Option<Bounds<Pixels>> {
    ACTIVATION_ORIGIN.with(|origin| {
        origin
            .borrow()
            .as_ref()
            .filter(|(host, _, _)| *host == window.window_handle())
            .map(|(_, bounds, _)| *bounds)
    })
}

pub(crate) fn activation_owner(window: &Window) -> Option<(Bounds<Pixels>, usize)> {
    ACTIVATION_ORIGIN.with(|origin| {
        origin
            .borrow()
            .as_ref()
            .filter(|(host, _, owner)| *host == window.window_handle() && *owner != 0)
            .map(|(_, bounds, owner)| (*bounds, *owner))
    })
}

pub(crate) struct ActivationOriginGuard(Option<(gpui::AnyWindowHandle, Bounds<Pixels>, usize)>);

impl ActivationOriginGuard {
    pub(crate) fn enter(window: &Window, bounds: Bounds<Pixels>) -> Self {
        Self::enter_owned(window, bounds, 0)
    }

    pub(crate) fn enter_owned(window: &Window, bounds: Bounds<Pixels>, owner_id: usize) -> Self {
        Self(ACTIVATION_ORIGIN.with(|origin| origin.replace(Some((window.window_handle(), bounds, owner_id)))))
    }
}

impl Drop for ActivationOriginGuard {
    fn drop(&mut self) {
        ACTIVATION_ORIGIN.with(|origin| {
            origin.replace(self.0.take());
        });
    }
}
