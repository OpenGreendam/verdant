//! The Adwaita controls of the editor. Look, states, focus and accessibility come
//! from the Proto UI sources in `proto-ui-04/src/adw-*`; this file resolves their
//! style tokens against the theme, places them, and hands a press to the editor.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, App, BoxShadow, Corners, Div, ElementId, Entity, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, RenderOnce, Role, SharedString, 
    StatefulInteractiveElement, StyleRefinement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px, svg,
};

use super::{Activation, ActivationOrigin, ActivationOriginGuard, UiAuthority};
use crate::theme::{Theme, mix, with_alpha};

/// The height of a menu item at the default font size.
pub(crate) const MENU_ITEM: f32 = 30.;

/// The thumb of a slider stops this far from the ends of its box.
pub(crate) const SCALE_END: f32 = 8.;
/// The same for a fader, whose trough stands at this share of the width.
pub(crate) const FADER_END: f32 = 7.;
pub(crate) const FADER_AT: f32 = 0.58;

thread_local! {
    static THEME: Cell<Theme> = Cell::new(Theme::dark());
    static TOUCH: Cell<bool> = const { Cell::new(false) };
    static FINGER: Cell<bool> = const { Cell::new(false) };
}

/// What every control draws with. The editor sets it before it renders. `finger` says that the last
/// input was a touch: a finger hovers over nothing, and what it touched last would stay lit.
pub(crate) fn set_theme(theme: Theme, touch: bool, finger: bool) {
    THEME.set(theme);
    TOUCH.set(touch);
    FINGER.set(finger);
}

/// The theme of the editor, for its other windows. They follow the look the user chose,
/// which can differ from that of the system.
pub(crate) fn theme() -> Theme {
    THEME.get()
}

