//! Polyphonic performance key widget with mouse/touch/keyboard overlap
//! handling and unmount/blur/authority-change note-off safety.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, AppContext as _, Context, DispatchPhase, Entity, FocusHandle, Global,
    HitboxBehavior, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseExitEvent,
    MouseUpEvent, ParentElement, Render, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, TouchDragEvent, TouchPhase, WeakEntity, Window, canvas, div,
};
use verdant_performance_key::{
    VerdantPerformanceKey, VerdantPerformanceKeyProps, VerdantPerformanceKeySignal,
};

use crate::ui::UiAuthority;

pub(crate) type DrawKey = Rc<dyn Fn(bool) -> AnyElement>;
pub(crate) type KeyCallback = Rc<dyn Fn(bool, &mut App)>;

#[derive(Default)]
struct ScopeRegistry {
    keys: HashMap<(String, u8), Vec<WeakEntity<PerformanceKeyHost>>>,
}
impl Global for ScopeRegistry {}

// The window's keyed state owns the key. A scope only routes input to live mounts.
fn register_key(scope: &str, note: u8, cx: &mut Context<PerformanceKeyHost>) {
    let slot = (scope.to_owned(), note);
    let id = cx.entity_id();
    let weak = cx.weak_entity();
    cx.default_global::<ScopeRegistry>().keys.entry(slot.clone()).or_default().push(weak);
    cx.on_release(move |host, app| {
        if app.has_global::<ScopeRegistry>() {
            let keys = &mut app.global_mut::<ScopeRegistry>().keys;
            if let Some(peers) = keys.get_mut(&slot) {
                peers.retain(|peer| peer.entity_id() != id);
                if peers.is_empty() {
                    keys.remove(&slot);
                }
            }
        }
        host.retire_control(app);
        if let Some(release) = host.delivered.take() {
            release(false, app);
        }
    }).detach();
}

fn key_note(key: &str) -> Option<u8> {
    match key.to_ascii_lowercase().as_str() {
        "a" => Some(60),
        "w" => Some(61),
        "s" => Some(62),
        "e" => Some(63),
        "d" => Some(64),
        "f" => Some(65),
        "t" => Some(66),
        "g" => Some(67),
        "y" => Some(68),
        "h" => Some(69),
        "u" => Some(70),
        "j" => Some(71),
        "k" => Some(72),
        _ => None,
    }
}

pub(crate) fn route_key(scope: &str, key: &str, down: bool, _window: &mut Window, cx: &mut App) -> bool {
    let Some(note) = key_note(key) else {
        return false;
    };
    let targets = cx
        .try_global::<ScopeRegistry>()
        .and_then(|reg| reg.keys.get(&(scope.to_owned(), note)))
        .cloned()
        .unwrap_or_default();
    let mut handled = false;
    for host in targets {
        if let Some(host) = host.upgrade() && !host.read(cx).disabled {
            host.update(cx, |key, cx| key.set_contact(Contact::Typing, down, cx));
            handled = true;
        }
    }
    handled
}

pub(crate) fn cancel_scope(scope: &str, _window: &mut Window, cx: &mut App) {
    let targets: Vec<_> = cx
        .try_global::<ScopeRegistry>()
        .map(|reg| {
            reg.keys
                .iter()
                .filter(|((s, _), _)| s == scope)
                .flat_map(|(_, hosts)| hosts.iter().cloned())
                .collect()
        })
        .unwrap_or_default();
    for host in targets {
        let _ = host.update(cx, PerformanceKeyHost::cancel);
    }
}

#[cfg(test)]
pub(crate) fn pressed(scope: &str, note: u8, _window: &Window, cx: &App) -> bool {
    cx.try_global::<ScopeRegistry>()
        .and_then(|reg| reg.keys.get(&(scope.to_owned(), note)))
        .is_some_and(|hosts| hosts.iter().filter_map(WeakEntity::upgrade).any(|h| h.read(cx).pressed()))
}

#[derive(IntoElement)]
pub(crate) struct Key {
    scope: String,
    note: u8,
    label: String,
    authority: UiAuthority,
    disabled: bool,
    momentary: bool,
    draw: DrawKey,
    callback: KeyCallback,
}

pub(crate) fn key(
    scope: impl Into<String>,
    note: u8,
    label: impl Into<String>,
    authority: UiAuthority,
    disabled: bool,
    draw: impl Fn(bool) -> AnyElement + 'static,
    callback: impl Fn(bool, &mut App) + 'static,
) -> Key {
    Key {
        scope: scope.into(),
        note,
        label: label.into(),
        authority,
        disabled,
        momentary: false,
        draw: Rc::new(draw),
        callback: Rc::new(callback),
    }
}

impl Key {
    pub(crate) fn momentary(mut self) -> Self {
        self.momentary = true;
        self
    }
}

