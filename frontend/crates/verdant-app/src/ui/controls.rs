//! Native GPUI Action control (button, toggle, switch, checkbox, radio, tab,
//! combobox, menu item) behind the Proto-UI 0.4 typed seam.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AccessibleAction, App, AppContext as _, Bounds, ClickEvent, Context, Div, ElementId, Entity,
    FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Role,
    SharedString, Stateful, StyleRefinement, Window, canvas, div, prelude::*,
};
use verdant_action_control::{VerdantActionControl, VerdantActionControlProps};

pub(crate) use super::Activation;
use super::{ActivationOrigin, ActivationOriginGuard, AppearanceHook, UiAuthority};

#[cfg(test)]
#[derive(Default)]
struct TestActionBounds(
    std::collections::HashMap<(gpui::WindowId, ElementId), (String, Bounds<Pixels>, FocusHandle, ActionProps)>,
);

#[cfg(test)]
impl gpui::Global for TestActionBounds {}

#[cfg(test)]
pub(crate) fn test_action_bounds(window: &Window, label: &str, cx: &App) -> Option<Bounds<Pixels>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestActionBounds>().and_then(|g| {
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name == label)
            .map(|(_, (_, b, _, _))| *b)
    })
}

#[cfg(test)]
pub(crate) fn test_all_action_bounds(window: &Window, label: &str, cx: &App) -> Vec<Bounds<Pixels>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestActionBounds>()
        .map(|g| {
            g.0.iter()
                .filter(|((id, _), (name, ..))| *id == win && name == label)
                .map(|(_, (_, b, _, _))| *b)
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
            .map(|(_, (_, b, _, _))| *b)
    })
}

#[cfg(test)]
pub(crate) fn test_action_focus(window: &mut Window, label: &str, cx: &mut App) -> bool {
    let win = window.window_handle().window_id();
    let focus = cx.try_global::<TestActionBounds>().and_then(|g| {
        g.0.iter()
            .find(|((id, _), (name, ..))| *id == win && name == label)
            .map(|(_, (_, _, f, _))| f.clone())
    });
    if let Some(focus) = focus {
        window.focus(&focus, cx);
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
            .map(|(_, (_, _, _, p))| p.clone())
    })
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

pub(crate) struct ActionState {
    focus: FocusHandle,
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    pressed: bool,
    proto: Entity<VerdantActionControl>,
}

