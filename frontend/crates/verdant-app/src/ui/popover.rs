//! The popover of a menu. The compiled `adw-popover` finds its place in the window and draws its
//! arrow; the host says what it belongs to and how large it is.

use std::{cell::{Cell, RefCell}, rc::Rc};

use gpui::{AnyElement, App, AppContext as _, Bounds, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement, Pixels, Point, RenderOnce, Size, Styled, Window, div, px};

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
    /// How tall a popover can be here. `view` is the part of the window that no system bar,
    /// cutout or keyboard covers.
    pub(crate) fn room(&self, view: Bounds<Pixels>) -> Pixels {
        let whole = view.size.height - MARGIN * 2.;
        match self {
            Self::Control(control) => whole.min((control.top() - view.top() - MARGIN).max(view.bottom() - MARGIN - control.bottom())),
            Self::Point(_) | Self::Row(_) => whole,
        }
    }

    /// The compiled popover keeps to the window. Where that would put it under a system bar, this
    /// gives it a place of its own inside `view`.
    fn props(self, size: Size<Pixels>, view: Bounds<Pixels>, window: Size<Pixels>) -> AdwPopoverProps {
        let (low, high) = (view.top() + MARGIN, view.bottom() - MARGIN - size.height);
        let within = |y: Pixels| y.min(high).max(low);
        // Under its anchor, or over it where the window has no room under it either.
        let fits = |top: Pixels, bottom: Pixels, gap: Pixels| {
            bottom + gap <= high || top - gap - size.height >= low && bottom + gap + size.height > window.height - MARGIN
        };
        let (anchor, target) = match self {
            Self::Point(at) if fits(at.y, at.y, ARROW) => ("point", Bounds::new(at, Size::default())),
            // Neither side holds it: it covers the pointer, as far down as the window allows.
            Self::Point(at) => ("free", Bounds::new(Point { x: at.x, y: within(at.y) }, Size::default())),
            Self::Control(control) if fits(control.top(), control.bottom(), Pixels::ZERO) => ("control", control),
            Self::Control(control) => {
                let over = control.top() - view.top() > view.bottom() - control.bottom();
                let y = within(if over { control.top() - size.height } else { control.bottom() });
                ("control", Bounds::new(Point { x: control.left(), y }, Size { width: control.size.width, height: Pixels::ZERO }))
            }
            Self::Row(row) => ("row", Bounds::new(Point { x: row.left(), y: within(row.top()) }, row.size)),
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
        let props = self.anchor.props(self.size, window.fully_visible_bounds(), window.viewport_size());
        let state = window.use_keyed_state(self.id, cx, |_, cx| {
            let (size, content) = (Rc::new(Cell::new(self.size)), Rc::<RefCell<Option<AnyElement>>>::default());
            let (own, children) = (size.clone(), content.clone());
            let popover = cx.new(|_| AdwPopover::new(props.clone(), resolve)
                .with_style_projection(move |_, style| {
                    style.size.width = Some(own.get().width.into());
                    style.size.height = Some(own.get().height.into());
                })
                .with_content(move |_, _| div().size_full().occlude().children(children.take()).into_any_element()));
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
    fn a_menu_stays_clear_of_what_covers_the_window() {
        let window = size(px(400.), px(300.));
        let place = |anchor: Anchor, height: f32, top: f32, bottom: f32| {
            let view = Bounds::new(point(px(0.), px(top)), size(px(400.), px(300. - top - bottom)));
            let props = anchor.props(size(px(100.), px(height)), view, window);
            (props.anchor, props.y)
        };
        let at = |y, height, bottom| place(Anchor::Point(point(px(200.), px(y))), height, 0., bottom);
        assert_eq!(at(150., 130., 0.), ("point".into(), 150.));
        // Too tall for both sides of the pointer, it floats.
        assert_eq!(at(150., 200., 0.), ("free".into(), 96.));
        assert_eq!(at(150., 292., 0.), ("free".into(), 4.));
        // The window has room under the pointer, but a system bar lies there.
        assert_eq!(at(150., 130., 24.), ("free".into(), 142.));
        let control = Anchor::Control(Bounds::new(point(px(10.), px(160.)), size(px(40.), px(20.))));
        assert_eq!(place(control, 100., 0., 0.), ("control".into(), 160.));
        assert_eq!(place(control, 100., 0., 40.), ("control".into(), 60.));
        assert_eq!(control.room(Bounds::new(point(px(0.), px(30.)), size(px(400.), px(230.)))), px(126.));
        let row = Anchor::Row(Bounds::new(point(px(10.), px(230.)), size(px(40.), px(20.))));
        assert_eq!(place(row, 100., 0., 40.), ("row".into(), 156.));
    }
}
