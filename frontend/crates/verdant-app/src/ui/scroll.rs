//! Native GPUI scrollable viewport and `ScrollHandle` binding, replacing
//! `proto_scroll.rs` without wrapping an empty outer scroll container.

use std::rc::Rc;

use gpui::{
    App, AppContext as _, ElementId, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent,
    Pixels, Point, RenderOnce, Role, ScrollHandle, SharedString, StyleRefinement,
    UniformListScrollHandle, Window, div, prelude::*,
};
use verdant_scroll_region::{VerdantScrollRegion, VerdantScrollRegionProps};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScrollAxis {
    Vertical,
    Horizontal,
    Both,
}

impl From<&str> for ScrollAxis {
    fn from(s: &str) -> Self {
        Self::from_str(s)
    }
}

#[derive(Clone)]
pub(crate) struct ScrollProps {
    pub id: ElementId,
    pub handle: ScrollHandle,
    pub axis: ScrollAxis,
    pub preserve_anchor: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScrollProjection {
    pub offset: Point<Pixels>,
    pub viewport_ratio: f32,
    pub at_start: bool,
    pub at_end: bool,
}

/// Exact native viewport engine. `UniformList` retains its own virtualization;
/// we bind its underlying `ScrollHandle` directly.
#[derive(Clone)]
pub(crate) enum Engine {
    Native(Entity<ScrollHandle>),
    Uniform(UniformListScrollHandle),
}

impl Engine {
    pub(crate) fn handle(&self, cx: &App) -> ScrollHandle {
        match self {
            Self::Native(entity) => entity.read(cx).clone(),
            Self::Uniform(uniform) => uniform.0.borrow().base_handle.clone(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct EngineBinding {
    engine: Engine,
}

impl EngineBinding {
    pub(crate) fn new(engine: Engine) -> Self {
        Self { engine }
    }

    pub(crate) fn handle(&self, cx: &App) -> ScrollHandle {
        self.engine.handle(cx)
    }

    pub(crate) fn notify_input(&self, _window: &mut Window, _cx: &mut App) {}
}

pub(crate) type Draw =
    Rc<dyn Fn(&FocusHandle, Option<EngineBinding>, &mut Window, &mut App) -> gpui::AnyElement>;

#[derive(IntoElement)]
pub(crate) struct Region {
    id: ElementId,
    label: SharedString,
    axes: ScrollAxis,
    tab_stop: bool,
    draw: Draw,
    engine: Option<Engine>,
}

pub(crate) fn region(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    draw: Draw,
) -> Region {
    Region {
        id: id.into(),
        label: label.into(),
        axes: ScrollAxis::Vertical,
        tab_stop: true,
        draw,
        engine: None,
    }
}

pub(crate) fn content(
    id: impl Into<ElementId>,
    label: impl Into<String>,
    draw: impl Fn(&mut Window, &mut App) -> gpui::AnyElement + 'static,
) -> Region {
    region(id, SharedString::from(label.into()), Rc::new(move |_, _, window, cx| draw(window, cx)))
}

type NativeDraw = Rc<dyn Fn(&ScrollHandle, &mut Window, &mut App) -> gpui::AnyElement>;

#[derive(IntoElement)]
pub(crate) struct NativeContent {
    id: ElementId,
    label: SharedString,
    axes: ScrollAxis,
    tab_stop: bool,
    draw: NativeDraw,
}

pub(crate) fn native_content(
    id: impl Into<ElementId>,
    label: impl Into<String>,
    draw: impl Fn(&ScrollHandle, &mut Window, &mut App) -> gpui::AnyElement + 'static,
) -> NativeContent {
    NativeContent {
        id: id.into(),
        label: label.into().into(),
        axes: ScrollAxis::Vertical,
        tab_stop: true,
        draw: Rc::new(draw),
    }
}

impl NativeContent {
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub(crate) fn axes(mut self, axes: &str) -> Self {
        self.axes = ScrollAxis::from_str(axes);
        self
    }
}

impl ScrollAxis {
    fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Both => "both",
        }
    }
}

fn ensure_scroll_proto(
    proto_key: SharedString,
    label: &str,
    axis: ScrollAxis,
    tab_stop: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<VerdantScrollRegion> {
    let label_owned = label.to_owned();
    let axis_str = axis.as_str();
    let proto = window.use_keyed_state(proto_key, cx, |_, _| {
        VerdantScrollRegion::new(VerdantScrollRegionProps {
            label: label_owned.clone(),
            axis: axis_str.to_owned(),
            tabStop: tab_stop,
        })
    });
    let changed = {
        let p = proto.read(cx).projection();
        p.label() != label || p.axis() != axis_str || p.tabStop() != tab_stop
    };
    if changed {
        let next = VerdantScrollRegionProps {
            label: label_owned,
            axis: axis_str.to_owned(),
            tabStop: tab_stop,
        };
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.set_props(next, cx);
        });
    }
    proto
}

impl RenderOnce for NativeContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = window.with_element_namespace(self.id.clone(), |window| {
            window.use_keyed_state("native-scroll-handle", cx, |_, _| ScrollHandle::new())
        });
        let physical = handle.read(cx).clone();
        let focus = window.use_keyed_state(
            SharedString::from(format!("scroll-focus-{:?}", self.id)),
            cx,
            |_, cx| cx.focus_handle(),
        );
        let focus_handle = focus.read(cx).clone();
        let proto = ensure_scroll_proto(
            SharedString::from(format!("scroll-native-proto-{:?}", self.id)),
            self.label.as_ref(),
            self.axes,
            self.tab_stop,
            window,
            cx,
        );
        let axes = self.axes;
        let scroll_kb = physical.clone();
        let proto_kb = proto;
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .track_focus(&focus_handle)
            .when(self.tab_stop, |d| d.tab_index(0))
            .size_full()
            .on_key_down(move |event, window, cx| {
                if scroll_key_inner(&scroll_kb, axes, event, window, cx) {
                    let off = scroll_kb.offset();
                    proto_kb.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).applyOffset(f64::from(off.x), f64::from(off.y));
                    });
                }
            })
            .child((self.draw)(&physical, window, cx))
    }
}