impl ActionState {
    fn new(cx: &mut Context<Self>) -> Self {
        let proto = cx.new(|_| VerdantActionControl::new(VerdantActionControlProps::new()));
        Self {
            focus: cx.focus_handle(),
            bounds: Rc::new(RefCell::new(None)),
            pressed: false,
            proto,
        }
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

    pub(crate) fn on_context_menu(
        self,
        listener: impl Fn(gpui::Point<gpui::Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_activation(move |event, window, cx| listener(event.position(), window, cx))
    }

    pub(crate) fn navigation(
        mut self,
        position: usize,
        count: usize,
        listener: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.position = position;
        self.count = count;
        self.navigation = Some(Rc::new(listener));
        self
    }

    pub(crate) fn on_key_down(
        mut self,
        listener: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.key_listeners.push(Rc::new(listener));
        self
    }

    pub(crate) fn on_click(
        mut self,
        listener: impl Fn(&Activation, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.clicks.push(Rc::new(listener));
        self
    }

    pub(crate) fn on_context_activation(
        mut self,
        listener: impl Fn(&Activation, &mut Window, &mut App) + 'static,
    ) -> Self {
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
        if let Some(context) = context_menu {
            context(&activation, window, cx);
        }
        return;
    }
    let _origin = bounds.map(|b| ActivationOriginGuard::enter_owned(window, b, owner_addr));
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
        let focus = state.read(cx).focus.clone().tab_stop(self.tab_stop && !self.disabled).tab_index(0);
        let bounds_ref = state.read(cx).bounds.clone();
        let proto = state.read(cx).proto.clone();
        let owner_addr = Rc::as_ptr(&bounds_ref) as *const () as usize;
        let popup_open = super::is_popup_owner(owner_addr);
        let focused = focus.is_focused(window);
        let authority_key = self.authority.key();
        let (props_changed, focus_changed) = {
            let p = proto.read(cx).projection();
            let changed = p.label() != self.label.as_ref()
                || p.selected() != self.selected
                || p.selectable() != self.selectable
                || p.disabled() != self.disabled
                || p.effectiveTabStop() != (self.tab_stop && !self.disabled)
                || p.authority() != authority_key.as_str()
                || p.visualPressed() != (!self.disabled && (p.pressed() || popup_open));
            (changed, p.focused() != focused)
        };
        if props_changed {
            let next_props = VerdantActionControlProps {
                label: self.label.to_string(),
                selected: self.selected,
                selectable: self.selectable,
                disabled: self.disabled,
                popupOpen: popup_open,
                tabStop: self.tab_stop,
                authority: authority_key,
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
            pressed: proto_proj.visualPressed() || popup_open || state.read(cx).pressed,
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
            .when(count > 0, |d| {
                d.aria_position_in_set(position + 1).aria_size_of_set(count)
            });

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
                            (test_label.to_string(), bounds, test_focus.clone(), test_props.clone()),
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
            let state_down = state.clone();
            let state_up = state.clone();
            let proto_down = proto.clone();
            let proto_up = proto.clone();
            shell = shell
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    state_down.update(cx, |s, cx| {
                        s.pressed = true;
                        cx.notify();
                    });
                    proto_down.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).pointerDown();
                    });
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    state_up.update(cx, |s, cx| {
                        s.pressed = false;
                        cx.notify();
                    });
                    proto_up.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).pointerUp();
                    });
                });

            if !clicks.is_empty() || assistive.is_some() {
                let clicks_c = clicks.clone();
                let a11y_c = assistive.clone();
                let bounds_c = bounds_ref.clone();
                let state_c = state.clone();
                let proto_c = proto.clone();
                shell = shell.on_click(move |event: &ClickEvent, window, cx| {
                    state_c.update(cx, |s, _| s.pressed = false);
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    let bounds = *bounds_c.borrow();
                    let modifiers = match event {
                        ClickEvent::Mouse(m) => m.down.modifiers,
                        ClickEvent::Keyboard(_) | ClickEvent::Touch(_) => gpui::Modifiers::default(),
                    };
                    let origin = match event {
                        ClickEvent::Mouse(_) | ClickEvent::Touch(_) => ActivationOrigin::Pointer,
                        ClickEvent::Keyboard(_) => ActivationOrigin::Keyboard,
                    };
                    proto_c.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).activate(origin_name(origin));
                    });
                    let activation = Activation {
                        origin,
                        selected: proposed_selected,
                        position: Some(event.position()),
                        modifiers,
                        native: Some(event.clone()),
                        native_context: None,
                    };
                    dispatch_activation(
                        activation,
                        bounds,
                        owner_addr,
                        &clicks_c,
                        a11y_c.as_ref(),
                        None,
                        false,
                        window,
                        cx,
                    );
                });
            }

            if let Some(ctx_listener) = context_menu.clone() {
                let bounds_c = bounds_ref.clone();
                let clicks_c = clicks.clone();
                let a11y_c = assistive.clone();
                let proto_ctx = proto.clone();
                shell = shell.on_mouse_down(MouseButton::Right, move |event: &MouseDownEvent, window, cx| {
                    proto_ctx.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).contextActivate("pointer".to_owned());
                    });
                    let bounds = *bounds_c.borrow();
                    let activation = Activation {
                        origin: ActivationOrigin::Pointer,
                        selected: proposed_selected,
                        position: Some(event.position),
                        modifiers: event.modifiers,
                        native: None,
                        native_context: Some(event.clone()),
                    };
                    dispatch_activation(
                        activation,
                        bounds,
                        owner_addr,
                        &clicks_c,
                        a11y_c.as_ref(),
                        Some(&ctx_listener),
                        true,
                        window,
                        cx,
                    );
                    cx.stop_propagation();
                });
            }

            // Keyboard activation (Enter/Space) + navigation (tabs/radios) + ContextMenu
            let clicks_k = clicks.clone();
            let a11y_k = assistive.clone();
            let ctx_k = context_menu.clone();
            let bounds_k = bounds_ref.clone();
            let proto_k = proto.clone();
            shell = shell.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if window.default_prevented() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == "enter" {
                    if let Some(submit_fn) = &submit {
                        proto_k.update(cx, |ctrl, cx| {
                            let _ = ctrl.actions(cx).submit();
                        });
                        submit_fn(window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                        return;
                    }
                }
                if matches!(key, "enter" | "space") {
                    proto_k.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).activate("keyboard".to_owned());
                    });
                    let bounds = *bounds_k.borrow();
                    let pos = bounds.map(|b| b.bottom_left());
                    let activation = Activation {
                        origin: ActivationOrigin::Keyboard,
                        selected: proposed_selected,
                        position: pos,
                        modifiers: event.keystroke.modifiers,
                        native: None,
                        native_context: None,
                    };
                    dispatch_activation(
                        activation,
                        bounds,
                        owner_addr,
                        &clicks_k,
                        a11y_k.as_ref(),
                        None,
                        false,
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
                    proto_k.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).contextActivate("keyboard".to_owned());
                    });
                    let bounds = *bounds_k.borrow();
                    let pos = bounds.map(|b| b.bottom_left());
                    let activation = Activation {
                        origin: ActivationOrigin::Keyboard,
                        selected: proposed_selected,
                        position: pos,
                        modifiers: event.keystroke.modifiers,
                        native: None,
                        native_context: None,
                    };
                    dispatch_activation(
                        activation,
                        bounds,
                        owner_addr,
                        &clicks_k,
                        a11y_k.as_ref(),
                        ctx_k.as_ref(),
                        true,
                        window,
                        cx,
                    );
                    window.prevent_default();
                    cx.stop_propagation();
                    return;
                }
                if let Some(nav) = &navigation {
                    if count > 0 {
                        let next = match key {
                            "left" | "up" => Some((position + count - 1) % count),
                            "right" | "down" => Some((position + 1) % count),
                            "home" => Some(0),
                            "end" => Some(count - 1),
                            _ => None,
                        };
                        if let Some(idx) = next {
                            proto_k.update(cx, |ctrl, cx| {
                                let _ = ctrl.actions(cx).navigate(idx as f64);
                            });
                            nav(idx, window, cx);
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
            let clicks_a = clicks;
            let a11y_a = assistive;
            let bounds_a = bounds_ref;
            let proto_a = proto;
            shell = shell.on_a11y_action(AccessibleAction::Click, move |data, window, cx| {
                proto_a.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).activate("assistive".to_owned());
                });
                if let Some(a11y) = &a11y_a {
                    let bounds = *bounds_a.borrow();
                    let _origin = bounds.map(|b| ActivationOriginGuard::enter_owned(window, b, owner_addr));
                    a11y.borrow_mut()(data, window, cx);
                } else {
                    let bounds = *bounds_a.borrow();
                    let pos = bounds.map(|b| b.bottom_left());
                    let activation = Activation {
                        origin: ActivationOrigin::Assistive,
                        selected: proposed_selected,
                        position: pos,
                        modifiers: gpui::Modifiers::default(),
                        native: None,
                        native_context: None,
                    };
                    dispatch_activation(
                        activation,
                        bounds,
                        owner_addr,
                        &clicks_a,
                        None,
                        None,
                        false,
                        window,
                        cx,
                    );
                }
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

        let window = cx.open_window(size(px(200.), px(100.)), |_, _| Harness {
            count: count_c,
            last_selected: sel_c,
            selected: false,
        });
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
    }
}