enum Contact {
    Direct,
    Touch,
    Typing,
    Latch,
}

struct KeyControl {
    proto: Entity<VerdantPerformanceKey>,
    _signals: gpui::Subscription,
}

struct PerformanceKeyHost {
    id: SharedString,
    scope: String,
    note: u8,
    label: SharedString,
    authority: UiAuthority,
    disabled: bool,
    momentary: bool,
    control: Option<KeyControl>,
    // Capture physical contacts immediately, including releases while the
    // generated control is still publishing a previous command.
    direct: bool,
    touch: bool,
    typing: bool,
    latched: bool,
    focus: FocusHandle,
    draw: DrawKey,
    callback: KeyCallback,
    requested_generation: f64,
    delivered: Option<KeyCallback>,
    _window_sub: gpui::Subscription,
}

impl PerformanceKeyHost {
    fn pressed(&self) -> bool {
        self.direct || self.touch || self.typing || self.latched
    }

    fn props(&self) -> VerdantPerformanceKeyProps {
        VerdantPerformanceKeyProps {
            scope: self.scope.clone(),
            note: f64::from(self.note),
            label: self.label.to_string(),
            disabled: self.disabled,
            momentary: self.momentary,
            authority: self.authority.key(),
        }
    }

    fn control(&mut self, cx: &mut Context<Self>) -> &Entity<VerdantPerformanceKey> {
        // Allocate only for a played key. After cancellation even a new press
        // with the same authority must use a fresh publisher and subscription.
        if self.control.is_none() {
            let proto = cx.new(|_| VerdantPerformanceKey::new(self.props()));
            let signals = cx.subscribe(&proto, Self::on_signal);
            self.control = Some(KeyControl { proto, _signals: signals });
        }
        &self.control.as_ref().unwrap().proto
    }

    fn retire_control(&mut self, app: &mut App) {
        if let Some(control) = self.control.take() {
            control.proto.update(app, |ctrl, cx| {
                let _ = ctrl.actions(cx).cancel();
            });
        }
        self.requested_generation = 0.0;
    }

    fn set_contact(&mut self, source: Contact, down: bool, cx: &mut Context<Self>) {
        let before = self.pressed();
        let active = match source {
            Contact::Direct => &mut self.direct,
            Contact::Touch => &mut self.touch,
            Contact::Typing => &mut self.typing,
            Contact::Latch => &mut self.latched,
        };
        if *active == down || self.disabled {
            return;
        }
        *active = down;
        if before != self.pressed() {
            self.requested_generation += 1.0;
            cx.notify();
        }
        self.control(cx).update(cx, |ctrl, cx| {
            let mut actions = ctrl.actions(cx);
            let _ = match source {
                Contact::Direct => actions.setDirect(down),
                Contact::Touch => actions.setTouch(down),
                Contact::Typing => actions.setTyping(down),
                Contact::Latch => actions.activateToggle(),
            };
        });
    }

    fn on_signal(
        &mut self,
        source: Entity<VerdantPerformanceKey>,
        signal: &VerdantPerformanceKeySignal,
        cx: &mut Context<Self>,
    ) {
        // A momentary press can emit both signals. Only the trigger auditions it.
        let (down, generation) = match signal {
            VerdantPerformanceKeySignal::pressedChanged(event) if !self.momentary => {
                (event.pressed, Some(event.generation))
            }
            VerdantPerformanceKeySignal::momentaryTriggered(event)
                if self.momentary && event.note == f64::from(self.note) => (true, None),
            _ => return,
        };
        let emitter = source.entity_id();
        let owner = cx.weak_entity();
        cx.defer(move |app| {
            let Ok(Some(callback)) = owner.update(app, |key, _| {
                if key.control.as_ref()?.proto.entity_id() != emitter {
                    return None;
                }
                // Cancel a start released before delivery. Never discard a
                // sounding note's off when a new down is already queued.
                if !down {
                    return key.delivered.take();
                }
                if let Some(generation) = generation {
                    if key.requested_generation != generation || key.delivered.is_some() {
                        return None;
                    }
                    key.delivered = Some(key.callback.clone());
                }
                Some(key.callback.clone())
            }) else { return };
            callback(down, app);
        });
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        self.retire_control(cx);
        if self.pressed() {
            self.direct = false;
            self.touch = false;
            self.typing = false;
            self.latched = false;
            cx.notify();
        }
        if let Some(release) = self.delivered.take() {
            // The parent can be retiring its own keyboard in this update.
            cx.defer(move |app| release(false, app));
        }
    }

