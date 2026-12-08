//! Native GPUI collection (menus, listboxes, virtualized tables, track lists)
//! replacing `proto_collection.rs` with typed props, events, and scroll binding.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    App, AppContext as _, Bounds, ElementId, Entity, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, Pixels, Point, RenderOnce, Role, SharedString, UniformListScrollHandle, Window,
    canvas, div, prelude::*,
};
use verdant_collection_control::{VerdantCollectionControl, VerdantCollectionControlProps};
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

#[derive(Clone)]
pub(crate) struct CollectionHandle {
    state: gpui::WeakEntity<CollectionState>,
}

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

impl CollectionHandle {
    pub(crate) fn cursor(&self, cx: &App) -> usize {
        self.state.upgrade().map_or(0, |s| s.read(cx).cursor.get())
    }

    pub(crate) fn bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        self.state.upgrade().and_then(|s| *s.read(cx).bounds.borrow())
    }

    pub(crate) fn focus_self(&self, window: &mut Window, cx: &mut App) {
        if let Some(s) = self.state.upgrade() {
            let focus = s.read(cx).focus.clone();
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
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, count) = {
            let r = s.read(cx);
            (
                r.sink.borrow().clone(),
                !r.props.borrow().disabled && &r.props.borrow().authority == authority,
                r.props.borrow().count,
            )
        };
        if !valid || index >= count {
            return;
        }
        let proto = s.update(cx, |st, cx| {
            st.cursor.set(index);
            cx.notify();
            st.proto.clone()
        });
        let auth_key = authority.key();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).choose(index as f64, extend, auth_key);
        });
        sink(CollectionEvent::Select { index, extend }, window, cx);
        sink(CollectionEvent::Activate { index, extend }, window, cx);
    }

    pub(crate) fn select_and_focus(
        &self,
        index: usize,
        extend: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.focus_self(window, cx);
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, count) = {
            let r = s.read(cx);
            (
                r.sink.borrow().clone(),
                !r.props.borrow().disabled && &r.props.borrow().authority == authority,
                r.props.borrow().count,
            )
        };
        if !valid || index >= count {
            return;
        }
        let proto = s.update(cx, |st, cx| {
            st.cursor.set(index);
            cx.notify();
            st.proto.clone()
        });
        let auth_key = authority.key();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).select(index as f64, extend, auth_key, false);
        });
        sink(CollectionEvent::Select { index, extend }, window, cx);
    }

    pub(crate) fn reconcile(&self, cx: &mut App) {
        if let Some(s) = self.state.upgrade() {
            let proto = s.update(cx, |st, cx| {
                let c = st.props.borrow().cursor;
                st.cursor.set(c);
                cx.notify();
                st.proto.clone()
            });
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).reconcile();
            });
        }
    }

    pub(crate) fn select(
        &self,
        index: usize,
        extend: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, count) = {
            let r = s.read(cx);
            (
                r.sink.borrow().clone(),
                !r.props.borrow().disabled && &r.props.borrow().authority == authority,
                r.props.borrow().count,
            )
        };
        if !valid || index >= count {
            return;
        }
        let proto = s.update(cx, |st, cx| {
            st.cursor.set(index);
            cx.notify();
            st.proto.clone()
        });
        let auth_key = authority.key();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).select(index as f64, extend, auth_key, false);
        });
        sink(CollectionEvent::Select { index, extend }, window, cx);
    }

    pub(crate) fn choose_selection(
        &self,
        index: usize,
        selected: bool,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, count) = {
            let r = s.read(cx);
            (
                r.sink.borrow().clone(),
                !r.props.borrow().disabled && &r.props.borrow().authority == authority,
                r.props.borrow().count,
            )
        };
        if !valid || index >= count {
            return;
        }
        let proto = s.update(cx, |st, cx| {
            st.cursor.set(index);
            cx.notify();
            st.proto.clone()
        });
        let auth_key = authority.key();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl
                .actions(cx)
                .chooseSelection(index as f64, selected, auth_key);
        });
        sink(CollectionEvent::Selection { index, selected }, window, cx);
    }

    pub(crate) fn authority(&self, cx: &App) -> Option<UiAuthority> {
        self.state.upgrade().map(|s| s.read(cx).props.borrow().authority.clone())
    }

    pub(crate) fn expanded(&self, cx: &App) -> Option<usize> {
        self.state.upgrade().and_then(|s| s.read(cx).props.borrow().expanded)
    }

    pub(crate) fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.state.upgrade().is_some_and(|s| s.read(cx).focus.is_focused(window))
    }

    pub(crate) fn expand(
        &self,
        index: Option<usize>,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, cursor, count) = {
            let r = s.read(cx);
            let props = r.props.borrow();
            (
                r.sink.borrow().clone(),
                !props.disabled && &props.authority == authority,
                r.cursor.get(),
                props.count,
            )
        };
        if !valid || index.is_some_and(|i| i >= count) {
            return;
        }
        let proto = s.read(cx).proto.clone();
        let auth_key = authority.key();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl
                .actions(cx)
                .expand(index.is_some(), index.unwrap_or(0) as f64, auth_key);
        });
        sink(CollectionEvent::Expand { index, cursor }, window, cx);
    }

    pub(crate) fn dismiss(
        &self,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, proto) = {
            let r = s.read(cx);
            let props = r.props.borrow();
            (
                r.sink.borrow().clone(),
                !props.disabled && &props.authority == authority,
                r.proto.clone(),
            )
        };
        if valid {
            let auth_key = authority.key();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).dismiss(auth_key);
            });
            sink(CollectionEvent::Close, window, cx);
        }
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
        let Some(s) = self.state.upgrade() else {
            return;
        };
        let (sink, valid, count, proto) = {
            let r = s.read(cx);
            let props = r.props.borrow();
            (
                r.sink.borrow().clone(),
                !props.disabled && &props.authority == authority,
                props.count,
                r.proto.clone(),
            )
        };
        if !valid || index >= count {
            return;
        }
        let auth_key = authority.key();
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).contextAt(index as f64, keyboard, auth_key);
        });
        sink(
            CollectionEvent::Context {
                index,
                position,
                keyboard,
            },
            window,
            cx,
        );
    }

    pub(crate) fn choose_current(&self, extend: bool, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        let idx = self.cursor(cx);
        self.choose(idx, extend, authority, window, cx);
    }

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
        let Some(s) = self.state.upgrade() else {
            return false;
        };
        let (props, cur, sink) = {
            let r = s.read(cx);
            (
                r.props.borrow().clone(),
                r.cursor.get(),
                r.sink.borrow().clone(),
            )
        };
        if props.disabled || &props.authority != authority {
            return false;
        }
        if cmd && key.eq_ignore_ascii_case("f") {
            sink(
                CollectionEvent::Command {
                    key: "focus-filter".into(),
                    shift,
                    command: cmd,
                },
                window,
                cx,
            );
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }
        if key.eq_ignore_ascii_case("escape") {
            sink(CollectionEvent::Close, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }
        if props.count == 0 || cur >= props.count {
            return false;
        }
        if from_filter && key.eq_ignore_ascii_case("enter") {
            sink(CollectionEvent::Activate { index: cur, extend: shift }, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }
        let next = match key.to_ascii_lowercase().as_str() {
            "arrowdown" | "down" => Some((cur + 1).min(props.count - 1)),
            "arrowup" | "up" => Some(cur.saturating_sub(1)),
            "pagedown" => Some((cur + 20).min(props.count - 1)),
            "pageup" => Some(cur.saturating_sub(20)),
            "home" if !from_filter => Some(0),
            "end" if !from_filter => Some(props.count - 1),
            _ => None,
        };
        if let Some(idx) = next {
            let proto = s.update(cx, |st, cx| {
                st.cursor.set(idx);
                cx.notify();
                st.proto.clone()
            });
            let auth_key = authority.key();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).select(idx as f64, shift, auth_key, true);
            });
            sink(CollectionEvent::Select { index: idx, extend: shift }, window, cx);
            sink(CollectionEvent::Reveal { index: idx }, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }
        false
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
        if composing {
            return false;
        }
        let mods = event.keystroke.modifiers;
        let cmd = mods.control || mods.platform;
        self.filter_key_str(
            event.keystroke.key.as_str(),
            mods.shift,
            cmd,
            from_filter,
            authority,
            window,
            cx,
        )
    }

    pub(crate) fn handle_key(
        &self,
        origin_index: Option<usize>,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if window.default_prevented() {
            return false;
        }
        let Some(s) = self.state.upgrade() else {
            return false;
        };
        let (props, cur, sink, bounds, page_step) = {
            let r = s.read(cx);
            let props = r.props.borrow().clone();
            let page_step = page_step(&r.engine.borrow(), props.count);
            (
                props,
                origin_index.unwrap_or_else(|| r.cursor.get()),
                r.sink.borrow().clone(),
                *r.bounds.borrow(),
                page_step,
            )
        };
        if props.disabled {
            return false;
        }
        let mods = event.keystroke.modifiers;
        let cmd = mods.control || mods.platform;
        let shift = mods.shift;
        let key = event.keystroke.key.as_str();

        if cmd && matches!(key, "up" | "down" | "left" | "right") {
            let name = match key {
                "up" => "ArrowUp",
                "down" => "ArrowDown",
                "left" => "ArrowLeft",
                "right" => "ArrowRight",
                _ => key,
            };
            sink(
                CollectionEvent::Command {
                    key: name.into(),
                    shift,
                    command: true,
                },
                window,
                cx,
            );
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }

        if props.mode == CollectionMode::Table && matches!(key, "tab" | "delete" | "backspace") {
            let name = match key {
                "tab" => "Tab",
                "delete" => "Delete",
                "backspace" => "Backspace",
                _ => key,
            };
            sink(
                CollectionEvent::Command {
                    key: name.into(),
                    shift,
                    command: cmd,
                },
                window,
                cx,
            );
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }

        if key == "escape" && props.mode != CollectionMode::Table {
            sink(CollectionEvent::Close, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }

        if key == "contextmenu" || (key == "f10" && shift) {
            let pos = bounds.map(|b| b.center());
            sink(
                CollectionEvent::Context {
                    index: cur,
                    position: pos,
                    keyboard: true,
                },
                window,
                cx,
            );
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }

        if matches!(key, "enter" | "space") && props.count > 0 && cur < props.count {
            sink(
                CollectionEvent::Activate {
                    index: cur,
                    extend: shift,
                },
                window,
                cx,
            );
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }

        if props.count == 0 {
            return false;
        }

        if props.mode == CollectionMode::Menu {
            if key == "right" && cur < props.count && is_interactive(cur, &props.interactive, props.count) {
                sink(
                    CollectionEvent::Expand {
                        index: Some(cur),
                        cursor: cur,
                    },
                    window,
                    cx,
                );
                window.prevent_default();
                cx.stop_propagation();
                return true;
            }
            if key == "left" && props.expanded.is_some() {
                sink(
                    CollectionEvent::Expand {
                        index: None,
                        cursor: cur,
                    },
                    window,
                    cx,
                );
                window.prevent_default();
                cx.stop_propagation();
                return true;
            }
        }

        let horiz = props.orientation == CollectionOrientation::Horizontal;
        let next = step_interactive(cur, key, horiz, &props.interactive, props.count, page_step);

        if let Some(idx) = next {
            let proto = s.update(cx, |st, cx| {
                st.cursor.set(idx);
                cx.notify();
                st.proto.clone()
            });
            let auth_key = props.authority.key();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).select(idx as f64, shift, auth_key, true);
            });
            sink(
                CollectionEvent::Select {
                    index: idx,
                    extend: shift,
                },
                window,
                cx,
            );
            sink(CollectionEvent::Reveal { index: idx }, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return true;
        }

        false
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

