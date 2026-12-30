//! Windows besides the editor's own.
//!
//! Plug-in editors, their tools and the option and help windows are *inner* windows: panels that float over
//! the workspace inside the editor window, with a header bar to drag and edges
//! to resize. They stay with the project, never hide behind another
//! application, and look the same on every system.
//!
//! The corners are concentric: a control in the header has a 9 px radius and
//! sits 6 px from the edge, so the window has 15 px (`CORNER_RADIUS`). A
//! compact control has 6 px and sits 9 px from the edge.

use gpui::{
    AnyElement, AnyView, AnyWindowHandle, App, Bounds, Context, CursorStyle, DispatchPhase, Element,
    ElementId, Entity, FocusHandle, FontWeight, GlobalElementId, HitboxBehavior, InspectorElementId, IntoElement,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, ResizeEdge, Role,
    SharedString, Size, Tiling, WeakEntity, Window, canvas, div, point, prelude::*, px, size,
};

use crate::devices::DeviceTarget;
use crate::editor::Editor;
use crate::window_chrome::{CORNER_RADIUS, resize_edge};

/// Height of the header bar: a 34 px control with 6 px around it, and the line below.
pub(crate) const HEADER: f32 = 47.0;
/// Room kept between an inner window and the workspace edges when it opens.
const MARGIN: f32 = 12.0;
/// How far each further window is moved from the one before.
const CASCADE: f32 = 28.0;
/// The part of a dragged window that always stays reachable.
const REACH: f32 = 96.0;

/// What an inner window needs besides its content.
pub(crate) struct InnerOptions {
    /// Opening the same key again brings the existing window forward.
    pub key: String,
    pub title: SharedString,
    pub size: Size<Pixels>,
    pub min: Size<Pixels>,
    /// The content draws its own header, with [`InnerFrame::drag_handle`] in it.
    pub own_header: bool,
    /// The device whose controls the window shows. They follow the zoom of plug-in editors.
    pub owner: Option<DeviceTarget>,
}

impl InnerOptions {
    pub(crate) fn new(key: impl Into<String>, title: impl Into<SharedString>, width: f32, height: f32) -> Self {
        let size = size(px(width), px(height));
        Self { key: key.into(), title: title.into(), size, min: size.map(|side| side.min(px(360.))), own_header: false, owner: None }
    }

    pub(crate) fn min(mut self, width: f32, height: f32) -> Self {
        self.min = size(px(width), px(height));
        self
    }
}

/// The inner window a view lives in. The default one stands for a system
/// window that shows nothing but the view.
#[derive(Clone, Default)]
pub(crate) struct InnerFrame {
    editor: Option<WeakEntity<Editor>>,
    id: u64,
}

impl InnerFrame {
    /// Closes the window after the current update.
    pub(crate) fn close(&self, window: &mut Window, cx: &mut App) {
        let Some(editor) = self.editor.clone() else { return window.remove_window() };
        let id = self.id;
        window.defer(cx, move |window, cx| {
            let _ = editor.update(cx, |ed, cx| ed.close_inner_window(id, window, cx));
        });
    }

    pub(crate) fn set_title(&self, title: impl Into<SharedString>, cx: &mut App) {
        let Some(editor) = &self.editor else { return };
        let _ = editor.update(cx, |ed, cx| {
            if let Some(inner) = ed.inner_windows.get_mut(self.id) { inner.options.title = title.into(); }
            cx.notify();
        });
    }

    pub(crate) fn toggle_maximized(&self, cx: &mut App) {
        let Some(editor) = &self.editor else { return };
        let _ = editor.update(cx, |ed, cx| {
            if let Some(inner) = ed.inner_windows.get_mut(self.id) { inner.maximized = !inner.maximized; }
            cx.notify();
        });
    }

    /// Makes an element of a header move the window, or fill the workspace on a double-click.
    pub(crate) fn drag_handle(&self, handle: gpui::Div) -> gpui::Div {
        let frame = self.clone();
        handle.on_mouse_down(MouseButton::Left, move |event, _, cx| {
            if event.click_count == 2 {
                frame.toggle_maximized(cx);
            } else if let Some(editor) = &frame.editor {
                let _ = editor.update(cx, |ed, cx| {
                    ed.inner_windows.grab(frame.id, None, event.position);
                    cx.notify();
                });
            }
        })
    }
}

struct Inner {
    id: u64,
    options: InnerOptions,
    view: AnyView,
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    /// Where the user put it, in window coordinates.
    bounds: Bounds<Pixels>,
    maximized: bool,
}