    fn activate_toggle(&mut self, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.momentary {
            self.control(cx).update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).activateToggle();
            });
        } else {
            self.set_contact(Contact::Latch, !self.latched, cx);
        }
    }

    fn release_mouse(owner: &WeakEntity<Self>, app: &mut App) {
        if let Some(key) = owner.upgrade() && key.read(app).direct {
            key.update(app, |key, cx| key.set_contact(Contact::Direct, false, cx));
        }
    }

    // Install capture before the first press so an outside up in the same frame
    // can release this key. GPUI offers one claimed touch drag per window.
    fn pointer_events(owner: WeakEntity<Self>, momentary: bool) -> impl IntoElement {
        canvas(
            move |bounds, window, _| {
                (!momentary).then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal))
            },
            move |bounds, hit, window, _| {
                let up = owner.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, app| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        Self::release_mouse(&up, app);
                    }
                });
                let exit = owner.clone();
                window.on_mouse_event(move |_: &MouseExitEvent, phase, _, app| {
                    if phase == DispatchPhase::Capture {
                        Self::release_mouse(&exit, app);
                    }
                });
                // Leave the piano roll's touch stream to GPUI. Pans become
                // scroll events and a completed tap synthesizes one down/up.
                let Some(hit) = hit else { return };
                window.on_mouse_event(move |event: &TouchDragEvent, phase, window, app| {
                    match (phase, event.phase) {
                        (DispatchPhase::Bubble, TouchPhase::Started) => {
                            if window.default_prevented() || window.captured_hitbox().is_some()
                                || !bounds.contains(&event.start_position)
                                || !hit.is_hovered_at(event.start_position, window)
                            {
                                return;
                            }
                            let Some(key) = owner.upgrade() else { return };
                            if key.read(app).disabled { return; }
                            key.update(app, |key, cx| {
                                window.focus(&key.focus, cx);
                                key.set_contact(Contact::Touch, true, cx);
                            });
                            window.prevent_default();
                            app.stop_propagation();
                        }
                        (DispatchPhase::Capture, TouchPhase::Ended | TouchPhase::Cancelled) => {
                            if let Some(key) = owner.upgrade() && key.read(app).touch {
                                key.update(app, |key, cx| key.set_contact(Contact::Touch, false, cx));
                                app.stop_propagation();
                            }
                        }
                        _ => {}
                    }
                });
            },
        ).absolute().inset_0().size_full()
    }
}

impl Render for PerformanceKeyHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pressed = self.pressed();
        let element = div()
            .id(self.id.clone())
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .aria_selected(pressed)
            .tab_index(0).tab_stop(!self.disabled)
            .child((self.draw)(pressed));
        if self.disabled {
            return element;
        }
        element
            .child(Self::pointer_events(cx.weak_entity(), self.momentary))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                if this.disabled || window.default_prevented() {
                    return;
                }
                window.focus(&this.focus, cx);
                this.set_contact(Contact::Direct, true, cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                if event.is_held || this.disabled {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == " " || key.eq_ignore_ascii_case("space") || key.eq_ignore_ascii_case("enter") {
                    this.activate_toggle(cx);
                    cx.stop_propagation();
                } else if key.eq_ignore_ascii_case("escape") && this.pressed() {
                    this.cancel(cx);
                    cx.stop_propagation();
                }
            }))
            .on_a11y_action(AccessibleAction::Click, {
                let ent_click = cx.weak_entity();
                move |_, _, cx| {
                    let _ = ent_click.update(cx, PerformanceKeyHost::activate_toggle);
                }
            })
    }
}

impl RenderOnce for Key {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_key = SharedString::from(format!("ui-perf-key-{}-{}", self.scope, self.note));
        let host = window.use_keyed_state(state_key, cx, |window, cx| {
            register_key(&self.scope, self.note, cx);
            let focus = cx.focus_handle();
            let _window_sub = cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.cancel(cx);
                }
            });
            PerformanceKeyHost {
                id: format!("perf-key-{}-{}", self.scope, self.note).into(),
                scope: self.scope.clone(),
                note: self.note,
                label: self.label.clone().into(),
                authority: self.authority.clone(),
                disabled: self.disabled,
                momentary: self.momentary,
                control: None,
                direct: false,
                touch: false,
                typing: false,
                latched: false,
                focus,
                draw: self.draw.clone(),
                callback: self.callback.clone(),
                requested_generation: 0.0,
                delivered: None,
                _window_sub,
            }
        });

        host.update(cx, |host, cx| {
            if host.authority != self.authority || host.momentary != self.momentary
                || (!host.disabled && self.disabled)
            {
                host.cancel(cx);
            }
            host.authority = self.authority;
            host.disabled = self.disabled;
            host.momentary = self.momentary;
            if host.label.as_ref() != self.label.as_str() {
                host.label = self.label.into();
                if let Some(control) = &host.control {
                    control.proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.set_props(host.props(), cx);
                    });
                }
            }
            host.draw = self.draw;
            host.callback = self.callback;
        });
        host
    }
}
