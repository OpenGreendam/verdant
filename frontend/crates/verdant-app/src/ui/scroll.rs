//! Viewports over content that is larger than themselves, on the compiled `scroll-area` prototypes.
//! The prototype hears the wheel, the finger and the scroll keys. A `UniformList` scrolls itself,
//! because it draws only the rows in view.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Display, ElementId, Entity, Pixels, Point, RenderOnce, ScrollHandle,
    SharedString, StyleRefinement, UniformListScrollHandle, Window, div, prelude::*, relative,
};
use verdant_scroll_both::{VerdantScrollBoth, VerdantScrollBothProps};
use verdant_scroll_horizontal::{VerdantScrollHorizontal, VerdantScrollHorizontalProps};
use verdant_scroll_vertical::{VerdantScrollVertical, VerdantScrollVerticalProps};

use super::adw::resolve;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScrollAxis {
    Vertical,
    Horizontal,
    Both,
}

#[derive(Clone)]
enum Area {
    Vertical(Entity<VerdantScrollVertical>),
    Horizontal(Entity<VerdantScrollHorizontal>),
    Both(Entity<VerdantScrollBoth>),
}

/// What a viewport hands to its compiled area for one frame.
#[derive(Default)]
struct Face {
    style: RefCell<StyleRefinement>,
    content: RefCell<Option<AnyElement>>,
}

/// One scrolled place. It keeps its offset for as long as someone holds it.
#[derive(Clone)]
pub(crate) struct Port {
    area: Area,
    face: Rc<Face>,
    handle: ScrollHandle,
    /// The boxes of the children as they lie before the offset.
    items: Rc<RefCell<Vec<Bounds<Pixels>>>>,
}

impl Port {
    pub(crate) fn new(axis: ScrollAxis, cx: &mut App) -> Self {
        let face = Rc::<Face>::default();
        macro_rules! area {
            ($kind:ident, $view:ident, $props:ident) => {{
                let (style, content) = (face.clone(), face.clone());
                let view = cx.new(|cx| {
                    $view::new($props { label: String::new() }, resolve, cx)
                        .with_style_projection(move |_, target| target.refine(&style.style.borrow()))
                        .with_content(move |_, _| content.content.take().unwrap_or_else(|| div().into_any_element()))
                });
                let handle = view.read(cx).scroll_handle();
                (Area::$kind(view), handle)
            }};
        }
        let (area, handle) = match axis {
            ScrollAxis::Vertical => area!(Vertical, VerdantScrollVertical, VerdantScrollVerticalProps),
            ScrollAxis::Horizontal => area!(Horizontal, VerdantScrollHorizontal, VerdantScrollHorizontalProps),
            ScrollAxis::Both => area!(Both, VerdantScrollBoth, VerdantScrollBothProps),
        };
        Self { area, face, handle, items: Rc::default() }
    }

    pub(crate) fn handle(&self) -> &ScrollHandle {
        &self.handle
    }

    fn axis(&self) -> ScrollAxis {
        match self.area {
            Area::Vertical(_) => ScrollAxis::Vertical,
            Area::Horizontal(_) => ScrollAxis::Horizontal,
            Area::Both(_) => ScrollAxis::Both,
        }
    }

    /// The box of a child before the offset, in window coordinates.
    pub(crate) fn item(&self, index: usize) -> Option<Bounds<Pixels>> {
        self.items.borrow().get(index).copied()
    }

    /// The box of a child where it was last drawn.
    pub(crate) fn drawn_item(&self, index: usize) -> Option<Bounds<Pixels>> {
        self.item(index).map(|item| item + self.handle.offset())
    }

    /// Moves the offset by as little as shows the child.
    pub(crate) fn reveal(&self, index: usize, window: &mut Window) {
        let Some(item) = self.item(index) else { return };
        let view = self.handle.bounds();
        let mut offset = self.handle.offset();
        let nearest = |start: Pixels, end: Pixels, from: Pixels, to: Pixels| {
            if start < from { from - start } else if end > to { to - end } else { Pixels::ZERO }
        };
        if self.axis() != ScrollAxis::Vertical {
            offset.x += nearest(item.left() + offset.x, item.right() + offset.x, view.left(), view.right());
        }
        if self.axis() != ScrollAxis::Horizontal {
            offset.y += nearest(item.top() + offset.y, item.bottom() + offset.y, view.top(), view.bottom());
        }
        set_scroll_offset(&self.handle, offset, window);
    }