struct Grab {
    id: u64,
    edge: Option<ResizeEdge>,
    start: Point<Pixels>,
    bounds: Bounds<Pixels>,
}

/// The open inner windows, the front one last.
#[derive(Default)]
pub(crate) struct InnerWindows {
    list: Vec<Inner>,
    next: u64,
    grab: Option<Grab>,
}

impl InnerWindows {
    fn get_mut(&mut self, id: u64) -> Option<&mut Inner> {
        self.list.iter_mut().find(|inner| inner.id == id)
    }

    fn raise(&mut self, id: u64) -> bool {
        let Some(at) = self.list.iter().position(|inner| inner.id == id) else { return false };
        if at + 1 == self.list.len() { return false; }
        let inner = self.list.remove(at);
        self.list.push(inner);
        true
    }

    fn grab(&mut self, id: u64, edge: Option<ResizeEdge>, start: Point<Pixels>) {
        self.grab = self.list.iter().find(|inner| inner.id == id && !inner.maximized)
            .map(|inner| Grab { id, edge, start, bounds: inner.bounds });
    }

    /// Whether a window shows the controls of this device owner.
    pub(crate) fn shows(&self, owner: &DeviceTarget) -> bool {
        self.list.iter().any(|inner| inner.options.owner.as_ref() == Some(owner))
    }

    #[cfg(test)]
    pub(crate) fn views<V: 'static>(&self) -> Vec<Entity<V>> {
        self.list.iter().filter_map(|inner| inner.view.clone().downcast().ok()).collect()
    }

    #[cfg(test)]
    pub(crate) fn placed(&self) -> Vec<(String, Bounds<Pixels>)> {
        self.list.iter().map(|inner| (inner.options.key.clone(), inner.bounds)).collect()
    }
}

/// Where a window is drawn: its own place, kept reachable in the space there is.
fn place(bounds: Bounds<Pixels>, maximized: bool, area: Bounds<Pixels>) -> Bounds<Pixels> {
    if maximized { return area; }
    let size = bounds.size.min(&area.size);
    let reach = px(REACH).min(size.width);
    Bounds {
        origin: point(
            bounds.origin.x.min(area.right() - reach).max(area.left() + reach - size.width),
            bounds.origin.y.min(area.bottom() - px(HEADER)).max(area.top()),
        ),
        size,
    }
}

/// A place for a new window: centred, further windows below and to the right.
fn opening_place(wanted: Size<Pixels>, open: usize, area: Bounds<Pixels>) -> Bounds<Pixels> {
    let margin = px(MARGIN);
    let size = wanted.min(&size(area.size.width - margin * 2., area.size.height - margin * 2.));
    let free = point(area.size.width - size.width, area.size.height - size.height);
    let step = px(CASCADE * (open % 6) as f32);
    let origin = area.origin + point((free.x / 2. + step).min(free.x - margin), (free.y / 2. + step).min(free.y - margin));
    Bounds { origin, size }
}

fn resized(grab: &Grab, position: Point<Pixels>, min: Size<Pixels>) -> Bounds<Pixels> {
    use ResizeEdge as E;
    let moved = position - grab.start;
    let mut bounds = grab.bounds;
    let Some(edge) = grab.edge else {
        bounds.origin += moved;
        return bounds;
    };
    if matches!(edge, E::Right | E::TopRight | E::BottomRight) { bounds.size.width = (bounds.size.width + moved.x).max(min.width); }
    if matches!(edge, E::Bottom | E::BottomLeft | E::BottomRight) { bounds.size.height = (bounds.size.height + moved.y).max(min.height); }
    if matches!(edge, E::Left | E::TopLeft | E::BottomLeft) {
        bounds.size.width = (bounds.size.width - moved.x).max(min.width);
        bounds.origin.x = grab.bounds.right() - bounds.size.width;
    }
    if matches!(edge, E::Top | E::TopLeft | E::TopRight) {
        bounds.size.height = (bounds.size.height - moved.y).max(min.height);
        bounds.origin.y = grab.bounds.bottom() - bounds.size.height;
    }
    bounds
}

fn edge_at(position: Point<Pixels>, bounds: Bounds<Pixels>) -> Option<ResizeEdge> {
    resize_edge(position - bounds.origin, bounds.size, Tiling::default(), 0.)
}

