//! Native GPUI editing surface controller replacing `proto_editor_surface.rs`
//! and `proto_roll.rs`.
//!
//! Coordinates domain gesture routing, axis/snap motion modifiers, edge-pan
//! autoscroll, ruler scrub physics, wheel/pinch zoom navigation, and monotonic
//! mouse/touch contact arbitration with zero JSON prop bags.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, DispatchPhase, ElementId, Entity, EntityId,
    FocusHandle, Global, Hitbox, InteractiveElement, IntoElement, KeyDownEvent, Modifiers,
    MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    Pixels, Point, Render, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    TouchDragEvent, TouchId, TouchPhase, WeakEntity, Window, div, prelude::FluentBuilder,
};
use verdant_gesture_surface::{VerdantGestureSurface, VerdantGestureSurfaceProps};
use verdant_session::PointerId;

use crate::{editor::Editor, ui::UiAuthority};

pub(crate) type CancelCallback = Rc<dyn Fn(&str, &mut Window, &mut App)>;
pub(crate) type DrawCallback = Rc<dyn Fn(Input) -> AnyElement>;
pub(crate) type SurfaceCommandCallback = Rc<dyn Fn(SurfaceCommand, &mut Window, &mut App)>;

/// Commands emitted directly from a focused editing surface (e.g. audio arrange shortcuts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SurfaceCommand {
    Delete,
    RippleDelete,
    Split,
    SelectAll,
    Join,
    RangeTool,
    SelectTool,
    ClearRange,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ContactPhase {
    Idle,
    Pressed,
    Dragging,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SurfaceOperation {
    None,
    // Region / Arrange gestures
    LaneMenu,
    RegionMenu,
    Range,
    CreatePart,
    Seek,
    Select,
    Split,
    OpenPart,
    FadeIn,
    FadeOut,
    ResizeLeft,
    ResizeRight,
    MoveRegion,
    // Point gestures (tempo / automation)
    PointMenu,
    EditTempo,
    MoveTempo,
    CreateTempo,
    MoveAutomation,
    CreateAutomation,
    // Curve / lane gestures
    CurveErase,
    CurvePoint,
    CurveSelect,
    CurveLine,
    CurveSmooth,
    PitchDraw,
    CurvePencil,
    // Piano roll note gestures
    NoteLyric,
    NoteMarquee,
    NoteModulation,
    EraseNote,
    DrawNote,
    NoteEdit,
    // Phoneme boundary gestures
    PhonemeDrag,
    SelectNote,
    // Ruler gestures
    RulerMenu,
    EditSegment,
    DragLoopStart,
    DragLoopEnd,
    SetLoopStart,
    SetLoopEnd,
    Scrub,
}

impl SurfaceOperation {
    fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::LaneMenu => "lane-menu",
            Self::RegionMenu => "region-menu",
            Self::Range => "range",
            Self::CreatePart => "create-part",
            Self::Seek => "seek",
            Self::Select => "select",
            Self::Split => "split",
            Self::OpenPart => "open-part",
            Self::FadeIn => "fade-in",
            Self::FadeOut => "fade-out",
            Self::ResizeLeft => "resize-left",
            Self::ResizeRight => "resize-right",
            Self::MoveRegion => "move-region",
            Self::PointMenu => "point-menu",
            Self::EditTempo => "edit-tempo",
            Self::MoveTempo => "move-tempo",
            Self::CreateTempo => "create-tempo",
            Self::MoveAutomation => "move-automation",
            Self::CreateAutomation => "create-automation",
            Self::CurveErase => "curve-erase",
            Self::CurvePoint => "curve-point",
            Self::CurveSelect => "curve-select",
            Self::CurveLine => "curve-line",
            Self::CurveSmooth => "curve-smooth",
            Self::PitchDraw => "pitch-draw",
            Self::CurvePencil => "curve-pencil",
            Self::NoteLyric => "note-lyric",
            Self::NoteMarquee => "note-marquee",
            Self::NoteModulation => "note-modulation",
            Self::EraseNote => "erase-note",
            Self::DrawNote => "draw-note",
            Self::NoteEdit => "note-edit",
            Self::PhonemeDrag => "phoneme-drag",
            Self::SelectNote => "select-note",
            Self::RulerMenu => "ruler-menu",
            Self::EditSegment => "edit-segment",
            Self::DragLoopStart => "drag-loop-start",
            Self::DragLoopEnd => "drag-loop-end",
            Self::SetLoopStart => "set-loop-start",
            Self::SetLoopEnd => "set-loop-end",
            Self::Scrub => "scrub",
        }
    }

    fn is_curve(self) -> bool {
        matches!(
            self,
            Self::CurvePoint
                | Self::CurveSelect
                | Self::CurveLine
                | Self::CurvePencil
                | Self::CurveSmooth
                | Self::CurveErase
                | Self::PitchDraw
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SelectionPolicy {
    None,
    Replace,
    Extend,
    Toggle,
    Keep,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GestureIntent {
    pub operation: SurfaceOperation,
    pub selection: SelectionPolicy,
    pub snap: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MotionIntent {
    pub operation: SurfaceOperation,
    pub snap: bool,
    pub fine: f64,
    pub axis: &'static str,
    pub move_x: bool,
    pub move_y: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EdgePan {
    pub position: f64,
    pub delta: f64,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RulerSample {
    pub position: f64,
    pub delta: f64,
    pub active: bool,
    pub snap: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NavigationKind {
    ZoomX,
    ZoomY,
    Pan,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Navigation {
    pub kind: NavigationKind,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub exponent: f64,
}

impl Navigation {
    /// Projects an accepted navigation intent onto the music-space viewport.
    pub(crate) fn apply(&self, viewport: &mut verdant_session::Viewport, anchor: (f64, f64)) -> bool {
        let scale = self.scale.powf(self.exponent);
        if !scale.is_finite() || scale <= 0.0 || !anchor.0.is_finite() || !anchor.1.is_finite() {
            return false;
        }
        match self.kind {
            NavigationKind::ZoomX => viewport.zoom_x_at(anchor.0, scale),
            NavigationKind::ZoomY => viewport.zoom_y_at(anchor.1, scale),
            NavigationKind::Pan => viewport.pan_px(self.x, self.y),
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerPhase {
    Begin,
    Sample,
    Finish,
    Context,
}

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub phase: PointerPhase,
    pub pointer: PointerId,
    pub x: f64,
    pub y: f64,
    pub position: Point<Pixels>,
    pub modifiers: Modifiers,
    pub clicks: usize,
}

/// Active contact state owned by the window/editor pair.
#[derive(Default)]
struct Contacts {
    next_lease: u64,
    next_generation: u64,
    active: HashMap<EntityId, Contact>,
}
impl Global for Contacts {}

struct Contact {
    owner: EntityId,
    generation: u64,
    window: gpui::AnyWindowHandle,
    input: Input,
    pointer: PointerId,
    authority: UiAuthority,
    lease: u64,
    cancel: CancelCallback,
    hitbox: Option<gpui::HitboxId>,
    touch_id: Option<TouchId>,
    touch_start: Option<Point<Pixels>>,
    capture: Option<crate::host_pointer::OwnedPointerCapture>,
}

#[derive(Default)]
struct Surfaces {
    registry: HashMap<(EntityId, String), (gpui::AnyWindowHandle, Input)>,
}
impl Global for Surfaces {}

pub(crate) fn has_contact(editor: EntityId, cx: &App) -> bool {
    cx.try_global::<Contacts>()
        .is_some_and(|contacts| contacts.active.contains_key(&editor))
}

#[cfg(test)]
pub(crate) fn surface_phase(editor: EntityId, key: &str, cx: &App) -> Option<ContactPhase> {
    let input = &cx
        .try_global::<Surfaces>()?
        .registry
        .get(&(editor, key.to_owned()))?
        .1;
    Some(input.state.borrow().phase)
}

#[cfg(test)]
pub(crate) fn surface_focused(editor: EntityId, key: &str, window: &Window, cx: &App) -> Option<bool> {
    let input = &cx
        .try_global::<Surfaces>()?
        .registry
        .get(&(editor, key.to_owned()))?
        .1;
    Some(input.focus.is_focused(window))
}

#[cfg(test)]
pub(crate) fn test_surface_input(editor: EntityId, key: &str, cx: &App) -> Option<Input> {
    Some(
        cx.try_global::<Surfaces>()?
            .registry
            .get(&(editor, key.to_owned()))?
            .1
            .clone(),
    )
}

#[derive(Clone)]
struct Target {
    editor: WeakEntity<Editor>,
    editor_id: EntityId,
    authority: UiAuthority,
    cancel: CancelCallback,
    command: Option<SurfaceCommandCallback>,
}

struct SurfaceState {
    phase: ContactPhase,
    pointer: Option<PointerId>,
    lease: u64,
    operation: SurfaceOperation,
    axis: &'static str,
    origin_x: f64,
    origin_y: f64,
    free_time: bool,
    disabled: bool,
    threshold: f64,
    label: SharedString,
    command_mode: SharedString,
    attached: bool,
}

impl Default for SurfaceState {
    fn default() -> Self {
        Self {
            phase: ContactPhase::Idle,
            pointer: None,
            lease: 0,
            operation: SurfaceOperation::None,
            axis: "",
            origin_x: 0.0,
            origin_y: 0.0,
            free_time: false,
            disabled: false,
            threshold: 0.0,
            label: SharedString::default(),
            command_mode: SharedString::default(),
            attached: false,
        }
    }
}

/// Typed handle passed into surface render callbacks so pointers, domain gesture
/// intent classification, and navigation stay anchored to the mounted surface.
#[derive(Clone)]
pub(crate) struct Input {
    owner: EntityId,
    focus: FocusHandle,
    state: Rc<RefCell<SurfaceState>>,
    target: Rc<RefCell<Target>>,
    proto: Entity<VerdantGestureSurface>,
}

fn command_name(cmd: SurfaceCommand) -> &'static str {
    match cmd {
        SurfaceCommand::Delete => "delete",
        SurfaceCommand::RippleDelete => "ripple-delete",
        SurfaceCommand::Split => "split",
        SurfaceCommand::SelectAll => "select-all",
        SurfaceCommand::Join => "join",
        SurfaceCommand::RangeTool => "range-tool",
        SurfaceCommand::SelectTool => "select-tool",
        SurfaceCommand::ClearRange => "clear-range",
    }
}

fn pointer_label(pointer: PointerId) -> &'static str {
    match pointer {
        PointerId::Mouse => "Mouse",
        PointerId::Touch(_) => "Touch",
        PointerId::Pen(_) => "Pen",
    }
}

impl Input {
    fn editor_id(&self) -> EntityId {
        self.target.borrow().editor_id
    }

    fn owns(&self, window: &Window, cx: &App) -> bool {
        let id = self.editor_id();
        cx.try_global::<Contacts>()
            .and_then(|c| c.active.get(&id))
            .is_some_and(|entry| {
                entry.owner == self.owner && entry.window == window.window_handle()
            })
    }

    fn contact<'a>(&self, window: &Window, cx: &'a App) -> Option<&'a Contact> {
        let id = self.editor_id();
        cx.try_global::<Contacts>()?
            .active
            .get(&id)
            .filter(|contact| contact.owner == self.owner && contact.window == window.window_handle())
    }

    fn clear(&self, window: &mut Window, cx: &mut App) -> Option<Contact> {
        if !self.owns(window, cx) {
            return None;
        }
        let id = self.editor_id();
        let mut contact = cx.global_mut::<Contacts>().active.remove(&id)?;
        if let Some(capture) = contact.capture.take() {
            capture.release(window, cx);
        }
        Some(contact)
    }

    fn reset_local_state(&self) -> Option<u64> {
        let mut state = self.state.borrow_mut();
        let was_active = state.phase != ContactPhase::Idle;
        let lease = state.lease;
        state.phase = ContactPhase::Idle;
        state.pointer = None;
        state.lease = 0;
        state.operation = SurfaceOperation::None;
        state.axis = "";
        state.free_time = false;
        was_active.then_some(lease)
    }

    fn capture(&self, hitbox: gpui::HitboxId, window: &mut Window, cx: &mut App) {
        if !self.owns(window, cx) {
            return;
        }
        let id = self.editor_id();
        let mouse = self
            .contact(window, cx)
            .is_some_and(|contact| contact.pointer == PointerId::Mouse);
        let capture = mouse.then(|| crate::host_pointer::OwnedPointerCapture::acquire(hitbox, window, cx));
        if let Some(contact) = cx.global_mut::<Contacts>().active.get_mut(&id) {
            contact.hitbox = Some(hitbox);
            contact.capture = capture;
        }
    }

    fn owns_mouse_capture(&self, window: &Window, cx: &App) -> bool {
        self.contact(window, cx).is_some_and(|contact| {
            contact.pointer == PointerId::Mouse
                && contact
                    .capture
                    .as_ref()
                    .is_some_and(|capture| capture.is_current(window, cx))
        })
    }

    pub(crate) fn contact_current(&self, window: &Window, cx: &App) -> bool {
        self.contact(window, cx).is_some_and(|contact| {
            contact.pointer != PointerId::Mouse
                || contact
                    .capture
                    .as_ref()
                    .is_some_and(|capture| capture.is_current(window, cx))
        })
    }

    fn set_touch_token(&self, touch_id: TouchId, start: Point<Pixels>, window: &Window, cx: &mut App) {
        if !self.owns(window, cx) {
            return;
        }
        let id = self.editor_id();
        if let Some(contact) = cx.global_mut::<Contacts>().active.get_mut(&id) {
            contact.touch_id = Some(touch_id);
            contact.touch_start = Some(start);
        }
    }

    fn owns_touch(&self, touch_id: TouchId, window: &Window, cx: &App) -> bool {
        self.contact(window, cx).is_some_and(|contact| {
            matches!(contact.pointer, PointerId::Touch(_)) && contact.touch_id == Some(touch_id)
        })
    }

    fn valid(&self, cx: &App) -> bool {
        let target = self.target.borrow();
        target.editor.upgrade().is_some_and(|e| {
            let editor = e.read(cx);
            surface_authority(editor) == target.authority
                && !editor.is_modal_active()
                && !editor.is_other_pointer_active()
        })
    }

    fn valid_ongoing(&self, cx: &App) -> bool {
        let target = self.target.borrow();
        target.editor.upgrade().is_some_and(|e| {
            let editor = e.read(cx);
            surface_authority(editor) == target.authority
                && !editor.is_modal_active()
                && !editor.has_proto_pointer_contact()
        })
    }

    fn authority_matches(&self, editor: &Editor) -> bool {
        surface_authority(editor) == self.target.borrow().authority
    }

    pub(crate) fn begin(&self, pointer_id: PointerId, x: f64, y: f64, window: &mut Window, cx: &mut App) -> bool {
        if !x.is_finite() || !y.is_finite() || !self.valid(cx) {
            return false;
        }
        let id = self.editor_id();
        if cx
            .try_global::<Contacts>()
            .and_then(|contacts| contacts.active.get(&id))
            .is_some()
        {
            return false;
        }
        {
            let state = self.state.borrow();
            if !state.attached || state.disabled || state.phase != ContactPhase::Idle {
                return false;
            }
        }
        if cx.try_global::<Contacts>().is_none() {
            cx.set_global(Contacts::default());
        }
        let lease = {
            let contacts = cx.global_mut::<Contacts>();
            contacts.next_lease = contacts.next_lease.wrapping_add(1).max(1);
            contacts.next_lease
        };
        {
            let mut state = self.state.borrow_mut();
            state.phase = ContactPhase::Pressed;
            state.pointer = Some(pointer_id);
            state.lease = lease;
            state.operation = SurfaceOperation::None;
            state.axis = "";
            state.origin_x = x;
            state.origin_y = y;
            state.free_time = false;
        }
        window.focus(&self.focus, cx);
        if !self.valid(cx) {
            self.reset_local_state();
            return false;
        }
        let kind = pointer_label(pointer_id).to_owned();
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).begin(kind, lease as f64, x, y);
        });
        let target = self.target.borrow().clone();
        let contacts = cx.global_mut::<Contacts>();
        contacts.next_generation = contacts
            .next_generation
            .checked_add(1)
            .expect("editor contact generation exhausted");
        let generation = contacts.next_generation;
        contacts.active.insert(
            id,
            Contact {
                owner: self.owner,
                generation,
                window: window.window_handle(),
                input: self.clone(),
                pointer: pointer_id,
                authority: target.authority,
                lease,
                cancel: target.cancel,
                hitbox: None,
                touch_id: None,
                touch_start: None,
                capture: None,
            },
        );
        true
    }

    pub(crate) fn sample(&self, pointer_id: PointerId, x: f64, y: f64, window: &mut Window, cx: &mut App) -> bool {
        if !self.owns(window, cx) {
            return false;
        }
        if !self.valid_ongoing(cx) || !x.is_finite() || !y.is_finite() {
            self.cancel(window, cx);
            return false;
        }
        let (was_pressed, op_str, axis_str, free_time) = {
            let mut state = self.state.borrow_mut();
            if !state.attached
                || state.disabled
                || state.phase == ContactPhase::Idle
                || state.pointer != Some(pointer_id)
            {
                return false;
            }
            let threshold = if state.threshold > 0.0 && state.threshold.is_finite() {
                state.threshold
            } else {
                0.0
            };
            let dx = x - state.origin_x;
            let dy = y - state.origin_y;
            if state.phase == ContactPhase::Pressed && dx * dx + dy * dy < threshold * threshold {
                return false;
            }
            let was_pressed = state.phase == ContactPhase::Pressed;
            state.phase = ContactPhase::Dragging;
            (was_pressed, state.operation.as_str(), state.axis, state.free_time)
        };
        if was_pressed {
            let kind = pointer_label(pointer_id).to_owned();
            let op_s = op_str.to_owned();
            let axis_s = axis_str.to_owned();
            self.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).setIntent(op_s, axis_s, free_time);
                let _ = ctrl.actions(cx).sample(kind, true);
            });
        }
        true
    }

    pub(crate) fn finish(&self, pointer_id: PointerId, x: f64, y: f64, window: &mut Window, cx: &mut App) -> bool {
        if !self.owns(window, cx) {
            return false;
        }
        if !self.valid_ongoing(cx) || !x.is_finite() || !y.is_finite() {
            self.cancel(window, cx);
            return false;
        }
        let matched = {
            let state = self.state.borrow();
            state.attached
                && !state.disabled
                && state.phase != ContactPhase::Idle
                && state.pointer == Some(pointer_id)
        };
        if !matched {
            return false;
        }
        self.reset_local_state();
        let kind = pointer_label(pointer_id).to_owned();
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).finish(kind);
        });
        self.clear(window, cx);
        true
    }

    pub(crate) fn cancel_pointer(&self, pointer_id: PointerId, window: &mut Window, cx: &mut App) {
        if !self
            .contact(window, cx)
            .is_some_and(|contact| contact.pointer == pointer_id)
        {
            return;
        }
        self.cancel(window, cx);
    }

    pub(crate) fn cancel(&self, window: &mut Window, cx: &mut App) {
        let lease = self.reset_local_state();
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).cancel("host-cancel".to_owned());
        });
        if let Some(contact) = self.clear(window, cx) {
            if lease.is_some_and(|l| l == contact.lease) || lease.is_none() {
                (contact.cancel)(pointer_label(contact.pointer), window, cx);
            }
        }
    }

    pub(crate) fn double_activate(&self, clicks: usize, window: &mut Window, cx: &mut App) -> bool {
        clicks >= 2 && self.activate(window, cx)
    }

    pub(crate) fn activate(&self, window: &mut Window, cx: &mut App) -> bool {
        if !self.valid(cx) || self.state.borrow().disabled || !self.state.borrow().attached {
            return false;
        }
        self.cancel(window, cx);
        window.focus(&self.focus, cx);
        true
    }

    fn admit_intent(
        &self,
        editor: &Editor,
        operation: SurfaceOperation,
        selection: SelectionPolicy,
        snap: bool,
    ) -> Option<GestureIntent> {
        if !self.authority_matches(editor) || editor.is_modal_active() {
            return None;
        }
        let mut state = self.state.borrow_mut();
        if !state.attached || state.disabled || state.operation != SurfaceOperation::None {
            return None;
        }
        if operation == SurfaceOperation::None {
            return None;
        }
        state.operation = operation;
        Some(GestureIntent {
            operation,
            selection,
            snap,
        })
    }

    pub(crate) fn note_gesture(
        &self,
        editor: &Editor,
        tool: crate::editor::Tool,
        hit: bool,
        touch: bool,
        long_press: bool,
        modulation: bool,
        alt: bool,
    ) -> Option<GestureIntent> {
        use crate::editor::Tool;
        if self.state.borrow().phase != ContactPhase::Pressed {
            return None;
        }
        if long_press {
            return match tool {
                Tool::Pitch => None,
                _ => self.admit_intent(
                    editor,
                    if hit {
                        SurfaceOperation::NoteLyric
                    } else {
                        SurfaceOperation::NoteMarquee
                    },
                    SelectionPolicy::None,
                    false,
                ),
            };
        }
        match tool {
            Tool::Pitch => self.admit_intent(
                editor,
                SurfaceOperation::PitchDraw,
                if hit {
                    SelectionPolicy::Replace
                } else {
                    SelectionPolicy::None
                },
                false,
            ),
            _ if !touch && modulation => {
                self.admit_intent(editor, SurfaceOperation::NoteModulation, SelectionPolicy::None, false)
            }
            Tool::Pointer if touch && !hit => None,
            Tool::Eraser => hit
                .then(|| {
                    self.admit_intent(editor, SurfaceOperation::EraseNote, SelectionPolicy::None, false)
                })
                .flatten(),
            Tool::Pencil if !hit => {
                self.admit_intent(editor, SurfaceOperation::DrawNote, SelectionPolicy::None, !alt)
            }
            Tool::Pointer | Tool::Pencil => {
                self.admit_intent(editor, SurfaceOperation::NoteEdit, SelectionPolicy::None, !alt)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn region_gesture(
        &self,
        editor: &Editor,
        hit: &str,
        range: bool,
        secondary: bool,
        extend: bool,
        split: bool,
        clicks: usize,
        left: f64,
        right: f64,
        fade_in: f64,
        fade_out: f64,
        fade_band: bool,
        alt: bool,
    ) -> Option<GestureIntent> {
        if !secondary && self.state.borrow().phase != ContactPhase::Pressed {
            return None;
        }
        if secondary {
            let op = if hit == "empty" {
                SurfaceOperation::LaneMenu
            } else {
                SurfaceOperation::RegionMenu
            };
            let sel = if hit == "audio" && extend {
                SelectionPolicy::Extend
            } else {
                SelectionPolicy::Replace
            };
            return self.admit_intent(editor, op, sel, !alt);
        }
        if range {
            return self.admit_intent(editor, SurfaceOperation::Range, SelectionPolicy::Replace, !alt);
        }
        if hit == "empty" {
            let op = if clicks >= 2 {
                SurfaceOperation::CreatePart
            } else {
                SurfaceOperation::Seek
            };
            return self.admit_intent(editor, op, SelectionPolicy::Clear, !alt);
        }
        if hit != "audio" && hit != "part" {
            return None;
        }
        if hit == "audio" && extend {
            return self.admit_intent(editor, SurfaceOperation::Select, SelectionPolicy::Extend, !alt);
        }
        if hit == "audio" && split {
            return self.admit_intent(editor, SurfaceOperation::Split, SelectionPolicy::Replace, !alt);
        }
        if clicks >= 2 {
            let op = if hit == "audio" {
                SurfaceOperation::RegionMenu
            } else {
                SurfaceOperation::OpenPart
            };
            return self.admit_intent(editor, op, SelectionPolicy::Replace, !alt);
        }
        if hit == "audio" && fade_band && (0.0..7.0).contains(&fade_in) {
            return self.admit_intent(editor, SurfaceOperation::FadeIn, SelectionPolicy::Replace, !alt);
        }
        if hit == "audio" && fade_band && (0.0..7.0).contains(&fade_out) {
            return self.admit_intent(editor, SurfaceOperation::FadeOut, SelectionPolicy::Replace, !alt);
        }
        if (0.0..7.0).contains(&left) {
            return self.admit_intent(
                editor,
                SurfaceOperation::ResizeLeft,
                SelectionPolicy::Replace,
                !alt,
            );
        }
        if (0.0..7.0).contains(&right) {
            return self.admit_intent(
                editor,
                SurfaceOperation::ResizeRight,
                SelectionPolicy::Replace,
                !alt,
            );
        }
        self.admit_intent(
            editor,
            SurfaceOperation::MoveRegion,
            SelectionPolicy::Replace,
            !alt,
        )
    }

    pub(crate) fn point_gesture(
        &self,
        editor: &Editor,
        family: &str,
        hit: bool,
        secondary: bool,
        clicks: usize,
        alt: bool,
    ) -> Option<GestureIntent> {
        if !secondary && self.state.borrow().phase != ContactPhase::Pressed {
            return None;
        }
        if family != "tempo" && family != "automation" {
            return None;
        }
        if secondary {
            return if family == "tempo" || hit {
                self.admit_intent(editor, SurfaceOperation::PointMenu, SelectionPolicy::None, !alt)
            } else {
                None
            };
        }
        if family == "tempo" && clicks >= 2 {
            return self.admit_intent(editor, SurfaceOperation::EditTempo, SelectionPolicy::None, !alt);
        }
        let op = match (family, hit) {
            ("tempo", true) => SurfaceOperation::MoveTempo,
            ("tempo", false) => SurfaceOperation::CreateTempo,
            (_, true) => SurfaceOperation::MoveAutomation,
            (_, false) => SurfaceOperation::CreateAutomation,
        };
        self.admit_intent(editor, op, SelectionPolicy::None, !alt)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn curve_gesture(
        &self,
        editor: &Editor,
        tool: crate::editor::LaneTool,
        eraser: bool,
        hit: bool,
        selected: bool,
        points: bool,
        portamento: bool,
        shift: bool,
        alt: bool,
    ) -> Option<GestureIntent> {
        use crate::editor::LaneTool;
        {
            let mut state = self.state.borrow_mut();
            if state.phase != ContactPhase::Pressed || state.operation != SurfaceOperation::None {
                return None;
            }
            state.free_time = portamento;
        }
        if eraser || tool == LaneTool::Eraser {
            return self.admit_intent(
                editor,
                SurfaceOperation::CurveErase,
                SelectionPolicy::None,
                false,
            );
        }
        match tool {
            LaneTool::Select if points && hit => {
                let sel = if shift {
                    SelectionPolicy::Toggle
                } else if selected {
                    SelectionPolicy::Keep
                } else {
                    SelectionPolicy::Replace
                };
                self.admit_intent(
                    editor,
                    SurfaceOperation::CurvePoint,
                    sel,
                    !alt && !portamento,
                )
            }
            LaneTool::Select => self.admit_intent(
                editor,
                SurfaceOperation::CurveSelect,
                SelectionPolicy::None,
                !alt && !portamento,
            ),
            LaneTool::Line => {
                self.admit_intent(editor, SurfaceOperation::CurveLine, SelectionPolicy::None, false)
            }
            LaneTool::Smooth => {
                self.admit_intent(editor, SurfaceOperation::CurveSmooth, SelectionPolicy::None, false)
            }
            LaneTool::Pencil => {
                self.admit_intent(editor, SurfaceOperation::CurvePencil, SelectionPolicy::None, false)
            }
            LaneTool::Eraser => None,
        }
    }

    pub(crate) fn phoneme_gesture(
        &self,
        editor: &Editor,
        boundary: bool,
        note: bool,
        editable: bool,
    ) -> Option<GestureIntent> {
        if self.state.borrow().phase != ContactPhase::Pressed {
            return None;
        }
        let op = if boundary && editable {
            SurfaceOperation::PhonemeDrag
        } else if note {
            SurfaceOperation::SelectNote
        } else {
            return None;
        };
        let sel = if note {
            SelectionPolicy::Replace
        } else {
            SelectionPolicy::None
        };
        self.admit_intent(editor, op, sel, false)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ruler_gesture(
        &self,
        editor: &Editor,
        secondary: bool,
        clicks: usize,
        arrange: bool,
        segment: bool,
        loop_start: bool,
        loop_end: bool,
        shift: bool,
        alt: bool,
    ) -> Option<GestureIntent> {
        if !secondary && self.state.borrow().phase != ContactPhase::Pressed {
            return None;
        }
        let op = if secondary {
            SurfaceOperation::RulerMenu
        } else if clicks >= 2 && !arrange && segment {
            SurfaceOperation::EditSegment
        } else if loop_start {
            SurfaceOperation::DragLoopStart
        } else if loop_end {
            SurfaceOperation::DragLoopEnd
        } else if shift {
            SurfaceOperation::SetLoopStart
        } else if alt {
            SurfaceOperation::SetLoopEnd
        } else {
            SurfaceOperation::Scrub
        };
        self.admit_intent(editor, op, SelectionPolicy::None, true)
    }

    pub(crate) fn motion(
        &self,
        editor: &Editor,
        x: f64,
        y: f64,
        modifiers: Modifiers,
    ) -> Option<MotionIntent> {
        if !self.authority_matches(editor)
            || editor.is_modal_active()
            || !x.is_finite()
            || !y.is_finite()
        {
            return None;
        }
        let mut state = self.state.borrow_mut();
        if !state.attached
            || state.disabled
            || state.phase == ContactPhase::Idle
            || state.operation == SurfaceOperation::None
        {
            return None;
        }
        let op = state.operation;
        let dx = (x - state.origin_x).abs();
        let dy = (y - state.origin_y).abs();
        if !modifiers.shift || !op.is_curve() {
            state.axis = "";
        } else if state.axis.is_empty() && (dx >= 3.0 || dy >= 3.0) {
            state.axis = if dx >= dy { "x" } else { "y" };
        }
        let snap = !modifiers.alt
            && !state.free_time
            && !matches!(
                op,
                SurfaceOperation::CurveLine
                    | SurfaceOperation::CurvePencil
                    | SurfaceOperation::CurveSmooth
                    | SurfaceOperation::CurveErase
                    | SurfaceOperation::PitchDraw
                    | SurfaceOperation::PhonemeDrag
            );
        Some(MotionIntent {
            operation: op,
            snap,
            fine: if modifiers.shift { 0.1 } else { 1.0 },
            axis: state.axis,
            move_x: dx >= 3.0,
            move_y: dy >= 3.0,
        })
    }

    pub(crate) fn edge_pan(&self, editor: &Editor, x: f64, width: f64) -> Option<EdgePan> {
        if !self.authority_matches(editor) || !x.is_finite() || !width.is_finite() || width <= 0.0 {
            return None;
        }
        let state = self.state.borrow();
        if !state.attached
            || state.disabled
            || state.phase == ContactPhase::Idle
            || !matches!(
                state.operation,
                SurfaceOperation::NoteEdit | SurfaceOperation::NoteMarquee
            )
        {
            return None;
        }
        if x > width - 16.0 {
            return Some(EdgePan {
                position: x.min(width + 40.0),
                delta: (x - (width - 16.0)).min(40.0),
                active: true,
            });
        }
        if x < 16.0 {
            return Some(EdgePan {
                position: x,
                delta: (x - 16.0).max(-40.0),
                active: true,
            });
        }
        Some(EdgePan {
            position: x,
            delta: 0.0,
            active: false,
        })
    }

    pub(crate) fn ruler_sample(
        &self,
        editor: &Editor,
        position: f64,
        outside: f64,
        elapsed: f64,
        window: &Window,
        cx: &App,
    ) -> Option<RulerSample> {
        if !self.authority_matches(editor)
            || !self.owns(window, cx)
            || !position.is_finite()
            || !outside.is_finite()
            || !elapsed.is_finite()
            || elapsed < 0.0
        {
            return None;
        }
        let state = self.state.borrow();
        if !state.attached
            || state.disabled
            || state.phase == ContactPhase::Idle
            || state.operation != SurfaceOperation::Scrub
        {
            return None;
        }
        let distance = outside.abs();
        let speed = (100.0 + 9.0 * distance).min(2000.0);
        let velocity = if outside == 0.0 {
            0.0
        } else if outside < 0.0 {
            -speed
        } else {
            speed
        };
        Some(RulerSample {
            position,
            delta: velocity * elapsed.min(0.05),
            active: outside != 0.0,
            snap: state.phase == ContactPhase::Pressed,
        })
    }

    pub(crate) fn wheel(
        &self,
        delta: gpui::ScrollDelta,
        mods: Modifiers,
        arrange: bool,
        cx: &App,
    ) -> Option<Navigation> {
        if !self.valid(cx) {
            return None;
        }
        let state = self.state.borrow();
        if !state.attached || state.disabled {
            return None;
        }
        let (dx, dy) = match delta {
            gpui::ScrollDelta::Pixels(p) => (f64::from(p.x), f64::from(p.y)),
            gpui::ScrollDelta::Lines(p) => (f64::from(p.x) * 40.0, f64::from(p.y) * 40.0),
        };
        if !dx.is_finite() || !dy.is_finite() {
            return None;
        }
        if mods.control || mods.platform {
            return Some(Navigation {
                kind: NavigationKind::ZoomX,
                x: 0.0,
                y: 0.0,
                scale: 1.0015,
                exponent: dy,
            });
        }
        if !arrange && mods.alt {
            return Some(Navigation {
                kind: NavigationKind::ZoomY,
                x: 0.0,
                y: 0.0,
                scale: 1.0015,
                exponent: dy,
            });
        }
        if mods.shift {
            return Some(Navigation {
                kind: NavigationKind::Pan,
                x: -if dx != 0.0 { dx } else { dy },
                y: 0.0,
                scale: 1.0,
                exponent: 0.0,
            });
        }
        if arrange && dx == 0.0 {
            return None;
        }
        Some(Navigation {
            kind: NavigationKind::Pan,
            x: -dx,
            y: if arrange { 0.0 } else { -dy },
            scale: 1.0,
            exponent: 0.0,
        })
    }

    pub(crate) fn pinch(&self, scale: f64, cx: &App) -> Option<Navigation> {
        if !self.valid(cx) || !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        let state = self.state.borrow();
        if !state.attached || state.disabled {
            return None;
        }
        Some(Navigation {
            kind: NavigationKind::ZoomX,
            x: 0.0,
            y: 0.0,
            scale,
            exponent: 1.0,
        })
    }
}

#[derive(IntoElement)]
pub(crate) struct Surface {
    editor: Entity<Editor>,
    key: String,
    label: String,
    threshold: f64,
    draw: DrawCallback,
    cancel: CancelCallback,
    command_mode: String,
    command: Option<SurfaceCommandCallback>,
}

fn surface_authority(ed: &Editor) -> UiAuthority {
    UiAuthority::new(
        ed.project().project_id.clone(),
        ed.document_generation,
        format!(
            "{}:{}:{:?}",
            ed.revision(),
            ed.session.track,
            ed.integrations.selected_clip
        ),
    )
}

pub(crate) fn surface(
    editor: Entity<Editor>,
    key: impl Into<String>,
    label: impl Into<String>,
    threshold: f64,
    draw: impl Fn(Input) -> AnyElement + 'static,
    cancel: impl Fn(&str, &mut Window, &mut App) + 'static,
) -> Surface {
    Surface {
        editor,
        key: key.into(),
        label: label.into(),
        threshold,
        draw: Rc::new(draw),
        cancel: Rc::new(cancel),
        command_mode: String::new(),
        command: None,
    }
}

impl Surface {
    pub(crate) fn commands(
        mut self,
        mode: &str,
        callback: impl Fn(SurfaceCommand, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.command_mode = mode.into();
        self.command = Some(Rc::new(callback));
        self
    }
}

struct SurfaceHost {
    input: Input,
    draw: DrawCallback,
    focus: FocusHandle,
    _window_sub: Option<gpui::Subscription>,
    _blur_sub: Option<gpui::Subscription>,
    surface_key: (EntityId, String),
    app: gpui::AsyncApp,
    window: gpui::AnyWindowHandle,
}

impl Drop for SurfaceHost {
    fn drop(&mut self) {
        let input = self.input.clone();
        let surface_key = self.surface_key.clone();
        let window_handle = self.window;
        input.state.borrow_mut().attached = false;
        let _ = input.reset_local_state();
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    if let Some(registry) = cx.try_global::<Surfaces>()
                        && registry
                            .registry
                            .get(&surface_key)
                            .is_some_and(|(_, current)| current.owner == input.owner)
                    {
                        cx.global_mut::<Surfaces>().registry.remove(&surface_key);
                    }
                    let editor = input.editor_id();
                    let owned = cx
                        .try_global::<Contacts>()
                        .and_then(|contacts| contacts.active.get(&editor))
                        .is_some_and(|contact| contact.owner == input.owner);
                    if !owned {
                        return;
                    }
                    let mut contact = cx
                        .global_mut::<Contacts>()
                        .active
                        .remove(&editor)
                        .expect("owned editor contact");
                    if let Some(capture) = contact.capture.take() {
                        capture.release_deferred(cx);
                    }
                    let _ = window_handle
                        .update(cx, |_, window, cx| (contact.cancel)(pointer_label(contact.pointer), window, cx));
                });
            })
            .detach();
    }
}

impl Render for SurfaceHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.input.state.borrow();
        let label = state.label.clone();
        let disabled = state.disabled;
        drop(state);

        let input = self.input.clone();
        let child = (self.draw)(self.input.clone());
        div()
            .id(ElementId::from(SharedString::from(format!(
                "surface-{}",
                self.surface_key.1
            ))))
            .size_full()
            .overflow_hidden()
            .track_focus(&self.focus)
            .role(gpui::Role::Group)
            .aria_label(label)
            .when(!disabled, |el| el.tab_index(0).tab_stop(false))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.is_held || !input.valid_ongoing(cx) {
                    return;
                }
                let state = input.state.borrow();
                if !state.attached || state.disabled {
                    return;
                }
                let audio = state.command_mode.as_ref() == "audio";
                let active = state.phase != ContactPhase::Idle;
                drop(state);

                let ks = &event.keystroke;
                let secondary = ks.modifiers.control || ks.modifiers.platform;
                let key = ks.key.as_str();
                let cmd = if audio {
                    if (key.eq_ignore_ascii_case("delete") || key.eq_ignore_ascii_case("backspace"))
                        && !secondary
                    {
                        Some(if ks.modifiers.shift {
                            SurfaceCommand::RippleDelete
                        } else {
                            SurfaceCommand::Delete
                        })
                    } else if key.eq_ignore_ascii_case("i") && secondary {
                        Some(SurfaceCommand::Split)
                    } else if key.eq_ignore_ascii_case("a") && secondary {
                        Some(SurfaceCommand::SelectAll)
                    } else if key.eq_ignore_ascii_case("j") && secondary {
                        Some(SurfaceCommand::Join)
                    } else if key.eq_ignore_ascii_case("r") && !secondary && !ks.modifiers.alt {
                        Some(SurfaceCommand::RangeTool)
                    } else if key.eq_ignore_ascii_case("v") && !secondary && !ks.modifiers.alt {
                        Some(SurfaceCommand::SelectTool)
                    } else if key.eq_ignore_ascii_case("escape") {
                        Some(SurfaceCommand::ClearRange)
                    } else {
                        None
                    }
                } else {
                    None
                };

                if cmd.is_none() && !(key.eq_ignore_ascii_case("escape") && active) {
                    return;
                }
                input.cancel(window, cx);
                cx.stop_propagation();
                if let Some(cmd) = cmd {
                    input.proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).emitCommand(command_name(cmd).to_owned());
                    });
                    let target = input.target.borrow().clone();
                    if input.valid(cx)
                        && let Some(callback) = target.command
                    {
                        callback(cmd, window, cx);
                    }
                }
            })
            .child(child)
            .into_any_element()
    }
}

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = self.editor.read(cx);
        let authority = surface_authority(editor);
        let disabled = editor.is_modal_active();
        let editor_id = self.editor.entity_id();
        let surface_key = (editor_id, self.key.clone());
        let state_key = SharedString::from(format!("ui-surface-{editor_id:?}-{}", self.key));

        let host = window.use_keyed_state(state_key, cx, |window, cx| {
            let focus = cx.focus_handle();
            let target = Rc::new(RefCell::new(Target {
                editor: self.editor.downgrade(),
                editor_id,
                authority: authority.clone(),
                cancel: self.cancel.clone(),
                command: self.command.clone(),
            }));
            let state = Rc::new(RefCell::new(SurfaceState {
                threshold: self.threshold,
                disabled,
                label: self.label.clone().into(),
                command_mode: self.command_mode.clone().into(),
                attached: true,
                ..SurfaceState::default()
            }));
            let proto = cx.new(|_| {
                VerdantGestureSurface::new(VerdantGestureSurfaceProps {
                    label: self.label.clone(),
                    commandMode: self.command_mode.clone(),
                    disabled,
                    attached: true,
                    threshold: self.threshold,
                    authority: authority.key(),
                })
            });
            let owner = cx.entity_id();
            let input = Input {
                owner,
                focus: focus.clone(),
                state,
                target,
                proto,
            };
            let win_input = input.clone();
            let _window_sub = Some(cx.observe_window_activation(window, move |_, window, cx| {
                if !window.is_window_active() {
                    win_input.cancel(window, cx);
                }
            }));
            let blur_input = input.clone();
            let _blur_sub = Some(cx.on_blur(&focus, window, move |_, window, cx| {
                if blur_input.state.borrow().phase != ContactPhase::Idle {
                    blur_input.cancel(window, cx);
                }
            }));
            SurfaceHost {
                input,
                draw: self.draw.clone(),
                focus,
                _window_sub,
                _blur_sub,
                surface_key: surface_key.clone(),
                app: cx.to_async(),
                window: window.window_handle(),
            }
        });

        let auth_key = authority.key();
        let next_label = self.label.clone();
        let next_cmd_mode = self.command_mode.clone();
        let next_threshold = self.threshold;
        let input_for_registry = host.update(cx, |host, cx| {
            let should_cancel = {
                let state = host.input.state.borrow();
                state.phase != ContactPhase::Idle
                    && (authority != host.input.target.borrow().authority || disabled)
            };
            {
                let mut target = host.input.target.borrow_mut();
                target.editor = self.editor.downgrade();
                target.authority = authority;
                target.cancel = self.cancel;
                target.command = self.command;
            }
            {
                let mut state = host.input.state.borrow_mut();
                state.disabled = disabled;
                state.threshold = self.threshold;
                state.label = self.label.into();
                state.command_mode = self.command_mode.into();
                state.attached = true;
            }
            host.draw = self.draw;
            if should_cancel {
                let input = host.input.clone();
                let wh = window.window_handle();
                cx.defer(move |cx| {
                    let _ = wh.update(cx, |_, window, cx| input.cancel(window, cx));
                });
            }
            cx.notify();
            host.input.clone()
        });
        let props_changed = {
            let p = input_for_registry.proto.read(cx).projection();
            p.label() != next_label.as_str()
                || p.commandMode() != next_cmd_mode.as_str()
                || p.disabled() != disabled
                || !p.attached()
                || p.threshold().to_bits() != next_threshold.to_bits()
                || p.authority() != auth_key.as_str()
        };
        if props_changed {
            let next_props = VerdantGestureSurfaceProps {
                label: next_label,
                commandMode: next_cmd_mode,
                disabled,
                attached: true,
                threshold: next_threshold,
                authority: auth_key,
            };
            input_for_registry.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.set_props(next_props, cx);
            });
        }

        if cx.try_global::<Surfaces>().is_none() {
            cx.set_global(Surfaces::default());
        }
        cx.global_mut::<Surfaces>()
            .registry
            .insert(surface_key, (window.window_handle(), input_for_registry));

        host
    }
}

