//! Native GPUI collection (menus, listboxes, virtualized tables, track lists)
//! replacing `proto_collection.rs` with typed props, events, and scroll binding.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};

use gpui::{
    App, AppContext as _, Bounds, ElementId, Entity, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, Pixels, Point, RenderOnce, Role, SharedString, UniformListScrollHandle, Window,
    canvas, div, prelude::*,
};
use proto_ui_gpui_support::ActionOutcome;
use verdant_collection_control::{
    VerdantCollectionControl, VerdantCollectionControlActions, VerdantCollectionControlProps,
    VerdantCollectionControlSignal as Signal,
};
#[cfg(test)]
use gpui::ScrollHandle;

use super::{
    UiAuthority,
    scroll::{Engine, EngineBinding},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CollectionMode {
    Menu,
    ListBox,
    FilterList,
    Table,
    TrackList,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CollectionOrientation {
    Vertical,
    Horizontal,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CollectionProps {
    pub mode: CollectionMode,
    pub label: SharedString,
    pub description: SharedString,
    pub cursor: usize,
    pub count: usize,
    pub orientation: CollectionOrientation,
    pub auto_focus: bool,
    pub disabled: bool,
    pub expanded: Option<usize>,
    pub interactive: Vec<bool>,
    pub authority: UiAuthority,
}

impl Default for CollectionProps {
    fn default() -> Self {
        Self {
            mode: CollectionMode::ListBox,
            label: SharedString::default(),
            description: SharedString::default(),
            cursor: 0,
            count: 0,
            orientation: CollectionOrientation::Vertical,
            auto_focus: false,
            disabled: false,
            expanded: None,
            interactive: Vec::new(),
            authority: UiAuthority::default(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum CollectionEvent {
    Select { index: usize, extend: bool },
    Activate { index: usize, extend: bool },
    Selection { index: usize, selected: bool },
    Expand { index: Option<usize>, cursor: usize },
    Context { index: usize, position: Option<Point<Pixels>>, keyboard: bool },
    Command { key: SharedString, shift: bool, command: bool },
    Close,
    Reveal { index: usize },
}

pub(crate) type Draw = Rc<
    dyn Fn(&CollectionHandle, &FocusHandle, Option<EngineBinding>, &mut Window, &mut App) -> gpui::AnyElement,
>;
pub(crate) type Sink = Rc<dyn Fn(CollectionEvent, &mut Window, &mut App)>;
type KeyFallback = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

fn mode_str(mode: CollectionMode) -> &'static str {
    match mode {
        CollectionMode::Menu => "menu",
        CollectionMode::ListBox => "listbox",
        CollectionMode::FilterList => "filter-list",
        CollectionMode::Table => "table",
        CollectionMode::TrackList => "track-list",
    }
}

fn orientation_str(orientation: CollectionOrientation) -> &'static str {
    match orientation {
        CollectionOrientation::Vertical => "vertical",
        CollectionOrientation::Horizontal => "horizontal",
    }
}

fn to_proto_props(props: &CollectionProps) -> VerdantCollectionControlProps {
    VerdantCollectionControlProps {
        mode: mode_str(props.mode).to_owned(),
        orientation: orientation_str(props.orientation).to_owned(),
        label: props.label.to_string(),
        propCursor: props.cursor as f64,
        count: props.count as f64,
        disabled: props.disabled,
        hasExpanded: props.expanded.is_some(),
        expandedIndex: props.expanded.unwrap_or(0) as f64,
        authority: props.authority.key(),
    }
}

#[derive(Clone)]
pub(crate) struct CollectionHandle {
    state: gpui::WeakEntity<CollectionState>,
    emitter: gpui::EntityId,
}

impl CollectionHandle {
    fn current<'a>(&self, cx: &'a App) -> Option<&'a CollectionState> {
        let state = self.state.upgrade()?.read(cx);
        (state.control.proto.entity_id() == self.emitter).then_some(state)
    }

    fn input<'a>(
        &self,
        authority: Option<&UiAuthority>,
        index: Option<usize>,
        window: &Window,
        cx: &'a App,
    ) -> Option<&'a CollectionState> {
        let state = self.current(cx)?;
        let props = &state.props;
        (state.window == window.window_handle()
            && !props.disabled
            && authority.is_none_or(|expected| *expected == props.authority)
            && index.is_none_or(|i| i < props.count))
            .then_some(state)
    }

    fn dispatch(
        &self,
        authority: &UiAuthority,
        index: Option<usize>,
        window: &Window,
        cx: &mut App,
        send: impl FnOnce(&mut VerdantCollectionControlActions<'_, '_>, String) -> ActionOutcome,
    ) {
        let Some(state) = self.input(Some(authority), index, window, cx) else { return };
        let proto = state.control.proto.clone();
        proto.update(cx, |ctrl, cx| {
            let _ = send(&mut ctrl.actions(cx), authority.key());
        });
    }

    pub(crate) fn cursor(&self, cx: &App) -> usize {
        self.current(cx).map_or(0, |state| state.cursor(cx))
    }

    pub(crate) fn bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        self.current(cx)?.bounds.get()
    }

    pub(crate) fn focus_self(&self, window: &mut Window, cx: &mut App) {
        if let Some(state) = self.input(None, None, window, cx) {
            let focus = state.focus.clone();
            window.focus(&focus, cx);
        }
    }

    pub(crate) fn choose(
        &self,
        index: usize,
        extend: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.dispatch(authority, Some(index), window, cx, |a, key| a.choose(index as f64, extend, key));
    }

    pub(crate) fn select_and_focus(
        &self,
        index: usize,
        extend: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(state) = self.input(Some(authority), Some(index), window, cx) else { return };
        let focus = state.focus.clone();
        window.focus(&focus, cx);
        self.select(index, extend, authority, window, cx);
    }

    pub(crate) fn reconcile(&self, cx: &mut App) {
        let Some(state) = self.current(cx) else { return };
        let proto = state.control.proto.clone();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).reconcile();
        });
    }

    pub(crate) fn select(
        &self,
        index: usize,
        extend: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.dispatch(authority, Some(index), window, cx, |a, key| a.select(index as f64, extend, key, false));
    }

    pub(crate) fn choose_selection(
        &self,
        index: usize,
        selected: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.dispatch(authority, Some(index), window, cx, |a, key| a.chooseSelection(index as f64, selected, key));
    }

    pub(crate) fn authority(&self, cx: &App) -> Option<UiAuthority> {
        Some(self.current(cx)?.props.authority.clone())
    }

    pub(crate) fn expanded(&self, cx: &App) -> Option<usize> {
        self.current(cx)?.props.expanded
    }

    pub(crate) fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.current(cx).is_some_and(|s| s.window == window.window_handle() && s.focus.is_focused(window))
    }

    pub(crate) fn expand(
        &self,
        index: Option<usize>,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.dispatch(authority, index, window, cx, |a, key| a.expand(index.is_some(), index.unwrap_or(0) as f64, key));
    }

    pub(crate) fn dismiss(&self, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        self.dispatch(authority, None, window, cx, |a, key| a.dismiss(key));
    }

    pub(crate) fn context_at(
        &self,
        index: usize,
        position: Option<Point<Pixels>>,
        keyboard: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(state) = self.input(Some(authority), Some(index), window, cx) else { return };
        // The source owns the request. Only the native anchor is absent from its payload.
        state.control.anchors.borrow_mut().push_back((index, keyboard, position));
        let proto = state.control.proto.clone();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).contextAt(index as f64, keyboard, authority.key());
        });
    }

    pub(crate) fn choose_current(&self, extend: bool, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        self.choose(self.cursor(cx), extend, authority, window, cx);
    }

    // Text-field navigation arrives after the field has already consumed the native key.
    pub(crate) fn filter_key_str(
        &self,
        key: &str,
        shift: bool,
        cmd: bool,
        from_filter: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let Some(state) = self.input(Some(authority), None, window, cx) else { return false };
        if cmd && key.eq_ignore_ascii_case("f") {
            self.dispatch(authority, None, window, cx, |a, auth| a.command("focus-filter".into(), shift, cmd, auth));
        } else if key.eq_ignore_ascii_case("escape") {
            self.dismiss(authority, window, cx);
        } else {
            let count = state.props.count;
            let cur = state.cursor(cx);
            if cur >= count { return false; }
            if from_filter && key.eq_ignore_ascii_case("enter") {
                self.dispatch(authority, Some(cur), window, cx, |a, auth| a.activate(cur as f64, shift, auth));
            } else {
                let next = match key.to_ascii_lowercase().as_str() {
                    "arrowdown" | "down" => (cur + 1).min(count - 1),
                    "arrowup" | "up" => cur.saturating_sub(1),
                    "pagedown" => (cur + 20).min(count - 1),
                    "pageup" => cur.saturating_sub(20),
                    "home" if !from_filter => 0,
                    "end" if !from_filter => count - 1,
                    _ => return false,
                };
                self.dispatch(authority, Some(next), window, cx, |a, auth| a.select(next as f64, shift, auth, true));
            }
        }
        true
    }

    pub(crate) fn filter_key(
        &self,
        event: &KeyDownEvent,
        composing: bool,
        from_filter: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if composing || window.default_prevented() { return false; }
        let mods = event.keystroke.modifiers;
        if !self.filter_key_str(
            event.keystroke.key.as_str(), mods.shift, mods.control || mods.platform,
            from_filter, authority, window, cx,
        ) {
            return false;
        }
        window.prevent_default();
        cx.stop_propagation();
        true
    }

    pub(crate) fn handle_key(
        &self,
        origin_index: Option<usize>,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if window.default_prevented() { return false; }
        let Some(state) = self.input(None, origin_index, window, cx) else { return false };
        let props = &state.props;
        let authority = props.authority.clone();
        let mods = event.keystroke.modifiers;
        let cmd = mods.control || mods.platform;
        let shift = mods.shift;
        let key = event.keystroke.key.as_str();
        let command = match key {
            "up" if cmd => Some("ArrowUp"),
            "down" if cmd => Some("ArrowDown"),
            "left" if cmd => Some("ArrowLeft"),
            "right" if cmd => Some("ArrowRight"),
            "tab" if props.mode == CollectionMode::Table => Some("Tab"),
            "delete" if props.mode == CollectionMode::Table => Some("Delete"),
            "backspace" if props.mode == CollectionMode::Table => Some("Backspace"),
            _ => None,
        };
        if let Some(name) = command {
            self.dispatch(&authority, None, window, cx, |a, auth| a.command(name.into(), shift, cmd, auth));
        } else if key == "escape" && props.mode != CollectionMode::Table {
            self.dismiss(&authority, window, cx);
        } else {
            let cur = origin_index.unwrap_or_else(|| state.cursor(cx));
            if cur >= props.count { return false; }
            let menu = props.mode == CollectionMode::Menu;
            if key == "contextmenu" || (key == "f10" && shift) {
                self.context_at(cur, state.bounds.get().map(|b| b.center()), true, &authority, window, cx);
            } else if matches!(key, "enter" | "space") {
                self.dispatch(&authority, Some(cur), window, cx, |a, auth| a.activate(cur as f64, shift, auth));
            } else if menu && key == "right" && is_interactive(cur, &props.interactive, props.count) {
                self.expand(Some(cur), &authority, window, cx);
            } else if menu && key == "left" && props.expanded.is_some() {
                self.expand(None, &authority, window, cx);
            } else {
                let horizontal = props.orientation == CollectionOrientation::Horizontal;
                let step = page_step(&state.engine, props.count);
                let Some(next) = step_interactive(cur, key, horizontal, &props.interactive, props.count, step) else {
                    return false;
                };
                self.dispatch(&authority, Some(next), window, cx, |a, auth| a.select(next as f64, shift, auth, true));
            }
        }
        window.prevent_default();
        cx.stop_propagation();
        true
    }

    pub(crate) fn reveal_item(&self, index: usize, window: &mut Window, cx: &App) {
        let Some(state) = self.input(None, Some(index), window, cx) else { return };
        if state.control.pending_reveal.replace(Some(index)).is_some() { return; }
        let handle = self.clone();
        window.on_next_frame(move |window, cx| {
            let Some(state) = handle.input(None, None, window, cx) else { return };
            let Some(index) = state.control.pending_reveal.take() else { return };
            let Some(engine) = &state.engine else { return };
            if state.cursor(cx) == index {
                let horizontal = state.props.orientation == CollectionOrientation::Horizontal;
                super::scroll::reveal_measured_item(&engine.handle(cx), index, horizontal, window);
            }
        });
    }
}