/// Opens an inner window once the current update is over.
pub(crate) fn embed<V: Render>(
    editor: WeakEntity<Editor>,
    options: InnerOptions,
    cx: &mut App,
    build: impl FnOnce(InnerFrame, &mut Window, &mut App) -> Entity<V> + 'static,
) {
    cx.defer(move |cx| {
        let Some(owner) = editor.upgrade() else { return };
        let host: AnyWindowHandle = owner.read(cx).host_window;
        let _ = host.update(cx, move |_, window, cx| {
            let existing = owner.read(cx).inner_windows.list.iter()
                .find(|inner| inner.options.key == options.key).map(|inner| (inner.id, inner.focus.clone()));
            if let Some((id, focus)) = existing {
                owner.update(cx, |ed, cx| { ed.inner_windows.raise(id); cx.notify(); });
                if !focus.contains_focused(window, cx) { window.focus(&focus, cx); }
                return;
            }
            let id = owner.update(cx, |ed, _| { ed.inner_windows.next += 1; ed.inner_windows.next });
            let previous_focus = window.focused(cx);
            let focus = cx.focus_handle();
            // The view may move the focus to a field of its own.
            window.focus(&focus, cx);
            let view = build(InnerFrame { editor: Some(editor), id }, window, cx);
            owner.update(cx, |ed, cx| {
                let area = ed.inner_area(window);
                let bounds = opening_place(options.size, ed.inner_windows.list.len(), area);
                ed.inner_windows.list.push(Inner { id, options, view: view.into(), focus, previous_focus, bounds, maximized: false });
                cx.notify();
            });
        });
    });
}

impl Editor {
    /// Inner windows may cover everything below the title bar.
    fn inner_area(&self, window: &Window) -> Bounds<Pixels> {
        let inset = crate::window_chrome::content_inset(self.window_chrome);
        let top = inset.top + px(crate::ui_controls::bar_height(self.touch_ui));
        let viewport = window.viewport_size();
        Bounds::from_corners(point(inset.left, top), point(viewport.width - inset.right, viewport.height - inset.bottom))
    }

    fn close_inner_window(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.inner_windows.list.iter().position(|inner| inner.id == id) else { return };
        self.cancel_device_drag_in(window.window_handle(), cx);
        self.close_menu(window, cx);
        let inner = self.inner_windows.list.remove(at);
        if self.inner_windows.grab.as_ref().is_some_and(|grab| grab.id == id) { self.inner_windows.grab = None; }
        // The keyboard goes to the next window, or back to the workspace.
        if inner.focus.contains_focused(window, cx) || window.focused(cx).is_none() {
            let next = self.inner_windows.list.last().map(|inner| inner.focus.clone()).or(inner.previous_focus);
            if let Some(next) = next { window.focus(&next, cx); }
        }
        cx.notify();
    }