/// Physical pointer + touch transport wiring into an [`Input`] contact controller.
pub(crate) fn install_pointer_input(
    input: &Input,
    bounds: Bounds<Pixels>,
    hitbox: &Hitbox,
    window: &mut Window,
    callback: impl Fn(Sample, &mut Window, &mut App) -> bool + 'static,
) {
    let callback = Rc::new(callback);

    // Mouse Down (Bubble)
    {
        let (gate, hit, send) = (input.clone(), hitbox.clone(), callback.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !hit.is_hovered(window) {
                return;
            }
            if !crate::host_pointer::contains_window_point(
                window,
                (f64::from(event.position.x), f64::from(event.position.y)),
            ) {
                return;
            }
            let p = event.position - bounds.origin;
            let mut sample = Sample {
                phase: PointerPhase::Begin,
                pointer: PointerId::Mouse,
                x: f64::from(p.x),
                y: f64::from(p.y),
                position: event.position,
                modifiers: event.modifiers,
                clicks: event.click_count,
            };
            if event.button == MouseButton::Right {
                if gate.activate(window, cx) {
                    sample.phase = PointerPhase::Context;
                    send(sample, window, cx);
                    cx.stop_propagation();
                }
            } else if event.button == MouseButton::Left
                && window.captured_hitbox().is_none()
                && gate.begin(sample.pointer, sample.x, sample.y, window, cx)
            {
                if send(sample, window, cx) {
                    gate.capture(hit.id, window, cx);
                } else {
                    gate.cancel(window, cx);
                }
                cx.stop_propagation();
            }
        });
    }

    // Mouse Move (Capture)
    {
        let (gate, send) = (input.clone(), callback.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            if !gate
                .contact(window, cx)
                .is_some_and(|contact| contact.pointer == PointerId::Mouse)
            {
                return;
            }
            if event.pressed_button != Some(MouseButton::Left) || !gate.owns_mouse_capture(window, cx) {
                gate.cancel_pointer(PointerId::Mouse, window, cx);
                return;
            }
            if !crate::host_pointer::contains_window_point(
                window,
                (f64::from(event.position.x), f64::from(event.position.y)),
            ) {
                gate.cancel_pointer(PointerId::Mouse, window, cx);
                return;
            }
            let p = event.position - bounds.origin;
            let sample = Sample {
                phase: PointerPhase::Sample,
                pointer: PointerId::Mouse,
                x: f64::from(p.x),
                y: f64::from(p.y),
                position: event.position,
                modifiers: event.modifiers,
                clicks: 1,
            };
            if gate.sample(sample.pointer, sample.x, sample.y, window, cx) {
                send(sample, window, cx);
            }
        });
    }

    // Mouse Up (Capture)
    {
        let (gate, send) = (input.clone(), callback.clone());
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            if !gate
                .contact(window, cx)
                .is_some_and(|contact| contact.pointer == PointerId::Mouse)
            {
                return;
            }
            if !gate.owns_mouse_capture(window, cx) {
                gate.cancel_pointer(PointerId::Mouse, window, cx);
                return;
            }
            if !crate::host_pointer::contains_window_point(
                window,
                (f64::from(event.position.x), f64::from(event.position.y)),
            ) {
                gate.cancel_pointer(PointerId::Mouse, window, cx);
                return;
            }
            let p = event.position - bounds.origin;
            let mut sample = Sample {
                phase: PointerPhase::Sample,
                pointer: PointerId::Mouse,
                x: f64::from(p.x),
                y: f64::from(p.y),
                position: event.position,
                modifiers: event.modifiers,
                clicks: 1,
            };
            if gate.sample(sample.pointer, sample.x, sample.y, window, cx) {
                send(sample, window, cx);
            }
            if gate.finish(sample.pointer, sample.x, sample.y, window, cx) {
                sample.phase = PointerPhase::Finish;
                send(sample, window, cx);
            }
        });
    }

    // Mouse Exit (Capture)
    {
        let gate = input.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture {
                gate.cancel_pointer(PointerId::Mouse, window, cx);
            }
        });
    }

    // Touch Arena (Bubble on Start, Capture on Move/End/Cancel)
    {
        let (gate, hit, send) = (input.clone(), hitbox.clone(), callback);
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
            let pointer = PointerId::Touch(0);
            if event.phase == TouchPhase::Started {
                if window.default_prevented()
                    || window.captured_hitbox().is_some()
                    || !hit.is_hovered_at(event.position, window)
                {
                    return;
                }
            } else if !gate.owns_touch(touch_id, window, cx) {
                return;
            }
            if !crate::host_pointer::contains_window_point(
                window,
                (f64::from(event.position.x), f64::from(event.position.y)),
            ) {
                gate.cancel_pointer(pointer, window, cx);
                return;
            }
            let p = event.position - bounds.origin;
            let mut sample = Sample {
                phase: PointerPhase::Sample,
                pointer,
                x: f64::from(p.x),
                y: f64::from(p.y),
                position: event.position,
                modifiers: Modifiers::default(),
                clicks: 1,
            };
            match event.phase {
                TouchPhase::Started => {
                    if !gate.begin(pointer, sample.x, sample.y, window, cx) {
                        return;
                    }
                    gate.set_touch_token(touch_id, event.position, window, cx);
                    sample.phase = PointerPhase::Begin;
                    if send(sample, window, cx) {
                        gate.capture(hit.id, window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    } else {
                        gate.cancel(window, cx);
                    }
                }
                TouchPhase::Moved => {
                    window.prevent_default();
                    cx.stop_propagation();
                    if gate.sample(pointer, sample.x, sample.y, window, cx) {
                        send(sample, window, cx);
                    }
                }
                TouchPhase::Ended => {
                    window.prevent_default();
                    cx.stop_propagation();
                    if gate.sample(pointer, sample.x, sample.y, window, cx) {
                        send(sample, window, cx);
                    }
                    if gate.finish(pointer, sample.x, sample.y, window, cx) {
                        sample.phase = PointerPhase::Finish;
                        send(sample, window, cx);
                    }
                }
                TouchPhase::Cancelled => {
                    gate.cancel_pointer(pointer, window, cx);
                    cx.stop_propagation();
                }
            }
        });
    }
}

