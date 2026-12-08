//! Native drag transport for modulation sources with monotonic `DragLease`,
//! `UiAuthority` validation, and live anchor bounds for keyboard/assistive choosers.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use gpui::{
    AccessibleAction, AnyElement, App, AppContext as _, Bounds, Entity, FocusHandle,
    Focusable, IntoElement, KeyDownEvent, Pixels, RenderOnce, Role, SharedString,
    Window, canvas, div, prelude::*,
};
use verdant_drag_source::{VerdantDragSource, VerdantDragSourceProps};

use super::UiAuthority;

static NEXT_LEASE_TOKEN: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub(crate) struct DragSourceProps<P> {
    pub id: SharedString,
    pub label: SharedString,
    pub payload: P,
    pub disabled: bool,
    pub authority: UiAuthority,
}

#[derive(Clone)]
pub(crate) struct DragLease {
    pub token: u64,
    pub generation: u64,
    authority: UiAuthority,
    input: Input,
    window: gpui::AnyWindowHandle,
    app: gpui::AsyncApp,
}

type Choose = Rc<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;
type Draw = Rc<dyn Fn(Input) -> AnyElement>;

#[derive(Clone)]
pub(crate) struct Input {
    live: Rc<Cell<bool>>,
    active_token: Rc<Cell<u64>>,
    authority: Rc<RefCell<UiAuthority>>,
    disabled: Rc<Cell<bool>>,
    bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    choose: Rc<RefCell<Choose>>,
    proto: Entity<VerdantDragSource>,
}

impl Input {
    pub(crate) fn begin(&self, window: &mut Window, cx: &mut App) -> Option<DragLease> {
        if !self.live.get() || self.disabled.get() || self.active_token.get() != 0 {
            return None;
        }
        let token = NEXT_LEASE_TOKEN.fetch_add(1, Ordering::Relaxed);
        self.active_token.set(token);
        let auth = self.authority.borrow().clone();
        let auth_key = auth.key();
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl
                .actions(cx)
                .begin(token as f64, auth.document_generation as f64, auth_key);
        });
        Some(DragLease {
            token,
            generation: auth.document_generation,
            authority: auth,
            input: self.clone(),
            window: window.window_handle(),
            app: cx.to_async(),
        })
    }
}

impl DragLease {
    pub(crate) fn is_current(&self) -> bool {
        self.input.live.get()
            && self.input.active_token.get() == self.token
            && *self.input.authority.borrow() == self.authority
    }

    pub(crate) fn accept(&self, _window: &mut Window, cx: &mut App) -> bool {
        if !self.is_current() {
            return false;
        }
        self.input.active_token.set(0);
        let auth_key = self.authority.key();
        let token = self.token;
        self.input.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).accept(token as f64, auth_key);
        });
        true
    }

    pub(crate) fn end(&self) {
        if self.input.active_token.get() != self.token {
            return;
        }
        self.input.active_token.set(0);
        let window = self.window;
        let proto = self.input.proto.clone();
        let token = self.token;
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).end(token as f64, "ended".to_owned());
                    });
                    let _ = window.update(cx, |_, window, cx| cx.stop_active_drag(window));
                });
            })
            .detach();
    }
}

#[derive(IntoElement)]
pub(crate) struct Source {
    key: String,
    label: String,
    authority: UiAuthority,
    disabled: bool,
    draw: Draw,
    choose: Choose,
}

pub(crate) fn source(
    key: impl Into<String>,
    label: impl Into<String>,
    authority: impl Into<UiAuthority>,
    disabled: bool,
    draw: impl Fn(Input) -> AnyElement + 'static,
    choose: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> Source {
    Source {
        key: key.into(),
        label: label.into(),
        authority: authority.into(),
        disabled,
        draw: Rc::new(draw),
        choose: Rc::new(choose),
    }
}

struct Mount {
    focus: FocusHandle,
    input: Input,
    window: gpui::AnyWindowHandle,
    app: gpui::AsyncApp,
}

impl Focusable for Mount {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for Mount {
    fn drop(&mut self) {
        self.input.live.set(false);
        let token = self.input.active_token.get();
        if token == 0 {
            return;
        }
        let input = self.input.clone();
        let window = self.window;
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    input.proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).retire();
                    });
                    if input.active_token.get() != token {
                        return;
                    }
                    input.active_token.set(0);
                    let _ = window.update(cx, |_, window, cx| cx.stop_active_drag(window));
                });
            })
            .detach();
    }
}

impl RenderOnce for Source {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = SharedString::from(format!("ui-drag-source-{}", self.key));
        let initial_auth = self.authority.clone();
        let initial_choose = self.choose.clone();
        let disabled = self.disabled;
        let initial_label = self.label.clone();
        let mount: Entity<Mount> = window.use_keyed_state(key.clone(), cx, move |window, cx| {
            let proto = cx.new(|_| {
                VerdantDragSource::new(VerdantDragSourceProps {
                    label: initial_label,
                    disabled,
                    authority: initial_auth.key(),
                })
            });
            Mount {
                focus: cx.focus_handle(),
                input: Input {
                    live: Rc::new(Cell::new(true)),
                    active_token: Rc::new(Cell::new(0)),
                    authority: Rc::new(RefCell::new(initial_auth)),
                    disabled: Rc::new(Cell::new(disabled)),
                    bounds: Rc::new(RefCell::new(None)),
                    choose: Rc::new(RefCell::new(initial_choose)),
                    proto,
                },
                window: window.window_handle(),
                app: cx.to_async(),
            }
        });

        let auth_key = self.authority.key();
        let (focus, input, invalidated) = mount.update(cx, |m, cx| {
            let invalidated =
                *m.input.authority.borrow() != self.authority && m.input.active_token.get() != 0;
            if invalidated {
                m.input.active_token.set(0);
                cx.stop_active_drag(window);
            }
            *m.input.authority.borrow_mut() = self.authority;
            m.input.disabled.set(self.disabled);
            *m.input.choose.borrow_mut() = self.choose;
            (m.focus.clone(), m.input.clone(), invalidated)
        });
        let props_changed = {
            let p = input.proto.read(cx).projection();
            p.label() != self.label.as_str()
                || p.disabled() != self.disabled
                || p.authority() != auth_key.as_str()
        };
        if props_changed {
            let next_props = VerdantDragSourceProps {
                label: self.label.clone(),
                disabled: self.disabled,
                authority: auth_key.clone(),
            };
            input.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.set_props(next_props, cx);
            });
        }
        if invalidated {
            input.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).invalidateAuthority(auth_key);
            });
        }

        let bounds_paint = input.bounds.clone();
        let trigger_input = input.clone();
        let a11y_input = input.clone();
        let trigger_chooser = move |inp: &Input, window: &mut Window, cx: &mut App| {
            if !inp.live.get() || inp.disabled.get() {
                return;
            }
            inp.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).triggerChooser();
            });
            if let Some(anchor) = *inp.bounds.borrow() {
                let cb = inp.choose.borrow().clone();
                cb(anchor, window, cx);
            }
        };

        div()
            .id(key)
            .relative()
            .role(Role::Button)
            .aria_label(self.label)
            .track_focus(&focus)
            .when(!self.disabled, |d| d.tab_index(0))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if !window.default_prevented() && matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    trigger_chooser(&trigger_input, window, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                trigger_chooser(&a11y_input, window, cx);
            })
            .child(
                canvas(
                    move |bounds, _, _| {
                        *bounds_paint.borrow_mut() = Some(bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child((self.draw)(input))
    }
}
