//! Native GPUI Action control (button, toggle, switch, checkbox, radio, tab,
//! combobox, menu item) behind the Proto-UI 0.4 typed seam.

use std::{cell::RefCell, collections::VecDeque, rc::Rc};

use gpui::{
    AccessibleAction, AnyWindowHandle, App, AppContext as _, Bounds, ClickEvent, Context, Div,
    ElementId, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, Role, SharedString, Stateful, StyleRefinement, Subscription, Window,
    canvas, div, prelude::*,
};
use verdant_action_control::{
    VerdantActionControl, VerdantActionControlProps, VerdantActionControlSignal,
};

pub(crate) use super::Activation;
use super::{ActivationOrigin, ActivationOriginGuard, AppearanceHook, UiAuthority};

#[cfg(test)]
use super::{activation_origin, activation_owner};

#[cfg(test)]
#[derive(Default)]
struct TestActionBounds(
    std::collections::HashMap<
        (gpui::WindowId, ElementId),
        (String, Bounds<Pixels>, TestFocus, ActionProps, Option<Entity<VerdantActionControl>>),
    >,
);

#[cfg(test)]
type TestFocus = Rc<dyn Fn(&mut Window, &mut App)>;

#[cfg(test)]
impl gpui::Global for TestActionBounds {}

/// Records an Adwaita control under its name, as `Action` records itself.
#[cfg(test)]
pub(crate) fn register_test_press(
    id: &ElementId,
    label: &SharedString,
    selected: Option<bool>,
    disabled: bool,
    press: Option<Rc<dyn Fn(&Activation, &mut Window, &mut App)>>,
    focus: TestFocus,
    window: &Window,
    cx: &mut App,
) {
    let window = window.window_handle().window_id();
    let props = ActionProps {
        id: id.clone(),
        label: label.clone(),
        description: SharedString::default(),
        role: if selected.is_some() { Role::Switch } else { Role::Button },
        selected: selected.unwrap_or(false),
        selectable: selected.is_some(),
        disabled,
        expanded: None,
        tab_stop: true,
        authority: UiAuthority::default(),
    };
    let presses = &mut cx.default_global::<TestActionKeyboardActivations>().0;
    presses.insert((window, label.to_string()), Rc::new(move |window, cx| {
        if let (Some(press), false) = (&press, disabled) {
            press(&Activation {
                origin: ActivationOrigin::Keyboard,
                selected: selected == Some(false),
                position: None,
                modifiers: gpui::Modifiers::default(),
                native: None,
                native_context: None,
            }, window, cx);
        }
    }));
    let bounds = &mut cx.default_global::<TestActionBounds>().0;
    let at = bounds.get(&(window, id.clone())).map(|entry| entry.1).unwrap_or_default();
    bounds.insert((window, id.clone()), (label.to_string(), at, focus, props, None));
}

#[cfg(test)]
pub(crate) fn place_test_press(window: gpui::WindowId, id: &ElementId, at: Bounds<Pixels>, cx: &mut App) {
    if let Some(entry) = cx.default_global::<TestActionBounds>().0.get_mut(&(window, id.clone())) {
        entry.1 = at;
    }
}

#[cfg(test)]
#[derive(Default)]
struct TestActionKeyboardActivations(
    std::collections::HashMap<
        (gpui::WindowId, String),
        Rc<dyn Fn(&mut Window, &mut App)>,
    >,
);

#[cfg(test)]
impl gpui::Global for TestActionKeyboardActivations {}

#[cfg(test)]
pub(crate) fn test_action_bounds(window: &Window, label: &str, cx: &App) -> Option<Bounds<Pixels>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestActionBounds>().and_then(|g| {
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name == label)
            .map(|(_, (_, b, _, _, _))| *b)
    })
}

#[cfg(test)]
pub(crate) fn test_all_action_bounds(window: &Window, label: &str, cx: &App) -> Vec<Bounds<Pixels>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestActionBounds>()
        .map(|g| {
            g.0.iter()
                .filter(|((id, _), (name, ..))| *id == win && name == label)
                .map(|(_, (_, b, _, _, _))| *b)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
pub(crate) fn test_action_bounds_containing(window: &Window, substr: &str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<TestActionBounds>().and_then(|g| {
        let win = window.window_handle().window_id();
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name.contains(substr))
            .map(|(_, (_, b, _, _, _))| *b)
    })
}

#[cfg(test)]
pub(crate) fn test_action_focus(window: &mut Window, label: &str, cx: &mut App) -> bool {
    let win = window.window_handle().window_id();
    let focus = cx.try_global::<TestActionBounds>().and_then(|g| {
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name == label)
            .map(|(_, (_, _, f, _, _))| f.clone())
    });
    if let Some(focus) = focus {
        focus(window, cx);
        true
    } else {
        false
    }
}

#[cfg(test)]
pub(crate) fn test_action_props(window: &Window, label: &str, cx: &App) -> Option<ActionProps> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestActionBounds>().and_then(|g| {
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name == label)
            .map(|(_, (_, _, _, p, _))| p.clone())
    })
}

#[cfg(test)]
pub(crate) fn test_action_activation_count(window: &Window, label: &str, cx: &App) -> Option<f64> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestActionBounds>().and_then(|g| {
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name == label)
            .and_then(|(_, (_, _, _, _, proto))| Some(proto.as_ref()?.read(cx).projection().activationCount()))
    })
}

#[cfg(test)]
fn dispatch_test_enter(window: &mut Window, cx: &mut App) {
    window.dispatch_event(
        gpui::PlatformInput::KeyDown(KeyDownEvent {
            keystroke: gpui::Keystroke {
                key: "enter".to_owned(),
                key_char: None,
                modifiers: gpui::Modifiers::default(),
            },
            is_held: false,
            prefer_character_input: false,
        }),
        cx,
    );
}

