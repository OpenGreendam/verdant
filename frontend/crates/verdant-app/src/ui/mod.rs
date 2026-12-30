//! Native GPUI UI seam modeled on Proto-UI 0.4's typed boundary
//! (`docs/PROTO-UI-04-MIGRATION-SEAM.md`).
//!
//! Every control family exposes plain Rust `Props`, `Projection`, and `Event`
//! structs with `UiAuthority` stale-callback validation and `AppearanceHook`
//! styling — zero `serde_json::Value` prop bags or dynamic interpreters.

#![allow(dead_code)]

pub(crate) mod adw;
pub(crate) mod collection;
pub(crate) mod controls;
pub(crate) mod drag;
pub(crate) mod gesture_surface;
pub(crate) mod graph_point;
pub(crate) mod knob;
pub(crate) mod overlay;
pub(crate) mod performance_key;
pub(crate) mod runtime_status;
pub(crate) mod scalar;
pub(crate) mod scroll;
pub(crate) mod text_field;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    App, Bounds, ClickEvent, DispatchPhase, Entity, FocusHandle, Hitbox,
    Modifiers, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, SharedString, StyleRefinement, TouchDragEvent, TouchId, TouchPhase, Window,
};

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
    pub native: Option<ClickEvent>,
    pub native_context: Option<MouseDownEvent>,
}

impl Activation {
    pub(crate) fn selected(&self) -> bool {
        self.selected
    }

    pub(crate) fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub(crate) fn is_mouse(&self) -> bool {
        self.native_context.is_some() || matches!(self.native, Some(ClickEvent::Mouse(_)))
    }

    pub(crate) fn is_assistive(&self) -> bool {
        self.origin == ActivationOrigin::Assistive
    }

    pub(crate) fn native_event(&self) -> Option<&ClickEvent> {
        self.native.as_ref()
    }

    pub(crate) fn position(&self) -> Point<Pixels> {
        self.position.unwrap_or_default()
    }
}

/// Appearance refinement hook matching Proto-UI 0.4's `with_appearance` / `set_appearance`.
pub(crate) type AppearanceHook<Proj> = Rc<dyn Fn(&Proj, &mut StyleRefinement)>;

/// Common seam for stateful UI components backed by native GPUI entities.
pub(crate) trait UiControl<Props, Proj, Event>: Sized {
    fn mount(props: Props, window: &mut Window, cx: &mut App) -> Entity<Self>;
    fn update_props(&mut self, props: Props, window: &mut Window, cx: &mut gpui::Context<Self>);
    fn projection(&self) -> Proj;
    fn focus_handle(&self, cx: &App) -> FocusHandle;
    fn on_event(
        &mut self,
        handler: impl Fn(Event, &mut Window, &mut gpui::Context<Self>) + 'static,
    );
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
    touch_id: Option<TouchId>,
    start_window_pos: Point<f64>,
    origin_bounds: Bounds<Pixels>,
    generation: u64,
    retired: bool,
}

