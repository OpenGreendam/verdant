//! In-window prompts as AdwAlertDialog: a dimmed scrim, a rounded card with
//! a centered heading and body, and pill buttons. The first non-cancel
//! answer is the suggested action (accent); Enter picks it and Escape picks
//! the cancel answer. Replaces GPUI's unstyled fallback prompt wherever the
//! platform has no native dialog.

use std::sync::Mutex;

use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, FontWeight, PromptButton, PromptHandle, PromptLevel,
    PromptResponse, Render, RenderablePromptHandle, Window, div, prelude::*, px,
};

use crate::theme::{Theme, with_alpha};
use crate::ui::UiAuthority;
use crate::ui::controls::action;
use crate::ui::overlay::{OverlayHandle, OverlayProps, overlay};

/// The theme the editor last rendered with; prompts follow it.
static THEME: Mutex<Option<Theme>> = Mutex::new(None);

pub fn remember_theme(theme: Theme) { *THEME.lock().unwrap_or_else(|p| p.into_inner()) = Some(theme); }

fn theme(window: &Window) -> Theme {
    THEME.lock().unwrap_or_else(|p| p.into_inner()).unwrap_or_else(|| Theme::for_appearance(window.appearance()))
}

pub fn install(cx: &mut App) { cx.set_prompt_builder(build); }

fn build(level: PromptLevel, message: &str, detail: Option<&str>, actions: &[PromptButton], handle: PromptHandle,
    window: &mut Window, cx: &mut App) -> RenderablePromptHandle {
    let view = cx.new(|cx| AlertDialog {
        level, heading: message.to_string(), body: detail.map(str::to_string), actions: actions.to_vec(), focus: cx.focus_handle(),
    });
    handle.with_view(view, window, cx)
}

pub struct AlertDialog {
    level: PromptLevel,
    heading: String,
    body: Option<String>,
    actions: Vec<PromptButton>,
    focus: FocusHandle,
}

impl EventEmitter<PromptResponse> for AlertDialog {}

impl Focusable for AlertDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() }
}

impl Render for AlertDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let authority = UiAuthority::new("alert", 1, format!("alert:{}", cx.entity_id()));
        let default_choice = self.actions.iter().position(|action| !action.is_cancel());
        let cancel_choice = self.actions.iter().position(|action| action.is_cancel()).unwrap_or(0);
        let props = OverlayProps {
            id: "compiled-alert-dialog".into(),
            label: self.heading.clone().into(),
            description: self.body.clone().unwrap_or_default().into(),
            role: gpui::Role::AlertDialog,
            open: true,
            default_choice,
            cancel_choice,
            authority: authority.clone(),
            ..Default::default()
        };
        let editor = cx.entity();
        let draw = std::rc::Rc::new(move |handle: &OverlayHandle, focus: &FocusHandle, window: &mut Window, cx: &mut App| {
            let auth = authority.clone();
            editor.update(cx, |alert, cx| {
                alert.focus = focus.clone();
                alert.native_content(handle, &auth, window, cx).into_any_element()
            })
        });
        let editor = cx.entity().downgrade();
        let response = std::rc::Rc::new(move |index: usize, _window: &mut Window, cx: &mut App| {
            let _ = editor.update(cx, |alert, cx| { if index < alert.actions.len() { cx.emit(PromptResponse(index)); } });
        });
        overlay(props, draw, response)
    }
}

impl AlertDialog {
    fn native_content(&self, handle: &OverlayHandle, authority: &UiAuthority, window: &mut Window, _cx: &mut Context<Self>) -> gpui::AnyElement {
        let th = theme(window);
        let suggested = handle.suggested_response();
        let destructive = self.level == PromptLevel::Critical;
        // Two short answers sit side by side; more stack, as libadwaita does.
        let stacked = self.actions.len() > 2 || self.actions.iter().any(|a| a.label().chars().count() > 8);
        let buttons = self.actions.iter().enumerate().map(|(ix, button)| {
            let primary = Some(ix) == suggested;
            let (bg, fg) = match (primary, destructive) {
                (true, true) => (th.error, gpui::rgb(0xffffff)),
                (true, false) => (th.accent, gpui::rgb(0xffffff)),
                _ => (th.control, th.text),
            };
            let response = handle.clone();
            let auth = authority.clone();
            let submit = handle.clone();
            let submit_auth = authority.clone();
            action(ix, button.label().to_string())
                .authority(authority.clone())
                .h(px(40.0)).px(px(16.0)).flex().items_center().justify_center().rounded(px(10.0))
                .bg(bg).text_color(fg).text_sm().font_weight(FontWeight::SEMIBOLD).cursor_pointer()
                .hover(move |s| s.bg(with_alpha(bg, 0.85))).active(move |s| s.bg(with_alpha(bg, 0.7)))
                .when(!stacked, |b| b.flex_1())
                .child(button.label().clone())
                .on_click(move |_, window, cx| { response.choose(ix, &auth, window, cx); cx.stop_propagation(); })
                .on_enter(move |window, cx| submit.submit(&submit_auth, window, cx))
        });
        let card = div().id("alert-dialog").w(px(372.0)).max_w(px(560.0)).flex().flex_col().gap(px(6.0))
            .p(px(24.0)).rounded(px(14.0)).bg(th.popover).border_1().border_color(th.shade).shadow_lg()
            .child(div().w_full().text_center().text_color(th.text).font_weight(FontWeight::BOLD).child(self.heading.clone()))
            .children(self.body.clone().map(|body| div().w_full().text_center().text_sm().text_color(th.text_secondary)
                .whitespace_normal().child(body)))
            .child(div().h(px(14.0)))
            .child(div().w_full().flex().gap(px(12.0)).when(stacked, |d| d.flex_col()).children(buttons));
        let size = window.viewport_size();
        div().w(size.width).h(size.height).occlude().bg(gpui::rgba(0x00000066)).flex().items_center().justify_center().child(card).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Entity, Subscription, TestAppContext, size};

