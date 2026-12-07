//! Native GPUI modal/popover overlay with focus trapping, Escape/outside
//! dismissal, previous-focus restoration, and `UiAuthority` response checks.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, Pixels, RenderOnce, Role, SharedString, Window, div, prelude::*,
};

use super::UiAuthority;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverlayPlacement {
    Center,
    AnchorBottomLeft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DismissReason {
    Escape,
    OutsidePress,
    Programmatic,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OverlayProps {
    pub id: ElementId,
    pub label: SharedString,
    pub description: SharedString,
    pub role: Role,
    pub open: bool,
    pub anchor: Option<Bounds<Pixels>>,
    pub placement: OverlayPlacement,
    pub trap_focus: bool,
    pub close_on_escape: bool,
    pub close_on_outside_press: bool,
    pub default_choice: Option<usize>,
    pub cancel_choice: usize,
    pub authority: UiAuthority,
}

impl Default for OverlayProps {
    fn default() -> Self {
        Self {
            id: ElementId::Name("overlay".into()),
            label: SharedString::default(),
            description: SharedString::default(),
            role: Role::Dialog,
            open: true,
            anchor: None,
            placement: OverlayPlacement::Center,
            trap_focus: true,
            close_on_escape: true,
            close_on_outside_press: false,
            default_choice: None,
            cancel_choice: 0,
            authority: UiAuthority::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OverlayEvent {
    DismissRequested(DismissReason),
    Response(usize),
    FocusRestored,
}

pub(crate) type Draw = Rc<dyn Fn(&OverlayHandle, &FocusHandle, &mut Window, &mut App) -> AnyElement>;
pub(crate) type Response = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub(crate) struct OverlayHandle {
    authority: UiAuthority,
    default_choice: Option<usize>,
    cancel_choice: usize,
    response: Response,
    retired: Rc<Cell<bool>>,
}

impl OverlayHandle {
    pub(crate) fn suggested_response(&self) -> Option<usize> {
        self.default_choice
    }

    pub(crate) fn choose(
        &self,
        index: usize,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.retired.get() || &self.authority != authority {
            return;
        }
        let retired = self.retired.clone();
        let expected = self.authority.clone();
        let active = self.authority.clone();
        let response = self.response.clone();
        window.defer(cx, move |window, cx| {
            if retired.get() || active != expected {
                return;
            }
            response(index, window, cx);
        });
    }

    pub(crate) fn cancel(&self, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        self.choose(self.cancel_choice, authority, window, cx);
    }

    pub(crate) fn submit(&self, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        if let Some(index) = self.default_choice {
            self.choose(index, authority, window, cx);
        }
    }

    pub(crate) fn is_retired(&self) -> bool {
        self.retired.get()
    }

    #[cfg(test)]
    pub(crate) fn test_retire(&self) {
        self.retired.set(true);
    }
}

struct OverlayState {
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    was_open: bool,
    retired: Rc<Cell<bool>>,
    window: gpui::AnyWindowHandle,
    app: gpui::AsyncApp,
}

impl Drop for OverlayState {
    fn drop(&mut self) {
        self.retired.set(true);
        if let Some(prev) = self.previous_focus.take() {
            let win = self.window;
            self.app
                .spawn(async move |cx| {
                    let _ = cx.update(|cx| {
                        let _ = win.update(cx, |_, window, cx| {
                            if window.focused(cx).is_none() {
                                window.focus(&prev, cx);
                            }
                        });
                    });
                })
                .detach();
        }
    }
}

impl Focusable for OverlayState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

#[derive(IntoElement)]
pub(crate) struct Overlay {
    props: OverlayProps,
    draw: Draw,
    response: Response,
}

pub(crate) fn overlay(
    props: OverlayProps,
    draw: Draw,
    response: Response,
) -> Overlay {
    Overlay {
        props,
        draw,
        response,
    }
}

impl RenderOnce for Overlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = self.props.id.clone();
        let state = window.use_keyed_state(key, cx, |window, cx| OverlayState {
            focus: cx.focus_handle(),
            previous_focus: window.focused(cx),
            was_open: false,
            retired: Rc::new(Cell::new(false)),
            window: window.window_handle(),
            app: cx.to_async(),
        });

        let (focus, retired, restore_prev) = state.update(cx, |s, cx| {
            if self.props.open && !s.was_open {
                s.previous_focus = window.focused(cx);
                s.was_open = true;
                s.retired.set(false);
                let target_focus = s.focus.clone();
                window.defer(cx, move |window, cx| {
                    if !target_focus.contains_focused(window, cx) {
                        window.focus(&target_focus, cx);
                    }
                });
            } else if !self.props.open && s.was_open {
                s.was_open = false;
                s.retired.set(true);
                return (s.focus.clone(), s.retired.clone(), s.previous_focus.take());
            }
            (s.focus.clone(), s.retired.clone(), None)
        });

        if let Some(prev) = restore_prev {
            window.defer(cx, move |window, cx| {
                window.focus(&prev, cx);
            });
        }

        if !self.props.open {
            return div().into_any_element();
        }

        let handle = OverlayHandle {
            authority: self.props.authority.clone(),
            default_choice: self.props.default_choice,
            cancel_choice: self.props.cancel_choice,
            response: self.response.clone(),
            retired,
        };

        let content = (self.draw)(&handle, &focus, window, cx);
        let close_escape = self.props.close_on_escape;
        let close_outside = self.props.close_on_outside_press;
        let trap_focus = self.props.trap_focus;
        let kb_handle = handle.clone();
        let kb_auth = self.props.authority.clone();
        let out_handle = handle.clone();
        let out_auth = self.props.authority.clone();
        let trap_focus_handle = focus.clone();

        div()
            .id(self.props.id)
            .role(self.props.role)
            .aria_label(self.props.label)
            .when(!self.props.description.is_empty(), |d| {
                d.aria_description(self.props.description)
            })
            .tab_group()
            .tab_index(0)
            .tab_stop(false)
            .track_focus(&focus)
            .absolute()
            .inset_0()
            .when(close_outside, |d| {
                d.on_mouse_down_out(move |_, window, cx| {
                    out_handle.cancel(&out_auth, window, cx);
                })
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if window.default_prevented() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" if close_escape => {
                        kb_handle.cancel(&kb_auth, window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    "enter" if kb_handle.default_choice.is_some() => {
                        kb_handle.submit(&kb_auth, window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    "tab" if trap_focus => {
                        let reverse = event.keystroke.modifiers.shift;
                        if reverse {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        if !trap_focus_handle.contains_focused(window, cx) {
                            window.focus(&trap_focus_handle, cx);
                            if reverse {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            })
            .child(content)
            .into_any_element()
    }
}
