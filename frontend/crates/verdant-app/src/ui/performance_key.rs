//! Polyphonic performance key widget with mouse/touch/keyboard overlap
//! handling and unmount/blur/authority-change note-off safety.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AccessibleAction, AnyElement, App, AppContext as _, Context, DispatchPhase, ElementId, Entity,
    FocusHandle, Global, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    MouseUpEvent, ParentElement, Render, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TouchDragEvent, TouchId, TouchPhase, Window, div,
    prelude::FluentBuilder,
};
use verdant_performance_key::{VerdantPerformanceKey, VerdantPerformanceKeyProps};

use crate::ui::UiAuthority;

pub(crate) type DrawKey = Rc<dyn Fn(bool) -> AnyElement>;
pub(crate) type KeyCallback = Rc<dyn Fn(bool, &mut App)>;

#[derive(Default)]
struct ScopeRegistry {
    keys: HashMap<(String, u8), Vec<Entity<PerformanceKeyHost>>>,
}
impl Global for ScopeRegistry {}

fn register_key(scope: &str, note: u8, host: Entity<PerformanceKeyHost>, cx: &mut App) {
    if cx.try_global::<ScopeRegistry>().is_none() {
        cx.set_global(ScopeRegistry::default());
    }
    let reg = cx.global_mut::<ScopeRegistry>();
    let bucket = reg.keys.entry((scope.to_owned(), note)).or_default();
    if !bucket.iter().any(|existing| existing.entity_id() == host.entity_id()) {
        bucket.push(host);
    }
    bucket.retain(|entry| entry.entity_id() != EntityId::default() || true);
}

fn unregister_key(scope: &str, note: u8, entity_id: EntityId, cx: &mut App) {
    if cx.has_global::<ScopeRegistry>() {
        let reg = cx.global_mut::<ScopeRegistry>();
        if let Some(bucket) = reg.keys.get_mut(&(scope.to_owned(), note)) {
            bucket.retain(|entry| entry.entity_id() != entity_id);
            if bucket.is_empty() {
                reg.keys.remove(&(scope.to_owned(), note));
            }
        }
    }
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

pub(crate) fn route_key(scope: &str, key: &str, down: bool, window: &mut Window, cx: &mut App) -> bool {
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
        handled |= host.update(cx, |host, cx| host.handle_typing(down, window, cx));
    }
    handled
}

pub(crate) fn cancel_scope(scope: &str, _window: &mut Window, cx: &mut App) {
    let targets: Vec<Entity<PerformanceKeyHost>> = cx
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
        host.update(cx, |host, cx| host.cancel(cx));
    }
}

#[cfg(test)]
pub(crate) fn pressed(scope: &str, note: u8, _window: &Window, cx: &App) -> bool {
    cx.try_global::<ScopeRegistry>()
        .and_then(|reg| reg.keys.get(&(scope.to_owned(), note)))
        .is_some_and(|hosts| hosts.iter().any(|h| h.read(cx).pressed))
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

struct PerformanceKeyHost {
    scope: String,
    note: u8,
    label: SharedString,
    authority: UiAuthority,
    disabled: bool,
    momentary: bool,
    pressed: bool,
    direct: bool,
    touch_id: Option<gpui::TouchId>,
    typing: bool,
    latched: bool,
    focus: FocusHandle,
    draw: DrawKey,
    callback: KeyCallback,
    delivery_gen: Rc<std::cell::Cell<u64>>,
    delivered: Rc<std::cell::Cell<bool>>,
    _window_sub: Option<gpui::Subscription>,
    app: gpui::AsyncApp,
    proto: Entity<VerdantPerformanceKey>,
}

impl PerformanceKeyHost {
    fn schedule_delivery(&self, next: bool) {
        let epoch = self.delivery_gen.get().wrapping_add(1);
        self.delivery_gen.set(epoch);
        let delivery_gen = self.delivery_gen.clone();
        let delivered = self.delivered.clone();
        let callback = self.callback.clone();
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    if delivery_gen.get() != epoch {
                        return;
                    }
                    if next {
                        delivered.set(true);
                        callback(true, cx);
                    } else if delivered.replace(false) {
                        callback(false, cx);
                    }
                });
            })
            .detach();
    }

    fn sync_pressed(&mut self) {
        let next = !self.disabled && (self.direct || self.touch_id.is_some() || self.typing || self.latched);
        if next != self.pressed {
            self.pressed = next;
            self.schedule_delivery(next);
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        self.direct = false;
        self.touch_id = None;
        self.typing = false;
        self.latched = false;
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).cancel();
        });
        self.sync_pressed();
        cx.notify();
    }

    fn handle_typing(&mut self, down: bool, _window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.disabled {
            return false;
        }
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).setTyping(down);
        });
        if down {
            let repeated = self.typing;
            self.typing = true;
            self.sync_pressed();
            if self.momentary && !repeated {
                let callback = self.callback.clone();
                self.app
                    .spawn(async move |cx| {
                        let _ = cx.update(|cx| callback(true, cx));
                    })
                    .detach();
            }
        } else {
            self.typing = false;
            self.sync_pressed();
        }
        cx.notify();
        true
    }

    fn activate_toggle(&mut self, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl.actions(cx).activateToggle();
        });
        if self.momentary {
            let callback = self.callback.clone();
            self.app
                .spawn(async move |cx| {
                    let _ = cx.update(|cx| callback(true, cx));
                })
                .detach();
            return;
        }
        self.latched = !self.latched;
        self.sync_pressed();
        cx.notify();
    }
}