/// Restores application canvas focus after a toolbar command.
pub(crate) fn focus_commands(mode: &str, window: &mut Window, cx: &mut App) -> bool {
    let target = cx.try_global::<Surfaces>().and_then(|surfaces| {
        surfaces
            .registry
            .values()
            .find(|(host, input)| {
                *host == window.window_handle()
                    && input.state.borrow().attached
                    && input.state.borrow().command_mode.as_ref() == mode
                    && input.target.borrow().command.is_some()
            })
            .map(|(_, input)| input.clone())
    });
    target.is_some_and(|input| input.activate(window, cx))
}

/// Toolbar or keyboard zoom sharing exact surface navigation scale & authority.
pub(crate) fn zoom(
    editor: &mut Editor,
    arrange: bool,
    zoom_in: bool,
    window: &mut Window,
    cx: &mut Context<Editor>,
) {
    if editor.is_modal_active() {
        return;
    }
    let keys = if arrange {
        ["arrangement", "ruler-true"]
    } else {
        ["piano-roll", "ruler-false"]
    };
    let input = cx.try_global::<Surfaces>().and_then(|surfaces| {
        keys.iter().find_map(|key| {
            surfaces
                .registry
                .get(&(cx.entity_id(), (*key).to_owned()))
                .filter(|(host, _)| *host == window.window_handle())
                .map(|(_, input)| input.clone())
        })
    });
    let Some(input) = input else {
        return;
    };
    if !input.authority_matches(editor) {
        return;
    }
    let nav = Navigation {
        kind: NavigationKind::ZoomX,
        x: 0.0,
        y: 0.0,
        scale: if zoom_in { 1.25 } else { 0.8 },
        exponent: 1.0,
    };
    let viewport = if arrange {
        &mut editor.arrange
    } else {
        &mut editor.session.viewport
    };
    if nav.apply(viewport, (viewport.width * 0.5, viewport.height * 0.5)) {
        editor.notify_viewport(
            if arrange {
                crate::clock::Space::Arrange
            } else {
                crate::clock::Space::Editor
            },
            cx,
        );
    }
}

