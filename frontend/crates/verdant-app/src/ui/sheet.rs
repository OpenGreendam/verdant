//! Areas that come and go with a spring, and the highlight that slides between tabs. The springs
//! are those of `adw-sheet` and `adw-indicator`; this file places them and reads the hand that
//! drags a sheet away.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Corners, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, Styled, Subscription, Window, div, prelude::FluentBuilder, px, relative,
};

use super::adw::{resolve, theme};
use adw_indicator::{AdwIndicator, AdwIndicatorProps};
use adw_sheet::{AdwSheet, AdwSheetProps};
use verdant_drag_region::{VerdantDragRegion, VerdantDragRegionProps, VerdantDragRegionSignal};

/// The strip at the top of a sheet that a hand takes hold of.
const GRIP: f32 = 22.;
/// A sheet leaves when it has been moved over this share of its height, or this fast in px/s.
const LET_GO: f64 = 0.33;
const FLING: f64 = 700.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Bottom,
    Side,
    Tray,
    Scrim,
    Page,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Side => "side",
            Self::Tray => "tray",
            Self::Scrim => "scrim",
            Self::Page => "page",
        }
    }
}

type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// An area that covers its parent, or the part of it that the caller's style gives. It is built in
/// every frame, also while it is away; what it holds is drawn only while some of it can be seen.
#[derive(IntoElement)]
pub(crate) struct Sheet {
    id: ElementId,
    place: gpui::Div,
    kind: Kind,
    open: bool,
    from: f64,
    corners: Corners<Pixels>,
    close: Option<Close>,
    children: Vec<AnyElement>,
}

/// A panel that rises over the page and is dragged down to close.
pub(crate) fn bottom(id: impl Into<ElementId>, open: bool) -> Sheet { Sheet::new(id, Kind::Bottom, open) }

/// The same inside a page, over its lower part.
pub(crate) fn tray(id: impl Into<ElementId>, open: bool) -> Sheet { Sheet::new(id, Kind::Tray, open) }

/// A drawer from the right edge.
pub(crate) fn side(id: impl Into<ElementId>, open: bool) -> Sheet { Sheet::new(id, Kind::Side, open) }

/// Dims what is under a sheet and closes it on a press.
pub(crate) fn scrim(id: impl Into<ElementId>, open: bool) -> Sheet { Sheet::new(id, Kind::Scrim, open) }

/// A page that takes the place of another. `id` tells the pages apart; `from` is -1 for one that
/// comes from the left and 1 for one that comes from the right.
pub(crate) fn page(id: impl Into<ElementId>, from: f64) -> Sheet {
    Sheet { from, ..Sheet::new(id, Kind::Page, true) }
}

impl Sheet {
    fn new(id: impl Into<ElementId>, kind: Kind, open: bool) -> Self {
        Self { id: id.into(), place: div().absolute(), kind, open, from: 0., corners: Corners::default(), close: None, children: Vec::new() }
    }

    /// The corners it shares with the main window, which GPUI does not clip.
    pub(crate) fn corners(self, corners: Corners<Pixels>) -> Self { Self { corners, ..self } }

    pub(crate) fn on_close(self, close: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { close: Some(Rc::new(close)), ..self }
    }
}

impl Styled for Sheet {
    fn style(&mut self) -> &mut gpui::StyleRefinement { self.place.style() }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) { self.children.extend(elements); }
}

/// What the hand on the grip has done to the sheet.
#[derive(Default)]
struct Hand {
    drag: Cell<f64>,
    held: Cell<bool>,
    /// The last places of the hand, for its speed.
    trace: RefCell<Vec<(Instant, f64)>>,
    height: Cell<f64>,
    corners: Cell<Corners<Pixels>>,
    close: RefCell<Option<Close>>,
}

impl Hand {
    fn speed(&self, now: Instant) -> f64 {
        let trace = self.trace.borrow();
        let recent = |at: Instant| now.saturating_duration_since(at) < Duration::from_millis(80);
        let (Some(first), Some(last)) = (trace.iter().find(|(at, _)| recent(*at)), trace.last()) else { return 0. };
        let seconds = last.0.saturating_duration_since(first.0).as_secs_f64();
        if seconds > 0. { (last.1 - first.1) / seconds } else { 0. }
    }

    /// Says whether the hand has let the sheet go.
    fn sample(&self, phase: &str, distance: f64, now: Instant) -> bool {
        let distance = distance.max(0.);
        match phase {
            "start" => {
                self.trace.borrow_mut().clear();
                self.trace.borrow_mut().push((now, 0.));
                self.held.set(true);
                false
            }
            "move" => {
                self.trace.borrow_mut().push((now, distance));
                self.drag.set(distance);
                false
            }
            _ => {
                let leaves = phase == "end" && self.held.get()
                    && (self.drag.get() > self.height.get() * LET_GO || self.speed(now) > FLING);
                self.held.set(false);
                self.drag.set(0.);
                leaves
            }
        }
    }
}

struct SheetState {
    sheet: Entity<AdwSheet>,
    grip: Entity<VerdantDragRegion>,
    children: Rc<RefCell<Vec<AnyElement>>>,
    hand: Rc<Hand>,
    /// A sheet is away in its first frame, so there is a place for it to come from.
    fresh: Cell<bool>,
    _samples: Subscription,
}