    fn element(&self, label: SharedString, cx: &mut App) -> AnyElement {
        macro_rules! draw {
            ($view:expr, $props:ident) => {{
                $view.update(cx, |view, cx| view.set_props($props { label: label.to_string() }, cx));
                $view.clone().into_any_element()
            }};
        }
        match &self.area {
            Area::Vertical(view) => draw!(view, VerdantScrollVerticalProps),
            Area::Horizontal(view) => draw!(view, VerdantScrollHorizontalProps),
            Area::Both(view) => draw!(view, VerdantScrollBothProps),
        }
    }
}

/// What scrolls the rows of a collection.
#[derive(Clone)]
pub(crate) enum Engine {
    Port(Port),
    Uniform(UniformListScrollHandle),
}

impl Engine {
    pub(crate) fn port(&self) -> &Port {
        match self {
            Self::Port(port) => port,
            Self::Uniform(_) => panic!("a uniform list scrolls itself"),
        }
    }

    pub(crate) fn handle(&self) -> ScrollHandle {
        match self {
            Self::Port(port) => port.handle.clone(),
            Self::Uniform(uniform) => uniform.0.borrow().base_handle.clone(),
        }
    }
}

// ScrollHandle stores offsets without invalidating its view. These updates can
// originate in input or next-frame callbacks, where there is no rendering view.
pub(super) fn set_scroll_offset(handle: &ScrollHandle, offset: Point<Pixels>, window: &mut Window) {
    if handle.offset() != offset {
        handle.set_offset(offset);
        window.refresh();
    }
}

/// The builder of a scrolled place. How the children lie (`flex`, `gap`, `p`, …) belongs to the
/// content, every other style to the viewport.
#[derive(IntoElement)]
pub(crate) struct Viewport {
    id: ElementId,
    content: gpui::Div,
    list: bool,
    children: Vec<AnyElement>,
    label: SharedString,
    axis: ScrollAxis,
    port: Option<Port>,
    reveal: Option<(usize, SharedString)>,
}

pub(crate) fn viewport(id: impl Into<ElementId>, label: impl Into<SharedString>, axis: ScrollAxis) -> Viewport {
    let id = id.into();
    Viewport {
        content: div(),
        list: false,
        id,
        children: Vec::new(),
        label: label.into(),
        axis,
        port: None,
        reveal: None,
    }
}

impl Viewport {
    /// Scrolls a place that someone else holds.
    pub(crate) fn port(mut self, port: &Port) -> Self {
        self.port = Some(port.clone());
        self
    }

    /// The children are the items of a list.
    pub(crate) fn list(mut self) -> Self {
        self.list = true;
        self
    }

    /// Shows a child when the child or `authority` changes.
    pub(crate) fn reveal_item(mut self, index: usize, authority: impl Into<String>) -> Self {
        self.reveal = Some((index, authority.into().into()));
        self
    }
}

impl Styled for Viewport {
    fn style(&mut self) -> &mut StyleRefinement {
        self.content.style()
    }
}

impl ParentElement for Viewport {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children);
    }
}

impl InteractiveElement for Viewport {
    fn interactivity(&mut self) -> &mut gpui::Interactivity {
        self.content.interactivity()
    }
}

/// Takes the styles that lay out the children, and leaves the rest.
fn take_layout(style: &mut StyleRefinement) -> StyleRefinement {
    StyleRefinement {
        display: style.display.take(),
        flex_direction: style.flex_direction.take(),
        flex_wrap: style.flex_wrap.take(),
        align_items: style.align_items.take(),
        align_content: style.align_content.take(),
        justify_content: style.justify_content.take(),
        gap: std::mem::take(&mut style.gap),
        padding: std::mem::take(&mut style.padding),
        ..Default::default()
    }
}