impl Drop for PerformanceKeyHost {
    fn drop(&mut self) {
        self.pressed = false;
        self.direct = false;
        self.touch_id = None;
        self.typing = false;
        self.latched = false;
        self.delivery_gen.set(self.delivery_gen.get().wrapping_add(1));
        let was_delivered = self.delivered.replace(false);
        let scope = self.scope.clone();
        let note = self.note;
        let callback = self.callback.clone();
        self.app
            .spawn(async move |cx| {
                let _ = cx.update(|cx| {
                    if cx.has_global::<ScopeRegistry>() {
                        let retained: Vec<_> = cx
                            .global::<ScopeRegistry>()
                            .keys
                            .get(&(scope.clone(), note))
                            .map(|bucket| bucket.iter().filter(|h| h.read(cx).pressed).cloned().collect())
                            .unwrap_or_default();
                        if let Some(bucket) = cx.global_mut::<ScopeRegistry>().keys.get_mut(&(scope.clone(), note)) {
                            *bucket = retained;
                        }
                    }
                    if was_delivered {
                        callback(false, cx);
                    }
                });
            })
            .detach();
    }
}

use gpui::EntityId;

impl Render for PerformanceKeyHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pressed = self.pressed;
        let disabled = self.disabled;
        let momentary = self.momentary;
        let label = self.label.clone();
        let child = (self.draw)(pressed);
        let entity = cx.entity();

        // Capture release outside element bounds so fast pointer drags never stick notes.
        if self.direct {
            let rel_entity = entity.clone();
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && ev.button == MouseButton::Left {
                    rel_entity.update(cx, |this, cx| {
                        if this.direct {
                            this.direct = false;
                            this.proto.update(cx, |ctrl, cx| {
                                let _ = ctrl.actions(cx).setDirect(false);
                            });
                            this.sync_pressed();
                            cx.notify();
                        }
                    });
                }
            });
        }
        if let Some(active_touch) = self.touch_id {
            let touch_entity = entity.clone();
            window.on_mouse_event(move |ev: &TouchDragEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture
                    && TouchId(0) == active_touch
                    && matches!(ev.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                {
                    touch_entity.update(cx, |this, cx| {
                        if this.touch_id == Some(active_touch) {
                            this.touch_id = None;
                            this.proto.update(cx, |ctrl, cx| {
                                let _ = ctrl.actions(cx).setTouch(false);
                            });
                            this.sync_pressed();
                            cx.notify();
                        }
                    });
                }
            });
        }

        div()
            .id(ElementId::from(SharedString::from(format!(
                "perf-key-{}-{}",
                self.scope, self.note
            ))))
            .size_full()
            .track_focus(&self.focus)
            .role(Role::Button)
            .aria_label(label)
            .aria_selected(pressed)
            .when(!disabled, |el| el.tab_index(0).tab_stop(true))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                if this.disabled {
                    return;
                }
                window.focus(&this.focus, cx);
                this.direct = true;
                this.proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.actions(cx).setDirect(true);
                });
                this.sync_pressed();
                if this.momentary {
                    let callback = this.callback.clone();
                    this.app
                        .spawn(async move |cx| {
                            let _ = cx.update(|cx| callback(true, cx));
                        })
                        .detach();
                }
                cx.notify();
                cx.stop_propagation();
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                if this.direct {
                    this.direct = false;
                    this.proto.update(cx, |ctrl, cx| {
                        let _ = ctrl.actions(cx).setDirect(false);
                    });
                    this.sync_pressed();
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                if event.is_held || this.disabled {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == " " || key.eq_ignore_ascii_case("space") || key.eq_ignore_ascii_case("enter") {
                    this.activate_toggle(cx);
                    cx.stop_propagation();
                } else if key.eq_ignore_ascii_case("escape") && this.pressed {
                    this.cancel(cx);
                    cx.stop_propagation();
                }
            }))
            .on_a11y_action(AccessibleAction::Click, {
                let ent_click = cx.entity().downgrade();
                move |_, _, cx| {
                    let _ = ent_click.update(cx, |this, cx| {
                        if !this.disabled {
                            this.activate_toggle(cx);
                        }
                    });
                }
            })
            .when(!momentary, |el| el)
            .child(child)
    }
}