    /// A different project has other devices.
    pub(crate) fn close_inner_windows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while let Some(id) = self.inner_windows.list.last().map(|inner| inner.id) { self.close_inner_window(id, window, cx); }
    }

    /// The layer with all inner windows, over the workspace and under dialogs.
    pub(crate) fn inner_window_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.inner_windows.list.is_empty() { return None; }
        let th = self.theme;
        let area = self.inner_area(window);
        let origin = area.origin - crate::window_chrome::content_origin(self.window_chrome);
        let zoom = self.prefs.extra.get("plugin_ui_zoom").and_then(serde_json::Value::as_f64).unwrap_or(1.).clamp(0.75, 2.);
        let editor = cx.entity();
        let count = self.inner_windows.list.len();
        let mut layer = div().id("inner-windows").absolute().left(origin.x).top(origin.y).w(area.size.width).h(area.size.height).overflow_hidden();
        let mut placed = Vec::with_capacity(count);
        for (index, inner) in self.inner_windows.list.iter().enumerate() {
            let id = inner.id;
            let bounds = place(inner.bounds, inner.maximized, area);
            placed.push((id, bounds));
            let frame = InnerFrame { editor: Some(editor.downgrade()), id };
            let close = frame.clone();
            let escape = frame.clone();
            let radius = px(if inner.maximized { 0. } else { CORNER_RADIUS });
            let zoom = if inner.options.owner.is_some() { zoom as f32 } else { 1. };
            let content = Zoom { rem: px(crate::ui_controls::rem_size(self.touch_ui) * zoom), child: Some(inner.view.clone().into_any_element()) };
            let at = bounds.origin - area.origin;
            let resizable = !inner.maximized;
            layer = layer.child(div().id(("inner-window", id)).role(Role::Dialog).aria_label(inner.options.title.clone())
                .key_context("InnerWindow").track_focus(&inner.focus)
                .absolute().left(at.x).top(at.y).w(bounds.size.width).h(bounds.size.height)
                .occlude().rounded(radius).bg(th.surface).text_color(th.text)
                .shadow(vec![
                    gpui::BoxShadow { color: gpui::hsla(0., 0., 0., if index + 1 == count { 0.36 } else { 0.22 }), offset: point(px(0.), px(6.)), blur_radius: px(28.), spread_radius: px(0.), inset: false },
                    gpui::BoxShadow { color: th.shade.into(), offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(1.), inset: false },
                ])
                // The workspace below never sees a press meant for the window.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" && !window.default_prevented() {
                        escape.close(window, cx);
                        cx.stop_propagation();
                    }
                })
                .flex().flex_col()
                .when(!inner.options.own_header, |panel| panel.child(
                    div().flex_none().h(px(HEADER)).flex().items_center().px(px(6.))
                        .child(div().w(px(34.)))
                        .child(frame.drag_handle(div()).flex_1().min_w_0().h_full().flex().items_center().justify_center()
                            .child(div().truncate().text_size(px(14.)).font_weight(FontWeight::BOLD).child(inner.options.title.clone())))
                        .child(crate::ui::adw::icon_button(("inner-close", id), "window-close", "关闭")
                            .on_click(move |_, window, cx| close.close(window, cx)))))
                .child(div().relative().flex_1().min_h_0().child(content))
                .when(resizable, |panel| panel.child(canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    |bounds, hitbox, window, _| {
                        let Some(edge) = edge_at(window.mouse_position(), bounds) else { return };
                        window.set_cursor_style(match edge {
                            ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
                            ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
                            ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
                            ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
                        }, &hitbox);
                    },
                ).absolute().inset_0())));
        }
        let covered = self.interaction.menu().is_some() || self.interaction.modal().is_some();
        // One handler for all of them: raise the pressed window, start a
        // resize at its edge, and follow the pointer until it is released.
        layer = layer.child(canvas(|_, _, _| (), move |_, (), window, _| {
            let pressed = editor.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if covered || phase != DispatchPhase::Capture { return; }
                let Some((id, bounds)) = placed.iter().rev().find(|(_, bounds)| bounds.contains(&event.position)).copied() else { return };
                let edge = (event.button == MouseButton::Left).then(|| edge_at(event.position, bounds)).flatten();
                pressed.update(cx, |ed, cx| {
                    let raised = ed.inner_windows.raise(id);
                    if let Some(inner) = ed.inner_windows.get_mut(id) && !inner.maximized { inner.bounds = bounds; }
                    if edge.is_some() { ed.inner_windows.grab(id, edge, event.position); }
                    if raised || edge.is_some() { cx.notify(); }
                    if edge.is_some() && ed.inner_windows.grab.is_some() { cx.stop_propagation(); }
                });
            });
            let moved = editor.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture || moved.read(cx).inner_windows.grab.is_none() { return; }
                moved.update(cx, |ed, cx| {
                    let Some(grab) = ed.inner_windows.grab.take() else { return };
                    // The release happened outside the window.
                    if event.pressed_button != Some(MouseButton::Left) { return; }
                    if let Some(inner) = ed.inner_windows.get_mut(grab.id) { inner.bounds = resized(&grab, event.position, inner.options.min); }
                    ed.inner_windows.grab = Some(grab);
                    cx.notify();
                });
                cx.stop_propagation();
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture || editor.read(cx).inner_windows.grab.is_none() { return; }
                editor.update(cx, |ed, _| ed.inner_windows.grab = None);
            });
        }).absolute().size_0());
        Some(layer.into_any_element())
    }
}

/// Lays out and paints its child at another root font size, so the zoom of
/// plug-in editors does not touch the rest of the window.
struct Zoom {
    rem: Pixels,
    child: Option<AnyElement>,
}

impl Element for Zoom {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, AnyElement) {
        let mut child = div().size_full().child(self.child.take().expect("laid out once")).into_any_element();
        let layout = window.with_rem_size(Some(self.rem), |window| child.request_layout(window, cx));
        (layout, child)
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, child: &mut AnyElement, window: &mut Window, cx: &mut App) {
        window.with_rem_size(Some(self.rem), |window| { child.prepaint(window, cx); });
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, child: &mut AnyElement, _: &mut (), window: &mut Window, cx: &mut App) {
        window.with_rem_size(Some(self.rem), |window| child.paint(window, cx));
    }
}
