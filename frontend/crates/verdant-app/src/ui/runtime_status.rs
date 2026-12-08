//! Proto-UI 0.4 compiled runtime-status chip host (`VerdantRuntimeStatus`).
//!
//! Bridges the statically compiled `verdant-runtime-status` component and
//! `proto-ui-gpui-support` into `Editor`'s control bar without touching
//! `editor.rs` or reintroducing any 0.3 JSON/interpreter machinery.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui::{
    AnyElement, AppContext as _, Context, Entity, EntityId, Global, IntoElement, StyleRefinement,
    Styled as _, Subscription, px,
};
#[cfg(test)]
use gpui::{App, Bounds, Pixels, Window, div, prelude::*};
use verdant_runtime_status::{
    VerdantRuntimeStatus, VerdantRuntimeStatusProps, VerdantRuntimeStatusSignal,
};

use crate::editor::Editor;
use crate::theme::{Theme, mix};

struct RuntimeStatusHost {
    entity: Entity<VerdantRuntimeStatus>,
    theme: Rc<Cell<Theme>>,
    _subscription: Subscription,
}

#[derive(Default)]
struct RuntimeStatusHosts(HashMap<EntityId, RuntimeStatusHost>);

impl Global for RuntimeStatusHosts {}

#[cfg(test)]
#[derive(Default)]
struct TestRuntimeStatus(
    HashMap<gpui::WindowId, (Bounds<Pixels>, Entity<VerdantRuntimeStatus>)>,
);

#[cfg(test)]
impl Global for TestRuntimeStatus {}

#[cfg(test)]
pub(crate) fn test_runtime_status_bounds(window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestRuntimeStatus>()
        .and_then(|g| g.0.get(&win).map(|(bounds, _)| *bounds))
}

#[cfg(test)]
pub(crate) fn test_runtime_status_entity(
    window: &Window,
    cx: &App,
) -> Option<Entity<VerdantRuntimeStatus>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestRuntimeStatus>()
        .and_then(|g| g.0.get(&win).map(|(_, entity)| entity.clone()))
}

pub(crate) fn runtime_status_tokens(
    theme: Rc<Cell<Theme>>,
) -> impl Fn(&str, &mut StyleRefinement) + 'static {
    move |token, style| {
        let theme = theme.get();
        if let Some(suffix) = token.strip_prefix("verdant-runtime-chip") {
            style.display = Some(gpui::Display::Flex);
            style.flex_direction = Some(gpui::FlexDirection::Row);
            style.align_items = Some(gpui::AlignItems::Center);
            style.gap = gpui::SizeRefinement {
                width: Some(px(6.0).into()),
                height: Some(px(0.0).into()),
            };
            style.size.height = Some(px(22.0).into());
            style.padding = gpui::EdgesRefinement {
                left: Some(px(8.0).into()),
                right: Some(px(8.0).into()),
                top: Some(px(3.0).into()),
                bottom: Some(px(3.0).into()),
            };
            style.corner_radii = gpui::CornersRefinement {
                top_left: Some(px(6.0).into()),
                top_right: Some(px(6.0).into()),
                bottom_right: Some(px(6.0).into()),
                bottom_left: Some(px(6.0).into()),
            };
            style.text.font_size = Some(px(11.0).into());
            style.text.color = Some(theme.text_secondary.into());
            let background = match suffix {
                "-success" => mix(theme.control, theme.success, 0.14),
                "-warning" => mix(theme.control, theme.warning, 0.16),
                "-error" => mix(theme.control, theme.error, 0.16),
                "-info" => mix(theme.control, theme.accent, 0.14),
                _ => theme.control,
            };
            style.background = Some(background.into());
        } else if let Some(suffix) = token.strip_prefix("verdant-runtime-dot") {
            style.size.width = Some(px(6.0).into());
            style.size.height = Some(px(6.0).into());
            style.corner_radii = gpui::CornersRefinement {
                top_left: Some(px(3.0).into()),
                top_right: Some(px(3.0).into()),
                bottom_right: Some(px(3.0).into()),
                bottom_left: Some(px(3.0).into()),
            };
            let color = match suffix {
                "-success" => theme.success,
                "-warning" => theme.warning,
                "-error" => theme.error,
                "-info" => theme.accent,
                _ => theme.text_secondary,
            };
            style.background = Some(color.into());
        }
    }
}

