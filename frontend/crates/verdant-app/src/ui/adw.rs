//! The Adwaita controls of the editor. Look, states, focus and accessibility come
//! from the Proto UI sources in `proto-ui-04/src/adw-*`; this file resolves their
//! style tokens against the theme, places them, and hands a press to the editor.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, App, BoxShadow, Div, ElementId, Entity, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, RenderOnce, Role, SharedString, 
    StatefulInteractiveElement, StyleRefinement, Styled, Subscription, Window, div,
    prelude::FluentBuilder, px, svg,
};

use super::{Activation, ActivationOrigin, ActivationOriginGuard, UiAuthority};
use crate::theme::{Theme, mix, with_alpha};

/// The height of a menu item at the default font size.
pub(crate) const MENU_ITEM: f32 = 30.;

thread_local! {
    static THEME: Cell<Theme> = Cell::new(Theme::dark());
    static TOUCH: Cell<bool> = const { Cell::new(false) };
}

/// What every control draws with. The editor sets it before it renders.
pub(crate) fn set_theme(theme: Theme, touch: bool) {
    THEME.set(theme);
    TOUCH.set(touch);
}

/// The theme of the editor, for its other windows. They follow the look the user chose,
/// which can differ from that of the system.
pub(crate) fn theme() -> Theme {
    THEME.get()
}

/// Heights, radii and type of libadwaita. Measures follow the root font size,
/// which is larger for touch.
fn resolve(token: &str, style: &mut StyleRefinement) {
    let th = THEME.get();
    let fill = |alpha: f32| with_alpha(th.text, alpha);
    let rem = |px: f32| gpui::rems(px / 16.);
    let compact = rem(if TOUCH.get() { 32. } else { 28. });
    let s = std::mem::take(style);
    *style = match token {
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
        "font-control" => s.font_weight(FontWeight::SEMIBOLD),
        "text-foreground" => s.text_color(th.text),
        "text-accent-foreground" => s.text_color(th.accent_text),
        "bg-control" => s.bg(fill(0.10)),
        "bg-control-hover" => s.bg(fill(0.15)),
        "bg-control-active" => s.bg(fill(0.30)),
        "bg-flat-hover" => s.bg(fill(0.07)),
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
        "bg-scrim" => s.bg(gpui::rgba(if th.dark { 0x00000080 } else { 0x00000040 })),
        "bg-popover" => s.bg(th.popover),
        "bg-field" => s.bg(fill(0.10)),
        "bg-toast" => s.bg(if th.dark { gpui::rgb(0x3c3c40) } else { gpui::rgb(0x2e2e32) }),
        "text-on-toast" => s.text_color(gpui::rgb(0xffffff)),
        "rounded-dialog" => s.rounded(px(15.)),
        "rounded-toast" => s.rounded(px(20.)),
        "shadow-dialog" => s.shadow_xl(),
        "p-alert" => s.p(px(24.)),
        // Its outline takes no room, so the list starts where the popover does.
        "shadow-popover" => {
            let mut s = s.shadow_xl();
            let outline = BoxShadow { inset: false, spread_radius: px(1.), ..ring(th.shade).remove(0) };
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
        "ring-field" => s.shadow(ring(th.accent)),
        "ring-invalid" => s.shadow(ring(th.error)),
        "opacity-50" => s.opacity(0.5),
        "ring-focus" => s.shadow(ring(with_alpha(th.accent, 0.5))),
        _ => {
            debug_assert!(false, "unknown Adwaita token {token}");
            s
        }
    };
}

/// Inside, as in libadwaita. An outer one would show through a translucent fill.
fn ring(color: gpui::Rgba) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: color.into(),
        offset: Default::default(),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: true,
    }]
}

/// An area that holds other content. Styles place it; its look comes from the prototype.
#[derive(IntoElement)]
pub(crate) struct Surface {
    place: Div,
    id: ElementId,
    variant: &'static str,
    focused: bool,
    current: bool,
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

/// The box of a text input.
pub(crate) fn field(id: impl Into<ElementId>, focused: bool) -> Surface {
    Surface { focused, ..Surface::new(id, "field") }
}

/// A message that goes away by itself.
pub(crate) fn toast(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "toast")
}

/// The popover of a menu. It fills the place the menu computes.
pub(crate) fn menu(id: impl Into<ElementId>) -> Surface {
    Surface::new(id, "menu").size_full()
}

/// The box of a number with its steps.
pub(crate) fn spin(id: impl Into<ElementId>, compact: bool, focused: bool) -> Surface {
    Surface { focused, ..Surface::new(id, if compact { "spin-compact" } else { "spin" }).w_full() }
}

impl Surface {
    /// A number among others in a table, whose rows already set it apart.
    pub(crate) fn plain(self, plain: bool) -> Self {
        Self { variant: if plain { "spin-plain" } else { self.variant }, ..self }
    }
}