/// Heights, radii and type of libadwaita. Measures follow the root font size,
/// which is larger for touch.
pub(crate) fn resolve(token: &str, style: &mut StyleRefinement) {
    if FINGER.get() && token.ends_with("-hover") { return; }
    let th = THEME.get();
    let fill = |alpha: f32| with_alpha(th.text, alpha);
    let rem = |px: f32| gpui::rems(px / 16.);
    let compact = rem(if TOUCH.get() { 32. } else { 28. });
    let s = std::mem::take(style);
    // Places along a scale carry their share of the way, from 0 to 100.
    if let Some((edge, share)) = token.strip_suffix(']').and_then(|token| token.split_once("-["))
        && let Ok(share) = share.parse::<f32>()
    {
        let at = |percent: f32| gpui::relative(percent / 100.);
        *style = match edge {
            "scale-left" => s.left(at(share)),
            "scale-right" => s.right(at(100. - share)),
            "scale-top" => s.top(at(share)),
            "scale-width" => s.w(at(share)),
            _ => {
                debug_assert!(false, "unknown Adwaita token {token}");
                s
            }
        };
        return;
    }
    *style = match token {
        "relative" => s.relative(),
        "absolute" => s.absolute(),
        "hidden" => s.hidden(),
        "cursor-ew-resize" => s.cursor(gpui::CursorStyle::ResizeLeftRight),
        "cursor-ns-resize" => s.cursor(gpui::CursorStyle::ResizeUpDown),
        "scale-all" | "inset-0" => s.inset_0(),
        "scale-way-x" => s.top_0().bottom_0().left(px(SCALE_END)).right(px(SCALE_END)),
        "scale-way-y" => s.top(px(FADER_END)).bottom(px(FADER_END)).left(gpui::relative(FADER_AT)),
        "scale-trough-x" => s.left_0().right_0().top(gpui::relative(0.5)).mt(px(-3.)).h(px(6.)),
        "scale-trough-y" => s.top(px(FADER_END)).bottom(px(FADER_END)).left(gpui::relative(FADER_AT)).ml(px(-3.)).w(px(6.)),
        "scale-fill-x" => s.top(gpui::relative(0.5)).mt(px(-3.)).h(px(6.)),
        "scale-lead-x" => s.left(px(-SCALE_END)),
        "scale-fill-y" => s.bottom_0().left(px(-3.)).w(px(6.)),
        "scale-thumb-x" => s.top(gpui::relative(0.5)).mt(px(-8.)).ml(px(-8.)).size(px(16.)),
        "scale-thumb-y" => s.left(px(-10.)).mt(px(-10.)).size(px(20.)),
        "scale-bar" => s.top(px(4.)).bottom(px(4.)).rounded_full(),
        "scale-line-x" => s.top_0().bottom_0().left(gpui::relative(0.5)).w(px(1.)),
        "scale-line-x-active" => s.top_0().bottom_0().left(gpui::relative(0.5)).ml(px(-1.)).w(px(2.)),
        "scale-line-y" => s.left_0().right_0().top(gpui::relative(0.5)).h(px(1.)),
        "scale-line-y-active" => s.left_0().right_0().top(gpui::relative(0.5)).mt(px(-1.)).h(px(2.)),
        "rounded-trough" => s.rounded(px(3.)),
        "rounded-full" => s.rounded_full(),
        "bg-trough" => s.bg(fill(0.15)),
        "text-trough" => s.text_color(fill(0.15)),
        "text-knob" => s.text_color(fill(0.10)),
        "text-accent" => s.text_color(th.accent),
        "bg-thumb" => s.bg(gpui::rgb(0xffffff)).shadow_sm(),
        "bg-scrollbar" => s.bg(th.surface),
        "bg-bar" => s.bg(fill(0.25)),
        "bg-bar-hover" => s.bg(fill(0.40)),
        "bg-bar-active" => s.bg(fill(0.55)),
        "bg-line" => s.bg(th.shade),
        "flex" => s.flex(),
        "items-center" => s.items_center(),
        "justify-center" => s.justify_center(),
        "w-full" => s.w_full(),
        "h-control" => s.h(rem(34.)),
        "h-control-compact" => s.h(compact),
        "size-control" => s.size(rem(34.)),
        "size-control-compact" => s.size(compact),
        "size-control-mini" => s.size(rem(22.)),
        "text-label" => s.text_xs(),
        "w-tile" => s.w(rem(44.)),
        "py-tile" => s.py(rem(6.)),
        // The corner of the card that holds the rows.
        "rounded-row" => s.rounded(px(12.)),
        "min-h-row" => s.min_h(rem(50.)),
        "px-control-text" => s.px(px(14.)),
        "px-control-compact" => s.px(px(10.)),
        "px-row" => s.px(px(12.)),
        "px-card" => s.px(px(8.)),
        "py-card" => s.py(px(5.)),
        "px-inline" => s.px(rem(4.)),
        "rounded-inline" => s.rounded(px(4.)),
        "size-strip" => s.size(px(16.)),
        "rounded-control" => s.rounded(px(9.)),
        "rounded-control-compact" => s.rounded(px(6.)),
        "text-body" => s.text_sm(),
        "font-control" => s.font_weight(FontWeight::MEDIUM),
        "text-foreground" => s.text_color(th.text),
        "text-accent-foreground" => s.text_color(th.accent_text),
        "bg-control" => s.bg(fill(0.10)),
        "bg-control-hover" => s.bg(fill(0.15)),
        "bg-control-active" => s.bg(fill(0.30)),
        "bg-flat-hover" | "bg-flat-current" => s.bg(fill(0.07)),
        "bg-flat-selected" => s.bg(fill(0.13)),
        "bg-flat-active" => s.bg(fill(0.19)),
        // In the light the chosen one is a white card; in the dark a shadow does not show.
        "bg-raised" => s.bg(if th.dark { fill(0.18) } else { gpui::rgb(0xffffff) }),
        "shadow-raised" if th.dark => s,
        "shadow-raised" => s.shadow_sm(),
        "bg-warning" => s.bg(th.warning),
        "text-on-warning" => s.text_color(th.on_track()),
        "bg-accent" => s.bg(th.accent),
        "bg-accent-hover" => s.bg(mix(th.accent, th.accent_text, 0.10)),
        "bg-accent-active" => s.bg(mix(th.accent, gpui::rgb(0), 0.20)),
        "bg-destructive" => s.bg(th.destructive),
        "bg-destructive-hover" => s.bg(mix(th.destructive, th.accent_text, 0.10)),
        "bg-destructive-active" => s.bg(mix(th.destructive, gpui::rgb(0), 0.20)),
        "size-full" => s.size_full(),
        "h-full" => s.h_full(),
        "bg-scrim" => s.bg(gpui::rgba(if th.dark { 0x00000080 } else { 0x00000040 })),
        "bg-popover" => s.bg(th.popover),
        "bg-field" => s.bg(fill(0.10)),
        "bg-toast" => s.bg(if th.dark { gpui::rgb(0x3c3c40) } else { gpui::rgb(0x2e2e32) }),
        "text-on-toast" => s.text_color(gpui::rgb(0xffffff)),
        "rounded-dialog" => s.rounded(px(15.)),
        "rounded-sheet" => s.rounded_t(px(15.)),
        "edge-left" => s.border_l_1().border_color(th.shade),
        "px-indicator" => s.px(px(3.)),
        "rounded-toast" => s.rounded(px(20.)),
        "shadow-dialog" => s.shadow_xl(),
        "p-alert" => s.p(px(24.)),
        // Its outline takes no room, so the list starts where the popover does.
        "shadow-popover" => {
            let mut s = s.shadow_xl();
            let outline = BoxShadow { inset: false, spread_radius: px(1.), ..halo(th.shade).remove(0) };
            s.box_shadow.get_or_insert_default().push(outline);
            s
        }
        "px-track" => s.px(px(10.)),
        "py-row" => s.py(px(8.)),
        "p-strip" => s.p(px(10.)),
        "rounded-card" => s.rounded(px(12.)),
        "border-row" => s.border_b_1().border_color(th.shade),
        "bg-surface" => s.bg(th.surface),
        "bg-surface-selected" => s.bg(mix(th.surface, th.accent, 0.16)),
        "bg-card" => s.bg(th.card),
        "bg-card-selected" => s.bg(mix(th.card, th.accent, 0.14)),
        "text-disabled" => s.text_color(th.text_tertiary),
        "w-caption" => s.w(px(34.)),
        "w-caption-wide" => s.w(px(46.)),
        "size-disc" => s.size(px(24.)),
        "bg-disc" => s.bg(fill(0.10)),
        "bg-disc-hover" => s.bg(fill(0.16)),
        "bg-disc-active" => s.bg(fill(0.26)),
        // The colour that Windows gives to the button that closes a window.
        "bg-close" => s.bg(gpui::rgb(0xc42b1c)),
        "px-hint" => s.px(px(10.)),
        "py-hint" => s.py(px(6.)),
        "bg-hint" => s.bg(gpui::rgba(0x000000cc)),
        "text-on-hint" => s.text_color(gpui::rgb(0xffffff)),
        "clip" => s.overflow_hidden(),
        "text-secondary" => s.text_color(th.text_secondary),
        "bg-error" => s.bg(th.error),
        "px-badge" => s.px(px(5.)),
        "py-badge" => s.py(px(1.)),
        "p-linked" => s.p(px(3.)),
        "size-check" => s.size(px(20.)),
        "bg-check" => s.bg(fill(0.15)),
        "bg-key-white" => s.bg(th.key_white),
        "bg-key-black" => s.bg(th.key_black),
        "edge-key" | "edge-all" => s.border_1().border_color(th.shade),
        "edge-top" => s.border_t_1().border_color(th.shade),
        "edge-bottom" => s.border_b_1().border_color(th.shade),
        "edge-right" => s.border_r_1().border_color(th.shade),
        "edge-accent" => s.border_1().border_color(th.accent),
        "edge-warning" => s.border_1().border_color(th.warning),
        "bg-header" => s.bg(th.headerbar),
        "bg-plot" => s.bg(th.lcd),
        "bg-accent-soft" => s.bg(with_alpha(th.accent, 0.18)),
        "px-pill" => s.px(px(8.)),
        "h-line" => s.h(px(1.)),
        "w-line" => s.w(px(1.)),
        "bg-view" => s.bg(th.view),
        "rounded-graph" => s.rounded(rem(10.)),
        "edge-ring" => s.border_2().border_color(th.accent),
        "bg-tick" => s.bg(th.text_tertiary),
        "bg-tick-current" => s.bg(th.text_secondary),
        "bg-key-lit" => s.bg(with_alpha(th.accent, 0.6)),
        "bg-mark" => s.bg(th.accent_text),
        "rounded-key" => s.rounded(px(4.)),
        // The shade of the main window, in the clear margin around it.
        "shadow-frame" => s.shadow(vec![
            BoxShadow { color: gpui::hsla(0., 0., 0., 0.28), offset: gpui::point(px(0.), px(2.)), blur_radius: px(crate::window_chrome::SHADOW_MARGIN - 2.), spread_radius: px(0.), inset: false },
            BoxShadow { color: gpui::hsla(0., 0., 0., 0.14), offset: Default::default(), blur_radius: px(2.), spread_radius: px(1.), inset: false },
        ]),
        "gap-meter" => s.gap(px(3.)),
        "w-meter" => s.w(px(6.)),
        "meter-lamp" => s.top_0().left_0().right_0().h(px(4.)),
        "meter-way" => s.top(px(6.)).bottom_0().left_0().right_0(),
        "meter-fill-x" => s.top_0().bottom_0().left_0(),
        "meter-mark" => s.top_0().bottom_0().ml(px(-2.)).w(px(2.)),
        "bg-secondary" => s.bg(th.text_secondary),
        "meter-fill-y" => s.bottom_0().left_0().right_0(),
        "bg-meter-low" => s.bg(th.meter_low),
        "bg-meter-high" => s.bg(th.meter_high),
        "shadow-window" => s.shadow(window_shadow(th, 0.22)),
        "shadow-window-front" => s.shadow(window_shadow(th, 0.36)),
        "h-menu-item" => s.h(rem(MENU_ITEM)),
        "px-menu-item" => s.px(px(10.)),
        "w-switch" => s.w(px(46.)),
        "h-switch" => s.h(px(26.)),
        "p-switch" => s.p(px(3.)),
        "rounded-switch" => s.rounded(px(13.)),
        "bg-switch" => s.bg(fill(0.20)),
        "px-field" => s.px(px(10.)),
        "px-toast" => s.px(px(18.)),
        "py-toast" => s.py(px(9.)),
        "ring-field" => s.shadow(halo(th.accent)),
        "ring-invalid" => s.shadow(halo(th.error)),
        "opacity-50" => s.opacity(0.5),
        "ring-focus" => s.shadow(halo(with_alpha(th.accent, 0.5))),
        _ => {
            debug_assert!(false, "unknown Adwaita token {token}");
            s
        }
    };
}

/// An outline in place of a border, which would take room, and the shade it casts.
fn window_shadow(th: Theme, strength: f32) -> Vec<BoxShadow> {
    let shade = |color, y, blur, spread| BoxShadow {
        color, offset: gpui::point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(spread), inset: false,
    };
    vec![shade(gpui::hsla(0., 0., 0., strength), 6., 28., 0.), shade(th.shade.into(), 0., 0., 1.)]
}

/// Inside, as in libadwaita. An outer one would show through a translucent fill.
fn halo(color: gpui::Rgba) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: color.into(),
        offset: Default::default(),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: true,
    }]
}