fn ensure_host(
    label: String,
    tone: &'static str,
    th: Theme,
    cx: &mut Context<Editor>,
) -> Entity<VerdantRuntimeStatus> {
    let editor_id = cx.entity_id();
    if cx.try_global::<RuntimeStatusHosts>().is_none() {
        cx.set_global(RuntimeStatusHosts::default());
    }

    let existing = cx
        .global::<RuntimeStatusHosts>()
        .0
        .get(&editor_id)
        .map(|host| (host.entity.clone(), host.theme.clone()));

    if let Some((entity, theme_cell)) = existing {
        if theme_cell.get() != th {
            theme_cell.set(th);
            entity.update(cx, |_, cx| cx.notify());
        }
        let changed = {
            let proj = entity.read(cx).projection();
            proj.label() != label.as_str() || proj.tone() != tone
        };
        if changed {
            entity.update(cx, |status, cx| {
                let _ = status.set_props(
                    VerdantRuntimeStatusProps {
                        label,
                        tone: tone.to_string(),
                    },
                    cx,
                );
            });
        }
        return entity;
    }

    let theme_cell = Rc::new(Cell::new(th));
    let token_theme = theme_cell.clone();
    let entity = cx.new(|_| {
        VerdantRuntimeStatus::new(
            VerdantRuntimeStatusProps {
                label,
                tone: tone.to_string(),
            },
            runtime_status_tokens(token_theme),
        )
        .with_appearance(|_, style| {
            style.mouse_cursor = Some(gpui::CursorStyle::PointingHand);
        })
    });

    let last_open_request = Rc::new(RefCell::new(None::<bool>));
    let subscription = cx.subscribe(
        &entity,
        move |editor, _source, signal: &VerdantRuntimeStatusSignal, cx| match signal {
            VerdantRuntimeStatusSignal::openDockRequest(req) => {
                *last_open_request.borrow_mut() = Some(req.open);
                if req.open {
                    editor.open_right_dock(crate::ui_controls::RightDockTab::RenderInserts, cx);
                }
            }
        },
    );

    cx.on_release(move |_, app| {
        if app.has_global::<RuntimeStatusHosts>() {
            app.global_mut::<RuntimeStatusHosts>().0.remove(&editor_id);
        }
    })
    .detach();

    cx.global_mut::<RuntimeStatusHosts>().0.insert(
        editor_id,
        RuntimeStatusHost {
            entity: entity.clone(),
            theme: theme_cell,
            _subscription: subscription,
        },
    );

    entity
}

/// Mount/update and return the compiled Proto-UI 0.4 `VerdantRuntimeStatus` chip.
pub(crate) fn chip(
    label: String,
    tone: &'static str,
    th: Theme,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let entity = ensure_host(label, tone, th, cx);
    let inner = entity
        .clone()
        .cached(StyleRefinement::default().flex_none().h(px(24.0)));

    #[cfg(test)]
    {
        return div()
            .id("runtime-status-chip")
            .relative()
            .flex_none()
            .h(px(24.0))
            .flex()
            .items_center()
            .child(inner)
            .child(
                gpui::canvas(
                    move |bounds, window, cx| {
                        if cx.try_global::<TestRuntimeStatus>().is_none() {
                            cx.set_global(TestRuntimeStatus::default());
                        }
                        cx.global_mut::<TestRuntimeStatus>().0.insert(
                            window.window_handle().window_id(),
                            (bounds, entity.clone()),
                        );
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .into_any_element();
    }

    #[cfg(not(test))]
    inner.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{test_runtime_status_bounds, test_runtime_status_entity};
    use crate::editor::Editor;
    use crate::native_test_support::{frames, instrument_project};
    use crate::ui_controls::RightDockTab;
    use gpui::{
        AppContext, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, px, size,
    };
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    use verdant_runtime_status::VerdantRuntimeStatusSignal;

    #[gpui::test]
    fn runtime_status_chip_click_emits_open_dock_request_and_opens_render_dock(
        cx: &mut TestAppContext,
    ) {
        let window = cx.open_window(size(px(1200.0), px(720.0)), |window, cx| {
            Editor::for_native_test(instrument_project(), window, cx)
        });
        window
            .update(cx, |ed, window, cx| {
                window.activate_window();
                // Start with right dock hidden and RenderInserts closed so the
                // chip click has to both reveal the dock and select RenderInserts.
                ed.layout.show_right_dock = false;
                ed.layout.set_panel_open(RightDockTab::RenderInserts, false);
                ed.layout.right_dock_tab = RightDockTab::VoiceTimbre;
                cx.notify();
            })
            .unwrap();
        frames(window, cx);

        let (bounds, status_entity, saw_signal) = window
            .update(cx, |ed, window, cx| {
                assert!(!ed.right_dock_visible());
                assert!(!ed.layout.panel_open(RightDockTab::RenderInserts));
                let bounds =
                    test_runtime_status_bounds(window, cx).expect("painted runtime status chip");
                let entity =
                    test_runtime_status_entity(window, cx).expect("mounted VerdantRuntimeStatus");
                let proj = entity.read(cx).projection();
                assert!(!proj.label().is_empty());
                assert_ne!(proj.tone(), "neutral");

                let flag = Arc::new(AtomicBool::new(false));
                let flag_c = flag.clone();
                cx.subscribe(
                    &entity,
                    move |_, _src, signal: &VerdantRuntimeStatusSignal, _| {
                        let VerdantRuntimeStatusSignal::openDockRequest(req) = signal;
                        if req.open {
                            flag_c.store(true, Ordering::SeqCst);
                        }
                    },
                )
                .detach();
                (bounds, entity, flag)
            })
            .unwrap();

        cx.update_window(window.into(), |_, window, cx| {
            let pos = bounds.center();
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(MouseDownEvent {
                    position: pos,
                    button: MouseButton::Left,
                    ..Default::default()
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(MouseUpEvent {
                    position: pos,
                    button: MouseButton::Left,
                    ..Default::default()
                }),
                cx,
            );
        })
        .unwrap();
        frames(window, cx);

        window
            .update(cx, |ed, _, cx| {
                assert!(
                    saw_signal.load(Ordering::SeqCst),
                    "clicking the compiled chip must emit openDockRequest"
                );
                assert!(ed.right_dock_visible(), "openDockRequest must open the right dock");
                assert!(
                    ed.layout.panel_open(RightDockTab::RenderInserts),
                    "openDockRequest must open the RenderInserts dock tab"
                );
                assert_eq!(ed.layout.right_dock_tab, RightDockTab::RenderInserts);
                assert_eq!(status_entity.read(cx).projection().tone(), "warning");
            })
            .unwrap();
    }
}