impl Region {
    pub(crate) fn scroll_engine(mut self, engine: Engine) -> Self {
        self.engine = Some(engine);
        self
    }

    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub(crate) fn axes(mut self, axes: &str) -> Self {
        self.axes = ScrollAxis::from_str(axes);
        self
    }
}

impl RenderOnce for Region {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_entity = window.use_keyed_state(
            SharedString::from(format!("scroll-region-focus-{:?}", self.id)),
            cx,
            |_, cx| cx.focus_handle(),
        );
        let focus = focus_entity.read(cx).clone();
        let engine = self.engine.or_else(|| {
            let h = window.use_keyed_state(
                SharedString::from(format!("scroll-region-handle-{:?}", self.id)),
                cx,
                |_, _| ScrollHandle::new(),
            );
            Some(Engine::Native(h))
        });
        let proto = ensure_scroll_proto(
            SharedString::from(format!("scroll-region-proto-{:?}", self.id)),
            self.label.as_ref(),
            self.axes,
            self.tab_stop,
            window,
            cx,
        );
        let binding = engine.map(EngineBinding::new);
        let physical = binding.as_ref().map(|b| b.handle(cx));
        let axes = self.axes;
        let content = (self.draw)(&focus, binding, window, cx);
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .track_focus(&focus)
            .when(self.tab_stop, |d| d.tab_index(0))
            .size_full()
            .when_some(physical, |d, handle| {
                d.on_key_down(move |event, window, cx| {
                    if scroll_key_inner(&handle, axes, event, window, cx) {
                        let off = handle.offset();
                        proto.update(cx, |ctrl, cx| {
                            let _ = ctrl
                                .actions(cx)
                                .applyOffset(f64::from(off.x), f64::from(off.y));
                        });
                    }
                })
            })
            .child(content)
    }
}

/// Scroll keyboard navigation (Arrow/PageUp/PageDown/Home/End).
pub(crate) fn scroll_key(
    handle: &ScrollHandle,
    axes: ScrollAxis,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let _ = scroll_key_inner(handle, axes, event, window, cx);
}