#[cfg(test)]
fn test_action_activate_keyboard(window: &mut Window, label: &str, cx: &mut App) -> bool {
    let win = window.window_handle().window_id();
    let activation = cx.try_global::<TestActionKeyboardActivations>().and_then(|g| {
        g.0.iter()
            .find(|((id, name), _)| *id == win && name == label)
            .map(|(_, activation)| activation.clone())
    });
    let Some(activation) = activation else {
        return false;
    };
    activation(window, cx);
    true
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ActionProps {
    pub id: ElementId,
    pub label: SharedString,
    pub description: SharedString,
    pub role: Role,
    pub selected: bool,
    pub selectable: bool,
    pub disabled: bool,
    pub expanded: Option<bool>,
    pub tab_stop: bool,
    pub authority: UiAuthority,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ActionProjection {
    pub pressed: bool,
    pub focused: bool,
    pub selected: bool,
    pub disabled: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum ActionEvent {
    Activated(Activation),
    ContextMenu(Activation),
    Navigate(usize),
    Submit,
}

type ClickListener = Rc<dyn Fn(&Activation, &mut Window, &mut App)>;
type SubmitListener = Rc<dyn Fn(&mut Window, &mut App)>;
type NavigationListener = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type AssistiveListener =
    Rc<RefCell<dyn FnMut(Option<&gpui::accesskit::ActionData>, &mut Window, &mut App)>>;
type KeyListener = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

enum NativeAction {
    Activate(Activation),
    Assistive(Activation, Option<gpui::accesskit::ActionData>),
    Context(Activation),
    Submit,
    Navigate(usize),
}

struct PendingNativeAction {
    action: NativeAction,
    bounds: Option<Bounds<Pixels>>,
    owner_addr: usize,
    clicks: Vec<ClickListener>,
    assistive: Option<AssistiveListener>,
    context_menu: Option<ClickListener>,
    submit: Option<SubmitListener>,
    navigation: Option<NavigationListener>,
    authority: String,
    window: AnyWindowHandle,
}

impl PendingNativeAction {
    fn deliver(self, proto: &Entity<VerdantActionControl>, selected: Option<bool>, cx: &mut App) {
        let projection = proto.read(cx).projection();
        if projection.authority() != self.authority || projection.disabled() {
            return;
        }
        let window_handle = self.window;
        let _ = window_handle.update(cx, |_, window, cx| {
            self.deliver_in_window(proto, selected, window, cx);
        });
    }

    fn deliver_in_window(
        self,
        proto: &Entity<VerdantActionControl>,
        selected: Option<bool>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let projection = proto.read(cx).projection();
        if projection.authority() != self.authority
            || projection.disabled()
            || window.window_handle() != self.window
        {
            return;
        }
        match self.action {
            NativeAction::Activate(mut activation) => {
                if let Some(selected) = selected {
                    activation.selected = selected;
                }
                dispatch_activation(
                    activation,
                    self.bounds,
                    self.owner_addr,
                    &self.clicks,
                    self.assistive.as_ref(),
                    None,
                    false,
                    window,
                    cx,
                );
            }
            NativeAction::Assistive(activation, data) => {
                if let Some(assistive) = &self.assistive {
                    dispatch_assistive(self.bounds, self.owner_addr, assistive, data.as_ref(), window, cx);
                } else {
                    let mut activation = activation;
                    if let Some(selected) = selected {
                        activation.selected = selected;
                    }
                    dispatch_activation(activation, self.bounds, self.owner_addr, &self.clicks, None, None, false, window, cx);
                }
            }
            NativeAction::Context(mut activation) => {
                if let Some(selected) = selected {
                    activation.selected = selected;
                }
                dispatch_activation(activation, self.bounds, self.owner_addr, &[], None, self.context_menu.as_ref(), true, window, cx);
            }
            NativeAction::Submit => {
                if let Some(submit) = &self.submit {
                    submit(window, cx);
                }
            }
            NativeAction::Navigate(index) => {
                if let Some(navigation) = &self.navigation {
                    navigation(index, window, cx);
                }
            }
        }
    }
}

fn dispatch_native_action(
    state: &Entity<ActionState>,
    task: PendingNativeAction,
    outcome: proto_ui_gpui_support::ActionOutcome,
    proto: &Entity<VerdantActionControl>,
    window: &mut Window,
    cx: &mut App,
) {
    match outcome {
        proto_ui_gpui_support::ActionOutcome::Committed => {
            // 同步回调已执行；保留空占位，避免它的 signal 错配后续 Queued 任务。
            state.update(cx, |state, _| {
                state.native_signal_deliveries.push_back(None);
            });
            task.deliver_in_window(proto, None, window, cx)
        }
        // The pinned compiler opens a delivery interval on pointerDown, so a
        // click later in the same input stack is Queued. The host callback
        // contract (stop_propagation / prevent_default must act inside the
        // input stack) still requires synchronous delivery for pointer
        // activations; the generated queue orders the state commit, and the
        // later signal finds the empty placeholder. Keyboard/submit
        // reentrancy keeps the deferred delivery the tests pin.
        proto_ui_gpui_support::ActionOutcome::Queued
            if matches!(
                &task.action,
                NativeAction::Activate(activation)
                    | NativeAction::Assistive(activation, _)
                    | NativeAction::Context(activation)
                    if matches!(activation.origin, ActivationOrigin::Pointer)
            ) =>
        {
            state.update(cx, |state, _| {
                state.native_signal_deliveries.push_back(None);
            });
            task.deliver_in_window(proto, None, window, cx)
        }
        proto_ui_gpui_support::ActionOutcome::Queued => {
            state.update(cx, |state, _| {
                state.native_signal_deliveries.push_back(Some(task));
            });
        }
        proto_ui_gpui_support::ActionOutcome::Disposed | proto_ui_gpui_support::ActionOutcome::Failed(_) => {}
    }
}

fn dispatch_keyboard_activation(
    state: &Entity<ActionState>,
    proto: &Entity<VerdantActionControl>,
    bounds: Option<Bounds<Pixels>>,
    owner_addr: usize,
    clicks: Vec<ClickListener>,
    assistive: Option<AssistiveListener>,
    authority: String,
    proposed_selected: bool,
    modifiers: gpui::Modifiers,
    window: &mut Window,
    cx: &mut App,
) {
    let activation = Activation {
        origin: ActivationOrigin::Keyboard,
        selected: proposed_selected,
        position: bounds.map(|b| b.bottom_left()),
        modifiers,
        native: None,
        native_context: None,
    };
    let outcome = proto.update(cx, |ctrl, cx| ctrl.actions(cx).activate("keyboard".to_owned()));
    dispatch_native_action(
        state,
        PendingNativeAction {
            action: NativeAction::Activate(activation),
            bounds,
            owner_addr,
            clicks,
            assistive,
            context_menu: None,
            submit: None,
            navigation: None,
            authority,
            window: window.window_handle(),
        },
        outcome,
        proto,
        window,
        cx,
    );
}

pub(crate) struct ActionState {
    focus: FocusHandle,
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    proto: Entity<VerdantActionControl>,
    authority: RefCell<UiAuthority>,
    native_signal_deliveries: VecDeque<Option<PendingNativeAction>>,
    _signal_subscription: Subscription,
}

impl ActionState {
    fn new(cx: &mut Context<Self>) -> Self {
        let proto = cx.new(|_| VerdantActionControl::new(VerdantActionControlProps::new()));
        let subscription = cx.subscribe(
            &proto,
            move |state: &mut Self, proto, signal: &VerdantActionControlSignal, cx| {
                state.deliver_ready_native_actions(signal, &proto, cx);
            },
        );
        let state = Self {
            focus: cx.focus_handle(),
            bounds: Rc::new(RefCell::new(None)),
            proto: proto.clone(),
            authority: RefCell::new(UiAuthority::default()),
            native_signal_deliveries: VecDeque::new(),
            _signal_subscription: subscription,
        };
        state
    }

    fn deliver_ready_native_actions(
        &mut self,
        signal: &VerdantActionControlSignal,
        proto: &Entity<VerdantActionControl>,
        cx: &mut Context<Self>,
    ) {
        let Some(delivery) = self.native_signal_deliveries.pop_front() else {
            return;
        };
        let Some(task) = delivery else {
            return;
        };
        let selected = match signal {
            VerdantActionControlSignal::activated(event) => Some(event.selected),
            VerdantActionControlSignal::contextMenu(event) => Some(event.selected),
            _ => None,
        };
        task.deliver(proto, selected, cx);
    }
}

fn origin_name(origin: ActivationOrigin) -> String {
    match origin {
        ActivationOrigin::Pointer => "pointer",
        ActivationOrigin::Keyboard => "keyboard",
        ActivationOrigin::Assistive => "assistive",
        ActivationOrigin::Programmatic => "programmatic",
    }
    .to_owned()
}

impl Focusable for ActionState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

#[derive(IntoElement)]
pub(crate) struct Action {
    shell: Stateful<Div>,
    children: Vec<gpui::AnyElement>,
    label: SharedString,
    description: SharedString,
    authority: UiAuthority,
    role: Role,
    selected: bool,
    selectable: bool,
    disabled: bool,
    tab_stop: bool,
    expanded: Option<bool>,
    clicks: Vec<ClickListener>,
    assistive: Option<AssistiveListener>,
    navigation: Option<NavigationListener>,
    context_menu: Option<ClickListener>,
    submit: Option<SubmitListener>,
    key_listeners: Vec<KeyListener>,
    position: usize,
    count: usize,
    pressed_style: Option<StyleRefinement>,
    appearance: Option<AppearanceHook<ActionProjection>>,
}

pub(crate) fn action(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Action {
    Action {
        shell: div().id(id).relative(),
        children: Vec::new(),
        label: label.into(),
        description: SharedString::default(),
        authority: UiAuthority::default(),
        role: Role::Button,
        selected: false,
        selectable: false,
        disabled: false,
        tab_stop: true,
        expanded: None,
        clicks: Vec::new(),
        assistive: None,
        navigation: None,
        context_menu: None,
        submit: None,
        key_listeners: Vec::new(),
        position: 0,
        count: 0,
        pressed_style: None,
        appearance: None,
    }
}

pub(crate) fn editor_authority(editor: &crate::editor::Editor) -> UiAuthority {
    UiAuthority::for_editor(editor)
}

impl Action {
    pub(crate) fn authority(mut self, authority: impl Into<UiAuthority>) -> Self {
        self.authority = authority.into();
        self
    }

    pub(crate) fn authority_tag(mut self, tag: impl Into<SharedString>) -> Self {
        self.authority.scope = tag.into();
        self
    }

    pub(crate) fn with_appearance(mut self, hook: AppearanceHook<ActionProjection>) -> Self {
        self.appearance = Some(hook);
        self
    }

    pub(crate) fn on_enter(mut self, listener: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.submit = Some(Rc::new(listener));
        self
    }

    pub(crate) fn on_context_menu(self, listener: impl Fn(gpui::Point<gpui::Pixels>, &mut Window, &mut App) + 'static) -> Self {
        self.on_context_activation(move |event, window, cx| listener(event.position(), window, cx))
    }

    pub(crate) fn navigation(mut self, position: usize, count: usize, listener: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.position = position;
        self.count = count;
        self.navigation = Some(Rc::new(listener));
        self
    }

    pub(crate) fn on_key_down(mut self, listener: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static) -> Self {
        self.key_listeners.push(Rc::new(listener));
        self
    }

    pub(crate) fn on_click(mut self, listener: impl Fn(&Activation, &mut Window, &mut App) + 'static) -> Self {
        self.clicks.push(Rc::new(listener));
        self
    }

    pub(crate) fn on_context_activation(mut self, listener: impl Fn(&Activation, &mut Window, &mut App) + 'static) -> Self {
        self.context_menu = Some(Rc::new(listener));
        self
    }

    pub(crate) fn on_a11y_action(
        mut self,
        action: AccessibleAction,
        listener: impl FnMut(Option<&gpui::accesskit::ActionData>, &mut Window, &mut App) + 'static,
    ) -> Self {
        if action == AccessibleAction::Click {
            self.assistive = Some(Rc::new(RefCell::new(listener)));
        } else {
            self.shell = self.shell.on_a11y_action(action, listener);
        }
        self
    }

    pub(crate) fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub(crate) fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub(crate) fn aria_description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = text.into();
        self
    }

    pub(crate) fn aria_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.selectable = true;
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn aria_disabled(self, disabled: bool) -> Self {
        self.disabled(disabled)
    }

    pub(crate) fn aria_expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub(crate) fn tab_index(mut self, index: isize) -> Self {
        self.tab_stop = index >= 0;
        self
    }

    pub(crate) fn focusable(self) -> Self {
        self
    }

    pub(crate) fn focus_self(state: &Entity<ActionState>, window: &mut Window, cx: &mut App) {
        let focus = state.read(cx).focus.clone();
        window.focus(&focus, cx);
    }
}

impl From<&str> for UiAuthority {
    fn from(scope: &str) -> Self {
        Self::default().with_scope(scope.to_owned())
    }
}

impl From<String> for UiAuthority {
    fn from(scope: String) -> Self {
        Self::default().with_scope(scope)
    }
}

impl Styled for Action {
    fn style(&mut self) -> &mut StyleRefinement {
        self.shell.style()
    }
}

impl ParentElement for Action {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl InteractiveElement for Action {
    fn interactivity(&mut self) -> &mut gpui::Interactivity {
        self.shell.interactivity()
    }
}

impl StatefulInteractiveElement for Action {
    fn active(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.pressed_style = Some(f(StyleRefinement::default()));
        self
    }
}

fn dispatch_assistive(
    bounds: Option<Bounds<Pixels>>,
    owner_addr: usize,
    assistive: &AssistiveListener,
    data: Option<&gpui::accesskit::ActionData>,
    window: &mut Window,
    cx: &mut App,
) {
    let _origin =
        bounds.map(|b| ActivationOriginGuard::enter_owned(window, b, owner_addr));
    assistive.borrow_mut()(data, window, cx);
}

fn dispatch_assistive_activation(
    state: &Entity<ActionState>,
    bounds: Option<Bounds<Pixels>>,
    owner_addr: usize,
    proto: &Entity<VerdantActionControl>,
    authority: &str,
    clicks: &[ClickListener],
    assistive: Option<&AssistiveListener>,
    data: Option<&gpui::accesskit::ActionData>,
    window: &mut Window,
    cx: &mut App,
) {
    let outcome = proto.update(cx, |ctrl, cx| ctrl.actions(cx).activate("assistive".to_owned()));
    let activation = Activation {
        origin: ActivationOrigin::Assistive,
        selected: proto.read(cx).projection().proposedSelected(),
        position: bounds.map(|b| b.bottom_left()),
        modifiers: gpui::Modifiers::default(),
        native: None,
        native_context: None,
    };
    dispatch_native_action(
        state,
        PendingNativeAction {
            action: NativeAction::Assistive(activation, data.cloned()),
            bounds,
            owner_addr,
            clicks: clicks.to_vec(),
            assistive: assistive.cloned(),
            context_menu: None,
            submit: None,
            navigation: None,
            authority: authority.to_owned(),
            window: window.window_handle(),
        },
        outcome,
        proto,
        window,
        cx,
    );
}

fn dispatch_activation(
    activation: Activation,
    bounds: Option<Bounds<Pixels>>,
    owner_addr: usize,
    clicks: &[ClickListener],
    assistive: Option<&AssistiveListener>,
    context_menu: Option<&ClickListener>,
    is_context: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if is_context {
        // Context menus historically anchor at the click point. Do not install the
        // control-bounds origin guard here, or Editor::show_menu would replace that
        // point with a control anchor.
        if let Some(context) = context_menu {
            context(&activation, window, cx);
        }
        return;
    }
    let _origin =
        bounds.map(|b| ActivationOriginGuard::enter_owned(window, b, owner_addr));
    if activation.is_assistive() {
        if let Some(a11y) = assistive {
            a11y.borrow_mut()(None, window, cx);
            return;
        }
    }
    if !clicks.is_empty() {
        for click in clicks {
            click(&activation, window, cx);
        }
    } else if let Some(a11y) = assistive {
        a11y.borrow_mut()(None, window, cx);
    }
}

impl RenderOnce for Action {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = self
            .shell
            .interactivity()
            .element_id
            .clone()
            .expect("ui::Action has a stable element_id");
        let state = window.use_keyed_state(key.clone(), cx, |_, cx| ActionState::new(cx));
        let native_state = state.clone();
        let focus = state.read(cx).focus.clone().tab_stop(self.tab_stop && !self.disabled).tab_index(0);
        let bounds_ref = state.read(cx).bounds.clone();
        let proto = state.read(cx).proto.clone();
        let owner_addr = Rc::as_ptr(&bounds_ref) as *const () as usize;
        let popup_open = super::is_popup_owner(owner_addr);
        let authority_key = self.authority.key();
        if state.read(cx).authority.borrow().key() != authority_key {
            state.update(cx, |state, _| {
                *state.authority.borrow_mut() = self.authority.clone();
            });
        }
        let focused = focus.is_focused(window);
        let (props_changed, focus_changed, admission_changed) = {
            let p = proto.read(cx).projection();
            let admission_changed = p.authority() != authority_key.as_str() || p.disabled() != self.disabled;
            let changed = p.label() != self.label.as_ref()
                || p.selected() != self.selected
                || p.selectable() != self.selectable
                || p.disabled() != self.disabled
                || p.effectiveTabStop() != (self.tab_stop && !self.disabled)
                || p.authority() != authority_key.as_str()
                || p.visualPressed() != (!self.disabled && (p.pressed() || popup_open));
            (changed, p.focused() != focused, admission_changed)
        };
        if props_changed {
            if admission_changed {
                state.update(cx, |state, _| state.native_signal_deliveries.clear());
            }
            let next_props = VerdantActionControlProps {
                label: self.label.to_string(),
                selected: self.selected,
                selectable: self.selectable,
                disabled: self.disabled,
                popupOpen: popup_open,
                tabStop: self.tab_stop,
                authority: authority_key.clone(),
            };
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.set_props(next_props, cx);
            });
        }
        if focus_changed {
            proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).setFocused(focused);
            });
        }

        let proto_proj = proto.read(cx).projection();
        let proj = ActionProjection {
            pressed: proto_proj.visualPressed() || popup_open,
            focused,
            selected: proto_proj.selected(),
            disabled: proto_proj.disabled(),
        };

        if let Some(hook) = &self.appearance {
            hook(&proj, self.shell.style());
        }
        if proj.pressed {
            if let Some(pressed_style) = &self.pressed_style {
                self.shell.style().refine(pressed_style);
            }
        }

        let proposed_selected = proto_proj.proposedSelected();
        let disabled = self.disabled;
        let clicks = self.clicks;
        let assistive = self.assistive;
        let context_menu = self.context_menu;
        let navigation = self.navigation;
        let submit = self.submit;
        let key_listeners = self.key_listeners;
        let position = self.position;
        let count = self.count;

        let mut shell = self
            .shell
            .role(self.role)
            .aria_label(self.label.clone())
            .track_focus(&focus)
            .when(self.tab_stop && !disabled, |d| d.tab_index(0))
            .when(!self.tab_stop || disabled, |d| d.tab_stop(false))
            .when(!self.description.is_empty(), |d| d.aria_description(self.description.clone()))
            .when(self.selectable, |d| d.aria_selected(self.selected))
            .when_some(self.expanded, |d, exp| d.aria_expanded(exp))
            .when(count > 0, |d| d.aria_position_in_set(position + 1).aria_size_of_set(count));

        // Record laid-out physical bounds for popup anchoring & keyboard activations.
        let bounds_capture = bounds_ref.clone();
        #[cfg(test)]
        let test_label = self.label.clone();
        #[cfg(test)]
        let test_focus = focus.clone();
        #[cfg(test)]
        let test_props = ActionProps {
            id: key.clone(),
            label: self.label.clone(),
            description: self.description.clone(),
            role: self.role,
            selected: self.selected,
            selectable: self.selectable,
            disabled: self.disabled,
            expanded: self.expanded,
            tab_stop: self.tab_stop,
            authority: self.authority.clone(),
        };
        #[cfg(test)]
        let test_key = key.clone();
        #[cfg(test)]
        let proto_capture = proto.clone();
        #[cfg(test)]
        {
            let proto_activation = proto.clone();
            let state_activation = native_state.clone();
            let bounds_activation = bounds_ref.clone();
            let clicks_activation = clicks.clone();
            let assistive_activation = assistive.clone();
            let authority_activation = authority_key.clone();
            let activation = move |window: &mut Window, cx: &mut App| {
                dispatch_keyboard_activation(
                    &state_activation,
                    &proto_activation,
                    *bounds_activation.borrow(),
                    owner_addr,
                    clicks_activation.clone(),
                    assistive_activation.clone(),
                    authority_activation.clone(),
                    proposed_selected,
                    gpui::Modifiers::default(),
                    window,
                    cx,
                );
            };
            if cx.try_global::<TestActionKeyboardActivations>().is_none() {
                cx.set_global(TestActionKeyboardActivations::default());
            }
            cx.global_mut::<TestActionKeyboardActivations>().0.insert(
                (window.window_handle().window_id(), test_label.to_string()),
                Rc::new(activation),
            );
        }
        shell = shell.child(
            canvas(
                #[allow(unused_variables)]
                move |bounds, window, cx| {
                    *bounds_capture.borrow_mut() = Some(bounds);
                    #[cfg(test)]
                    {
                        if cx.try_global::<TestActionBounds>().is_none() {
                            cx.set_global(TestActionBounds::default());
                        }
                        cx.global_mut::<TestActionBounds>().0.insert(
                            (window.window_handle().window_id(), test_key.clone()),
                            (test_label.to_string(), bounds, { let focus = test_focus.clone(); Rc::new(move |window: &mut Window, cx: &mut App| window.focus(&focus, cx)) }, test_props.clone(), Some(proto_capture.clone())),
                        );
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full(),
        );

        if !disabled {
            // Generated action 负责状态迁移；原生 listener 在同一输入栈内分发 host
            // callback，确保 stop_propagation / prevent_default 保持同步语义。
            let proto_down = proto.clone();
            let proto_up = proto.clone();
            shell = shell
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    proto_down.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).pointerDown();
                    });
                    window.refresh();
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    proto_up.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).pointerUp();
                    });
                    window.refresh();
                });

            if !clicks.is_empty() || assistive.is_some() {
                let proto_c = proto.clone();
                let bounds_c = bounds_ref.clone();
                let native_state_c = native_state.clone();
                let click_callbacks = clicks.clone();
                let click_assistive = assistive.clone();
                let authority_c = authority_key.clone();
                shell = shell.on_click(move |event: &ClickEvent, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    let modifiers = match event {
                        ClickEvent::Mouse(m) => m.down.modifiers,
                        ClickEvent::Keyboard(_) | ClickEvent::Touch(_) => gpui::Modifiers::default(),
                    };
                    let origin = match event {
                        ClickEvent::Mouse(_) | ClickEvent::Touch(_) => ActivationOrigin::Pointer,
                        ClickEvent::Keyboard(_) => ActivationOrigin::Keyboard,
                    };
                    let activation = Activation {
                        origin,
                        selected: proposed_selected,
                        position: Some(event.position()),
                        modifiers,
                        native: Some(event.clone()),
                        native_context: None,
                    };
                    let outcome = proto_c.update(cx, |ctrl, cx| ctrl.actions(cx).activate(origin_name(origin)));
                    dispatch_native_action(
                        &native_state_c,
                        PendingNativeAction {
                            action: NativeAction::Activate(activation),
                            bounds: *bounds_c.borrow(),
                            owner_addr,
                            clicks: click_callbacks.clone(),
                            assistive: click_assistive.clone(),
                            context_menu: None,
                            submit: None,
                            navigation: None,
                            authority: authority_c.clone(),
                            window: window.window_handle(),
                        },
                        outcome,
                        &proto_c,
                        window,
                        cx,
                    );
                });
            }

            if context_menu.is_some() {
                let proto_ctx = proto.clone();
                let bounds_ctx = bounds_ref.clone();
                let native_state_ctx = native_state.clone();
                let context_callbacks = context_menu.clone();
                let authority_ctx = authority_key.clone();
                shell = shell.on_mouse_down(MouseButton::Right, move |event: &MouseDownEvent, window, cx| {
                    let activation = Activation {
                        origin: ActivationOrigin::Pointer,
                        selected: proposed_selected,
                        position: Some(event.position),
                        modifiers: event.modifiers,
                        native: None,
                        native_context: Some(event.clone()),
                    };
                    let outcome = proto_ctx.update(cx, |ctrl, cx| ctrl.actions(cx).contextActivate("pointer".to_owned()));
                    dispatch_native_action(
                        &native_state_ctx,
                        PendingNativeAction {
                            action: NativeAction::Context(activation),
                            bounds: *bounds_ctx.borrow(),
                            owner_addr,
                            clicks: Vec::new(),
                            assistive: None,
                            context_menu: context_callbacks.clone(),
                            submit: None,
                            navigation: None,
                            authority: authority_ctx.clone(),
                            window: window.window_handle(),
                        },
                        outcome,
                        &proto_ctx,
                        window,
                        cx,
                    );
                    cx.stop_propagation();
                });
            }

            // Keyboard activation (Enter/Space) + navigation (tabs/radios) + ContextMenu
            let clicks_a = clicks.clone();
            let ctx_k = context_menu.clone();
            let bounds_k = bounds_ref.clone();
            let proto_k = proto.clone();
            let native_state_k = native_state.clone();
            let key_assistive = assistive.clone();
            let authority_k = authority_key.clone();
            shell = shell.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if window.default_prevented() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == "enter" && submit.is_some() {
                    let outcome = proto_k.update(cx, |ctrl, cx| ctrl.actions(cx).submit());
                    dispatch_native_action(
                        &native_state_k,
                        PendingNativeAction {
                            action: NativeAction::Submit,
                            bounds: *bounds_k.borrow(),
                            owner_addr,
                            clicks: Vec::new(),
                            assistive: None,
                            context_menu: None,
                            submit: submit.clone(),
                            navigation: None,
                            authority: authority_k.clone(),
                            window: window.window_handle(),
                        },
                        outcome,
                        &proto_k,
                        window,
                        cx,
                    );
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if matches!(key, "enter" | "space") {
                    dispatch_keyboard_activation(
                        &native_state_k,
                        &proto_k,
                        *bounds_k.borrow(),
                        owner_addr,
                        clicks.clone(),
                        key_assistive.clone(),
                        authority_k.clone(),
                        proposed_selected,
                        event.keystroke.modifiers,
                        window,
                        cx,
                    );
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if (key == "contextmenu" || (key == "f10" && event.keystroke.modifiers.shift))
                    && ctx_k.is_some()
                {
                    let bounds = *bounds_k.borrow();
                    let activation = Activation {
                        origin: ActivationOrigin::Keyboard,
                        selected: proposed_selected,
                        position: bounds.map(|b| b.bottom_left()),
                        modifiers: event.keystroke.modifiers,
                        native: None,
                        native_context: None,
                    };
                    let outcome = proto_k.update(cx, |ctrl, cx| ctrl.actions(cx).contextActivate("keyboard".to_owned()));
                    dispatch_native_action(
                        &native_state_k,
                        PendingNativeAction {
                            action: NativeAction::Context(activation),
                            bounds,
                            owner_addr,
                            clicks: Vec::new(),
                            assistive: None,
                            context_menu: ctx_k.clone(),
                            submit: None,
                            navigation: None,
                            authority: authority_k.clone(),
                            window: window.window_handle(),
                        },
                        outcome,
                        &proto_k,
                        window,
                        cx,
                    );
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if navigation.is_some() {
                    if count > 0 {
                        let next = match key {
                            "left" | "up" => Some((position + count - 1) % count),
                            "right" | "down" => Some((position + 1) % count),
                            "home" => Some(0),
                            "end" => Some(count - 1),
                            _ => None,
                        };
                        if let Some(idx) = next {
                            let outcome = proto_k.update(cx, |ctrl, cx| ctrl.actions(cx).navigate(idx as f64));
                            dispatch_native_action(
                                &native_state_k,
                                PendingNativeAction {
                                    action: NativeAction::Navigate(idx),
                                    bounds: *bounds_k.borrow(),
                                    owner_addr,
                                    clicks: Vec::new(),
                                    assistive: None,
                                    context_menu: None,
                                    submit: None,
                                    navigation: navigation.clone(),
                                    authority: authority_k.clone(),
                                    window: window.window_handle(),
                                },
                                outcome,
                                &proto_k,
                                window,
                                cx,
                            );
                            window.prevent_default();
                            cx.stop_propagation();
                            return;
                        }
                    }
                }
                for listener in &key_listeners {
                    listener(event, window, cx);
                    if window.default_prevented() {
                        break;
                    }
                }
            });

            // AccessKit Click action (without synthesizing mouse events)
            let bounds_a = bounds_ref;
            let proto_a = proto;
            let native_state_a = native_state;
            let authority_a = authority_key;
            shell = shell.on_a11y_action(AccessibleAction::Click, move |data, window, cx| {
                dispatch_assistive_activation(
                    &native_state_a,
                    *bounds_a.borrow(),
                    owner_addr,
                    &proto_a,
                    &authority_a,
                    &clicks_a,
                    assistive.as_ref(),
                    data,
                    window,
                    cx,
                );
            });
        }

        shell.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, px, size};

    #[gpui::test]
    fn action_control_supports_keyboard_and_pointer_activation(cx: &mut TestAppContext) {
        let count = Rc::new(std::cell::Cell::new(0usize));
        let last_selected = Rc::new(std::cell::Cell::new(false));
        let count_c = count.clone();
        let sel_c = last_selected.clone();

        struct Harness {
            count: Rc<std::cell::Cell<usize>>,
            last_selected: Rc<std::cell::Cell<bool>>,
            selected: bool,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let count = self.count.clone();
                let last_sel = self.last_selected.clone();
                div().size_full().child(
                    action("test-btn", "Test Action")
                        .role(Role::Switch)
                        .aria_selected(self.selected)
                        .w(px(120.))
                        .h(px(32.))
                        .child("Test")
                        .on_click(cx.listener(move |this, ev: &Activation, _, cx| {
                            count.set(count.get() + 1);
                            last_sel.set(ev.selected());
                            this.selected = ev.selected();
                            cx.notify();
                        })),
                )
            }
        }

        let window = cx.open_window(size(px(200.), px(100.)), |_, _| Harness { count: count_c, last_selected: sel_c, selected: false });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        cx.update_window(window.into(), |_, window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(MouseDownEvent {
                        position: gpui::point(px(40.), px(16.)),
                        button: MouseButton::Left,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position: gpui::point(px(40.), px(16.)),
                        button: MouseButton::Left,
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .unwrap();
        crate::native_test_support::frames(window, cx);
        assert_eq!(count.get(), 1);
        assert!(last_selected.get());
        window
            .update(cx, |_, window, cx| {
                assert_eq!(test_action_activation_count(window, "Test Action", cx), Some(1.0));
            })
            .unwrap();
    }

    #[gpui::test]
    fn assistive_click_falls_back_to_native_click_callback(cx: &mut TestAppContext) {
        struct Empty;
        impl gpui::Render for Empty {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        let window = cx.open_window(size(px(100.), px(100.)), |_, _| Empty);
        let bounds = gpui::Bounds { origin: gpui::point(px(12.), px(20.)), size: size(px(80.), px(24.)) };
        let owner_bounds: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
        let owner_addr = Rc::as_ptr(&owner_bounds) as *const () as usize;
        let authority = "assistive-fallback-test".to_owned();
        let state = cx.new(|cx| ActionState::new(cx));
        let control = cx.read(|cx| state.read(cx).proto.clone());
        control.update(cx, |control, cx| {
            let _ = control.set_props(
                VerdantActionControlProps {
                    label: "Play".into(),
                    selected: false,
                    selectable: true,
                    disabled: false,
                    popupOpen: false,
                    tabStop: true,
                    authority: authority.clone(),
                },
                cx,
            );
        });
        let calls = Rc::new(std::cell::Cell::new(0usize));
        let observed_origin = Rc::new(RefCell::new(None));
        let observed_owner = Rc::new(RefCell::new(None));
        let observed_position = Rc::new(RefCell::new(None));
        let observed_selected = Rc::new(std::cell::Cell::new(false));
        let calls_in_click = calls.clone();
        let origin_in_click = observed_origin.clone();
        let owner_in_click = observed_owner.clone();
        let position_in_click = observed_position.clone();
        let selected_in_click = observed_selected.clone();
        let clicks: Vec<ClickListener> = vec![Rc::new(move |activation, window, _| {
            calls_in_click.set(calls_in_click.get() + 1);
            *origin_in_click.borrow_mut() = activation_origin(window);
            *owner_in_click.borrow_mut() = activation_owner(window).map(|(_, owner)| owner);
            *position_in_click.borrow_mut() = Some(activation.position());
            selected_in_click.set(activation.selected());
        })];

        window
            .update(cx, |_, window, cx| {
                dispatch_assistive_activation(&state, Some(bounds), owner_addr, &control, &authority, &clicks, None, None, window, cx);
            })
            .unwrap();

        assert_eq!(calls.get(), 1);
        assert_eq!(*observed_origin.borrow(), Some(bounds));
        assert_eq!(*observed_owner.borrow(), Some(owner_addr));
        assert_eq!(*observed_position.borrow(), Some(bounds.bottom_left()));
        assert!(observed_selected.get());
    }

    #[gpui::test]
    fn assistive_activation_preserves_origin_guard_and_action_data(cx: &mut TestAppContext) {
        struct Empty;
        impl gpui::Render for Empty {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        let window = cx.open_window(size(px(100.), px(100.)), |_, _| Empty);
        let bounds = gpui::Bounds { origin: gpui::point(px(12.), px(20.)), size: size(px(80.), px(24.)) };
        let observed_origin = Rc::new(RefCell::new(None));
        let observed_owner = Rc::new(RefCell::new(None));
        let observed_data = Rc::new(RefCell::new(None));
        let origin_for_listener = observed_origin.clone();
        let owner_for_listener = observed_owner.clone();
        let data_for_listener = observed_data.clone();
        let owner_bounds: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
        let owner_addr = Rc::as_ptr(&owner_bounds) as *const () as usize;
        let assistive: AssistiveListener = Rc::new(RefCell::new(move |data: Option<&gpui::accesskit::ActionData>, window: &mut Window, _: &mut App| {
            *origin_for_listener.borrow_mut() = activation_origin(window);
            *owner_for_listener.borrow_mut() = activation_owner(window).map(|(_, owner)| owner);
            *data_for_listener.borrow_mut() = data.cloned();
        }));
        let data = gpui::accesskit::ActionData::NumericValue(7.0);
        window
            .update(cx, |_, window, cx| {
                dispatch_assistive(Some(bounds), owner_addr, &assistive, Some(&data), window, cx);
            })
            .unwrap();

        assert_eq!(*observed_origin.borrow(), Some(bounds));
        assert_eq!(*observed_owner.borrow(), Some(owner_addr));
        assert_eq!(
            *observed_data.borrow(),
            Some(gpui::accesskit::ActionData::NumericValue(7.0))
        );
    }

    #[gpui::test]
    fn nested_action_dispatches_host_callback_before_propagation_continues(cx: &mut TestAppContext) {
        struct Harness {
            activated: Rc<std::cell::Cell<usize>>,
            parent_activated: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let activated = self.activated.clone();
                let parent_activated = self.parent_activated.clone();
                div()
                    .id("nested-action-parent")
                    .size_full()
                    .on_click(move |_, _, _| parent_activated.set(parent_activated.get() + 1))
                    .child(action("nested-btn", "Nested").w(px(120.)).h(px(32.)).on_click(move |_, _, cx| {
                        activated.set(activated.get() + 1);
                        cx.stop_propagation();
                    }))
            }
        }

        let activated = Rc::new(std::cell::Cell::new(0));
        let parent_activated = Rc::new(std::cell::Cell::new(0));
        let window = cx.open_window(size(px(200.), px(100.)), |_, _| Harness {
            activated: activated.clone(),
            parent_activated: parent_activated.clone(),
        });
        crate::native_test_support::frames(window, cx);
        let position = gpui::point(px(40.), px(16.));
        window
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        button: MouseButton::Left,
                        ..Default::default()
                    }),
                    cx,
                );
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position,
                        button: MouseButton::Left,
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .unwrap();
        crate::native_test_support::frames(window, cx);
        assert_eq!(activated.get(), 1);
        assert_eq!(parent_activated.get(), 0);
    }

    #[gpui::test]
    fn queued_reentrant_activation_dispatches_host_callback_once(cx: &mut TestAppContext) {
        struct Harness {
            activated: Rc<std::cell::Cell<usize>>,
            seen_after_reentrant_events: Rc<std::cell::Cell<usize>>,
            parent_activated: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let activated = self.activated.clone();
                let seen_after_reentrant_events = self.seen_after_reentrant_events.clone();
                let parent_activated = self.parent_activated.clone();
                div()
                    .id("queued-action-parent")
                    .size_full()
                    .on_click(move |_, _, _| parent_activated.set(parent_activated.get() + 1))
                    // Both activations re-enter the production keyboard callback
                    // directly: Window::dispatch_event would implicitly draw the
                    // dirtied window and try to update this Harness again. The
                    // generated publication queue still observes a real Queued
                    // action, and every activation keeps the keyboard origin.
                    .child(action("queued-btn", "Queued").w(px(120.)).h(px(32.)).on_click(
                        move |_: &Activation, window, cx| {
                            activated.set(activated.get() + 1);
                            if activated.get() == 1 {
                                assert!(test_action_activate_keyboard(window, "Queued", cx));
                                seen_after_reentrant_events.set(activated.get());
                            }
                            cx.stop_propagation();
                        },
                    ))
            }
        }

        let activated = Rc::new(std::cell::Cell::new(0));
        let seen_after_reentrant_events = Rc::new(std::cell::Cell::new(0));
        let parent_activated = Rc::new(std::cell::Cell::new(0));
        let window = cx.open_window(size(px(200.), px(100.)), |_, _| Harness {
            activated: activated.clone(),
            seen_after_reentrant_events: seen_after_reentrant_events.clone(),
            parent_activated: parent_activated.clone(),
        });
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |_, window, cx| {
                assert!(test_action_focus(window, "Queued", cx));
                assert!(test_action_activate_keyboard(window, "Queued", cx));
            })
            .unwrap();
        assert_eq!(seen_after_reentrant_events.get(), 1, "a queued activation must not dispatch before its generated action commits");
        cx.run_until_parked();
        crate::native_test_support::frames(window, cx);
        assert_eq!(activated.get(), 2, "the queued host callback must run exactly once");
        assert_eq!(parent_activated.get(), 0);
        window
            .update(cx, |_, window, cx| {
                assert_eq!(test_action_activation_count(window, "Queued", cx), Some(2.0));
            })
            .unwrap();
    }

    #[gpui::test]
    fn queued_same_origin_activations_follow_generated_commit_order(cx: &mut TestAppContext) {
        struct Harness {
            observed_counts: Rc<RefCell<Vec<f64>>>,
            parent_activated: Rc<std::cell::Cell<usize>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let observed_counts = self.observed_counts.clone();
                let parent_activated = self.parent_activated.clone();
                div()
                    .id("queued-batch-parent")
                    .size_full()
                    .on_click(move |_, _, _| parent_activated.set(parent_activated.get() + 1))
                    // Re-enter the production keyboard-activation callback directly
                    // for both outer and nested actions; nesting Window::dispatch_event
                    // would implicitly draw and update this Harness again.
                    .child(action("queued-batch-btn", "Queued Batch").w(px(120.)).h(px(32.)).on_click(
                        move |_: &Activation, window, cx| {
                            let call = observed_counts.borrow().len() + 1;
                            observed_counts
                                .borrow_mut()
                                .push(test_action_activation_count(window, "Queued Batch", cx).unwrap());
                            if call == 1 {
                                for _ in 0..2 {
                                    assert!(test_action_activate_keyboard(window, "Queued Batch", cx));
                                }
                                assert_eq!(observed_counts.borrow().len(), 1);
                            }
                            cx.stop_propagation();
                        },
                    ))
            }
        }

        let observed_counts = Rc::new(RefCell::new(Vec::new()));
        let parent_activated = Rc::new(std::cell::Cell::new(0));
        let window = cx.open_window(size(px(200.), px(100.)), |_, _| Harness {
            observed_counts: observed_counts.clone(),
            parent_activated: parent_activated.clone(),
        });
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |_, window, cx| {
                assert!(test_action_focus(window, "Queued Batch", cx));
                assert!(test_action_activate_keyboard(window, "Queued Batch", cx));
            })
            .unwrap();
        cx.run_until_parked();
        crate::native_test_support::frames(window, cx);
        assert_eq!(*observed_counts.borrow(), vec![1.0, 2.0, 3.0]);
        assert_eq!(parent_activated.get(), 0);
        window
            .update(cx, |_, window, cx| {
                assert_eq!(test_action_activation_count(window, "Queued Batch", cx), Some(3.0));
            })
            .unwrap();
    }

    #[gpui::test]
    fn pointer_actions_repaint_native_pressed_appearance(cx: &mut TestAppContext) {
        struct Harness {
            pressed: Rc<std::cell::Cell<bool>>,
        }
        impl gpui::Render for Harness {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let pressed = self.pressed.clone();
                div().size_full().child(
                    action("pressed-btn", "Pressed")
                        .w(px(120.))
                        .h(px(32.))
                        .active(|style| style.bg(gpui::rgb(0xffffff)))
                        .with_appearance(Rc::new(move |projection, _| {
                            pressed.set(projection.pressed);
                        }),
                    ),
                )
            }
        }

        let pressed = Rc::new(std::cell::Cell::new(false));
        let window = cx.open_window(size(px(200.), px(100.)), |_, _| Harness { pressed: pressed.clone() });
        crate::native_test_support::frames(window, cx);
        assert!(!pressed.get());
        let position = gpui::point(px(40.), px(16.));
        window
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(MouseDownEvent {
                        position,
                        button: MouseButton::Left,
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .unwrap();
        crate::native_test_support::frames(window, cx);
        assert!(pressed.get(), "generated pointerDown must repaint the native view");
        window
            .update(cx, |_, window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position,
                        button: MouseButton::Left,
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .unwrap();
        crate::native_test_support::frames(window, cx);
        assert!(!pressed.get(), "generated pointerUp must clear the native pressed appearance");
    }

    #[gpui::test]
    fn compiled_action_control_transitions_and_emits_typed_signals(cx: &mut TestAppContext) {
        let activations = Rc::new(std::cell::Cell::new(0usize));
        let observed = activations.clone();
        let control = cx.new(|_| {
            VerdantActionControl::new(VerdantActionControlProps {
                label: "Play".into(),
                selected: false,
                selectable: true,
                disabled: false,
                popupOpen: false,
                tabStop: true,
                authority: "action-test".into(),
            })
        });
        cx.update(|cx| {
            cx.subscribe(&control, move |_, signal: &VerdantActionControlSignal, _| {
                if let VerdantActionControlSignal::activated(event) = signal
                    && event.origin == "keyboard"
                    && event.selected
                {
                    observed.set(observed.get() + 1);
                }
            })
            .detach();
            control.update(cx, |control, cx| {
                let _ = control.actions(cx).pointerDown();
                let _ = control.actions(cx).activate("keyboard".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| {
            let projection = control.read(cx).projection();
            assert!(!projection.pressed());
            assert_eq!(projection.activationCount(), 1.0);
        });
        assert_eq!(activations.get(), 1);
    }

    #[gpui::test]
    fn compiled_action_control_rejects_disabled_activation(cx: &mut TestAppContext) {
        let activations = Rc::new(std::cell::Cell::new(0usize));
        let observed = activations.clone();
        let control = cx.new(|_| {
            VerdantActionControl::new(VerdantActionControlProps {
                label: "Disabled".into(),
                disabled: true,
                authority: "action-test".into(),
                ..VerdantActionControlProps::new()
            })
        });
        cx.update(|cx| {
            cx.subscribe(&control, move |_, signal: &VerdantActionControlSignal, _| {
                if matches!(signal, VerdantActionControlSignal::activated(_)) {
                    observed.set(observed.get() + 1);
                }
            })
            .detach();
            control.update(cx, |control, cx| {
                let _ = control.actions(cx).pointerDown();
                let _ = control.actions(cx).activate("pointer".into());
            });
        });
        cx.run_until_parked();
        cx.read(|cx| {
            let projection = control.read(cx).projection();
            assert!(!projection.pressed());
            assert_eq!(projection.activationCount(), 0.0);
        });
        assert_eq!(activations.get(), 0);
    }
}
