//! Native GPUI runtime-status chip.
//!
//! The compiled Proto-UI 0.4 unit remains under `proto-ui-04/generated/` as a
//! compiler regression fixture. The editor host renders and activates the chip
//! directly with native GPUI elements instead of depending on that crate.

#[cfg(test)]
use std::collections::HashMap;

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role, StatefulInteractiveElement as _, Styled as _, px,
};
#[cfg(test)]
use gpui::{App, Bounds, Global, Pixels, Window, prelude::*};

use crate::editor::Editor;
use crate::theme::{Theme, mix};

#[cfg(test)]
#[derive(Default)]
struct TestRuntimeStatus(HashMap<gpui::WindowId, (Bounds<Pixels>, String, String)>);

#[cfg(test)]
impl Global for TestRuntimeStatus {}

#[cfg(test)]
pub(crate) fn test_runtime_status_bounds(window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestRuntimeStatus>().and_then(|g| g.0.get(&win).map(|(bounds, _, _)| *bounds))
}

#[cfg(test)]
pub(crate) fn test_runtime_status_props(window: &Window, cx: &App) -> Option<(String, String)> {
    let win = window.window_handle().window_id();
    cx.try_global::<TestRuntimeStatus>().and_then(|g| g.0.get(&win).map(|(_, label, tone)| (label.clone(), tone.clone())))
}

/// Render the native runtime-status chip and route activation to the render dock.
pub(crate) fn chip(label: String, tone: &'static str, th: Theme, cx: &mut Context<Editor>) -> AnyElement {
    let (background, dot) = match tone {
        "success" => (mix(th.control, th.success, 0.14), th.success),
        "warning" => (mix(th.control, th.warning, 0.16), th.warning),
        "error" => (mix(th.control, th.error, 0.16), th.error),
        "info" => (mix(th.control, th.accent, 0.14), th.accent),
        _ => (th.control, th.text_secondary),
    };

    #[cfg(test)]
    let test_label = label.clone();
    #[cfg(test)]
    let test_tone = tone.to_owned();
    let button = gpui::div()
        .id("runtime-status-chip")
        .role(Role::Button)
        .aria_label(label.clone())
        .tab_index(0)
        .relative()
        .flex_none()
        .h(px(24.0))
        .flex()
        .items_center()
        .cursor_pointer()
        .child(
            gpui::div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .h(px(22.0))
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px(6.0))
                .text_xs()
                .text_color(th.text_secondary)
                .bg(background)
                .child(gpui::div().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(dot))
                .child(label),
        )
        .on_click(cx.listener(|ed, _: &gpui::ClickEvent, _, cx| {
            ed.open_right_dock(crate::ui_controls::RightDockTab::RenderInserts, cx);
        }));

    #[cfg(test)]
    {
        button
            .child(
                gpui::canvas(
                    move |bounds, window, cx| {
                        if cx.try_global::<TestRuntimeStatus>().is_none() {
                            cx.set_global(TestRuntimeStatus::default());
                        }
                        cx.global_mut::<TestRuntimeStatus>()
                            .0
                            .insert(window.window_handle().window_id(), (bounds, test_label.clone(), test_tone.clone()));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .into_any_element()
    }

    #[cfg(not(test))]
    {
        button.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{test_runtime_status_bounds, test_runtime_status_props};
    use crate::editor::Editor;
    use crate::native_test_support::{frames, instrument_project};
    use crate::ui_controls::RightDockTab;
    use gpui::{AppContext, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, px, size};

    #[gpui::test]
    fn runtime_status_chip_click_opens_render_dock(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(1200.0), px(720.0)), |window, cx| Editor::for_native_test(instrument_project(), window, cx));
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

        let (bounds, label, tone) = window
            .update(cx, |ed, window, cx| {
                assert!(!ed.right_dock_visible());
                assert!(!ed.layout.panel_open(RightDockTab::RenderInserts));
                let bounds = test_runtime_status_bounds(window, cx).expect("painted runtime status chip");
                let (label, tone) = test_runtime_status_props(window, cx).expect("rendered runtime status props");
                assert!(!label.is_empty());
                assert_ne!(tone, "neutral");
                (bounds, label, tone)
            })
            .unwrap();

        cx.update_window(window.into(), |_, window, cx| {
            let pos = bounds.center();
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(MouseDownEvent { position: pos, button: MouseButton::Left, ..Default::default() }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(MouseUpEvent { position: pos, button: MouseButton::Left, ..Default::default() }),
                cx,
            );
        })
        .unwrap();
        frames(window, cx);

        window
            .update(cx, |ed, window, cx| {
                assert!(ed.right_dock_visible(), "chip click must open the right dock");
                assert!(ed.layout.panel_open(RightDockTab::RenderInserts), "chip click must open the RenderInserts dock tab");
                assert_eq!(ed.layout.right_dock_tab, RightDockTab::RenderInserts);
                let (_, current_tone) = test_runtime_status_props(window, cx).expect("runtime status remains mounted");
                assert_eq!(current_tone, "warning");
            })
            .unwrap();
    }
}
