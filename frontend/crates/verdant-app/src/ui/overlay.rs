//! Native GPUI modal/popover overlay with focus trapping, Escape/outside
//! dismissal, previous-focus restoration, and `UiAuthority` response checks.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, ElementId, Entity, FocusHandle, Focusable,
    IntoElement, KeyDownEvent, Pixels, RenderOnce, Role, SharedString, Window, div, prelude::*,
};
use verdant_overlay_control::{
    VerdantOverlayControl, VerdantOverlayControlProps, VerdantOverlayControlSignal,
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

fn to_proto_props(props: &OverlayProps) -> VerdantOverlayControlProps {
    VerdantOverlayControlProps {
        label: props.label.to_string(),
        open: props.open,
        trapFocus: props.trap_focus,
        closeOnEscape: props.close_on_escape,
        closeOnOutsidePress: props.close_on_outside_press,
        hasDefaultChoice: props.default_choice.is_some(),
        defaultChoice: props.default_choice.unwrap_or(0) as f64,
        cancelChoice: props.cancel_choice as f64,
        authority: props.authority.key(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResponseState {
    Ready,
    Delivering,
    Retired,
}

#[derive(Clone)]
pub(crate) struct OverlayHandle {
    owner: gpui::WeakEntity<OverlayState>,
    state: Rc<Cell<ResponseState>>,
    default_choice: Option<usize>,
}

impl OverlayHandle {
    pub(crate) fn suggested_response(&self) -> Option<usize> {
        self.default_choice
    }

    fn current<'a>(&self, window: &Window, cx: &'a App) -> Option<&'a OverlaySession> {
        if self.state.get() != ResponseState::Ready {
            return None;
        }
        let owner = self.owner.upgrade()?.read(cx);
        let session = owner.session.as_ref()?;
        (owner.window == window.window_handle() && Rc::ptr_eq(&self.state, &session.handle.state))
            .then_some(session)
    }

    fn target(
        &self,
        authority: &UiAuthority,
        window: &Window,
        cx: &App,
    ) -> Option<Entity<VerdantOverlayControl>> {
        let session = self.current(window, cx)?;
        (&session.props.authority == authority).then(|| session.proto.clone())
    }

    fn deliver(&self, index: usize, window: &mut Window, cx: &mut App) {
        let Some(session) = self.current(window, cx) else { return };
        let response = session.response.clone();
        self.state.set(ResponseState::Delivering);
        response(index, window, cx);
        if self.state.get() == ResponseState::Delivering {
            self.state.set(ResponseState::Ready);
        }
    }

    pub(crate) fn choose(
        &self,
        index: usize,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(proto) = self.target(authority, window, cx) else { return };
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).choose(index as f64, authority.key());
        });
    }

    pub(crate) fn cancel(&self, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        self.cancel_with_reason("programmatic", authority, window, cx);
    }

    fn cancel_with_reason(
        &self,
        reason: &str,
        authority: &UiAuthority,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(proto) = self.target(authority, window, cx) else { return };
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).cancel(reason.to_owned(), authority.key());
        });
    }

    pub(crate) fn submit(&self, authority: &UiAuthority, window: &mut Window, cx: &mut App) {
        let Some(proto) = self.target(authority, window, cx) else { return };
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).submit(authority.key());
        });
    }

    pub(crate) fn is_retired(&self) -> bool {
        self.state.get() == ResponseState::Retired || self.owner.upgrade().is_none()
    }

    #[cfg(test)]
    pub(crate) fn test_retire(&self) {
        self.state.set(ResponseState::Retired);
    }
}

// Each open response policy has its own emitter. A queued response from an earlier
// opening cannot match a new one, even if both have the same authority string.
struct OverlaySession {
    props: OverlayProps,
    handle: OverlayHandle,
    proto: Entity<VerdantOverlayControl>,
    response: Response,
    _signals: gpui::Subscription,
}

