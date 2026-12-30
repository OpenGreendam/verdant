//! Compact Adwaita surfaces shared by every native processor.
//! Presentation preferences follow the instance, independently of audio state.

use super::*;
use crate::ui::UiAuthority;

pub(super) fn page(ed: &Editor, target: &Target) -> u8 {
    workflow::read_workspace(ed, target).editor_page.min(2)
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
    let _th = ed.theme;
    div()
        .id(format!("device-pages-{}", target.slot))
        .role(Role::TabList)
        .aria_label("插件工作区")
        .child(crate::ui::adw::linked().children([(0u8, "编辑"), (1, "高级"), (2, "计量")].into_iter().map(|(index, label)| {
            let active = selected == index;
            let auth = UiAuthority::for_editor(ed)
                .with_scope(format!("page:{:?}:{}:{index}", target.key.0, target.slot));
            semantic_click(
                crate::ui::adw::segment(format!("device-page-{}-{index}", target.slot), label, active)
                    .authority(auth)
                    .role(Role::Tab),
                page_command(target.clone(), index, cx),
            )
            .into_any_element()
        })))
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
        crate::ui::adw::bare(SharedString::from(format!("section-{}-{label}", target.slot)), label.to_string())
            .fill()
            .authority(auth)
            .aria_label(format!("{label} 参数组，{} 项", count))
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
