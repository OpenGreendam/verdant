//! Native GPUI UI seam modeled on Proto-UI 0.4's typed boundary
//! (`docs/PROTO-UI-04-MIGRATION-SEAM.md`).
//!
//! Every control family exposes plain Rust `Props`, `Projection`, and `Event`
//! structs with `UiAuthority` stale-callback validation and `AppearanceHook`
//! styling — zero `serde_json::Value` prop bags or dynamic interpreters.

#![allow(dead_code)]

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
        format!(
            "{}|{}|{}|{}",
            self.project_id, self.document_generation, self.revision, self.scope
        )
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

#[cfg(test)]
mod proto04_tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use gpui::{AppContext as _, TestAppContext};
    use verdant_action_control::{
        VerdantActionControl, VerdantActionControlProps, VerdantActionControlSignal,
    };
    use verdant_collection_control::{
        VerdantCollectionControl, VerdantCollectionControlProps, VerdantCollectionControlSignal,
    };
    use verdant_continuous_control::{
        VerdantContinuousControl, VerdantContinuousControlProps, VerdantContinuousControlSignal,
    };
    use verdant_drag_source::{VerdantDragSource, VerdantDragSourceProps, VerdantDragSourceSignal};
    use verdant_gesture_surface::{
        VerdantGestureSurface, VerdantGestureSurfaceProps, VerdantGestureSurfaceSignal,
    };
    use verdant_graph_point::{VerdantGraphPoint, VerdantGraphPointProps, VerdantGraphPointSignal};
    use verdant_normalized_knob::{
        VerdantNormalizedKnob, VerdantNormalizedKnobProps, VerdantNormalizedKnobSignal,
    };
    use verdant_overlay_control::{
        VerdantOverlayControl, VerdantOverlayControlProps, VerdantOverlayControlSignal,
    };
    use verdant_performance_key::{
        VerdantPerformanceKey, VerdantPerformanceKeyProps, VerdantPerformanceKeySignal,
    };
    use verdant_runtime_status::{
        VerdantRuntimeStatus, VerdantRuntimeStatusProps, VerdantRuntimeStatusSignal,
    };
    use verdant_scroll_region::{
        VerdantScrollRegion, VerdantScrollRegionProps, VerdantScrollRegionSignal,
    };
    use verdant_text_field::{VerdantTextField, VerdantTextFieldProps, VerdantTextFieldSignal};

    #[gpui::test]
    fn all_twelve_compiled_proto04_controls_transition_and_emit_signals(cx: &mut TestAppContext) {
        let signals = Arc::new(AtomicUsize::new(0));

        // 1. runtime-status
        let s = signals.clone();
        let rt = cx.new(|_| {
            VerdantRuntimeStatus::new(
                VerdantRuntimeStatusProps {
                    label: "Ready".into(),
                    tone: "info".into(),
                },
                |_, _| {},
            )
        });
        cx.update(|cx| {
            cx.subscribe(&rt, move |_, sig: &VerdantRuntimeStatusSignal, _| {
                let VerdantRuntimeStatusSignal::openDockRequest(req) = sig;
                if req.open {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            rt.update(cx, |c, cx| {
                let _ = c.actions(cx).openDock();
            });
        });

        // 2. action-control
        let s = signals.clone();
        let act = cx.new(|_| {
            VerdantActionControl::new(VerdantActionControlProps {
                label: "Play".into(),
                selected: false,
                selectable: true,
                disabled: false,
                popupOpen: false,
                tabStop: true,
                authority: "a1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&act, move |_, sig: &VerdantActionControlSignal, _| {
                if let VerdantActionControlSignal::activated(ev) = sig
                    && ev.selected
                    && ev.origin == "keyboard"
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            act.update(cx, |c, cx| {
                let _ = c.actions(cx).pointerDown();
                let _ = c.actions(cx).activate("keyboard".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| {
            let p = act.read(cx).projection();
            assert!(!p.pressed());
            assert_eq!(p.activationCount(), 1.0);
        });

        // 3. collection-control
        let s = signals.clone();
        let col = cx.new(|_| {
            VerdantCollectionControl::new(VerdantCollectionControlProps {
                mode: "listbox".into(),
                orientation: "vertical".into(),
                label: "Tracks".into(),
                propCursor: 0.0,
                count: 5.0,
                disabled: false,
                hasExpanded: false,
                expandedIndex: 0.0,
                authority: "auth".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&col, move |_, sig: &VerdantCollectionControlSignal, _| {
                if let VerdantCollectionControlSignal::activated(ev) = sig
                    && ev.index == 3.0
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            col.update(cx, |c, cx| {
                // Wrong authority must be ignored.
                let _ = c.actions(cx).choose(2.0, false, "stale".into());
                let _ = c.actions(cx).choose(3.0, false, "auth".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert_eq!(col.read(cx).projection().cursor(), 3.0));

        // 4. drag-source
        let s = signals.clone();
        let drag = cx.new(|_| {
            VerdantDragSource::new(VerdantDragSourceProps {
                label: "LFO 1".into(),
                disabled: false,
                authority: "d1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&drag, move |_, sig: &VerdantDragSourceSignal, _| {
                if let VerdantDragSourceSignal::dragAccepted(ev) = sig
                    && ev.token == 7.0
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            drag.update(cx, |c, cx| {
                let _ = c.actions(cx).begin(7.0, 1.0, "d1".into());
                let _ = c.actions(cx).accept(7.0, "d1".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert!(!drag.read(cx).projection().dragging()));

        // 5. normalized-knob
        let s = signals.clone();
        let knob = cx.new(|_| {
            VerdantNormalizedKnob::new(VerdantNormalizedKnobProps {
                label: "Gain".into(),
                acceptedNorm: 0.5,
                defaultNorm: 0.25,
                stepNorm: 0.01,
                disabled: false,
                basisKey: "k1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&knob, move |_, sig: &VerdantNormalizedKnobSignal, _| {
                if let VerdantNormalizedKnobSignal::valueCommit(ev) = sig
                    && (ev.normalized - 0.8).abs() < 1e-9
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            knob.update(cx, |c, cx| {
                let _ = c.actions(cx).begin("mouse".into(), false);
                let _ = c.actions(cx).preview(0.75, true);
                let _ = c.actions(cx).finish(0.8, true);
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert_eq!(knob.read(cx).projection().phase(), "idle"));

        // 6. continuous-control
        let s = signals.clone();
        let scalar = cx.new(|_| {
            VerdantContinuousControl::new(VerdantContinuousControlProps {
                label: "Volume".into(),
                value: 0.4,
                min: 0.0,
                max: 1.0,
                defaultValue: 0.5,
                step: 0.01,
                fineStep: 0.001,
                dragMode: "absolute".into(),
                trackPress: "jump".into(),
                doubleAction: "reset".into(),
                tapAction: "none".into(),
                keyMode: "scalar".into(),
                previewEcho: false,
                disabled: false,
                authority: "s1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&scalar, move |_, sig: &VerdantContinuousControlSignal, _| {
                if let VerdantContinuousControlSignal::committed(ev) = sig
                    && (ev.value - 0.9).abs() < 1e-9
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            scalar.update(cx, |c, cx| {
                let _ = c.actions(cx).begin(0.4, false);
                let _ = c.actions(cx).preview(0.85, true);
                let _ = c.actions(cx).finish(0.9, true);
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert!(!scalar.read(cx).projection().active()));

        // 7. graph-point
        let s = signals.clone();
        let gp = cx.new(|_| {
            VerdantGraphPoint::new(VerdantGraphPointProps {
                label: "EQ 1".into(),
                x: 0.3,
                y: 0.6,
                hasX: true,
                hasY: true,
                disabled: false,
                authority: "g1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&gp, move |_, sig: &VerdantGraphPointSignal, _| {
                if let VerdantGraphPointSignal::valueCommit(ev) = sig
                    && (ev.x - 0.7).abs() < 1e-9
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            gp.update(cx, |c, cx| {
                let _ = c.actions(cx).switchAxis();
                let _ = c.actions(cx).begin(false);
                let _ = c.actions(cx).preview(0.7, 0.2, true);
                let _ = c.actions(cx).propose(0.7, 0.2, false);
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert_eq!(gp.read(cx).projection().axis(), "x"));

        // 8. overlay-control
        let s = signals.clone();
        let ov = cx.new(|_| {
            VerdantOverlayControl::new(VerdantOverlayControlProps {
                label: "Export".into(),
                open: true,
                trapFocus: true,
                closeOnEscape: true,
                closeOnOutsidePress: false,
                hasDefaultChoice: true,
                defaultChoice: 1.0,
                cancelChoice: 0.0,
                authority: "o1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&ov, move |_, sig: &VerdantOverlayControlSignal, _| {
                if let VerdantOverlayControlSignal::responded(ev) = sig
                    && ev.index == 1.0
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            ov.update(cx, |c, cx| {
                let _ = c.actions(cx).syncOpen(true);
                let _ = c.actions(cx).submit("o1".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert_eq!(ov.read(cx).projection().lastChoice(), 1.0));

        // 9. scroll-region
        let s = signals.clone();
        let sc = cx.new(|_| {
            VerdantScrollRegion::new(VerdantScrollRegionProps {
                label: "List".into(),
                axis: "vertical".into(),
                tabStop: true,
            })
        });
        cx.update(|cx| {
            cx.subscribe(&sc, move |_, sig: &VerdantScrollRegionSignal, _| {
                if let VerdantScrollRegionSignal::scrolled(ev) = sig
                    && (ev.offsetY + 40.0).abs() < 1e-9
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            sc.update(cx, |c, cx| {
                let _ = c.actions(cx).applyOffset(0.0, -40.0);
                let _ = c.actions(cx).requestReveal(4.0, "rev1".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| {
            let p = sc.read(cx).projection();
            assert!(!p.allowX());
            assert!(p.allowY());
            assert_eq!(p.revealIndex(), 4.0);
        });

        // 10. text-field
        let s = signals.clone();
        let tf = cx.new(|_| {
            VerdantTextField::new(VerdantTextFieldProps {
                label: "Lyric".into(),
                initialValue: "la".into(),
                readOnly: false,
                disabled: false,
                submitOnEnter: true,
                cancelOnEscape: true,
                advanceOnTab: true,
                commitOnBlur: false,
                searchNavigation: false,
                hasNumeric: false,
            })
        });
        cx.update(|cx| {
            cx.subscribe(&tf, move |_, sig: &VerdantTextFieldSignal, _| {
                if let VerdantTextFieldSignal::submitted(ev) = sig
                    && ev.value == "a😀"
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            tf.update(cx, |c, cx| {
                let _ = c.actions(cx).editText("a😀".into(), 3.0, 3.0, false, false, true);
                let _ = c.actions(cx).submit();
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert_eq!(tf.read(cx).projection().value(), "a😀"));

        // 11. performance-key
        let s = signals.clone();
        let pk = cx.new(|_| {
            VerdantPerformanceKey::new(VerdantPerformanceKeyProps {
                scope: "roll".into(),
                note: 60.0,
                label: "C4".into(),
                disabled: false,
                momentary: false,
                authority: "p1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&pk, move |_, sig: &VerdantPerformanceKeySignal, _| {
                if let VerdantPerformanceKeySignal::pressedChanged(ev) = sig
                    && ev.pressed
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            pk.update(cx, |c, cx| {
                let _ = c.actions(cx).setDirect(true);
                let _ = c.actions(cx).setTyping(true);
                let _ = c.actions(cx).setDirect(false);
            });
        });
        cx.run_until_parked();
        cx.read(|cx| {
            // Overlap safety: still pressed because typing is held.
            assert!(pk.read(cx).projection().pressed());
        });

        // 12. gesture-surface
        let s = signals.clone();
        let gs = cx.new(|_| {
            VerdantGestureSurface::new(VerdantGestureSurfaceProps {
                label: "Piano Roll".into(),
                commandMode: "audio".into(),
                disabled: false,
                attached: true,
                threshold: 3.0,
                authority: "gs1".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&gs, move |_, sig: &VerdantGestureSurfaceSignal, _| {
                if let VerdantGestureSurfaceSignal::contactFinished(ev) = sig
                    && ev.lease == 11.0
                {
                    s.fetch_add(1, Ordering::SeqCst);
                }
            })
            .detach();
            gs.update(cx, |c, cx| {
                let _ = c.actions(cx).begin("Mouse".into(), 11.0, 10.0, 20.0);
                let _ = c.actions(cx).setIntent("draw-note".into(), "x".into(), false);
                let _ = c.actions(cx).sample("Mouse".into(), true);
                let _ = c.actions(cx).finish("Mouse".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| assert_eq!(gs.read(cx).projection().phase(), "idle"));

        assert_eq!(signals.load(Ordering::SeqCst), 12);
    }
}