#[cfg(test)]
#[derive(Default)]
struct TestViewportScroll(
    std::collections::HashMap<(gpui::WindowId, String), (ScrollHandle, crate::host_pointer::SurfaceToken)>,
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

struct ViewportState {
    port: Port,
    reveal: Option<(usize, SharedString)>,
    /// The child to show once the next frame has placed it.
    pending: Rc<Cell<Option<usize>>>,
}

impl RenderOnce for Viewport {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let axis = self.axis;
        let given = self.port.take();
        let state = window.use_keyed_state(self.id, cx, |_, cx| ViewportState {
            port: given.clone().unwrap_or_else(|| Port::new(axis, cx)),
            reveal: None,
            pending: Rc::default(),
        });
        let port = state.update(cx, |state, _| {
            if let Some(given) = given { state.port = given; }
            if state.reveal != self.reveal {
                state.pending.set(self.reveal.as_ref().map(|(index, _)| *index));
                state.reveal = self.reveal;
                let (pending, port) = (Rc::downgrade(&state.pending), state.port.clone());
                window.on_next_frame(move |window, _| {
                    if let Some(index) = pending.upgrade().and_then(|pending| pending.take()) {
                        port.reveal(index, window);
                    }
                });
            }
            state.port.clone()
        });
        #[cfg(test)]
        {
            let mount = crate::host_pointer::track_surface(
                SharedString::from(format!("viewport-mount-{}", self.label)), window, cx, |_, _| {},
            );
            cx.default_global::<TestViewportScroll>().0.insert(
                (window.window_handle().window_id(), self.label.to_string()),
                (port.handle.clone(), mount),
            );
        }

        let mut content = self.content;
        let mut style = std::mem::take(content.style());
        let layout = take_layout(&mut style);
        // A column is as wide as its viewport. A row is as wide as its children, so the viewport lays
        // it out as a flex child that keeps its size.
        if axis != ScrollAxis::Vertical { style.display = Some(Display::Flex); }
        // Stretched, the content would be as high as the viewport and hide what goes below it.
        if axis == ScrollAxis::Both { style.align_items = Some(gpui::AlignItems::FlexStart); }
        *port.face.style.borrow_mut() = style;
        *content.style() = layout;
        let content = match axis {
            ScrollAxis::Vertical => content.w_full().min_h(relative(1.)),
            ScrollAxis::Horizontal => content.flex_none().h_full().min_w(relative(1.)),
            ScrollAxis::Both => content.flex_none().min_w(relative(1.)).min_h(relative(1.)),
        };
        let (items, handle) = (port.items.clone(), port.handle.clone());
        let content = content
            .on_children_prepainted(move |bounds, _, _| {
                let offset = handle.offset();
                *items.borrow_mut() = bounds.into_iter().map(|bounds| bounds - offset).collect();
            })
            .children(self.children)
            .id("content")
            .when(self.list, |content| content.role(gpui::Role::List));
        *port.face.content.borrow_mut() = Some(content.into_any_element());
        port.element(self.label, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, TestAppContext, VisualTestContext, point, px, size};

    struct Ports([Port; 3]);

    impl Render for Ports {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col().children(self.0.iter().enumerate().map(|(index, port)| {
                viewport(("port", index), format!("port {index}"), port.axis()).port(port)
                    .w(px(200.)).h(px(100.)).flex_none().flex().gap(px(10.)).p(px(5.))
                    .when(port.axis() == ScrollAxis::Vertical, |view| view.flex_col())
                    .children((0..4).map(|_| div().flex_none().w(px(90.)).h(px(140.))))
            }))
        }
    }

    #[gpui::test]
    fn a_viewport_reaches_all_of_its_content_and_shows_a_child(cx: &mut TestAppContext) {
        let ports = cx.update(|cx| [ScrollAxis::Vertical, ScrollAxis::Horizontal, ScrollAxis::Both].map(|axis| Port::new(axis, cx)));
        let held = ports.clone();
        let window = cx.add_window(move |_, _| Ports(held));
        let mut ui = VisualTestContext::from_window(window.into(), cx);
        ui.run_until_parked();
        // Four children of 90 by 140, three gaps of 10 and 5 of padding on each side.
        let range = |index: usize| ports[index].handle().max_offset();
        assert_eq!(range(0).y, px(4. * 140. + 30. + 10. - 100.));
        assert_eq!(range(1).x, px(4. * 90. + 30. + 10. - 200.));
        assert_eq!(range(2), point(px(200.), px(50.)));

        ui.update(|window, _| ports.iter().for_each(|port| port.reveal(3, window)));
        ui.run_until_parked();
        assert_eq!(ports[0].handle().offset().y, -(range(0).y - px(5.)));
        assert_eq!(ports[1].handle().offset().x, -(range(1).x - px(5.)));
        assert_eq!(ports[2].drawn_item(3).unwrap().size, size(px(90.), px(140.)));
    }
}