/// The picture of a switch, for a control that carries its role and its press (GtkSwitch).
pub(crate) fn switch(on: bool) -> Surface {
    Surface { current: on, ..Surface::new("switch", "switch") }
        .child(div().when(on, |d| d.ml(px(20.))).size(px(20.)).rounded_full().bg(gpui::rgb(0xffffff)).shadow_sm())
}

struct SurfaceState {
    control: Entity<adw_surface::AdwSurface>,
    children: Rc<RefCell<Vec<AnyElement>>>,
}

impl Surface {
    fn new(id: impl Into<ElementId>, variant: &'static str) -> Self {
        Self { place: div().flex().flex_none(), id: id.into(), variant, focused: false, current: false, children: Vec::new() }
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        self.place.style()
    }
}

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
            invalid: false,
            current: self.current,
            disabled: false,
        };
        let state = window.use_keyed_state((self.id, "surface"), cx, |_, cx| {
            let children = Rc::<RefCell<Vec<AnyElement>>>::default();
            let content = children.clone();
            let centred = self.variant == "scrim";
            let row = matches!(self.variant, "spin" | "spin-compact" | "spin-plain");
            let control = AdwSurface::new(props.clone(), resolve)
                .with_style_projection(|_, style| {
                    style.flex_grow = Some(1.);
                    style.min_size.width = Some(px(0.).into());
                })
                .with_content(move |_, _| {
                    div()
                        .size_full()
                        .min_w_0()
                        .when(centred, |d| d.flex().items_center().justify_center())
                        .when(row, |d| d.flex().items_center())
                        .children(content.take())
                        .into_any_element()
                });
            let control = cx.new(|_| control);
            SurfaceState { control, children }
        });
        let (control, children) = {
            let state = state.read(cx);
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
    children: Vec<AnyElement>,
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
}

impl RenderOnce for Row {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use adw_row::{AdwRow, AdwRowProps};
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
        };
        let state = window.use_keyed_state((self.id.clone(), "row"), cx, |_, cx| {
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
            RowState { control, children }
        });
        let (control, children) = {
            let state = state.read(cx);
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
}

/// The two generated controls differ only in what they tell assistive technology.
enum Control {
    Button(Entity<adw_button::AdwButton>),
    Toggle(Entity<adw_toggle::AdwToggle>),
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
            let $crate_::$Signal::activated(event) = signal;
            press(&shared, event.selected, window, cx);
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
pub(crate) fn linked() -> Div {
    let th = THEME.get();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .p(px(3.))
        .rounded(px(9.))
        .bg(with_alpha(th.text, 0.10))
}

/// The colour that stands for a band or a source.
pub(crate) fn dot(color: gpui::Rgba) -> Div {
    div().flex_none().size(px(9.)).rounded_full().bg(color)
}

/// The box of a check button (GtkCheckButton).
pub(crate) fn check(on: bool) -> Div {
    let th = THEME.get();
    div()
        .flex_none()
        .size(px(20.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .bg(if on { th.accent } else { with_alpha(th.text, 0.15) })
        .when(on, |d| d.child(svg().path(crate::assets::icon("check")).size(px(14.)).text_color(th.accent_text)))
}

/// The dot of a radio button (a grouped GtkCheckButton).
pub(crate) fn radio(on: bool) -> Div {
    let th = THEME.get();
    div()
        .flex_none()
        .size(px(20.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(if on { th.accent } else { with_alpha(th.text, 0.15) })
        .when(on, |d| d.child(div().size(px(8.)).rounded_full().bg(th.accent_text)))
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
            },
            selected: self.selected.unwrap_or(false),
            disabled: self.disabled,
            popup_open: false,
            tab_stop: self.tab_stop,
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
            // The CJK face has a taller ascent than Inter, so its glyphs sit below the middle.
            let cjk = text.chars().any(|c| c >= '\u{2e80}');
            div()
                .when(cjk, |d| d.relative().top(px(-1.)))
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
        };
        let pointer = shared.clone();
        let released = shared.clone();
        let keyboard = shared.clone();
        let below = shared.clone();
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
            .when_some(self.context.filter(|_| !self.disabled), |d, open| {
                let menu_key = open.clone();
                d.on_mouse_down(gpui::MouseButton::Right, move |event, window, cx| {
                    open(event.position, window, cx);
                    cx.stop_propagation();
                })
                .on_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if key != "contextmenu" && !(key == "f10" && event.keystroke.modifiers.shift) {
                        return;
                    }
                    let Some(bounds) = below.bounds.get() else { return };
                    menu_key(bounds.bottom_left(), window, cx);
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
        div().pt(px(6.)).child(
            div()
                .px(px(10.))
                .py(px(6.))
                .rounded(px(9.))
                .bg(gpui::rgba(0x000000cc))
                .text_sm()
                .text_color(gpui::rgb(0xffffff))
                .child(self.0.clone()),
        )
    }
}
