//! Native drag transport for modulation sources with monotonic `DragLease`,
//! `UiAuthority` validation, and live anchor bounds for keyboard/assistive choosers.
//!
//! The lease state machine (which token is active, which authority and
//! generation it was issued for, and when it is invalidated) lives in the
//! compiled `VerdantDragSource` component. The host keeps GPUI's drag
//! transport, hit-testing, anchor bounds, and document writes; it mirrors its
//! intent into the generated entity so stale leases can never commit.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use gpui::{
    AccessibleAction, AnyElement, App, AppContext as _, Bounds, Context, Entity, FocusHandle,
    Focusable, IntoElement, KeyDownEvent, Pixels, RenderOnce, Role, SharedString, Subscription,
    Window, canvas, div, prelude::*,
};
use verdant_drag_source::{VerdantDragSource, VerdantDragSourceProps, VerdantDragSourceSignal};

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
    /// Compiled lease state machine. Kept on the `Input` so a drag payload that
    /// outlives the element still reaches the same authority checks.
    proto: Entity<VerdantDragSource>,
}

impl Input {
    /// Mirror the host's authority and disabled flag into the compiled lease
    /// machine, and announce an authority change so the generated entity can
    /// cancel a lease it now considers stale.
    fn sync_props(&self, authority: &UiAuthority, disabled: bool, label: &str, cx: &mut App) {
        let authority_key = authority.key();
        let changed = {
            let projection = self.proto.read(cx).projection();
            projection.authority() != authority_key.as_str()
                || projection.disabled() != disabled || projection.label() != label
        };
        if !changed {
            return;
        }
        self.proto.update(cx, |ctrl, cx| {
            let token = ctrl.projection().activeToken();
            if token != 0.0 {
                if ctrl.projection().leaseAuthority() != authority_key {
                    ctrl.actions(cx).invalidateAuthority(authority_key.clone());
                } else if disabled {
                    ctrl.actions(cx).end(token, "disabled".into());
                }
            }
            ctrl.set_props(
                VerdantDragSourceProps {
                    label: label.to_owned(),
                    disabled,
                    authority: authority_key,
                },
                cx,
            )
        });
    }

    pub(crate) fn begin(&self, _window: &mut Window, cx: &mut App) -> Option<DragLease> {
        if !self.live.get() || self.disabled.get() || self.active_token.get() != 0 {
            return None;
        }
        let token = NEXT_LEASE_TOKEN.fetch_add(1, Ordering::Relaxed);
        let auth = self.authority.borrow().clone();
        let generation = auth.document_generation;
        let authority_key = auth.key();
        let state = self.proto.read(cx).projection();
        if !state.canBegin() || state.authority() != authority_key {
            return None;
        }
        let outcome = self.proto.update(cx, |ctrl, cx| {
            ctrl.actions(cx).begin(token as f64, generation as f64, authority_key)
        });
        if outcome == ::proto_ui_gpui_support::ActionOutcome::Queued {
            // GPUI needs its payload synchronously. Pair a deferred begin with
            // its token-specific end so it cannot strand the next drag.
            self.proto.update(cx, |ctrl, cx| ctrl.actions(cx).end(token as f64, "unclaimed".into()));
            return None;
        }
        if self.proto.read(cx).projection().activeToken() != token as f64 {
            return None;
        }
        self.active_token.set(token);
        Some(DragLease {
            token,
            generation,
            authority: auth,
            input: self.clone(),
            app: cx.to_async(),
        })
    }
}

impl DragLease {
    pub(crate) fn is_current(&self) -> bool {
        self.input.live.get()
            && !self.input.disabled.get()
            && self.input.active_token.get() == self.token
            && *self.input.authority.borrow() == self.authority
    }

    pub(crate) fn accept(&self, _window: &mut Window, cx: &mut App) -> bool {
        if !self.is_current() {
            return false;
        }
        let authority_key = self.authority.key();
        let state = self.input.proto.read(cx).projection();
        if state.activeToken() != self.token as f64 || state.leaseAuthority() != authority_key
            || state.authority() != authority_key || state.disabled() || !state.live() {
            return false;
        }
        let outcome = self.input.proto.update(cx, |ctrl, cx| {
            ctrl.actions(cx).accept(self.token as f64, authority_key)
        });
        if !matches!(outcome, ::proto_ui_gpui_support::ActionOutcome::Committed)
            || self.input.proto.read(cx).projection().dragging() {
            return false;
        }
        self.input.active_token.set(0);
        true
    }

    pub(crate) fn end(&self) {
        if !self.is_current() {
            return;
        }
        // GPUI has dropped the drag label. Retire only this source's token,
        // never a different drag that may already own the window.
        self.input.active_token.set(0);
        let proto = self.input.proto.clone();
        let token = self.token;
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    proto.update(cx, |ctrl, cx| {
                        ctrl.actions(cx).end(token as f64, "host-ended".into());
                    });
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
    _signal_subscription: Subscription,
}

impl Focusable for Mount {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for Mount {
    fn drop(&mut self) {
        self.input.live.set(false);
        let proto = self.input.proto.clone();
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).retire();
                    });
                });
            })
            .detach();
        let token = self.input.active_token.get();
        if token == 0 {
            return;
        }
        let input = self.input.clone();
        let window = self.window;
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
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

