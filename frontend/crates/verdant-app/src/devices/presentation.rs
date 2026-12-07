//! Compact Adwaita surfaces shared by every native processor.
//! Presentation preferences follow the instance, independently of audio state.

use super::*;
use crate::ui::controls::{Action, action};
use crate::ui::UiAuthority;
use crate::ui_controls::AdwStates;

pub(super) fn page(ed: &Editor, target: &Target) -> u8 {
    workflow::read_workspace(ed, target).editor_page.min(2)
}

pub(super) fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    th: Theme,
) -> Action {
    let label = label.into();
    action(id, label.clone())
        .role(Role::Button)
        .tab_index(0)
        .cursor_pointer()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .min_h(gpui::rems(30.0 / 16.0))
        .px(gpui::rems(10.0 / 16.0))
        .py(gpui::rems(4.0 / 16.0))
        .rounded(gpui::rems(6.0 / 16.0))
        .border_1()
        .border_color(with_alpha(th.text, 0.0))
        .flat_states(th, selected)
        .focus(move |s| s.border_color(th.accent))
        .text_sm()
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(th.text)
        .child(label)
}

/// A flat square icon button (AdwButton.flat with an icon child).
pub(super) fn icon_button(
    id: impl Into<gpui::ElementId>,
    icon_name: &'static str,
    label: impl Into<SharedString>,
    selected: bool,
    th: Theme,
) -> Action {
    let label = label.into();
    action(id, label.clone())
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .cursor_pointer()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(gpui::rems(30.0 / 16.0))
        .rounded(gpui::rems(6.0 / 16.0))
        .border_1()
        .border_color(with_alpha(th.text, 0.0))
        .flat_states(th, selected)
        .focus(move |s| s.border_color(th.accent))
        .child(svg().path(icon(icon_name)).size(gpui::rems(16.0 / 16.0)).text_color(th.text))
}

/// Buttons joined into one AdwToggleGroup-style trough.
pub(super) fn linked(children: impl IntoIterator<Item = gpui::AnyElement>, th: Theme) -> gpui::AnyElement {
    div()
        .flex()
        .items_center()
        .gap(gpui::rems(2.0 / 16.0))
        .p(gpui::rems(2.0 / 16.0))
        .rounded(gpui::rems(8.0 / 16.0))
        .bg(th.control)
        .children(children)
        .into_any_element()
}

/// One segment of a linked toggle group.
pub(super) fn segment(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    th: Theme,
) -> Action {
    let label = label.into();
    segment_shell(id, label.clone(), selected, th).child(label)
}

/// A segment whose visible content is a colour dot and a short label while
/// `name` stays the accessible label.
pub(super) fn dot_segment(
    id: impl Into<gpui::ElementId>,
    name: impl Into<SharedString>,
    short: impl Into<SharedString>,
    color: gpui::Rgba,
    selected: bool,
    th: Theme,
) -> Action {
    let name = name.into();
    segment_shell(id, name.clone(), selected, th)
        .aria_label(name)
        .gap(gpui::rems(6.0 / 16.0))
        .px(gpui::rems(8.0 / 16.0))
        .child(div().flex_none().size(gpui::rems(8.0 / 16.0)).rounded_full().bg(color))
        .child(short.into())
}

fn segment_shell(
    id: impl Into<gpui::ElementId>,
    label: SharedString,
    selected: bool,
    th: Theme,
) -> Action {
    let base = action(id, label)
        .role(Role::Button)
        .tab_index(0)
        .cursor_pointer()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .min_h(gpui::rems(26.0 / 16.0))
        .min_w(gpui::rems(30.0 / 16.0))
        .px(gpui::rems(10.0 / 16.0))
        .rounded(gpui::rems(6.0 / 16.0))
        .border_1()
        .focus(move |s| s.border_color(th.accent))
        .text_sm()
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(th.text);
    if selected {
        base.border_color(th.shade)
            .bg(th.card)
            .hover(move |s| s.bg(th.card))
            .active(move |s| s.bg(crate::theme::mix(th.card, th.text, 0.06)))
    } else {
        base.border_color(with_alpha(th.text, 0.0))
            .flat_states(th, false)
    }
}