fn page_step(engine: &Option<Engine>, count: usize) -> usize {
    if let Some(Engine::Uniform(scroll)) = engine {
        let s = scroll.0.borrow();
        if let Some(size) = s.last_item_size {
            let viewport_h = f32::from(s.base_handle.bounds().size.height);
            let row_height = f32::from(size.contents.height) / count.max(1) as f32;
            if viewport_h > 0.0 && row_height > 0.0 {
                return (viewport_h / row_height).floor().max(1.0) as usize;
            }
        }
    }
    20
}

fn is_interactive(index: usize, interactive: &[bool], count: usize) -> bool {
    interactive.len() != count || interactive.get(index).copied().unwrap_or(true)
}

fn step_interactive(
    cur: usize,
    key: &str,
    horiz: bool,
    interactive: &[bool],
    count: usize,
    page_step: usize,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let step = page_step.max(1);
    let ok = |i: usize| is_interactive(i, interactive, count);
    match key {
        "down" if !horiz => ((cur + 1)..count).find(|&i| ok(i)),
        "up" if !horiz => (0..cur).rev().find(|&i| ok(i)),
        "right" if horiz => ((cur + 1)..count).find(|&i| ok(i)),
        "left" if horiz => (0..cur).rev().find(|&i| ok(i)),
        "pagedown" => {
            let target = (cur + step).min(count - 1);
            (target..count).find(|&i| ok(i)).or_else(|| ((cur + 1)..target).rev().find(|&i| ok(i)))
        }
        "pageup" => {
            let target = cur.saturating_sub(step);
            (0..=target).rev().find(|&i| ok(i)).or_else(|| ((target + 1)..cur).find(|&i| ok(i)))
        }
        "home" => (0..count).find(|&i| ok(i)),
        "end" => (0..count).rev().find(|&i| ok(i)),
        _ => None,
    }
}