fn scroll_key_inner(
    handle: &ScrollHandle,
    axes: ScrollAxis,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if window.default_prevented() {
        return false;
    }
    let bounds = handle.bounds();
    let max_off = handle.max_offset();
    let mut off = handle.offset();
    let page_y = f64::from(bounds.size.height).max(80.0) * 0.85;
    let _page_x = f64::from(bounds.size.width).max(80.0) * 0.85;
    let step = 40.0_f32;
    let allow_y = !matches!(axes, ScrollAxis::Horizontal);
    let allow_x = !matches!(axes, ScrollAxis::Vertical);
    let handled = match event.keystroke.key.as_str() {
        "down" if allow_y => {
            off.y = (off.y - gpui::px(step)).max(-max_off.y);
            true
        }
        "up" if allow_y => {
            off.y = (off.y + gpui::px(step)).min(gpui::px(0.0));
            true
        }
        "pagedown" if allow_y => {
            off.y = (off.y - gpui::px(page_y as f32)).max(-max_off.y);
            true
        }
        "pageup" if allow_y => {
            off.y = (off.y + gpui::px(page_y as f32)).min(gpui::px(0.0));
            true
        }
        "right" if allow_x => {
            off.x = (off.x - gpui::px(step)).max(-max_off.x);
            true
        }
        "left" if allow_x => {
            off.x = (off.x + gpui::px(step)).min(gpui::px(0.0));
            true
        }
        "home" => {
            if allow_y {
                off.y = gpui::px(0.0);
            }
            if allow_x {
                off.x = gpui::px(0.0);
            }
            true
        }
        "end" => {
            if allow_y {
                off.y = -max_off.y;
            }
            if allow_x {
                off.x = -max_off.x;
            }
            true
        }
        _ => false,
    };
    if handled {
        handle.set_offset(off);
        window.prevent_default();
        cx.stop_propagation();
    }
    handled
}

/// Fluent native scrollable viewport binding a real `gpui::ScrollHandle`.
#[derive(IntoElement)]
pub(crate) struct Viewport {
    shell: gpui::Stateful<gpui::Div>,
    children: Vec<gpui::AnyElement>,
    label: SharedString,
    axes: ScrollAxis,
    reveal: Option<(usize, SharedString)>,
}

#[cfg(test)]
#[derive(Default)]
struct TestViewportScroll(
    std::collections::HashMap<
        (gpui::WindowId, String),
        (ScrollHandle, crate::host_pointer::SurfaceToken),
    >,
);

#[cfg(test)]
impl gpui::Global for TestViewportScroll {}

#[cfg(test)]
pub(crate) fn test_viewport_scroll(window: &Window, label: &str, cx: &App) -> Option<ScrollHandle> {
    cx.try_global::<TestViewportScroll>().and_then(|g| {
        g.0.get(&(window.window_handle().window_id(), label.to_owned()))
            .filter(|(_, mount)| mount.is_live())
            .map(|(h, _)| h.clone())
    })
}

impl ScrollAxis {
    pub(crate) fn from_str(s: &str) -> Self {
        match s {
            "horizontal" => Self::Horizontal,
            "both" => Self::Both,
            _ => Self::Vertical,
        }
    }
}

pub(crate) fn viewport(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    axes: impl Into<ScrollAxis>,
) -> Viewport {
    Viewport {
        shell: div().id(id).relative(),
        children: Vec::new(),
        label: label.into(),
        axes: axes.into(),
        reveal: None,
    }
}

impl Viewport {
    pub(crate) fn reveal_item(mut self, index: usize, authority: impl Into<String>) -> Self {
        self.reveal = Some((index, authority.into().into()));
        self
    }
}

impl Styled for Viewport {
    fn style(&mut self) -> &mut StyleRefinement {
        self.shell.style()
    }
}

impl ParentElement for Viewport {
    fn extend(&mut self, children: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(children);
    }
}

impl InteractiveElement for Viewport {
    fn interactivity(&mut self) -> &mut gpui::Interactivity {
        self.shell.interactivity()
    }
}