struct CollectionState {
    focus: FocusHandle,
    props: RefCell<CollectionProps>,
    cursor: Cell<usize>,
    sink: RefCell<Sink>,
    bounds: RefCell<Option<Bounds<Pixels>>>,
    last_reveal: RefCell<Option<(usize, UiAuthority, usize)>>,
    engine: RefCell<Option<Engine>>,
    proto: Entity<VerdantCollectionControl>,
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
    _authority: &UiAuthority,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    handle.handle_key(Some(index), event, window, cx);
}

pub(crate) fn reveal_item(
    index: usize,
    engine: EngineBinding,
    horizontal: bool,
    window: &mut Window,
) {
    window.on_next_frame(move |_, cx| {
        let scroll = engine.handle(cx);
        let Some(item) = scroll.bounds_for_item(index) else {
            return;
        };
        let viewport = scroll.bounds();
        let mut offset = scroll.offset();
        if horizontal {
            let left = item.left() + offset.x;
            let right = item.right() + offset.x;
            if left < viewport.left() {
                offset.x += viewport.left() - left;
            } else if right > viewport.right() {
                offset.x -= right - viewport.right();
            }
        } else {
            let top = item.top() + offset.y;
            let bottom = item.bottom() + offset.y;
            if top < viewport.top() {
                offset.y += viewport.top() - top;
            } else if bottom > viewport.bottom() {
                offset.y -= bottom - viewport.bottom();
            }
        }
        scroll.set_offset(offset);
    });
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
    let request = (index, authority.clone(), count);
    let remembered = window.use_keyed_state(key, cx, |_, _| None::<(usize, UiAuthority, usize)>);
    let changed = remembered.update(cx, |last, _| {
        if last.as_ref() == Some(&request) {
            false
        } else {
            *last = Some(request);
            true
        }
    });
    if !changed || index >= count || count == 0 {
        return;
    }
    let scroll = scroll.clone();
    window.on_next_frame(move |_, _| {
        let (offset, target_y) = {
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
        offset.set_offset(target_y);
    });
}

impl RenderOnce for Collection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = self.props.clone();
        let sink = self.sink.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let focus = cx.focus_handle();
            if props.auto_focus {
                let f = focus.clone();
                window.defer(cx, move |window, cx| {
                    window.focus(&f, cx);
                });
            }
            let proto = cx.new(|_| VerdantCollectionControl::new(to_proto_props(&props)));
            CollectionState {
                focus,
                props: RefCell::new(props.clone()),
                cursor: Cell::new(props.cursor),
                sink: RefCell::new(sink.clone()),
                bounds: RefCell::new(None),
                last_reveal: RefCell::new(None),
                engine: RefCell::new(self.engine.clone()),
                proto,
            }
        });

        let (focus, handle, proto, props_changed, cursor_reset) = state.update(cx, |s, cx| {
            *s.sink.borrow_mut() = self.sink;
            *s.engine.borrow_mut() = self.engine.clone();
            let prev = s.props.borrow().clone();
            let cursor_reset = prev.cursor != self.props.cursor || prev.authority != self.props.authority;
            if cursor_reset {
                s.cursor.set(self.props.cursor);
            }
            let props_changed = prev != self.props;
            *s.props.borrow_mut() = self.props.clone();
            (
                s.focus.clone(),
                CollectionHandle {
                    state: cx.entity().downgrade(),
                },
                s.proto.clone(),
                props_changed,
                cursor_reset,
            )
        });
        if props_changed {
            let next_props = to_proto_props(&self.props);
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.set_props(next_props, cx);
            });
        }
        if cursor_reset {
            let next_cursor = self.props.cursor as f64;
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).syncCursor(next_cursor);
            });
        }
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
                            *st.read(cx).bounds.borrow_mut() = Some(bounds);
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