#[cfg(test)]
#[derive(Default)]
struct TestCollectionRegistry(
    std::collections::HashMap<(gpui::WindowId, String), (CollectionHandle, Option<ScrollHandle>)>,
);

#[cfg(test)]
impl gpui::Global for TestCollectionRegistry {}

#[cfg(test)]
pub(crate) fn test_collection_handle(window: &Window, label: &str, cx: &App) -> Option<CollectionHandle> {
    cx.try_global::<TestCollectionRegistry>()
        .and_then(|g| g.0.get(&(window.window_handle().window_id(), label.to_owned())).map(|(h, _)| h.clone()))
}

#[cfg(test)]
pub(crate) fn test_collection_scroll(window: &Window, label: &str, cx: &App) -> Option<ScrollHandle> {
    cx.try_global::<TestCollectionRegistry>()
        .and_then(|g| g.0.get(&(window.window_handle().window_id(), label.to_owned())).and_then(|(_, s)| s.clone()))
}

// The source omits authority on most signals. Replacing both the emitter and its
// subscription on a policy change retires queued work even across A → B → A.
struct CollectionControl {
    proto: Entity<VerdantCollectionControl>,
    pending_reveal: Cell<Option<usize>>,
    anchors: RefCell<VecDeque<(usize, bool, Option<Point<Pixels>>)>>,
    _signals: gpui::Subscription,
    _projection: gpui::Subscription,
}