/// How an area arranges what it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Layout {
    #[default]
    Block,
    Centre,
    Line(f32),
    Stack(f32),
    /// From the top to the bottom, with the room between them.
    Spread,
    /// Side by side, each as tall as the place.
    Fill,
}

/// An area that holds other content. Styles place it; its look comes from the prototype.
#[derive(IntoElement)]
pub(crate) struct Surface {
    place: gpui::Stateful<Div>,
    id: ElementId,
    variant: &'static str,
    layout: Layout,
    /// Room at the top, right, bottom and left of the content.
    inset: [f32; 4],
    corners: Corners<Pixels>,
    focused: bool,
    current: bool,
    invalid: bool,
    children: Vec<AnyElement>,
}

/// Dims the window behind a dialog, which it centres, and keeps presses from it.
pub(crate) fn scrim(id: impl Into<ElementId>) -> Surface {
    let mut scrim = Surface::new(id, "scrim");
    scrim.place = scrim.place.absolute().inset_0().occlude();
    scrim
}

/// A dialog with a title bar (AdwDialog). Its content reaches the edges.
pub(crate) fn dialog(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "dialog")
}

/// A short question (AdwAlertDialog).
pub(crate) fn alert(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "alert")
}

/// A message that goes away by itself.
pub(crate) fn toast(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "toast")
}

/// A piece of a menu that is dragged about.
pub(crate) fn menu(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "menu").size_full()
}

/// The box of a number with its steps.
pub(crate) fn spin(id: impl Into<ElementId>, compact: bool, focused: bool) -> Surface {
    Surface { focused, ..Surface::new(id, if compact { "spin-compact" } else { "spin" }).w_full() }
}

impl Surface {
    pub(crate) fn line(self, gap: f32) -> Self { Self { layout: Layout::Line(gap), ..self } }

    pub(crate) fn inset(self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self { inset: [top, right, bottom, left], ..self }
    }

    pub(crate) fn stack(self, gap: f32) -> Self { Self { layout: Layout::Stack(gap), ..self } }

    pub(crate) fn current(self, current: bool) -> Self { Self { current, ..self } }

    pub(crate) fn centre(self) -> Self { Self { layout: Layout::Centre, ..self } }

    pub(crate) fn spread(self) -> Self { Self { layout: Layout::Spread, ..self } }

    pub(crate) fn fill(self) -> Self { Self { layout: Layout::Fill, ..self } }

    /// The corners it shares with the main window, which GPUI does not clip.
    pub(crate) fn corners(self, corners: Corners<Pixels>) -> Self { Self { corners, ..self } }

    /// A number among others in a table, whose rows already set it apart.
    pub(crate) fn plain(self, plain: bool) -> Self {
        Self { variant: if plain { "spin-plain" } else { self.variant }, ..self }
    }
}

/// The picture of a switch, for a control that carries its role and its press (GtkSwitch).
pub(crate) fn switch(on: bool) -> Surface {
    Surface { current: on, ..Surface::new("switch", "switch") }
        .child(Surface::new("thumb", "thumb").when(on, |d| d.ml(px(20.))).size(px(20.)))
}

/// Things that belong together, one under the other. The padding is the caller's.
pub(crate) fn card(id: impl Into<ElementId>, gap: f32) -> Surface {
    Surface { layout: Layout::Stack(gap), ..Surface::new(id, "card") }
}

/// A quiet box in a card or a bar.
pub(crate) fn well(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "well")
}

/// A short reading beside a title. `alarm` is for one that must not be missed.
pub(crate) fn badge(id: impl Into<ElementId>, alarm: bool) -> Surface {
    Surface { invalid: alarm, ..Surface::new(id, "badge") }
}

/// The ground of a window inside the main one.
pub(crate) fn window(id: impl Into<ElementId>, maximized: bool, front: bool) -> Surface {
    Surface { current: front, layout: Layout::Stack(0.), ..Surface::new(id, if maximized { "window-full" } else { "window" }) }
        .size_full()
}

/// The main window where it draws its own frame: its shade, which lies behind, or its edge, which lies on top.
pub(crate) fn frame(edge: bool, corners: Corners<Pixels>) -> Surface {
    Surface::new(if edge { "frame-edge" } else { "frame" }, if edge { "frame-edge" } else { "frame" })
        .corners(corners).absolute().inset_0()
}

/// How loud the two sides of a sound are. `line` shows the louder one alone.
pub(crate) fn meter(line: bool, peaks: (f32, f32)) -> adw_meter::AdwMeterProps {
    adw_meter::AdwMeterProps {
        shape: if line { "line" } else { "columns" }.to_owned(),
        left: 100. - loudness(peaks.0),
        right: 100. - loudness(peaks.1),
        ..adw_meter::AdwMeterProps::new()
    }
}

/// A share of the way from -60 dB to full scale, from 0 to 100.
fn loudness(level: f32) -> f64 { (f64::from(crate::clock::meter_fraction(level)) * 1e4).round() / 100. }

/// One side of a sound beside its numbers: a bar for the average and a mark at the peak.
#[derive(IntoElement)]
pub(crate) struct Reading {
    place: Div,
    id: ElementId,
    props: adw_meter::AdwMeterProps,
}

pub(crate) fn reading(id: impl Into<ElementId>, peak: f32, average: f32, accent: bool) -> Reading {
    let props = adw_meter::AdwMeterProps {
        shape: "reading".to_owned(),
        left: 100. - loudness(peak),
        average: loudness(average),
        accent,
        ..adw_meter::AdwMeterProps::new()
    };
    Reading { place: div(), id: id.into(), props }
}

impl Styled for Reading {
    fn style(&mut self) -> &mut StyleRefinement { self.place.style() }
}

impl RenderOnce for Reading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui::AppContext as _;
        let props = self.props;
        let control = window.use_keyed_state((self.id, "reading"), cx, |_, cx| cx.new(|_| adw_meter::AdwMeter::new(props.clone(), resolve)));
        let control = control.read(cx).clone();
        control.update(cx, |control, cx| control.set_props(props, cx));
        self.place.child(control)
    }
}

/// A key of a piano.
pub(crate) fn piano_key(black: bool, pressed: bool) -> Surface {
    Surface { current: pressed, ..Surface::new("key", if black { "key-black" } else { "key-white" }) }.size_full()
}

struct SurfaceState {
    control: Entity<adw_surface::AdwSurface>,
    layout: Rc<Cell<(Layout, [f32; 4])>>,
    corners: Rc<Cell<Corners<Pixels>>>,
    children: Rc<RefCell<Vec<AnyElement>>>,
}

impl Surface {
    fn new(id: impl Into<ElementId>, variant: &'static str) -> Self {
        let id = id.into();
        let layout = match variant {
            "scrim" | "check" | "radio" => Layout::Centre,
            "spin" | "spin-compact" => Layout::Line(0.),
            _ => Layout::Block,
        };
        Self {
            place: div().id(id.clone()).flex().flex_none(),
            id, variant, layout,
            inset: [0.; 4],
            corners: Corners::default(),
            focused: false,
            current: false,
            invalid: false,
            children: Vec::new(),
        }
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        self.place.style()
    }
}

impl InteractiveElement for Surface {
    fn interactivity(&mut self) -> &mut gpui::Interactivity { self.place.interactivity() }
}

