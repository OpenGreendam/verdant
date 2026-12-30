//! Review foreign preset mappings before adding them to the user library.
use crate::windows::{InnerFrame, InnerOptions};
use super::*;

pub(super) struct Imported {
    pub preset: Option<PresetFile>,
    pub report: Option<verdant_plugins::preset_interop::FabFilterImportReport>,
    name: String,
    parameters: Vec<(String, String)>,
}

pub(super) fn inspect(path: &Path, device: &str, params: &[ParamDesc]) -> Result<Imported, String> {
    if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ffp")) {
        let report = verdant_plugins::preset_interop::inspect_fabfilter_preset(&read_preset_bytes(path)?, device)?;
        let name: String = path.file_stem().and_then(|s| s.to_str()).unwrap_or("导入预设").chars().take(120).collect();
        let parameters = report.values.iter().map(|(id, value)| {
            let label = params.iter().find(|d| d.id == *id).map_or(id.as_str(), |d| d.name.as_str());
            let unit = params.iter().find(|d| d.id == *id).map_or("", |d| d.unit.as_str());
            (format!("{label} · {id}"), format!("{value:.4} {unit}"))
        }).collect();
        let preset = if report.values.is_empty() { None } else {
            let preset = PresetFile { format: "verdant-device-preset".into(), version: 1, device: device.into(),
                name: name.clone(), tags: vec!["FabFilter".into(), "Imported".into()], favorite: false,
                category: "Imported".into(), author: String::new(), description: String::new(), origin_factory_id: None,
                parameters: report.values.iter().cloned().collect() };
            preset.validate(device, params)?;
            Some(preset)
        };
        Ok(Imported { preset, report: Some(report), name, parameters })
    } else {
        let preset = read_preset(path, device, params)?;
        Ok(Imported { name: preset.name.clone(), preset: Some(preset), report: None, parameters: Vec::new() })
    }
}

pub(super) fn open(editor: WeakEntity<Editor>, library: WeakEntity<Library>, items: Vec<Imported>, th: Theme, cx: &mut App) {
    let key = format!("preset-import/{:?}", library.entity_id());
    crate::windows::embed(editor, InnerOptions::new(key, "检查预设参数映射", 800., 650.).min(460., 360.), cx, move |frame, _, cx| {
        cx.new(|_| Preview { frame, library, items, th })
    });
}