impl CollectionControl {
    fn new(
        props: &CollectionProps,
        window: &mut Window,
        cx: &mut gpui::Context<CollectionState>,
    ) -> Self {
        let proto = cx.new(|_| VerdantCollectionControl::new(to_proto_props(props)));
        let owner = cx.weak_entity();
        // Subscribe through the window so the sink can read this same collection
        // or reconcile a rejected selection without reentering a GPUI update.
        let signals = window.subscribe(&proto, cx, move |emitter, signal: &Signal, window, cx| {
            let Some(owner) = owner.upgrade() else { return };
            let state = owner.read(cx);
            if state.control.proto.entity_id() != emitter.entity_id() || state.props.disabled {
                return;
            }
            let event = match signal {
                Signal::selected(e) => CollectionEvent::Select { index: e.index as usize, extend: e.extend },
                Signal::activated(e) => CollectionEvent::Activate { index: e.index as usize, extend: e.extend },
                Signal::selectionChanged(e) => CollectionEvent::Selection { index: e.index as usize, selected: e.selected },
                Signal::expanded(e) => CollectionEvent::Expand {
                    index: e.hasIndex.then_some(e.index as usize),
                    cursor: e.cursor as usize,
                },
                Signal::contextRequested(e) => {
                    let index = e.index as usize;
                    let mut anchors = state.control.anchors.borrow_mut();
                    let Some(slot) = anchors.iter().position(|&(i, keyboard, _)| i == index && keyboard == e.keyboard) else {
                        return;
                    };
                    let (_, _, position) = anchors.remove(slot).unwrap();
                    CollectionEvent::Context { index, position, keyboard: e.keyboard }
                }
                Signal::commandRequested(e) => CollectionEvent::Command {
                    key: e.key.clone().into(), shift: e.shift, command: e.command,
                },
                Signal::closed(e) => {
                    if e.authority != state.props.authority.key() { return; }
                    CollectionEvent::Close
                }
                Signal::revealed(e) => CollectionEvent::Reveal { index: e.index as usize },
            };
            let sink = state.sink.clone();
            sink(event, window, cx);
        });
        let projection = cx.observe(&proto, |state, emitter, cx| {
            if state.control.proto.entity_id() == emitter.entity_id() {
                cx.notify();
            }
        });
        Self {
            proto,
            pending_reveal: Cell::new(None),
            anchors: RefCell::default(),
            _signals: signals,
            _projection: projection,
        }
    }
}