impl StatefulInteractiveElement for Surface {}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Surface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use adw_surface::{AdwSurface, AdwSurfaceProps};
        use gpui::AppContext as _;
        let props = AdwSurfaceProps {
            variant: self.variant.to_owned(),
            focused: self.focused,
            invalid: self.invalid,
            current: self.current,
            disabled: false,
        };
        let state = window.use_keyed_state((self.id, "surface"), cx, |_, cx| {
            let children = Rc::<RefCell<Vec<AnyElement>>>::default();
            let content_of = children.clone();
            let layout = Rc::new(Cell::new((self.layout, self.inset)));
            let arrange = layout.clone();
            let corners = Rc::new(Cell::new(self.corners));
            let shape = corners.clone();
            let control = AdwSurface::new(props.clone(), resolve)
                .with_style_projection(move |_, style| {
                    style.flex_grow = Some(1.);
                    style.min_size.width = Some(px(0.).into());
                    let corners = shape.get();
                    if corners != Corners::default() {
                        style.corner_radii.top_left = Some(corners.top_left.into());
                        style.corner_radii.top_right = Some(corners.top_right.into());
                        style.corner_radii.bottom_left = Some(corners.bottom_left.into());
                        style.corner_radii.bottom_right = Some(corners.bottom_right.into());
                    }
                })
                .with_content(move |_, _| {
                    let (layout, [top, right, bottom, left]) = arrange.get();
                    let content = div().size_full().min_w_0().pt(px(top)).pr(px(right)).pb(px(bottom)).pl(px(left));
                    match layout {
                        Layout::Block => content,
                        Layout::Centre => content.flex().items_center().justify_center(),
                        Layout::Line(gap) => content.flex().items_center().gap(px(gap)),
                        Layout::Stack(gap) => content.flex().flex_col().gap(px(gap)),
                        Layout::Spread => content.flex().flex_col().items_center().justify_between(),
                        Layout::Fill => content.flex(),
                    }
                    .children(content_of.take())
                    .into_any_element()
                });
            let control = cx.new(|_| control);
            SurfaceState { control, layout, corners, children }
        });
        let (control, children) = {
            let state = state.read(cx);
            state.layout.set((self.layout, self.inset));
            state.corners.set(self.corners);
            (state.control.clone(), state.children.clone())
        };
        control.update(cx, |control, cx| control.set_props(props, cx));
        children.replace(self.children);
        self.place.child(control)
    }
}

/// The list a row belongs to, which sets its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum List {
    /// Results in a dialog.
    Plain,
    Table,
    Menu,
    /// The tracks of the arrangement.
    Tracks,
    /// The channels of the mixer.
    Strips,
}

/// One member of a list that keeps the focus and the keys itself. The methods of a GPUI element
/// give it its place among the others; its look comes from the prototype.
#[derive(IntoElement)]
pub(crate) struct Row {
    place: gpui::Stateful<Div>,
    id: ElementId,
    label: SharedString,
    list: List,
    role: Role,
    selected: Option<bool>,
    current: bool,
    disabled: bool,
    press: Option<RowPress>,
    context: Option<Context>,
    children: Vec<AnyElement>,
}

/// Calls what opens the menu of a control, outside of the borrow: it can draw the control again.
fn open_menu(context: &RefCell<Option<Context>>, x: f64, y: f64, window: &mut Window, cx: &mut App) {
    let open = context.borrow().clone();
    if let Some(open) = open {
        open(gpui::point(px(x as f32), px(y as f32)), window, cx);
    }
}

type RowPress = Rc<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;

pub(crate) fn row(id: impl Into<ElementId>, list: List, label: impl Into<SharedString>) -> Row {
    let id = id.into();
    let (label, role) = (label.into(), match list {
        List::Table => Role::Row,
        List::Menu => Role::MenuItem,
        _ => Role::ListBoxOption,
    });
    let place = div();
    #[cfg(test)]
    let place = {
        let id = id.clone();
        place.on_children_prepainted(move |bounds, window, cx| {
            if let Some(bounds) = bounds.first() {
                super::test_press::place(window.window_handle().window_id(), &id, *bounds, cx);
            }
        })
    };
    Row {
        place: place.id(id.clone()).flex().flex_none(),
        id, label, list, role,
        selected: None,
        current: false,
        disabled: false,
        press: None,
        context: None,
        children: Vec::new(),
    }
}

impl Row {
    pub(crate) fn kind(self, role: Role) -> Self { Self { role, ..self } }

    pub(crate) fn selected(self, selected: bool) -> Self { Self { selected: Some(selected), ..self } }

    /// The keys are on this row.
    pub(crate) fn current(self, current: bool) -> Self { Self { current, ..self } }

    pub(crate) fn disabled(self, disabled: bool) -> Self { Self { disabled, ..self } }

    /// Heard for the pointer and for assistive technology. The keys go to the list.
    pub(crate) fn on_press(self, press: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self { press: Some(Rc::new(press)), ..self }
    }

    /// Opens a menu where the row is pressed with the secondary button or for long.
    pub(crate) fn on_context_menu(self, open: impl Fn(gpui::Point<Pixels>, &mut Window, &mut App) + 'static) -> Self {
        Self { context: Some(Rc::new(open)), ..self }
    }
}

impl Styled for Row {
    fn style(&mut self) -> &mut StyleRefinement { self.place.style() }
}

impl InteractiveElement for Row {
    fn interactivity(&mut self) -> &mut gpui::Interactivity { self.place.interactivity() }
}

impl StatefulInteractiveElement for Row {}

impl ParentElement for Row {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) { self.children.extend(elements); }
}

struct RowState {
    control: Entity<adw_row::AdwRow>,
    children: Rc<RefCell<Vec<AnyElement>>>,
    context: Rc<RefCell<Option<Context>>>,
    _menus: Subscription,
}

impl RenderOnce for Row {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use adw_row::{AdwRow, AdwRowProps, AdwRowSignal};
        let list = self.list;
        let props = AdwRowProps {
            variant: match list {
                List::Plain => "list",
                List::Table => "table",
                List::Menu => "menu",
                List::Tracks => "track",
                List::Strips => "strip",
            }.to_owned(),
            // The check of a menu item shows that it is on.
            selected: self.selected.unwrap_or(false) && list != List::Menu,
            current: self.current,
            disabled: self.disabled,
            menu: self.context.is_some(),
        };
        let state = window.use_keyed_state((self.id.clone(), "row"), cx, |window, cx| {
            let children = Rc::<RefCell<Vec<AnyElement>>>::default();
            let content = children.clone();
            thread_local! {
                static SCOPE: adw_row::ContextScope = adw_row::ContextScope::new(resolve);
            }
            let control = SCOPE
                .with(|scope| AdwRow::mount(props.clone(), scope, cx))
                .unwrap_or_else(|_| unreachable!("the scope has a style resolver"));
            control.update(cx, |control, cx| {
                control.set_style_projection(|_, style| {
                    style.flex_grow = Some(1.);
                    style.min_size.width = Some(px(0.).into());
                }, cx);
                control.set_content(move |_, _| {
                    let content = div().flex_1().min_w_0().flex().children(content.take());
                    match list {
                        List::Plain => content.items_center().gap(px(10.)),
                        List::Table => content.items_center().gap(px(12.)),
                        List::Menu => content.items_center(),
                        List::Tracks => content.flex_col().gap(px(4.)),
                        List::Strips => content.h_full().flex_col().gap(px(6.)),
                    }
                    .into_any_element()
                }, cx);
            });
            let context = Rc::<RefCell<Option<Context>>>::default();
            let open = context.clone();
            let menus = window.subscribe(&control, cx, move |_, signal: &AdwRowSignal, window, cx| {
                let AdwRowSignal::menuAsked(at) = signal;
                open_menu(&open, at.x, at.y, window, cx);
            });
            RowState { control, children, context, _menus: menus }
        });
        let (control, children) = {
            let state = state.read(cx);
            state.context.replace(self.context);
            (state.control.clone(), state.children.clone())
        };
        control.update(cx, |control, cx| control.set_props(props, cx));
        children.replace(self.children);
        #[cfg(test)]
        super::test_press::register(
            &self.id,
            super::test_press::Facts {
                label: self.label.clone(),
                role: self.role,
                selected: self.selected,
                disabled: self.disabled,
            },
            None,
            window,
            cx,
        );
        self.place
            .role(self.role)
            .aria_label(self.label)
            .when_some(self.selected, |d, on| d.aria_selected(on))
            .when(self.current, |d| d.aria_active_descendant())
            .when_some(self.press.filter(|_| !self.disabled), |d, press| {
                proto_ui_gpui_support::on_press(d, move |event, window, cx| press(event, window, cx))
            })
            .child(control)
    }
}