struct Preview { frame: InnerFrame, library: WeakEntity<Library>, items: Vec<Imported>, th: Theme }
impl Preview {
    fn body(&mut self, overlay: &crate::ui::overlay::OverlayHandle, authority: &crate::ui::UiAuthority, cx: &mut Context<Self>) -> gpui::AnyElement {
        let th = self.th;
        let mut rows = crate::ui::scroll::viewport("preset-import-report", "预设参数映射报告", crate::ui::scroll::ScrollAxis::Vertical).flex_1().min_h_0()
            .flex().flex_col().gap(px(12.));
        for (index, item) in self.items.iter().enumerate() {
            let mut card = div().id(SharedString::from(format!("import-report-{index}"))).p(px(12.)).rounded(px(12.)).bg(th.card).flex().flex_col().gap(px(8.))
                .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(item.name.clone()));
            if let Some(report) = &item.report {
                card = card.child(div().text_xs().text_color(th.text_secondary)
                    .child(format!("{} · 格式 {} · 转换结果 {} 项参数", report.product, report.format_version, report.values.len())));
                for warning in &report.warnings {
                    card = card.child(div().text_sm().child(format!("转换说明：{warning}")));
                }
                for unsupported in &report.unsupported {
                    card = card.child(div().text_sm().child(format!("未映射：{unsupported}")));
                }
                if item.preset.is_none() {
                    card = card.child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("没有已验证的参数映射，此文件不会导入。"));
                } else {
                    card = card.child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child("将导入以下参数："));
                    for (label, value) in &item.parameters {
                        card = card.child(div().flex().gap(px(10.)).text_xs()
                            .child(div().flex_1().min_w_0().child(label.clone())).child(value.clone()));
                    }
                }
            } else {
                card = card.child(div().text_sm().child("已验证的 Verdant 预设"));
            }
            rows = rows.child(card);
        }
        let count = self.items.iter().filter(|item| item.preset.is_some()).count();
        let cancel = overlay.clone();
        let accept = overlay.clone();
        let cancel_auth = authority.clone();
        let accept_auth = authority.clone();
        let mut actions = div().flex().flex_wrap().justify_end().gap(px(8.))
            .child(crate::ui::adw::button("import-preview-cancel", "取消")
                .authority(authority.clone().with_scope("cancel"))
                .on_click(move |_, window, cx| cancel.choose(0, &cancel_auth, window, cx)));
        if count > 0 {
            actions = actions.child(crate::ui::adw::button("import-preview-accept", format!("导入转换预设（{count} 个）")).suggested()
                .authority(authority.clone().with_scope("accept"))
                .on_click(move |_, window, cx| accept.choose(1, &accept_auth, window, cx)));
        }
        div().size_full().px(px(12.)).pt(px(3.)).pb(px(12.)).text_color(th.text)
            .font(crate::theme::window_font(cx))
            .flex().flex_col().gap(px(12.))
            .child(div().text_sm().text_color(th.text_secondary)
                .child("仅转换已验证的字段。未映射参数在载入时使用 Verdant 默认值，声音可能不同。导入后保存在预设库，选择“载入”才会修改当前插件。"))
            .child(rows).child(actions).into_any_element()
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let authority = crate::ui::UiAuthority::new("import-preview", 0, format!("preview:{:?}", cx.entity_id()));
        let body_auth = authority.clone();
        let entity = cx.entity();
        let entity_resp = cx.entity().downgrade();
        let can_import = self.items.iter().any(|item| item.preset.is_some());
        crate::ui::overlay::overlay(
            crate::ui::overlay::OverlayProps {
                id: "compiled-preset-import-preview".into(),
                label: "预设参数映射".into(),
                role: Role::Dialog,
                open: true,
                default_choice: can_import.then_some(1),
                cancel_choice: 0,
                authority,
                ..Default::default()
            },
            std::rc::Rc::new(move |handle, _, _, cx| {
                entity.update(cx, |view, cx| view.body(handle, &body_auth, cx))
            }),
            std::rc::Rc::new(move |index, window, cx| {
                let _ = entity_resp.update(cx, |view, cx| {
                    if index == 1 && view.items.iter().any(|item| item.preset.is_some()) {
                        let presets = view.items.iter().filter_map(|item| item.preset.clone()).collect();
                        let _ = view.library.update(cx, |library, cx| library.import_presets(presets, cx));
                    }
                    view.frame.close(window, cx);
                });
            }),
        )
    }
}

#[cfg(test)]
mod native_preview_tests {
    use super::*;
    use gpui::{TestAppContext, Render};
    struct Harness { editor: Entity<Editor>, _library: Entity<Library>, preview: Entity<Preview> }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.preview.clone()
        }
    }
    #[gpui::test]
    fn native_import_preview_uses_overlay_cancel_policy_and_closes_on_escape(cx: &mut TestAppContext) {
        let window = cx.open_window(gpui::size(px(800.), px(650.)), |window, cx| {
            let editor = cx.new(|cx| Editor::for_native_test(crate::native_test_support::instrument_project(), window, cx));
            let track = editor.read(cx).session.track.clone();
            let generation = editor.read(cx).document_generation;
            let key = crate::instrument::instrument_key_for_generation(&track, dsp::SYNTH_ID, generation);
            let target = Target { track: track.into(), slot: crate::instrument::INSTRUMENT_SLOT, key };
            let params = current_params(editor.read(cx), &target).unwrap();
            let th = editor.read(cx).theme;
            let font = crate::theme::plugin_ui_font(editor.read(cx).ui_font.clone());
            let weak = editor.downgrade();
            let library = cx.new(|cx| Library::create(weak, target, generation, dsp::SYNTH_ID.into(), params, Vec::new(), th, font, window, cx));
            let library_weak = library.downgrade();
            let preview = cx.new(|_| Preview {
                frame: InnerFrame::default(),
                library: library_weak,
                th,
                items: (0..30).map(|index| Imported { preset: None, report: None, name: format!("Mapping {index}"), parameters: Vec::new() }).collect(),
            });
            let shown = preview.clone();
            crate::windows::embed(editor.downgrade(), InnerOptions::new("preview", "映射", 800., 650.), cx, move |frame, _, cx| {
                shown.update(cx, |preview, _| preview.frame = frame);
                shown
            });
            Harness { editor, _library: library, preview }
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, cx| assert_eq!(host.editor.read(cx).inner_windows.placed().len(), 1)).unwrap();
        cx.simulate_keystrokes(window.into(), "escape");
        cx.run_until_parked();
        window.update(cx, |host, _, cx| assert!(host.editor.read(cx).inner_windows.placed().is_empty(), "overlay Escape closes the preview window")).unwrap();
    }
}