impl StatefulInteractiveElement for Viewport {}

struct ViewportState {
    handle: ScrollHandle,
    focus: FocusHandle,
    last_reveal: Option<(usize, SharedString)>,
    proto: Entity<VerdantScrollRegion>,
}

impl Focusable for ViewportState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl RenderOnce for Viewport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut shell = self.shell;
        let key_id = shell.interactivity().element_id.clone().expect("viewport id");
        let init_label = self.label.to_string();
        let init_axis = self.axes.as_str().to_owned();
        let state = window.use_keyed_state(key_id, cx, |_, cx| {
            let proto = cx.new(|_| {
                VerdantScrollRegion::new(VerdantScrollRegionProps {
                    label: init_label,
                    axis: init_axis,
                    tabStop: true,
                })
            });
            ViewportState {
                handle: ScrollHandle::new(),
                focus: cx.focus_handle(),
                last_reveal: None,
                proto,
            }
        });
        let (handle, focus, reveal_req, proto) = state.update(cx, |s, _| {
            let reveal = if s.last_reveal != self.reveal {
                s.last_reveal = self.reveal.clone();
                s.last_reveal.clone()
            } else {
                None
            };
            (s.handle.clone(), s.focus.clone(), reveal, s.proto.clone())
        });
        let axis_str = self.axes.as_str();
        let changed = {
            let p = proto.read(cx).projection();
            p.label() != self.label.as_ref() || p.axis() != axis_str
        };
        if changed {
            let next = VerdantScrollRegionProps {
                label: self.label.to_string(),
                axis: axis_str.to_owned(),
                tabStop: true,
            };
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.set_props(next, cx);
            });
        }
        if let Some((index, auth)) = &reveal_req {
            let idx = *index as f64;
            let auth_s = auth.to_string();
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).requestReveal(idx, auth_s);
            });
        }
        let reveal_idx = reveal_req.map(|(i, _)| i);
        if let Some(index) = reveal_idx {
            let h = handle.clone();
            let horizontal = self.axes == ScrollAxis::Horizontal;
            window.on_next_frame(move |_, _| {
                let Some(item) = h.bounds_for_item(index) else {
                    return;
                };
                let vp = h.bounds();
                let mut off = h.offset();
                if horizontal {
                    let left = item.left() + off.x;
                    let right = item.right() + off.x;
                    if left < vp.left() {
                        off.x += vp.left() - left;
                    } else if right > vp.right() {
                        off.x -= right - vp.right();
                    }
                } else {
                    let top = item.top() + off.y;
                    let bottom = item.bottom() + off.y;
                    if top < vp.top() {
                        off.y += vp.top() - top;
                    } else if bottom > vp.bottom() {
                        off.y -= bottom - vp.bottom();
                    }
                }
                h.set_offset(off);
            });
            window.request_animation_frame();
        }
        let axes = self.axes;
        let kb_handle = handle.clone();
        #[cfg(test)]
        {
            let mount = crate::host_pointer::track_surface(
                SharedString::from(format!("viewport-mount-{}", self.label)),
                window,
                cx,
                |_, _| {},
            );
            if cx.try_global::<TestViewportScroll>().is_none() {
                cx.set_global(TestViewportScroll::default());
            }
            cx.global_mut::<TestViewportScroll>().0.insert(
                (window.window_handle().window_id(), self.label.to_string()),
                (handle.clone(), mount),
            );
        }
        if !matches!(self.axes, ScrollAxis::Horizontal) {
            shell = shell.overflow_y_scroll();
        }
        if !matches!(self.axes, ScrollAxis::Vertical) {
            shell = shell.overflow_x_scroll();
        }
        shell
            .role(Role::Group)
            .aria_label(self.label)
            .track_focus(&focus)
            .track_scroll(&handle)
            .on_key_down(move |event, window, cx| {
                if scroll_key_inner(&kb_handle, axes, event, window, cx) {
                    let off = kb_handle.offset();
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl
                            .actions(cx)
                            .applyOffset(f64::from(off.x), f64::from(off.y));
                    });
                }
            })
            .children(self.children)
    }
}