/// What moves along a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    Slider,
    Fader,
    Scrollbar,
    /// The edge between two panes side by side, or one above the other.
    Columns,
    Rows,
}

/// The picture of a scalar control. Places are shares of the way, from the left or from the top.
#[derive(IntoElement)]
pub(crate) struct Scale {
    shape: Shape,
    at: f64,
    fill: Option<(f64, f64)>,
    extent: f64,
    active: bool,
    focused: bool,
    printed: Vec<AnyElement>,
}

pub(crate) fn scale(shape: Shape, at: f64) -> Scale {
    Scale { shape, at, fill: None, extent: 0., active: false, focused: false, printed: Vec::new() }
}

impl Scale {
    /// The highlight, between two places in any order.
    pub(crate) fn fill(self, a: f64, b: f64) -> Self { Self { fill: Some((a.min(b), a.max(b))), ..self } }

    /// The length of the thumb of a scrollbar.
    pub(crate) fn extent(self, extent: f64) -> Self { Self { extent, ..self } }

    pub(crate) fn state(self, display: super::scalar::Display) -> Self {
        Self { active: display.active, focused: display.focus_visible, ..self }
    }
}

/// A printed scale, under the picture.
impl ParentElement for Scale {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) { self.printed.extend(elements); }
}

struct ScaleState {
    control: Entity<adw_scale::AdwScale>,
    printed: Rc<RefCell<Vec<AnyElement>>>,
}

impl RenderOnce for Scale {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use adw_scale::{AdwScale, AdwScaleProps};
        let share = |at: f64| (at.clamp(0., 1.) * 1e4).round() / 100.;
        let (start, end) = self.fill.unwrap_or_default();
        let props = AdwScaleProps {
            shape: match self.shape {
                Shape::Slider => "horizontal",
                Shape::Fader => "vertical",
                Shape::Scrollbar => "scrollbar",
                Shape::Columns => "splitter-x",
                Shape::Rows => "splitter-y",
            }.to_owned(),
            at: share(self.at),
            start: share(start),
            end: share(end),
            extent: share(self.extent),
            active: self.active,
            focused: self.focused,
        };
        let state = window.use_keyed_state("scale", cx, |_, cx| {
            thread_local! {
                static SCOPE: adw_scale::ContextScope = adw_scale::ContextScope::new(resolve);
            }
            let control = SCOPE
                .with(|scope| AdwScale::mount(props.clone(), scope, cx))
                .unwrap_or_else(|_| unreachable!("the scope has a style resolver"));
            let printed = Rc::<RefCell<Vec<AnyElement>>>::default();
            let content = printed.clone();
            control.update(cx, |control, cx| {
                control.set_content(move |_, _| div().absolute().inset_0().children(content.take()).into_any_element(), cx);
            });
            ScaleState { control, printed }
        });
        let (control, printed) = {
            let state = state.read(cx);
            (state.control.clone(), state.printed.clone())
        };
        control.update(cx, |control, cx| control.set_props(props, cx));
        printed.replace(self.printed);
        div().size_full().child(control)
    }
}

/// The picture of a knob at `at`, with the highlight from `zero`. Both are shares of its turn.
#[derive(IntoElement)]
pub(crate) struct Dial {
    /// The side at the default font size.
    pub size: f32,
    pub at: f64,
    pub zero: f64,
    pub focused: bool,
}

impl RenderOnce for Dial {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use adw_dial::{AdwDial, AdwDialProps};
        use gpui::AppContext as _;
        const RADIUS: f64 = 29.;
        let angle = |share: f64| 135. + 270. * share.clamp(0., 1.);
        let arc = |a: f64, z: f64| {
            let point = |share: f64| {
                let (sin, cos) = angle(share).to_radians().sin_cos();
                (32. + RADIUS * cos, 32. + RADIUS * sin)
            };
            let ((x0, y0), (x1, y1)) = (point(a), point(z));
            let large = u8::from((z - a) * 270. > 180.);
            format!("M{x0:.3} {y0:.3}A{RADIUS} {RADIUS} 0 {large} 1 {x1:.3} {y1:.3}")
        };
        let (a, z) = (self.at.min(self.zero), self.at.max(self.zero));
        let props = AdwDialProps {
            trough: arc(0., 1.),
            fill: if z - a > 0.002 { arc(a, z) } else { String::new() },
            turn: format!("rotate({:.2} 32 32)", angle(self.at)),
            size: f64::from(gpui::rems(self.size / 16.).to_pixels(window.rem_size()).as_f32()),
            focused: self.focused,
        };
        let dial = window.use_keyed_state("dial", cx, |_, cx| cx.new(|_| AdwDial::new(props.clone(), resolve)));
        let dial = dial.read(cx).clone();
        dial.update(cx, |dial, cx| dial.set_props(props, cx));
        div().size(gpui::rems(self.size / 16.)).child(dial)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Variant {
    #[default]
    Default,
    Suggested,
    Destructive,
    /// A state that is easy to forget and changes what is heard, such as solo.
    Caution,
    Flat,
    /// One of a linked group; the chosen one is raised out of the trough.
    Segment,
    /// Red under the pointer, as Windows closes a window.
    Close,
    /// No paint of its own, for a control whose content shows its state.
    Bare,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Suggested => "suggested",
            Self::Destructive => "destructive",
            Self::Caution => "caution",
            Self::Flat => "flat",
            Self::Segment => "segment",
            Self::Close => "close",
            Self::Bare => "bare",
        }
    }
}

/// Where the control sits: on its own, in a tool bar, or as a row of a list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Size {
    #[default]
    Regular,
    Compact,
    /// A single letter in a track header.
    Mini,
    /// An icon over its label, in the panel rail.
    Tile,
    Row,
    /// Lines of text in a panel or a strip. They set the height.
    Card,
    /// A value in running text.
    Inline,
    /// An icon in the bar beside a scrollbar.
    Strip,
    /// A button of the window, with a disc inside an area as high as the title bar.
    Caption,
    /// The same as a plain cell, for Windows.
    CaptionWide,
}

/// The prototype's name for a native role.
fn role_name(role: Role) -> &'static str {
    match role {
        Role::Button => "button",
        Role::Switch => "switch",
        Role::CheckBox => "checkbox",
        Role::Tab => "tab",
        Role::RadioButton => "radio",
        Role::ComboBox => "combobox",
        Role::MenuItem => "menuitem",
        Role::ListBoxOption => "option",
        _ => {
            debug_assert!(false, "{role:?} is not the role of a pressable control");
            "button"
        }
    }
}

type Navigate = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Enter = Rc<dyn Fn(&mut Window, &mut App)>;
type Context = Rc<dyn Fn(gpui::Point<Pixels>, &mut Window, &mut App)>;
type Press = Rc<dyn Fn(&Activation, &mut Window, &mut App)>;

/// What the mounted control reads back from the element that was built last.
#[derive(Default)]
struct Shared {
    children: RefCell<Vec<AnyElement>>,
    press: RefCell<Option<Press>>,
    context: RefCell<Option<Context>>,
    authority: RefCell<UiAuthority>,
    /// How the press under way began, and what the editor showed at that time.
    began: RefCell<Option<(ActivationOrigin, UiAuthority)>>,
    bounds: Cell<Option<gpui::Bounds<Pixels>>>,
    fill: Cell<bool>,
    gap: Cell<Pixels>,
}

