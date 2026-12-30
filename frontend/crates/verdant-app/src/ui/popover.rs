//! The popover of a menu. The compiled `adw-popover` finds its place in the window and draws its
//! arrow; the host says what it belongs to and how large it is.

use std::{cell::{Cell, RefCell}, rc::Rc};

use gpui::{AnyElement, App, AppContext as _, Bounds, ElementId, Entity, IntoElement, ParentElement, Pixels, Point, RenderOnce, Size, Styled, Window, div, px};

use super::adw::resolve;
use adw_popover::{AdwPopover, AdwPopoverProps};

/// What the window keeps free around a popover.
pub(crate) const MARGIN: Pixels = px(4.);
const ARROW: Pixels = px(10.);

/// What a popover belongs to, in the coordinates of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Anchor {
    Point(Point<Pixels>),
    Control(Bounds<Pixels>),
    Row(Bounds<Pixels>),
}

impl Anchor {
    /// How tall a popover can be here.
    pub(crate) fn room(&self, window: Size<Pixels>) -> Pixels {
        let whole = window.height - MARGIN * 2.;
        match self {
            Self::Control(control) => whole.min((control.top() - MARGIN).max(window.height - MARGIN - control.bottom())),
            Self::Point(_) | Self::Row(_) => whole,
        }
    }

    fn props(self, size: Size<Pixels>, window: Size<Pixels>) -> AdwPopoverProps {
        let (anchor, target) = match self {
            Self::Point(at) if at.y.max(window.height - at.y) - MARGIN - ARROW >= size.height => ("point", Bounds::new(at, Size::default())),
            // Neither side holds it: it covers the pointer, as far down as the window allows.
            Self::Point(at) => ("free", Bounds::new(Point { x: at.x, y: at.y.min(window.height - MARGIN - size.height).max(MARGIN) }, Size::default())),
            Self::Control(control) => ("control", control),
            Self::Row(row) => ("row", row),
        };
        AdwPopoverProps {
            anchor: anchor.into(),
            x: target.left().as_f32().into(),
            y: target.top().as_f32().into(),
            width: target.size.width.as_f32().into(),
            height: target.size.height.as_f32().into(),
        }
    }
}

struct State {
    popover: Entity<AdwPopover>,
    size: Rc<Cell<Size<Pixels>>>,
    content: Rc<RefCell<Option<AnyElement>>>,
}

#[derive(IntoElement)]
pub(crate) struct Popover {
    id: ElementId,
    anchor: Anchor,
    size: Size<Pixels>,
    content: AnyElement,
}

pub(crate) fn popover(id: impl Into<ElementId>, anchor: Anchor, size: Size<Pixels>, content: impl IntoElement) -> Popover {
    Popover { id: id.into(), anchor, size, content: content.into_any_element() }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = self.anchor.props(self.size, window.viewport_size());
        let state = window.use_keyed_state(self.id, cx, |_, cx| {
            let (size, content) = (Rc::new(Cell::new(self.size)), Rc::<RefCell<Option<AnyElement>>>::default());
            let (own, children) = (size.clone(), content.clone());
            let popover = cx.new(|_| AdwPopover::new(props.clone(), resolve)
                .with_style_projection(move |_, style| {
                    style.size.width = Some(own.get().width.into());
                    style.size.height = Some(own.get().height.into());
                })
                .with_content(move |_, _| div().size_full().children(children.take()).into_any_element()));
            State { popover, size, content }
        });
        let state = state.read(cx);
        state.size.set(self.size);
        state.content.replace(Some(self.content));
        let popover = state.popover.clone();
        popover.update(cx, |popover, cx| popover.set_props(props, cx));
        popover
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    #[test]
    fn a_menu_too_tall_for_both_sides_of_the_pointer_floats_within_the_window() {
        let window = size(px(400.), px(300.));
        let at = |y, height| {
            let props = Anchor::Point(point(px(200.), px(y))).props(size(px(100.), px(height)), window);
            (props.anchor, props.y)
        };
        assert_eq!(at(150., 130.), ("point".into(), 150.));
        assert_eq!(at(150., 200.), ("free".into(), 96.));
        assert_eq!(at(150., 292.), ("free".into(), 4.));
    }
}