struct CollectionState {
    window: gpui::AnyWindowHandle,
    focus: FocusHandle,
    props: CollectionProps,
    sink: Sink,
    bounds: Cell<Option<Bounds<Pixels>>>,
    engine: Option<Engine>,
    control: CollectionControl,
}

impl CollectionState {
    fn cursor(&self, cx: &App) -> usize {
        self.control.proto.read(cx).projection().cursor() as usize
    }

    fn same_policy(&self, next: &CollectionProps) -> bool {
        let props = &self.props;
        props.authority == next.authority
            && props.mode == next.mode
            && props.orientation == next.orientation
            && props.count == next.count
            && props.disabled == next.disabled
            && props.interactive == next.interactive
            && props.expanded == next.expanded
    }
}

impl Focusable for CollectionState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

#[derive(IntoElement)]
pub(crate) struct Collection {
    id: ElementId,
    props: CollectionProps,
    draw: Draw,
    sink: Sink,
    engine: Option<Engine>,
    fallback: Option<KeyFallback>,
}

pub(crate) fn collection(
    id: impl Into<ElementId>,
    props: CollectionProps,
    draw: Draw,
    sink: Sink,
) -> Collection {
    Collection {
        id: id.into(),
        props,
        draw,
        sink,
        engine: None,
        fallback: None,
    }
}

impl Collection {
    pub(crate) fn scroll_engine(mut self, engine: Engine) -> Self {
        self.engine = Some(engine);
        self
    }

    pub(crate) fn unhandled_key(mut self, fallback: KeyFallback) -> Self {
        self.fallback = Some(fallback);
        self
    }
}

pub(crate) fn key(
    handle: &CollectionHandle,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    handle.handle_key(None, event, window, cx);
}

pub(crate) fn key_at(
    handle: &CollectionHandle,
    index: usize,
    authority: &UiAuthority,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if handle.input(Some(authority), Some(index), window, cx).is_some() {
        handle.handle_key(Some(index), event, window, cx);
    }
}

struct UniformReveal {
    index: usize,
    authority: UiAuthority,
    count: usize,
    scroll: UniformListScrollHandle,
    pending: bool,
}

pub(crate) fn reveal_uniform_item(
    key: &'static str,
    index: usize,
    authority: &UiAuthority,
    count: usize,
    scroll: &UniformListScrollHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let remembered = window.use_keyed_state(key, cx, |_, _| None::<UniformReveal>);
    let schedule = remembered.update(cx, |last, _| {
        if let Some(previous) = last {
            if previous.index == index && previous.authority == *authority && previous.count == count
                && Rc::ptr_eq(&previous.scroll.0, &scroll.0)
            {
                return false;
            }
            previous.index = index;
            previous.authority = authority.clone();
            previous.count = count;
            previous.scroll = scroll.clone();
            if previous.pending || index >= count { return false; }
            previous.pending = true;
        } else {
            *last = Some(UniformReveal {
                index, authority: authority.clone(), count, scroll: scroll.clone(), pending: index < count,
            });
        }
        index < count
    });
    if !schedule { return; }
    let owner = remembered.downgrade();
    window.on_next_frame(move |window, cx| {
        let Some(owner) = owner.upgrade() else { return };
        let Some((index, count, scroll)) = owner.update(cx, |last, _| {
            let request = last.as_mut()?;
            request.pending = false;
            (request.index < request.count).then(|| (request.index, request.count, request.scroll.clone()))
        }) else { return };
        let (handle, target) = {
            let s = scroll.0.borrow();
            let Some(size) = s.last_item_size else {
                return;
            };
            let viewport = s.base_handle.bounds();
            let mut offset = s.base_handle.offset();
            let row_height = size.contents.height / count as f32;
            let physical_index = if s.y_flipped {
                count - index - 1
            } else {
                index
            };
            let start = viewport.top() + offset.y + row_height * physical_index as f32;
            let end = start + row_height;
            if start < viewport.top() {
                offset.y += viewport.top() - start;
            } else if end > viewport.bottom() {
                offset.y -= end - viewport.bottom();
            }
            (s.base_handle.clone(), offset)
        };
        super::scroll::set_scroll_offset(&handle, target, window);
    });
}