impl Shared {
    fn begin(&self, origin: ActivationOrigin) {
        *self.began.borrow_mut() = Some((origin, self.authority.borrow().clone()));
    }
}

#[derive(Clone, PartialEq)]
struct Props {
    label: SharedString,
    role: Role,
    variant: Variant,
    size: &'static str,
    selected: bool,
    disabled: bool,
    popup_open: bool,
    tab_stop: bool,
    menu: bool,
}

/// The generated controls differ in what they tell assistive technology and where the state shows.
enum Control {
    Button(Entity<adw_button::AdwButton>),
    Toggle(Entity<adw_toggle::AdwToggle>),
    Caption(Entity<adw_caption::AdwCaption>),
}

struct State {
    control: Control,
    props: Props,
    shared: Rc<Shared>,
    _presses: Subscription,
}

macro_rules! generated {
    ($crate_:ident, $Props:ident, $props:expr) => {
        $crate_::$Props {
            label: $props.label.to_string(),
            role: role_name($props.role).to_owned(),
            variant: $props.variant.name().to_owned(),
            size: $props.size.to_owned(),
            selected: $props.selected,
            disabled: $props.disabled,
            popupOpen: $props.popup_open,
            tabStop: $props.tab_stop,
            menu: $props.menu,
        }
    };
}

macro_rules! mount {
    ($crate_:ident, $Name:ident, $Props:ident, $Signal:ident, $props:expr, $shared:expr, $window:expr, $cx:expr) => {{
        thread_local! {
            static SCOPE: $crate_::ContextScope = $crate_::ContextScope::new(resolve);
        }
        let props: $crate_::$Props = generated!($crate_, $Props, $props);
        let control = SCOPE
            .with(|scope| $crate_::$Name::mount(props, scope, $cx))
            .unwrap_or_else(|_| unreachable!("the scope has a style resolver"));
        let content = $shared.clone();
        control.update($cx, |control, cx| {
            control.set_style_projection(|_, style| {
                style.flex_grow = Some(1.);
                style.min_size.width = Some(px(0.).into());
            }, cx);
            control.set_content(
                move |_, _| {
                    div()
                        .flex()
                        .items_center()
                        .gap(content.gap.get())
                        .min_w_0()
                        .when(content.fill.get(), |d| d.flex_1())
                        .children(content.children.take())
                        .into_any_element()
                },
                cx,
            );
        });
        let shared = $shared.clone();
        let presses = $window.subscribe(&control, $cx, move |_, signal: &$crate_::$Signal, window, cx| {
            match signal {
                $crate_::$Signal::activated(event) => press(&shared, event.selected, window, cx),
                $crate_::$Signal::menuAsked(at) => open_menu(&shared.context, at.x, at.y, window, cx),
            }
        });
        (control, presses)
    }};
}

impl State {
    fn new(props: Props, selectable: bool, window: &mut Window, cx: &mut App) -> Self {
        let shared = Rc::<Shared>::default();
        let (control, presses) = if selectable {
            let (control, presses) =
                mount!(adw_toggle, AdwToggle, AdwToggleProps, AdwToggleSignal, props, shared, window, cx);
            (Control::Toggle(control), presses)
        } else if props.size == "caption" {
            let (control, presses) =
                mount!(adw_caption, AdwCaption, AdwCaptionProps, AdwCaptionSignal, props, shared, window, cx);
            (Control::Caption(control), presses)
        } else {
            let (control, presses) =
                mount!(adw_button, AdwButton, AdwButtonProps, AdwButtonSignal, props, shared, window, cx);
            (Control::Button(control), presses)
        };
        Self { control, props, shared, _presses: presses }
    }

    #[cfg(test)]
    fn focus(&self, window: &mut Window, cx: &mut App) {
        match &self.control {
            Control::Button(control) => control.update(cx, |control, cx| control.actions(cx).focusSelf(window)),
            Control::Toggle(control) => control.update(cx, |control, cx| control.actions(cx).focusSelf(window)),
            Control::Caption(control) => control.update(cx, |control, cx| control.actions(cx).focusSelf(window)),
        }
    }

    fn set_props(&mut self, props: Props, cx: &mut App) {
        if self.props == props {
            return;
        }
        match &self.control {
            Control::Button(control) => {
                let next = generated!(adw_button, AdwButtonProps, props);
                control.update(cx, |control, cx| control.set_props(next, cx));
            }
            Control::Caption(control) => {
                let next = generated!(adw_caption, AdwCaptionProps, props);
                control.update(cx, |control, cx| control.set_props(next, cx));
            }
            Control::Toggle(control) => {
                let next = generated!(adw_toggle, AdwToggleProps, props);
                control.update(cx, |control, cx| control.set_props(next, cx));
            }
        }
        self.props = props;
    }
}

fn press(shared: &Rc<Shared>, selected: bool, window: &mut Window, cx: &mut App) {
    let began = shared.began.take();
    // The project or the selection changed under the pointer: the press meant something else.
    if began.as_ref().is_some_and(|(_, authority)| *authority != *shared.authority.borrow()) {
        return;
    }
    let Some(listener) = shared.press.borrow().clone() else { return };
    let bounds = shared.bounds.get();
    let origin = began.map_or(ActivationOrigin::Assistive, |(origin, _)| origin);
    let activation = Activation {
        origin,
        selected,
        position: if origin == ActivationOrigin::Pointer {
            Some(window.mouse_position())
        } else {
            bounds.map(|bounds| bounds.bottom_left())
        },
        modifiers: window.modifiers(),
    };
    let _anchor = bounds.map(|bounds| {
        ActivationOriginGuard::enter_owned(window, bounds, Rc::as_ptr(shared) as usize)
    });
    listener(&activation, window, cx);
}

/// A button, or a toggle once it has a `selected` state.
#[derive(IntoElement)]
pub(crate) struct Button {
    place: Div,
    id: ElementId,
    label: SharedString,
    text: Option<SharedString>,
    icon: Option<&'static str>,
    tint: Option<gpui::Rgba>,
    leading: Option<AnyElement>,
    fill: bool,
    drops: bool,
    children: Vec<AnyElement>,
    role: Role,
    variant: Variant,
    size: Size,
    selected: Option<bool>,
    disabled: bool,
    tab_stop: bool,
    tooltip: Option<SharedString>,
    authority: UiAuthority,
    navigation: Option<(usize, usize, Navigate)>,
    press: Option<Press>,
    enter: Option<Enter>,
    context: Option<Context>,
}