impl OverlaySession {
    fn new(
        props: &OverlayProps,
        response: Response,
        window: &mut Window,
        cx: &mut gpui::Context<OverlayState>,
    ) -> Self {
        let proto = cx.new(|_| VerdantOverlayControl::new(to_proto_props(props)));
        let signals = cx.subscribe_in(&proto, window, |owner, emitter, signal: &VerdantOverlayControlSignal, window, cx| {
            // Cancellation also publishes dismissRequested. Only responded commits a choice.
            let VerdantOverlayControlSignal::responded(event) = signal else { return };
            let Some(session) = &owner.session else { return };
            if session.proto.entity_id() != emitter.entity_id()
                || session.handle.state.get() != ResponseState::Ready
                || event.authority != session.props.authority.key()
            {
                return;
            }
            let handle = session.handle.clone();
            let index = event.index as usize;
            // Release the GPUI subscriber lease before entering application code. The
            // window and session may have closed or been replaced in the meantime.
            window.defer(cx, move |window, cx| handle.deliver(index, window, cx));
        });
        proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).syncOpen(true);
        });
        Self {
            props: props.clone(),
            handle: OverlayHandle {
                owner: cx.weak_entity(),
                state: Rc::new(Cell::new(ResponseState::Ready)),
                default_choice: props.default_choice,
            },
            proto,
            response,
            _signals: signals,
        }
    }

    fn matches(&self, props: &OverlayProps) -> bool {
        self.props.authority == props.authority
            && self.props.default_choice == props.default_choice
            && self.props.cancel_choice == props.cancel_choice
            && self.props.close_on_escape == props.close_on_escape
            && self.props.close_on_outside_press == props.close_on_outside_press
    }

    fn refresh(&mut self, props: &OverlayProps, response: Response, cx: &mut App) {
        self.response = response;
        if self.props.label != props.label || self.props.trap_focus != props.trap_focus {
            self.props = props.clone();
            self.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.set_props(to_proto_props(props), cx);
            });
        }
    }
}

struct OverlayState {
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    session: Option<OverlaySession>,
    window: gpui::AnyWindowHandle,
    app: gpui::AsyncApp,
}

impl Drop for OverlayState {
    fn drop(&mut self) {
        let Some(session) = self.session.take() else { return };
        session.handle.state.set(ResponseState::Retired);
        let proto = session.proto;
        let prev_focus = self.previous_focus.take();
        let win = self.window;
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).retire();
                    });
                    if let Some(prev) = prev_focus {
                        let _ = win.update(cx, |_, window, cx| {
                            if window.focused(cx).is_none() {
                                window.focus(&prev, cx);
                            }
                        });
                    }
                });
            })
            .detach();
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
            previous_focus: None,
            session: None,
            window: window.window_handle(),
            app: cx.to_async(),
        });

        let (focus, handle) = state.update(cx, |s, cx| {
            let was_open = s.session.is_some();
            if s.session.as_ref().is_some_and(|session| !self.props.open || !session.matches(&self.props)) {
                let old = s.session.take().unwrap();
                old.handle.state.set(ResponseState::Retired);
                old.proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).syncOpen(false);
                });
            }
            if !self.props.open {
                if let Some(prev) = s.previous_focus.take() {
                    let owner = cx.weak_entity();
                    window.defer(cx, move |window, cx| {
                        if owner.upgrade().is_none_or(|s| s.read(cx).session.is_none()) {
                            window.focus(&prev, cx);
                        }
                    });
                }
                return (s.focus.clone(), None);
            }
            if !was_open {
                s.previous_focus = window.focused(cx);
                let owner = cx.weak_entity();
                let target_focus = s.focus.clone();
                window.defer(cx, move |window, cx| {
                    if owner.upgrade().is_some_and(|s| s.read(cx).session.is_some())
                        && !target_focus.contains_focused(window, cx)
                    {
                        window.focus(&target_focus, cx);
                    }
                });
            }
            let session = match &mut s.session {
                Some(session) => {
                    session.refresh(&self.props, self.response, cx);
                    session
                }
                None => s.session.insert(OverlaySession::new(&self.props, self.response, window, cx)),
            };
            (s.focus.clone(), Some(session.handle.clone()))
        });
        let Some(handle) = handle else { return div().into_any_element() };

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
                    out_handle.cancel_with_reason("outside-press", &out_auth, window, cx);
                })
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if window.default_prevented() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "escape" if close_escape => {
                        kb_handle.cancel_with_reason("escape", &kb_auth, window, cx);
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