fn page_command(target: Target, index: u8, cx: &Context<Editor>) -> SemanticCommand {
    semantic_command(cx.weak_entity(), cx.weak_entity(), move |ed, _, window, cx| {
        if !DeviceScope::for_window(window).allows(&target.track, ed)
            || !ed.device_target_matches(&target.track, target.slot, target.key)
        {
            return;
        }
        let mut state = workflow::read_workspace(ed, &target);
        state.editor_page = index;
        workflow::write_workspace(ed, &target, &state);
        cx.notify();
    })
}

pub(super) fn section_command(target: Target, label: String, cx: &Context<Editor>) -> SemanticCommand {
    semantic_command(cx.weak_entity(), cx.weak_entity(), move |ed, _, window, cx| {
        if !DeviceScope::for_window(window).allows(&target.track, ed)
            || !ed.device_target_matches(&target.track, target.slot, target.key)
        {
            return;
        }
        let mut state = workflow::read_workspace(ed, &target);
        if !state.expanded_sections.remove(&label) {
            state.expanded_sections.insert(label.clone());
        }
        workflow::write_workspace(ed, &target, &state);
        cx.notify();
    })
}

pub(super) fn tabs(ed: &Editor, target: &Target, cx: &mut Context<Editor>) -> gpui::AnyElement {
    let selected = page(ed, target);
    let th = ed.theme;
    div()
        .id(format!("device-pages-{}", target.slot))
        .role(Role::TabList)
        .aria_label("插件工作区")
        .flex()
        .items_center()
        .gap(gpui::rems(2.0 / 16.0))
        .p(gpui::rems(2.0 / 16.0))
        .rounded(gpui::rems(8.0 / 16.0))
        .bg(th.control)
        .children([(0u8, "编辑"), (1, "高级"), (2, "计量")].into_iter().map(|(index, label)| {
            let active = selected == index;
            let auth = UiAuthority::for_editor(ed)
                .with_scope(format!("page:{:?}:{}:{index}", target.key.0, target.slot));
            semantic_click(
                segment(format!("device-page-{}-{index}", target.slot), label, active, th)
                    .authority(auth)
                    .role(Role::Tab)
                    .aria_selected(active),
                page_command(target.clone(), index, cx),
            )
            .into_any_element()
        }))
        .into_any_element()
}

pub(super) fn section_header(
    ed: &Editor,
    target: &Target,
    label: &str,
    count: usize,
    cx: &mut Context<Editor>,
) -> gpui::AnyElement {
    let th = ed.theme;
    let open = workflow::read_workspace(ed, target)
        .expanded_sections
        .contains(label);
    let auth = UiAuthority::for_editor(ed)
        .with_scope(format!("section:{:?}:{}:{label}", target.key.0, target.slot));
    semantic_click(
        action(SharedString::from(format!("section-{}-{label}", target.slot)), label.to_string())
            .authority(auth)
            .role(Role::Button)
            .aria_label(format!("{label} 参数组，{} 项", count))
            .tab_index(0)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(gpui::rems(8.0 / 16.0))
            .py(gpui::rems(4.0 / 16.0))
            .child(
                svg()
                    .path(icon(if open { "chevron-down" } else { "chevron-right" }))
                    .size(gpui::rems(14.0 / 16.0))
                    .text_color(th.text_secondary),
            )
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(label.to_string()))
            .child(div().flex_1())
            .child(div().text_xs().text_color(th.text_secondary).child(format!("{count} 项"))),
        section_command(target.clone(), label.to_string(), cx),
    )
    .into_any_element()
}

pub(super) fn caption(title: &str, detail: &str, th: Theme) -> gpui::AnyElement {
    div()
        .flex()
        .items_baseline()
        .gap(gpui::rems(8.0 / 16.0))
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(title.to_string()))
        .child(div().text_xs().text_color(th.text_secondary).child(detail.to_string()))
        .into_any_element()
}