impl RenderOnce for Key {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_key = SharedString::from(format!("ui-perf-key-{}-{}", self.scope, self.note));
        let host = window.use_keyed_state(state_key, cx, |window, cx| {
            let focus = cx.focus_handle();
            let weak = cx.weak_entity();
            let _window_sub = Some(cx.observe_window_activation(window, move |this: &mut PerformanceKeyHost, window, cx| {
                if !window.is_window_active() {
                    this.cancel(cx);
                }
            }));
            let _ = weak;
            let proto = cx.new(|_| {
                VerdantPerformanceKey::new(VerdantPerformanceKeyProps {
                    scope: self.scope.clone(),
                    note: f64::from(self.note),
                    label: self.label.clone(),
                    disabled: self.disabled,
                    momentary: self.momentary,
                    authority: self.authority.key(),
                })
            });
            PerformanceKeyHost {
                scope: self.scope.clone(),
                note: self.note,
                label: self.label.clone().into(),
                authority: self.authority.clone(),
                disabled: self.disabled,
                momentary: self.momentary,
                pressed: false,
                direct: false,
                touch_id: None,
                typing: false,
                latched: false,
                focus,
                draw: self.draw.clone(),
                callback: self.callback.clone(),
                delivery_gen: Rc::new(std::cell::Cell::new(0)),
                delivered: Rc::new(std::cell::Cell::new(false)),
                _window_sub,
                app: cx.to_async(),
                proto,
            }
        });

        let auth_key = self.authority.key();
        host.update(cx, |host, cx| {
            let scope_changed = host.scope != self.scope || host.note != self.note;
            if scope_changed {
                let id = cx.entity_id();
                unregister_key(&host.scope, host.note, id, cx);
                host.scope = self.scope.clone();
                host.note = self.note;
            }
            let props_changed = {
                let p = host.proto.read(cx).projection();
                p.scope() != self.scope.as_str()
                    || p.note().to_bits() != f64::from(self.note).to_bits()
                    || p.label() != self.label.as_str()
                    || p.disabled() != self.disabled
                    || p.momentary() != self.momentary
                    || p.authority() != auth_key.as_str()
            };
            let reset = host.authority != self.authority || self.disabled;
            host.authority = self.authority;
            host.disabled = self.disabled;
            host.momentary = self.momentary;
            host.label = self.label.clone().into();
            host.draw = self.draw;
            host.callback = self.callback;
            if props_changed {
                let next_props = VerdantPerformanceKeyProps {
                    scope: self.scope.clone(),
                    note: f64::from(self.note),
                    label: self.label,
                    disabled: self.disabled,
                    momentary: self.momentary,
                    authority: auth_key,
                };
                host.proto.update(cx, |ctrl, cx| {
                    let _ = ctrl.set_props(next_props, cx);
                });
            }
            if reset {
                host.cancel(cx);
            } else {
                cx.notify();
            }
        });
        register_key(&self.scope, self.note, host.clone(), cx);
        host
    }
}