    struct Harness {
        alert: Entity<AlertDialog>, responses: Vec<usize>, _responses: Subscription,
    }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.alert.clone()
        }
    }
    fn focus_action(label: &str, window: &mut Window, cx: &mut App) {
        assert!(crate::ui::controls::test_action_focus(window, label, cx), "missing alert action {label}");
    }
    fn release_key(window: gpui::WindowHandle<Harness>, cx: &mut TestAppContext, key: &'static str) {
        cx.update_window(window.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            }), cx);
        }).unwrap();
    }

    #[gpui::test]
    fn alert_enter_uses_source_default_while_space_and_escape_keep_their_response(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(620.), px(440.)), |_, cx| {
            let alert = cx.new(|cx| AlertDialog {
                level: PromptLevel::Warning, heading: "恢复工程？".into(), body: None,
                actions: vec![PromptButton::cancel("取消"), PromptButton::new("恢复"), PromptButton::new("放弃")],
                focus: cx.focus_handle(),
            });
            let responses = cx.subscribe(&alert, |host: &mut Harness, _, response: &PromptResponse, cx| {
                host.responses.push(response.0); cx.notify();
            });
            Harness { alert, responses: Vec::new(), _responses: responses }
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        window.update(cx, |_, window, cx| {
            focus_action("取消", window, cx);
        }).unwrap();
        crate::native_test_support::frames(window, cx);
        cx.simulate_keystrokes(window.into(), "enter");
        release_key(window, cx, "enter");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, _| assert_eq!(host.responses, vec![1], "Enter resolves the default choice, even when the cancel button has focus")).unwrap();
        cx.simulate_keystrokes(window.into(), "space");
        release_key(window, cx, "space");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, _| assert_eq!(host.responses, vec![1, 0], "Space activates the focused response")).unwrap();
        cx.simulate_keystrokes(window.into(), "escape");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, _| assert_eq!(host.responses, vec![1, 0, 0], "Escape selects the cancel response exactly once")).unwrap();
    }

    struct PromptHarness;
    impl Render for PromptHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }

    #[gpui::test]
    fn actual_window_prompt_draws_compiled_overlay_and_resolves_response(cx: &mut TestAppContext) {
        cx.update(install);
        let window = cx.open_window(size(px(620.), px(440.)), |_, _| PromptHarness);
        let mut response = window.update(cx, |_, window, cx| {
            window.activate_window();
            window.prompt(
                PromptLevel::Warning,
                "恢复工程？",
                Some("发现比已保存工程更新的恢复记录。"),
                &[PromptButton::cancel("取消"), PromptButton::new("恢复"), PromptButton::new("放弃")],
                cx,
            )
        }).unwrap();

        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| {
                window.simulate_next_frame(cx);
                window.draw(cx).clear(cx);
                assert!(window.has_active_prompt());
            }).unwrap();
        }
        assert_eq!(response.try_recv().expect("pending prompt receiver"), None);
        window.update(cx, |_, window, cx| {
            focus_action("取消", window, cx);
        }).unwrap();
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| {
                window.simulate_next_frame(cx);
                window.draw(cx).clear(cx);
            }).unwrap();
        }
        cx.simulate_keystrokes(window.into(), "enter");
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| {
                window.simulate_next_frame(cx);
                window.draw(cx).clear(cx);
            }).unwrap();
        }
        assert_eq!(response.try_recv().expect("resolved prompt receiver"), Some(1));
        cx.update_window(window.into(), |_, window, cx| {
            assert!(!window.has_active_prompt());
            window.draw(cx).clear(cx);
        }).unwrap();
    }
}