pub(crate) struct MoveGestureLease {
    state: Rc<RefCell<MoveGestureState>>,
    binding: Rc<dyn MoveGestureBinding>,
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
            state.touch_id = None;
            state.generation = state.generation.wrapping_add(1);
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
            state.touch_id = None;
            state.generation = state.generation.wrapping_add(1);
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
            state.touch_id = None;
            state.generation = state.generation.wrapping_add(1);
            active
        };
        if was_active {
            self.binding.on_cancel(MoveGestureCancelReason::HostCancel, None);
        }
    }

    fn local_sample(
        &self,
        input: MoveGestureInput,
        window_pos: Point<Pixels>,
        bounds: Bounds<Pixels>,
        modifiers: Modifiers,
        start: Point<f64>,
    ) -> MoveGestureSample {
        let wx = f64::from(window_pos.x);
        let wy = f64::from(window_pos.y);
        MoveGestureSample {
            input,
            position: Point::new(wx - f64::from(bounds.origin.x), wy - f64::from(bounds.origin.y)),
            total_delta: Point::new(wx - start.x, wy - start.y),
            modifiers,
        }
    }

    /// Install mouse + touch listeners on the current frame's `hitbox` and `bounds`.
    pub(crate) fn install(
        self: &Rc<Self>,
        bounds: Bounds<Pixels>,
        hitbox: &Hitbox,
        window: &mut Window,
    ) {
        self.state.borrow_mut().origin_bounds = bounds;

        // Mouse Down (Bubble)
        {
            let lease = Rc::clone(self);
            let hit = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                    return;
                }
                if !hit.is_hovered(window) || window.default_prevented() || window.captured_hitbox().is_some() {
                    return;
                }
                {
                    let state = lease.state.borrow();
                    if state.retired || state.active_input.is_some() {
                        return;
                    }
                }
                let start = Point::new(f64::from(event.position.x), f64::from(event.position.y));
                let sample = lease.local_sample(
                    MoveGestureInput::Mouse,
                    event.position,
                    bounds,
                    event.modifiers,
                    start,
                );
                if !lease.binding.should_start(&sample, window, cx) {
                    return;
                }
                {
                    let mut state = lease.state.borrow_mut();
                    state.active_input = Some(MoveGestureInput::Mouse);
                    state.start_window_pos = start;
                    state.origin_bounds = bounds;
                    state.generation = state.generation.wrapping_add(1);
                }
                window.prevent_default();
                cx.stop_propagation();
                lease.binding.on_start(&sample, window, cx);
            });
        }

        // Mouse Move (Capture)
        {
            let lease = Rc::clone(self);
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let (active, start, current_bounds) = {
                    let state = lease.state.borrow();
                    if state.retired || state.active_input != Some(MoveGestureInput::Mouse) {
                        return;
                    }
                    (true, state.start_window_pos, state.origin_bounds)
                };
                if !active {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left)
                    || !crate::host_pointer::contains_window_point(
                        window,
                        (f64::from(event.position.x), f64::from(event.position.y)),
                    )
                {
                    let reason = if event.pressed_button != Some(MouseButton::Left) {
                        MoveGestureCancelReason::ButtonReleased
                    } else {
                        MoveGestureCancelReason::PointerExited
                    };
                    lease.cancel(reason, window, cx);
                    return;
                }
                let sample = lease.local_sample(
                    MoveGestureInput::Mouse,
                    event.position,
                    current_bounds,
                    event.modifiers,
                    start,
                );
                lease.binding.on_move(&sample, window, cx);
            });
        }

        // Mouse Up (Capture)
        {
            let lease = Rc::clone(self);
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                if !crate::host_pointer::contains_window_point(
                    window,
                    (f64::from(event.position.x), f64::from(event.position.y)),
                ) {
                    lease.cancel(MoveGestureCancelReason::PointerExited, window, cx);
                    return;
                }
                let (start, current_bounds) = {
                    let mut state = lease.state.borrow_mut();
                    if state.retired || state.active_input != Some(MoveGestureInput::Mouse) {
                        return;
                    }
                    state.active_input = None;
                    state.generation = state.generation.wrapping_add(1);
                    (state.start_window_pos, state.origin_bounds)
                };
                let sample = lease.local_sample(
                    MoveGestureInput::Mouse,
                    event.position,
                    current_bounds,
                    event.modifiers,
                    start,
                );
                lease.binding.on_end(&sample, window, cx);
            });
        }

        // Mouse Exit (Capture)
        {
            let lease = Rc::clone(self);
            window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let is_mouse = {
                    let state = lease.state.borrow();
                    !state.retired && state.active_input == Some(MoveGestureInput::Mouse)
                };
                if is_mouse {
                    lease.cancel(MoveGestureCancelReason::PointerExited, window, cx);
                }
            });
        }

        // Touch arena (raw TouchEvent)
        {
            let lease = Rc::clone(self);
            let hit = hitbox.clone();
            window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                let expected = if event.phase == TouchPhase::Started {
                    DispatchPhase::Bubble
                } else {
                    DispatchPhase::Capture
                };
                if phase != expected {
                    return;
                }
                let touch_id = TouchId(0);
                match event.phase {
                    TouchPhase::Started => {
                        if !hit.is_hovered_at(event.position, window) || window.default_prevented() {
                            return;
                        }
                        {
                            let state = lease.state.borrow();
                            if state.retired || state.active_input.is_some() {
                                return;
                            }
                        }
                        let start = Point::new(f64::from(event.position.x), f64::from(event.position.y));
                        let sample = lease.local_sample(
                            MoveGestureInput::Touch,
                            event.position,
                            bounds,
                            Modifiers::default(),
                            start,
                        );
                        if !lease.binding.should_start(&sample, window, cx) {
                            return;
                        }
                        {
                            let mut state = lease.state.borrow_mut();
                            state.active_input = Some(MoveGestureInput::Touch);
                            state.touch_id = Some(touch_id);
                            state.start_window_pos = start;
                            state.origin_bounds = bounds;
                            state.generation = state.generation.wrapping_add(1);
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                        lease.binding.on_start(&sample, window, cx);
                    }
                    TouchPhase::Moved => {
                        if !crate::host_pointer::contains_window_point(
                            window,
                            (f64::from(event.position.x), f64::from(event.position.y)),
                        ) {
                            let active = {
                                let state = lease.state.borrow();
                                !state.retired
                                    && state.active_input == Some(MoveGestureInput::Touch)
                                    && state.touch_id == Some(touch_id)
                            };
                            if active {
                                cx.stop_propagation();
                                lease.cancel(MoveGestureCancelReason::TouchCancelled, window, cx);
                            }
                            return;
                        }
                        let (start, current_bounds) = {
                            let state = lease.state.borrow();
                            if state.retired
                                || state.active_input != Some(MoveGestureInput::Touch)
                                || state.touch_id != Some(touch_id)
                            {
                                return;
                            }
                            (state.start_window_pos, state.origin_bounds)
                        };
                        window.prevent_default();
                        cx.stop_propagation();
                        let sample = lease.local_sample(
                            MoveGestureInput::Touch,
                            event.position,
                            current_bounds,
                            Modifiers::default(),
                            start,
                        );
                        lease.binding.on_move(&sample, window, cx);
                    }
                    TouchPhase::Ended => {
                        if !crate::host_pointer::contains_window_point(
                            window,
                            (f64::from(event.position.x), f64::from(event.position.y)),
                        ) {
                            let active = {
                                let state = lease.state.borrow();
                                !state.retired
                                    && state.active_input == Some(MoveGestureInput::Touch)
                                    && state.touch_id == Some(touch_id)
                            };
                            if active {
                                cx.stop_propagation();
                                lease.cancel(MoveGestureCancelReason::TouchCancelled, window, cx);
                            }
                            return;
                        }
                        let (start, current_bounds) = {
                            let mut state = lease.state.borrow_mut();
                            if state.retired
                                || state.active_input != Some(MoveGestureInput::Touch)
                                || state.touch_id != Some(touch_id)
                            {
                                return;
                            }
                            state.active_input = None;
                            state.touch_id = None;
                            state.generation = state.generation.wrapping_add(1);
                            (state.start_window_pos, state.origin_bounds)
                        };
                        window.prevent_default();
                        cx.stop_propagation();
                        let sample = lease.local_sample(
                            MoveGestureInput::Touch,
                            event.position,
                            current_bounds,
                            Modifiers::default(),
                            start,
                        );
                        lease.binding.on_end(&sample, window, cx);
                    }
                    TouchPhase::Cancelled => {
                        let matches = {
                            let state = lease.state.borrow();
                            !state.retired
                                && state.active_input == Some(MoveGestureInput::Touch)
                                && state.touch_id == Some(touch_id)
                        };
                        if matches {
                            cx.stop_propagation();
                            lease.cancel(MoveGestureCancelReason::TouchCancelled, window, cx);
                        }
                    }
                }
            });
        }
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