/// Retires an active contact synchronously when `Editor` cancels from domain code.
pub(crate) fn cancel_from_editor(editor: EntityId, window: &mut Window, cx: &mut App) {
    let input = cx
        .try_global::<Contacts>()
        .and_then(|c| c.active.get(&editor))
        .filter(|contact| contact.window == window.window_handle())
        .map(|contact| contact.input.clone());
    if let Some(input) = input {
        input.reset_local_state();
        input.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).cancel("editor-cancel".to_owned());
        });
        input.clear(window, cx);
    }
}

pub(crate) fn cancel_from_editor_deferred(editor: EntityId, cx: &mut App) {
    let entry = cx
        .try_global::<Contacts>()
        .and_then(|c| c.active.get(&editor))
        .map(|c| (c.owner, c.generation, c.window, c.input.clone()));
    if let Some((owner, generation, handle, input)) = entry {
        cx.defer(move |cx| {
            let current = cx
                .try_global::<Contacts>()
                .and_then(|c| c.active.get(&editor))
                .is_some_and(|c| c.owner == owner && c.generation == generation);
            if !current {
                return;
            }
            if handle
                .update(cx, |_, window, cx| {
                    input.reset_local_state();
                    input.proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).cancel("editor-cancel-deferred".to_owned());
                    });
                    input.clear(window, cx);
                })
                .is_err()
            {
                let current = cx
                    .try_global::<Contacts>()
                    .and_then(|contacts| contacts.active.get(&editor))
                    .is_some_and(|contact| contact.owner == owner && contact.generation == generation);
                if current {
                    cx.global_mut::<Contacts>().active.remove(&editor);
                }
            }
        });
    }
}