impl RenderOnce for Collection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let control = CollectionControl::new(&self.props, window, cx);
            if self.props.auto_focus {
                let source = CollectionHandle { state: cx.weak_entity(), emitter: control.proto.entity_id() };
                window.defer(cx, move |window, cx| source.focus_self(window, cx));
            }
            CollectionState {
                window: window.window_handle(),
                focus: cx.focus_handle(),
                props: self.props.clone(),
                sink: self.sink.clone(),
                bounds: Cell::new(None),
                engine: None,
                control,
            }
        });
        let (focus, handle, proto) = state.update(cx, |s, cx| {
            s.sink = self.sink;
            s.engine = self.engine.clone();
            if s.props != self.props {
                if !s.same_policy(&self.props) {
                    s.control = CollectionControl::new(&self.props, window, cx);
                } else {
                    let reset = s.props.cursor != self.props.cursor;
                    s.control.proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.set_props(to_proto_props(&self.props), cx);
                        if reset {
                            let _ = ctrl.actions(cx).syncCursor(self.props.cursor as f64);
                        }
                    });
                }
                s.props = self.props.clone();
            }
            let proto = s.control.proto.clone();
            let handle = CollectionHandle { state: cx.weak_entity(), emitter: proto.entity_id() };
            (s.focus.clone(), handle, proto)
        });
        let focused = focus.is_focused(window);
        if proto.read(cx).projection().focused() != focused {
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).setFocused(focused);
            });
        }

        let binding = self.engine.as_ref().map(|e| EngineBinding::new(e.clone()));
        #[cfg(test)]
        {
            let test_scroll = self.engine.as_ref().map(|e| e.handle(cx));
            let test_label = self.props.label.to_string();
            let test_handle = handle.clone();
            if cx.try_global::<TestCollectionRegistry>().is_none() {
                cx.set_global(TestCollectionRegistry::default());
            }
            cx.global_mut::<TestCollectionRegistry>().0.insert(
                (window.window_handle().window_id(), test_label),
                (test_handle, test_scroll),
            );
        }
        let content = (self.draw)(&handle, &focus, binding, window, cx);
        let role = match self.props.mode {
            CollectionMode::Menu => Role::Menu,
            CollectionMode::Table => Role::Table,
            CollectionMode::ListBox | CollectionMode::FilterList | CollectionMode::TrackList => Role::ListBox,
        };
        let kb_handle = handle.clone();
        let fallback = self.fallback;
        let state_bounds = state.downgrade();

        let body = div()
            .id(self.id)
            .relative()
            .track_focus(&focus)
            .role(role)
            .aria_label(self.props.label)
            .when(!self.props.description.is_empty(), |d| {
                d.aria_description(self.props.description)
            })
            .on_key_down(move |event, window, cx| {
                kb_handle.handle_key(None, event, window, cx);
                if !window.default_prevented() {
                    if let Some(fb) = &fallback {
                        fb(event, window, cx);
                    }
                }
            })
            .child(
                canvas(
                    move |bounds, _, cx| {
                        if let Some(st) = state_bounds.upgrade() {
                            st.read(cx).bounds.set(Some(bounds));
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(content);

        if self.props.mode == CollectionMode::Menu {
            body.absolute().inset_0().into_any_element()
        } else {
            body.size_full().min_h_0().into_any_element()
        }
    }
}