impl SheetState {
    fn new(props: AdwSheetProps, window: &mut Window, cx: &mut App) -> Self {
        let children = Rc::<RefCell<Vec<AnyElement>>>::default();
        let content = children.clone();
        let hand = Rc::<Hand>::default();
        let shape = hand.clone();
        let sheet = cx.new(|_| {
            AdwSheet::new(props, resolve)
                .with_style_projection(move |_, style| {
                    let corners = shape.corners.get();
                    for (radius, corner) in [
                        (&mut style.corner_radii.top_left, corners.top_left),
                        (&mut style.corner_radii.top_right, corners.top_right),
                        (&mut style.corner_radii.bottom_left, corners.bottom_left),
                        (&mut style.corner_radii.bottom_right, corners.bottom_right),
                    ] {
                        if corner > px(0.) { *radius = Some(corner.into()); }
                    }
                })
                .with_content(move |_, _| div().size_full().flex().flex_col().children(content.take()).into_any_element())
        });
        let grip = cx.new(|_| VerdantDragRegion::new(VerdantDragRegionProps { disabled: false }, resolve));
        let (moved, held) = (sheet.clone(), hand.clone());
        let samples = window.subscribe(&grip, cx, move |_, signal: &VerdantDragRegionSignal, window, cx| {
            let VerdantDragRegionSignal::sampled(sample) = signal;
            let leaves = held.sample(&sample.phase, sample.distanceY, Instant::now());
            // The view around it draws again too, and hands the new place on.
            moved.update(cx, |_, cx| cx.notify());
            if leaves {
                let close = held.close.borrow().clone();
                if let Some(close) = close { close(window, cx); }
            }
        });
        Self { sheet, grip, children, hand, fresh: Cell::new(true), _samples: samples }
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = |open, drag, held| AdwSheetProps { kind: self.kind.name().to_owned(), open, drag, held, from: self.from };
        let state = window.use_keyed_state((self.id.clone(), "sheet"), cx, |window, cx| {
            SheetState::new(props(false, 0., false), window, cx)
        });
        let (sheet, grip, children, hand, fresh) = {
            let state = state.read(cx);
            (state.sheet.clone(), state.grip.clone(), state.children.clone(), state.hand.clone(), state.fresh.replace(false))
        };
        let open = self.open && !fresh;
        if fresh && self.open { window.request_animation_frame(); }
        if !self.open { hand.held.set(false); hand.drag.set(0.); }
        let next = props(open, hand.drag.get(), hand.held.get());
        sheet.update(cx, |sheet, cx| sheet.set_props(next, cx));
        let grips = matches!(self.kind, Kind::Bottom | Kind::Tray) && self.close.is_some();
        hand.corners.set(self.corners);
        *hand.close.borrow_mut() = self.close.clone();
        let mut content = self.children;
        if grips {
            content.insert(0, div().relative().w_full().h(px(GRIP)).flex_none().flex().items_center().justify_center()
                .child(div().w(px(36.)).h(px(4.)).rounded_full().bg(crate::theme::with_alpha(theme().text, 0.25)))
                .child(grip).into_any_element());
        }
        children.replace(content);
        let press = self.close.filter(|_| self.kind == Kind::Scrim && self.open);
        self.place
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, _| {
                if let Some(bounds) = bounds.first() { hand.height.set(bounds.size.height.as_f32().into()); }
            })
            .id(self.id)
            // What has gone, or is on its way, takes no press from the page.
            .when(self.open && self.kind != Kind::Page, |place| place.occlude())
            .when_some(press, |place, close| {
                use gpui::StatefulInteractiveElement as _;
                place.on_click(move |_, window, cx| close(window, cx))
            })
            .child(sheet)
    }
}

/// The highlight behind tab `index` of `count` tabs that share the width of their parent.
#[derive(IntoElement)]
pub(crate) struct Indicator {
    index: usize,
    count: usize,
}

pub(crate) fn indicator(index: usize, count: usize) -> Indicator { Indicator { index, count } }

impl RenderOnce for Indicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let props = AdwIndicatorProps { index: self.index as f64 };
        let control = window.use_keyed_state("indicator", cx, |_, cx| cx.new(|_| AdwIndicator::new(props.clone(), resolve)));
        let control = control.read(cx).clone();
        control.update(cx, |control, cx| control.set_props(props, cx));
        div().absolute().top_0().bottom_0().left_0().w(relative(1. / self.count.max(1) as f32)).child(control)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_leaves_after_a_third_of_its_height_or_a_fling() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let hand = Hand { height: Cell::new(300.), ..Hand::default() };
        for (way, took, leaves) in [(120., 900, true), (60., 900, false), (60., 40, true), (-60., 40, false)] {
            hand.sample("start", 0., start);
            hand.sample("move", way / 2., at(took / 2));
            hand.sample("move", way, at(took));
            assert_eq!(hand.drag.get(), way.max(0.));
            assert_eq!(hand.sample("end", way, at(took)), leaves, "{way} px in {took} ms");
            assert_eq!((hand.drag.get(), hand.held.get()), (0., false));
        }
        hand.sample("start", 0., start);
        hand.sample("move", 200., at(20));
        assert!(!hand.sample("cancel", 200., at(20)), "what takes the pointer away does not close it");
    }
}