impl Mount {
    /// Create the compiled lease machine and route its signals into GPUI's drag
    /// transport: whatever the component drops, the host drag must stop too.
    fn new(input: Input, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscription = cx.subscribe_in(&input.proto, window, |state: &mut Self, _, signal: &VerdantDragSourceSignal, window, cx| {
            let input = &state.input;
            match signal {
                VerdantDragSourceSignal::dragEnded(event) if input.active_token.get() as f64 == event.token => {
                    input.active_token.set(0);
                    cx.stop_active_drag(window);
                }
                VerdantDragSourceSignal::dragAccepted(event) if input.active_token.get() as f64 == event.token => {
                    input.active_token.set(0);
                }
                VerdantDragSourceSignal::chooserRequested(_) if input.live.get() && !input.disabled.get() => {
                    if let Some(anchor) = *input.bounds.borrow() {
                        let choose = input.choose.borrow().clone();
                        choose(anchor, window, cx);
                    }
                }
                _ => {}
            }
        });
        Self {
            focus: cx.focus_handle().tab_stop(true),
            input,
            window: window.window_handle(),
            app: cx.to_async(),
            _signal_subscription: subscription,
        }
    }
}

impl RenderOnce for Source {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = SharedString::from(format!("ui-drag-source-{}", self.key));
        let initial_auth = self.authority.clone();
        let initial_choose = self.choose.clone();
        let disabled = self.disabled;
        let mount: Entity<Mount> = window.use_keyed_state(key.clone(), cx, move |window, cx| {
            let input = Input {
                live: Rc::new(Cell::new(true)),
                active_token: Rc::new(Cell::new(0)),
                authority: Rc::new(RefCell::new(initial_auth)),
                disabled: Rc::new(Cell::new(disabled)),
                bounds: Rc::new(RefCell::new(None)),
                choose: Rc::new(RefCell::new(initial_choose)),
                proto: cx.new(|_| VerdantDragSource::new(VerdantDragSourceProps::new())),
            };
            Mount::new(input, window, cx)
        });

        let (focus, input) = mount.update(cx, |m, _| {
            *m.input.authority.borrow_mut() = self.authority.clone();
            m.input.disabled.set(self.disabled);
            *m.input.choose.borrow_mut() = self.choose;
            (m.focus.clone(), m.input.clone())
        });

        // Mirror authority/disabled into the compiled lease machine. An authority
        // change retires the lease it was issued for, so a stale drag can be
        // dropped by the component itself rather than by host-side guessing.
        input.sync_props(&self.authority, self.disabled, &self.label, cx);