/// A control with visible text, which is also its name.
pub(crate) fn button(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Button {
    let text = text.into();
    Button { text: Some(text.clone()), ..Button::new(id.into(), text) }
}

/// A control that shows only an icon. Its name appears when the pointer rests on it.
pub(crate) fn icon_button(id: impl Into<ElementId>, icon: &'static str, label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button { icon: Some(icon), tooltip: Some(label.clone()), ..Button::new(id.into(), label) }.flat()
}

/// One member of a `linked` group.
pub(crate) fn segment(id: impl Into<ElementId>, text: impl Into<SharedString>, selected: bool) -> Button {
    button(id, text).compact().variant(Variant::Segment).selected(selected)
}

/// The trough that joins segments into one control (AdwToggleGroup).
pub(crate) fn linked(id: impl Into<ElementId>) -> Surface {
    Surface { layout: Layout::Line(2.), ..Surface::new(id, "linked") }
}

/// The colour that stands for a track, a band or a source.
pub(crate) fn dot(id: impl Into<ElementId>, color: gpui::Rgba) -> Dot {
    Dot { place: div().flex_none(), id: id.into(), color, size: 10. }
}

#[derive(IntoElement)]
pub(crate) struct Dot {
    place: Div,
    id: ElementId,
    color: gpui::Rgba,
    size: f32,
}

impl Dot {
    /// The small one, a mark on an icon.
    pub(crate) fn mark(self) -> Self { Self { size: 7., ..self } }
}

impl Styled for Dot {
    fn style(&mut self) -> &mut StyleRefinement { self.place.style() }
}

impl RenderOnce for Dot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use adw_dot::{AdwDot, AdwDotProps};
        use gpui::AppContext as _;
        let props = AdwDotProps {
            color: format!("#{:06x}", u32::from(self.color) >> 8),
            size: f64::from(self.size),
        };
        let dot = window.use_keyed_state((self.id, "dot"), cx, |_, cx| cx.new(|_| AdwDot::new(props.clone(), resolve)));
        let dot = dot.read(cx).clone();
        dot.update(cx, |dot, cx| dot.set_props(props, cx));
        // GPUI drawings take no alpha in a colour.
        self.place.size(px(self.size)).opacity(self.color.a).child(dot)
    }
}

/// The ground of a part of the main window.
pub(crate) fn pane(id: impl Into<ElementId>) -> Surface { Surface::new(id, "pane") }

/// A bar at the start of a part of the window, or at its end.
pub(crate) fn bar(id: impl Into<ElementId>, end: bool) -> Surface {
    Surface { layout: Layout::Line(0.), ..Surface::new(id, if end { "bar-end" } else { "bar" }) }
}

/// The bar at the top of a window, or the one that takes its place at the bottom of a phone.
pub(crate) fn header(id: impl Into<ElementId>, end: bool) -> Surface {
    Surface { layout: Layout::Line(0.), ..Surface::new(id, if end { "header-end" } else { "header" }) }
}

/// The head of a lane. `current` is for the lane that is edited.
pub(crate) fn lane(id: impl Into<ElementId>, current: bool) -> Surface {
    Surface { current, ..Surface::new(id, "lane") }
}

/// The head of a lane that stands on the ground of its plot.
pub(crate) fn plot_lane(id: impl Into<ElementId>) -> Surface { Surface::new(id, "lane-plot") }

/// The empty corner above a column of lane heads, or below it.
pub(crate) fn corner(id: impl Into<ElementId>, end: bool) -> Surface {
    Surface::new(id, if end { "corner-end" } else { "corner" })
}

/// A message in the flow of the window, with its answer at the end.
pub(crate) fn banner(id: impl Into<ElementId>) -> Surface {
    Surface { layout: Layout::Line(8.), ..Surface::new(id, "banner") }.w_full().inset(5., 12., 5., 12.)
}

/// A state that is worth a colour, beside a title.
pub(crate) fn pill(id: impl Into<ElementId>) -> Surface { Surface::new(id, "pill") }

/// Choices that float at the thing they are for.
pub(crate) fn popup(id: impl Into<ElementId>) -> Surface { Surface::new(id, "popup") }

/// The box that is being written in, over the thing it changes.
pub(crate) fn entry(id: impl Into<ElementId>, composing: bool) -> Surface {
    Surface { invalid: composing, ..Surface::new(id, "entry") }
}

/// The line between two groups.
pub(crate) fn line(id: impl Into<ElementId>) -> Surface { Surface::new(id, "line").w_full() }

/// A side of a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge { Top, Bottom, Left }

pub(crate) trait Edged: ParentElement + Styled + Sized {
    /// A line along one side of a box, over what the box already holds. It takes no room.
    fn edge(self, id: impl Into<ElementId>, edge: Edge) -> Self {
        let line = match edge {
            Edge::Top => line(id).top_0().left_0(),
            Edge::Bottom => line(id).bottom_0().left_0(),
            Edge::Left => Surface::new(id, "line-upright").h_full().top_0().left_0(),
        };
        self.relative().child(line.absolute())
    }
}

impl<T: ParentElement + Styled> Edged for T {}

/// The box of a drawing.
pub(crate) fn graph(id: impl Into<ElementId>) -> Surface { Surface::new(id, "graph") }

/// The ring of a point on a drawing.
pub(crate) fn ring(id: impl Into<ElementId>, shown: bool) -> Surface {
    Surface { current: shown, ..Surface::new(id, "ring") }.size_full()
}

/// The handle by which a sheet is dragged.
pub(crate) fn grip() -> Surface { Surface::new("grip", "grip").w(px(36.)).h(px(4.)) }

/// A step of a scale.
pub(crate) fn tick(id: impl Into<ElementId>, zero: bool) -> Surface {
    Surface { current: zero, ..Surface::new(id, "tick") }.w(px(if zero { 8. } else { 5. })).h(px(1.))
}

/// The light on a piano key that is part of a drawing.
pub(crate) fn key_light() -> Surface { Surface::new("key-light", "key-lit").size_full() }

/// The box of a check button (GtkCheckButton).
pub(crate) fn check(on: bool) -> Surface {
    Surface { current: on, ..Surface::new("check", "check") }
        .when(on, |d| d.child(svg().path(crate::assets::icon("check")).size(px(14.)).text_color(THEME.get().accent_text)))
}

/// The dot of a radio button (a grouped GtkCheckButton).
pub(crate) fn radio(on: bool) -> Surface {
    Surface { current: on, ..Surface::new("radio", "radio") }
        .when(on, |d| d.child(Surface::new("mark", "mark").size(px(8.))))
}

/// A control that shows its state in its content, such as a switch.
pub(crate) fn bare(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id.into(), label.into()).variant(Variant::Bare)
}

impl Button {
    fn new(id: ElementId, label: SharedString) -> Self {
        Self {
            place: div().flex().flex_none().items_center(),
            id,
            label,
            text: None,
            icon: None,
            tint: None,
            leading: None,
            fill: false,
            drops: false,
            children: Vec::new(),
            role: Role::Button,
            variant: Variant::default(),
            size: Size::default(),
            selected: None,
            disabled: false,
            tab_stop: true,
            tooltip: None,
            authority: UiAuthority::default(),
            navigation: None,
            press: None,
            enter: None,
            context: None,
        }
    }

    pub(crate) fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The control opens a menu, so it ends in a chevron.
    pub(crate) fn drops(mut self) -> Self {
        self.drops = true;
        self.role = Role::ComboBox;
        self
    }

    pub(crate) fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub(crate) fn flat(self) -> Self {
        self.variant(Variant::Flat)
    }

    pub(crate) fn suggested(self) -> Self {
        self.variant(Variant::Suggested)
    }

    pub(crate) fn compact(mut self) -> Self {
        self.size = Size::Compact;
        self
    }

    pub(crate) fn mini(mut self) -> Self {
        self.size = Size::Mini;
        self
    }

    pub(crate) fn tile(mut self) -> Self {
        self.size = Size::Tile;
        self.flat()
    }

    pub(crate) fn row(mut self) -> Self {
        self.size = Size::Row;
        self.fill().flat()
    }

    pub(crate) fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The control takes the width it is given and its content starts at the left.
    pub(crate) fn fill(mut self) -> Self {
        self.fill = true;
        self.place = self.place.w_full();
        self
    }

    /// Colours the icon where the colour carries the meaning, as for recording.
    pub(crate) fn tint(mut self, color: gpui::Rgba) -> Self {
        self.tint = Some(color);
        self
    }

    /// Shown before the text, in place of an icon.
    pub(crate) fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub(crate) fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// A press that began under another authority is dropped.
    pub(crate) fn authority(mut self, authority: UiAuthority) -> Self {
        self.authority = authority;
        self
    }