        let bounds_paint = input.bounds.clone();
        let trigger_input = input.clone();
        let a11y_input = input.clone();
        let trigger_chooser = |inp: &Input, cx: &mut App| {
            inp.proto.update(cx, |ctrl, cx| ctrl.actions(cx).triggerChooser());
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
                    trigger_chooser(&trigger_input, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, _, cx| {
                trigger_chooser(&a11y_input, cx);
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


#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, px, size};
    use std::cell::Cell;

    struct Harness {
        chosen: Rc<Cell<usize>>,
        disabled: bool,
        input: Rc<RefCell<Option<Input>>>,
    }

    impl gpui::Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let chosen = self.chosen.clone();
            let input = self.input.clone();
            div()
                .size_full()
                .child(source("test-drag", "源", UiAuthority::default(), self.disabled, move |source| {
                    *input.borrow_mut() = Some(source);
                    div().size_full().into_any_element()
                }, move |_, _, _| {
                    chosen.set(chosen.get() + 1);
                }))
        }
    }

    fn open(cx: &mut TestAppContext) -> (gpui::WindowHandle<Harness>, Rc<Cell<usize>>) {
        let chosen = Rc::new(Cell::new(0));
        let window = cx.open_window(size(px(300.), px(120.)), |_, _| Harness {
            chosen: chosen.clone(), disabled: false, input: Rc::default(),
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        (window, chosen)
    }

    #[gpui::test]
    fn keyboard_activation_runs_the_chooser_through_the_generated_gate(cx: &mut TestAppContext) {
        let (window, chosen) = open(cx);
        window.update(cx, |_, window, cx| window.focus_next(cx)).unwrap();
        crate::native_test_support::frames(window, cx);
        cx.simulate_keystrokes(window.into(), "enter");
        crate::native_test_support::frames(window, cx);
        assert_eq!(chosen.get(), 1);
        window.update(cx, |host, _, cx| { host.disabled = true; cx.notify(); }).unwrap();
        crate::native_test_support::frames(window, cx);
        cx.simulate_keystrokes(window.into(), "enter");
        crate::native_test_support::frames(window, cx);
        assert_eq!(chosen.get(), 1, "a disabled chooser cannot fire");
    }

    #[gpui::test]
    fn native_lease_is_single_use_and_disable_releases_it(cx: &mut TestAppContext) {
        let (window, _) = open(cx);
        let input = window.update(cx, |host, _, _| host.input.borrow().clone().unwrap()).unwrap();
        let first = window.update(cx, |_, window, cx| input.begin(window, cx).unwrap()).unwrap();
        window.update(cx, |_, window, cx| {
            assert!(first.accept(window, cx));
            assert!(!first.accept(window, cx));
        }).unwrap();
        let second = window.update(cx, |_, window, cx| input.begin(window, cx).unwrap()).unwrap();
        window.update(cx, |host, _, cx| { host.disabled = true; cx.notify(); }).unwrap();
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, window, cx| {
            assert!(!second.accept(window, cx));
            assert!(!input.proto.read(cx).projection().dragging());
            assert_eq!(input.active_token.get(), 0);
            host.disabled = false;
            cx.notify();
        }).unwrap();
        crate::native_test_support::frames(window, cx);
        window.update(cx, |_, window, cx| {
            let third = input.begin(window, cx).unwrap();
            assert!(!second.accept(window, cx));
            assert!(third.is_current());
            third.end();
        }).unwrap();
        cx.run_until_parked();
        cx.read(|cx| assert!(!input.proto.read(cx).projection().dragging()));
    }

    #[gpui::test]
    fn compiled_drag_source_routes_lease_lifecycle_through_generated_actions(cx: &mut TestAppContext) {
        let accepted = Rc::new(Cell::new(0usize));
        let ended = Rc::new(Cell::new(0usize));
        let control = cx.new(|_| {
            VerdantDragSource::new(VerdantDragSourceProps {
                label: "源".into(),
                disabled: false,
                authority: "drag-test".into(),
            })
        });
        let accepted_in_sub = accepted.clone();
        let ended_in_sub = ended.clone();
        cx.update(|cx| {
            cx.subscribe(&control, move |_, signal: &VerdantDragSourceSignal, _| {
                match signal {
                    VerdantDragSourceSignal::dragAccepted(_) => {
                        accepted_in_sub.set(accepted_in_sub.get() + 1)
                    }
                    VerdantDragSourceSignal::dragEnded(_) => ended_in_sub.set(ended_in_sub.get() + 1),
                    _ => {}
                }
            })
            .detach();
            control.update(cx, |control, cx| {
                let outcome = control.actions(cx).begin(7.0, 3.0, "drag-test".into());
                assert!(matches!(outcome, ::proto_ui_gpui_support::ActionOutcome::Committed));
                assert!(control.projection().dragging());
                let outcome = control.actions(cx).accept(7.0, "drag-test".into());
                assert_eq!(outcome, ::proto_ui_gpui_support::ActionOutcome::Queued);
            });
        });
        cx.run_until_parked();
        assert_eq!(accepted.get(), 1, "the compiled accept must emit dragAccepted");
        assert_eq!(ended.get(), 0);
        cx.read(|cx| {
            let projection = control.read(cx).projection();
            assert!(!projection.dragging(), "accept must clear the compiled active token");
            assert_eq!(projection.activeToken(), 0.0);
        });
    }

    #[gpui::test]
    fn compiled_drag_source_retires_a_lease_issued_for_a_stale_authority(cx: &mut TestAppContext) {
        let ended: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let control = cx.new(|_| {
            VerdantDragSource::new(VerdantDragSourceProps {
                label: "源".into(),
                disabled: false,
                authority: "drag-test".into(),
            })
        });
        let ended_in_sub = ended.clone();
        cx.update(|cx| {
            cx.subscribe(&control, move |_, signal: &VerdantDragSourceSignal, _| {
                if let VerdantDragSourceSignal::dragEnded(event) = signal {
                    ended_in_sub.borrow_mut().push(event.reason.clone());
                }
            })
            .detach();
            control.update(cx, |control, cx| {
                assert!(matches!(
                    control.actions(cx).begin(11.0, 3.0, "drag-test".into()),
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                ));
            });
        });
        cx.run_until_parked();
        cx.update(|cx| {
            control.update(cx, |control, cx| {
                // A different authority must not be able to accept this lease.
                let stale = control.actions(cx).accept(11.0, "stale-authority".into());
                assert_eq!(stale, ::proto_ui_gpui_support::ActionOutcome::Committed);
                assert!(control.projection().dragging(), "the stale accept must leave the lease live");
                // An authority change retires the lease instead.
                assert!(matches!(
                    control.actions(cx).invalidateAuthority("next-authority".into()),
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                ));
            });
        });
        cx.run_until_parked();
        assert_eq!(ended.borrow().as_slice(), ["authority-changed"]);
        cx.read(|cx| assert!(!control.read(cx).projection().dragging()));
    }
}