    /// Arrow keys, Home and End move through the `count` members of a group.
    pub(crate) fn navigation(
        mut self,
        position: usize,
        count: usize,
        go: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.navigation = Some((position, count, Rc::new(go)));
        self
    }

    /// The name for assistive technology where the visible text is too short.
    pub(crate) fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub(crate) fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub(crate) fn on_click(mut self, press: impl Fn(&Activation, &mut Window, &mut App) + 'static) -> Self {
        self.press = Some(Rc::new(press));
        self
    }

    /// Enter answers the dialog around the control. Space still presses the control.
    pub(crate) fn on_enter(mut self, enter: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.enter = Some(Rc::new(enter));
        self
    }

    /// Opens a menu at the pointer for the secondary button, or below the control for the menu key.
    pub(crate) fn on_context_menu(mut self, open: impl Fn(gpui::Point<Pixels>, &mut Window, &mut App) + 'static) -> Self {
        self.context = Some(Rc::new(open));
        self
    }
}

/// Styles place the control among its neighbours. Its look comes from the prototype.
impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        self.place.style()
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = THEME.get();
        let selectable = self.selected.is_some();
        let iconic = self.text.is_none() && self.children.is_empty();
        let mut props = Props {
            label: self.label.clone(),
            role: self.role,
            variant: self.variant,
            size: match (self.size, iconic) {
                (Size::Regular, _) if self.variant == Variant::Bare => "bare",
                (Size::Regular, false) => "default",
                (Size::Regular, true) => "icon",
                (Size::Compact, false) => "compact",
                (Size::Compact, true) => "icon-compact",
                (Size::Mini, _) => "mini",
                (Size::Tile, _) => "tile",
                (Size::Row, _) => "row",
                (Size::Card, _) => "card",
                (Size::Inline, _) => "inline",
                (Size::Strip, _) => "strip",
                (Size::Caption, _) => "caption",
                (Size::CaptionWide, _) => "caption-wide",
            },
            selected: self.selected.unwrap_or(false),
            disabled: self.disabled,
            popup_open: false,
            tab_stop: self.tab_stop,
            menu: self.context.is_some(),
        };
        let key = ElementId::from((self.id.clone(), if selectable { "toggle" } else { "button" }));
        let state = window.use_keyed_state(key, cx, |window, cx| State::new(props.clone(), selectable, window, cx));
        let shared = state.read(cx).shared.clone();
        props.popup_open = super::is_popup_owner(Rc::as_ptr(&shared) as usize);
        state.update(cx, |state, cx| state.set_props(props, cx));

        let fg = match self.variant {
            Variant::Suggested | Variant::Destructive => th.accent_text,
            Variant::Caution => th.on_track(),
            _ => self.tint.unwrap_or(th.text),
        };
        let glyph = |name: &'static str, size: f32| {
            svg().path(crate::assets::icon(name)).size(px(size)).flex_none().text_color(fg)
        };
        let mut children = Vec::with_capacity(4 + self.children.len());
        children.extend(self.leading);
        let icon_size = if self.size == Size::Strip { 10. } else { 16. };
        children.extend(self.icon.map(|name| glyph(name, icon_size).into_any_element()));
        children.extend(self.text.map(|text| {
            div()
                .when(self.fill, |d| d.flex_1())
                .min_w_0()
                .truncate()
                .child(text)
                .into_any_element()
        }));
        children.extend(self.children);
        children.extend(self.drops.then(|| glyph("chevron-down", 16.).into_any_element()));
        shared.children.replace(children);
        shared.fill.set(self.fill);
        shared.gap.set(px(if self.size == Size::Row { 12. } else { 6. }));
        let open = super::is_popup_owner(Rc::as_ptr(&shared) as usize);
        shared.press.replace(self.press);
        shared.context.replace(self.context);
        shared.authority.replace(self.authority);

        #[cfg(test)]
        super::test_press::register(
            &self.id,
            super::test_press::Facts {
                label: self.label.clone(),
                role: self.role,
                selected: self.selected,
                disabled: self.disabled,
            },
            Some({
                let state = state.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| {
                    state.update(cx, |state, cx| state.focus(window, cx));
                })
            }),
            window,
            cx,
        );

        let control = match &state.read(cx).control {
            Control::Button(control) => control.clone().into_any_element(),
            Control::Toggle(control) => control.clone().into_any_element(),
            Control::Caption(control) => control.clone().into_any_element(),
        };
        let pointer = shared.clone();
        let released = shared.clone();
        let keyboard = shared.clone();
        #[cfg(test)]
        let (test_id, window_id) = (self.id.clone(), window.window_handle().window_id());
        self.place
            // The control itself, which can be smaller than its place: a menu opens from it.
            .on_children_prepainted(move |bounds, _, _cx| {
                let Some(bounds) = bounds.first() else { return };
                shared.bounds.set(Some(*bounds));
                #[cfg(test)]
                super::test_press::place(window_id, &test_id, *bounds, _cx);
            })
            .id(self.id)
            .capture_any_mouse_down(move |_, _, _| pointer.begin(ActivationOrigin::Pointer))
            .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, _| drop(released.began.take()))
            .capture_key_down(move |event, window, cx| {
                if let Some(enter) = self.enter.as_ref().filter(|_| event.keystroke.key == "enter") {
                    enter(window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                } else if matches!(event.keystroke.key.as_str(), "space" | "enter") {
                    keyboard.begin(ActivationOrigin::Keyboard);
                }
            })
            .when_some(self.navigation, |d, (position, count, go)| {
                d.on_key_down(move |event, window, cx| {
                    let next = match event.keystroke.key.as_str() {
                        _ if count == 0 => return,
                        "left" | "up" => (position + count - 1) % count,
                        "right" | "down" => (position + 1) % count,
                        "home" => 0,
                        "end" => count - 1,
                        _ => return,
                    };
                    go(next, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                })
            })
            // What is behind the control must not take the press as well.
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_up(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            // An open menu says more than the name of its button.
            .when_some(self.tooltip.filter(|_| !open), |d, text| d.tooltip(move |_, cx| tooltip(text.clone(), cx)))
            .child(control)
    }
}

struct Tooltip(SharedString);

pub(crate) fn tooltip(text: SharedString, cx: &mut App) -> gpui::AnyView {
    use gpui::AppContext as _;
    cx.new(|_| Tooltip(text)).into()
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div().pt(px(6.)).child(Surface::new("hint", "hint").child(self.0.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A token that `resolve` does not know stops a debug build only once its rule applies, which
    /// for a caption button is on Wayland alone.
    #[test]
    fn every_token_of_the_prototypes_resolves() {
        let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../proto-ui-04/src");
        let mut seen = std::collections::BTreeSet::new();
        for file in std::fs::read_dir(sources).unwrap().map(|entry| entry.unwrap().path()) {
            if !file.file_name().unwrap().to_string_lossy().starts_with("adw-") { continue; }
            let text = std::fs::read_to_string(&file).unwrap();
            for line in text.lines().filter(|line| !line.trim_start().starts_with(['*', '/'])) {
                let parts: Vec<_> = line.split('\'').collect();
                for (before, quoted) in parts.iter().zip(&parts[1..]).step_by(2) {
                    let style = before.ends_with("tw(") || quoted.contains(' ');
                    if style && !quoted.starts_with(|c: char| c.is_ascii_digit()) {
                        seen.extend(quoted.split_whitespace().map(str::to_owned));
                    }
                }
            }
        }
        assert!(seen.len() > 80, "the prototypes were not read: {seen:?}");
        for token in seen {
            let token = match token.split_once("[var(") {
                Some((edge, _)) => format!("{edge}[50]"),
                None => token,
            };
            resolve(&token, &mut StyleRefinement::default());
        }
    }
}
