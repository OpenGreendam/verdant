//! Mixer strips bind persisted inserts to real isolated hosts. Fader/pan
//! previews use audio atomics; one release is one undoable edit. Retained
//! child meters repaint independently of these controls and insert slots.
//! Master bus owns a real Master Fader, Master Pan, Master Mute, Master
//! Inserts and stereo peak/clip metering shared with offline WAV export.

#[cfg(test)]
use gpui::MouseButton;
use gpui::{
    Context, Entity, FontWeight,
    IntoElement, Role,
    SharedString, div, point, prelude::*, px,
};
#[cfg(test)]
use gpui::{App, DispatchPhase, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
use verdant_domain::TrackId;
use verdant_plugins::{InsertSlot, InsertSpec, InsertStatus};

use crate::commands::{AppCommand, CommandArg, NumericId};
use crate::editor::{Editor, MixerControl};
use crate::menu::MenuItem;
use crate::theme::Theme;
use crate::ui::UiAuthority;
use crate::ui::collection::{CollectionEvent, CollectionHandle, CollectionMode, CollectionOrientation, CollectionProps};
use crate::ui::adw::Button;
use crate::ui::Activation;
use crate::ui::scalar::{EventKind, Sample, Spec, scalar};
use crate::ui::scroll::{Port, ScrollAxis, viewport};
use crate::ui::adw::{Size, Variant};
use crate::ui_controls::{numeric_pill, selectable_command_button};

pub const STRIP_W: f32 = 196.0;

pub fn fader_pos(mdb: i32) -> f64 {
    (10f64.powf(mdb as f64 / 20_000.0) / 2.0).powf(0.25).clamp(0.0, 1.0)
}

pub fn fader_mdb(pos: f64) -> i32 {
    if pos <= 0.02 {
        -96_000
    } else {
        (20_000.0 * (2.0 * pos.clamp(0.0, 1.0).powi(4)).log10()).round().clamp(-96_000.0, 6_000.0) as i32
    }
}

fn peak_db_label(peaks: (f32, f32)) -> (String, bool) {
    let p = peaks.0.max(peaks.1);
    if p >= 0.999 {
        ("CLIP".into(), true)
    } else if p <= 1e-4 {
        ("-∞".into(), false)
    } else {
        (format!("{:+.1}", 20.0 * p.log10()), false)
    }
}

pub fn mixer(ed: &Editor, entity: &Entity<Editor>, cx: &mut Context<Editor>) -> impl IntoElement {
    // Below the strips, which are cards and would not show on the white of a view.
    crate::ui::adw::pane("mixer")
        .size_full()
        .corners(crate::window_chrome::pane_corners(ed.window_chrome, true))
        .inset(8., 8., 8., 8.)
        .line(8.)
        .child(div().flex_1().min_w_0().h_full().child(MixerTracks { editor:entity.clone() }))
        .child(master_strip(ed, entity, cx))
}


fn mixer_authority(ed: &Editor) -> UiAuthority {
    UiAuthority::new(ed.project().project_id.clone(), ed.document_generation, ed.revision().to_string())
        .with_scope("mixer")
}

#[derive(Clone, Debug)]
enum ToggleTarget {
    TrackMute(TrackId), TrackSolo(TrackId), TrackAutomation(TrackId), MasterMute, MasterAutomation,
}
impl ToggleTarget {
    fn current(&self, ed: &Editor) -> Option<bool> {
        match self {
            Self::TrackMute(track) => ed.project().track(track).map(|track| track.muted),
            Self::TrackSolo(track) => ed.project().track(track).map(|track| track.solo),
            Self::TrackAutomation(track) => ed.project().track(track).map(|_| ed.automation_ui.expanded_tracks.contains(track)),
            Self::MasterMute => Some(crate::mix::MasterBusSettings::from_project(ed.project()).muted),
            Self::MasterAutomation => Some(ed.automation_ui.show_master),
        }
    }
    fn accept(&self, ed: &mut Editor, selected: bool, cx: &mut Context<Editor>) {
        match self {
            Self::TrackMute(track) => ed.edit_header(track, if selected { "静音" } else { "取消静音" }, cx, |header| header.muted = selected),
            Self::TrackSolo(track) => ed.edit_header(track, if selected { "独奏" } else { "取消独奏" }, cx, |header| header.solo = selected),
            Self::TrackAutomation(track) => {
                if selected { ed.automation_ui.expanded_tracks.insert(track.clone()); }
                else { ed.automation_ui.expanded_tracks.remove(track); }
            },
            Self::MasterMute => ed.edit_master_bus("主总线静音", cx, |settings| settings.muted = selected),
            Self::MasterAutomation => ed.automation_ui.show_master = selected,
        }
        cx.notify();
    }
}

/// Source-owned switch proposal with the same persisted or UI-only domain
/// transaction as the previous command. The domain never recomputes `!value`.
fn toggle_button(ed: &Editor, target: ToggleTarget, label: impl Into<SharedString>, key: impl Into<SharedString>, cx: &mut Context<Editor>) -> Button {
    let selected = target.current(ed).unwrap_or(false);
    let basis = mixer_authority(ed);
    crate::ui::adw::button(key.into(), label).compact().selected(selected).role(Role::Switch)
        .authority(basis.clone().with_scope(format!("{target:?}")))
        .on_click(cx.listener(move |ed, event: &Activation, _, cx| {
            // Retained/queued actions can outlive a project switch or a newer
            // accepted value even when the native element key is unchanged.
            if mixer_authority(ed) != basis || target.current(ed) != Some(selected) { return; }
            if event.selected() != selected { target.accept(ed, event.selected(), cx); }
        }))
}

/// Both master-insert surfaces consume the same source selection proposal.
/// The editor owns slot identity, pending host work and the persisted write.
pub(crate) fn master_insert_bypass_button(ed: &Editor, slot: usize, spec: &InsertSpec, key: &'static str, cx: &mut Context<Editor>) -> Button {
    let basis = mixer_authority(ed);
    let runtime = ed.live_master_insert(slot).map(|handle| handle.key());
    let busy = ed.inserts_loading || runtime.is_some_and(|key| ed.plugin_busy.contains(&key));
    let expected = spec.clone();
    route_button(key, if spec.bypass { "启用" } else { "旁通" }, spec.bypass)
        .role(Role::Switch)
        .aria_label(format!("主总线插入 {} 旁通", slot + 1))
        .authority(basis.clone().with_scope(format!("master:{slot}:{}:{runtime:?}", spec.instance_id)))
        .disabled(busy)
        .on_click(cx.listener(move |ed, event: &Activation, _, cx| {
            cx.stop_propagation();
            if mixer_authority(ed) != basis { return; }
            ed.accept_master_insert_bypass(slot, &expected, runtime, event.selected(), cx);
        }))
}

#[derive(IntoElement)]
struct MixerTracks { editor: Entity<Editor> }
impl gpui::RenderOnce for MixerTracks {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let ed = self.editor.read(cx);
        let authority = mixer_authority(ed);
        let count = ed.project().tracks.len();
        let cursor = ed.project().tracks.iter().position(|track| track.id == ed.session.track).unwrap_or(0);
        let props = CollectionProps {
            mode: CollectionMode::TrackList,
            label: "混音轨道".into(),
            cursor,
            count,
            orientation: CollectionOrientation::Horizontal,
            disabled: ed.interaction.is_modal(),
            authority: authority.clone(),
            ..Default::default()
        };
        let engine = window.use_keyed_state(SharedString::from(format!("mixer-engine-{:?}",self.editor.entity_id())),cx,|_,cx|Port::new(ScrollAxis::Horizontal,cx));
        let source = std::rc::Rc::new(std::cell::RefCell::new(None::<(CollectionHandle, Port)>));
        let source_draw = source.clone(); let entity = self.editor.clone(); let draw_auth = authority.clone();
        let draw: crate::ui::collection::Draw = std::rc::Rc::new(move |handle, focus, engine, _, cx| {
            let engine = engine.expect("mixer collection viewport");
            *source_draw.borrow_mut() = Some((handle.clone(), engine.clone()));
            let keyboard = handle.clone();
            entity.update(cx, |ed, cx| {
                let rows = ed.project().tracks.iter().enumerate().map(|(index,track)| {
                    let header = ed.interaction.mixer_drag().filter(|drag|drag.track==track.id).map(|drag|drag.header.clone()).unwrap_or_else(||track.header());
                    strip(ed,&entity,index,track.id.clone(),header,handle,&draw_auth,cx).into_any_element()
                }).collect::<Vec<_>>();
                viewport("mixer-strips", "混音轨道", ScrollAxis::Horizontal).port(&engine).size_full().track_focus(focus).flex().gap(px(8.0))
                    .on_key_down(move |event,window,cx|crate::ui::collection::key(&keyboard,event,window,cx)).children(rows).into_any_element()
            })
        });
        let entity = self.editor.downgrade(); let basis = authority;
        let sink: crate::ui::collection::Sink = std::rc::Rc::new(move |event,window,cx| {
            let Some((source, engine)) = source.borrow().clone() else { return; };
            match event {
                CollectionEvent::Reveal { index } => {
                    if entity.upgrade().is_some_and(|editor| mixer_authority(editor.read(cx)) == basis) {
                        source.reveal_item(index, window, cx);
                    }
                }
                CollectionEvent::Select { index, .. } | CollectionEvent::Activate { index, .. } => {
                    let _ = entity.update(cx, |ed, cx| {
                        if mixer_authority(ed) != basis { return; }
                        let Some(track) = ed.project().tracks.get(index).map(|track| track.id.clone()) else { return; };
                        if !ed.select_track(track, cx) {
                            source.reconcile(cx);
                            return;
                        }
                        source.reveal_item(index, window, cx);
                    });
                }
                CollectionEvent::Context { index, position, keyboard } => {
                    let _ = entity.update(cx, |ed, cx| {
                        if mixer_authority(ed) != basis { return; }
                        let Some(track) = ed.project().tracks.get(index).map(|track| track.id.clone()) else { return; };
                        if !ed.select_track(track.clone(), cx) {
                            source.reconcile(cx);
                            return;
                        }
                        let anchor = if keyboard {
                            let viewport = engine.handle().bounds();
                            engine.drawn_item(index).map(|bounds| {
                                let x = bounds.center().x.clamp(viewport.left(), viewport.right());
                                point(x, viewport.top() + px(24.))
                            }).unwrap_or_else(|| window.mouse_position())
                        } else {
                            position.unwrap_or_else(|| window.mouse_position())
                        };
                        ed.track_menu(track, anchor, window, cx);
                    });
                }
                CollectionEvent::Selection { .. } | CollectionEvent::Expand { .. }
                | CollectionEvent::Command { .. } | CollectionEvent::Close => {}
            }
        });
        crate::ui::collection::collection("mixer-track-list", props, draw, sink)
            .scroll_port(engine.read(cx).clone())
    }
}

fn insert_state(loading: bool, runtime: Option<&InsertSlot>, spec: &InsertSpec) -> (String, bool) {
    if loading {
        return ("正在重建插件链…".into(), false);
    }
    match runtime {
        Some(InsertSlot::Live(handle)) if handle.spec().id == spec.id && handle.spec().format == spec.format => match handle.status() {
            InsertStatus::Running => {
                // What is as it should be goes without saying.
                let mut text = String::from(if spec.bypass { "旁通" } else { "运行中" });
                let latency = handle.plugin_latency_samples() + handle.transport_latency_samples();
                if latency > 0 { text += &format!(" · 延迟 {latency} 帧"); }
                let dropouts = handle.xruns();
                if dropouts > 0 { text += &format!(" · 断音 {dropouts} 次"); }
                (text, dropouts > 0)
            }
            InsertStatus::Crashed { detail } => (format!("崩溃已旁通 · {detail}"), true),
        },
        Some(InsertSlot::Missing { reason, .. }) => (format!("缺失 · {reason}"), true),
        _ => ("正在载入插件…".into(), false),
    }
}

/// The name of an insert over its state.
fn insert_label(slot: usize, name: &str, state: String, warning: bool, th: crate::theme::Theme) -> gpui::Div {
    div().flex_1().min_w_0().flex().flex_col().gap(px(1.0)).text_xs().font_weight(FontWeight::NORMAL)
        .child(div().truncate().child(format!("{} · {name}", slot + 1)))
        .child(div().truncate().text_color(if warning { th.warning } else { th.text_secondary }).child(state))
}

/// A strip of a phone: every value has one control, and a few strips stand side by side.
struct PhoneStrip {
    head: gpui::AnyElement,
    effects: gpui::AnyElement,
    pan: gpui::AnyElement,
    fader: gpui::AnyElement,
    meter: gpui::AnyElement,
    gain: gpui::AnyElement,
    switches: gpui::AnyElement,
}

impl PhoneStrip {
    /// The strips and the master share the page, within what a fader and its parts need.
    fn width(ed: &Editor) -> f32 {
        let count = ed.project().tracks.len() as f32 + 1.0;
        let (least, most) = if ed.on_side { (180.0, 236.0) } else { (109.0, 200.0) };
        ((ed.page_width - 8.0) / count - 8.0).clamp(least, most)
    }

    fn pan(permille: i32, control: gpui::AnyElement, th: Theme) -> gpui::AnyElement {
        div().w_full().flex_none().flex().flex_col().gap(px(2.0))
            .child(div().flex().justify_between().text_xs().text_color(th.text_secondary)
                .child("声像").child(crate::ui_controls::format_pan_percent(permille as f64 / 10.0)))
            .child(div().w_full().h(px(22.0)).child(control)).into_any_element()
    }

    /// Upright the parts stand over each other. On its side the strip is low, so its fader takes
    /// the whole height beside them.
    fn parts(self, side: bool) -> Vec<gpui::AnyElement> {
        // The level reads below its fader.
        let level = div().flex_1().min_h(px(72.0)).flex().flex_col().gap(px(2.0))
            .child(div().flex_1().min_h_0().flex().gap(px(4.0))
                .child(div().flex_1().child(self.fader)).child(div().w(px(10.0)).h_full().child(self.meter)))
            .child(self.gain).into_any_element();
        if !side {
            return vec![self.head, self.effects, level, self.pan, self.switches];
        }
        vec![self.head, div().w_full().flex_1().min_h_0().flex().gap(px(8.0))
            .child(div().flex_1().min_h_0().flex().flex_col().gap(px(8.0))
                .child(self.effects).child(div().flex_1().min_h_0()).child(self.pan).child(self.switches))
            .child(level).into_any_element()]
    }
}

fn master_strip(ed: &Editor, entity: &Entity<Editor>, cx: &mut Context<Editor>) -> impl IntoElement {
    let th = ed.theme;
    let phone = ed.width_class == crate::ui_controls::WidthClass::Phone;
    let specs = ed.master_insert_specs();
    let master = ed.master_bus();
    let (peak_str, clipped) = peak_db_label(ed.master_meter);
    let mut slots = viewport("master-insert-slots", "主总线插入效果器", ScrollAxis::Vertical).flex().flex_col().gap(px(3.0))
        .map(|slots| if phone { slots.flex_shrink(1.0).min_h_0().max_h(px(108.0)) } else { slots.h(px(108.0)).flex_none() });
    for (slot, spec) in specs.iter().enumerate() {
        let runtime = ed.master_insert_slots().get(slot);
        let (state, warning) = insert_state(ed.inserts_loading, runtime, spec);
        let busy = ed.inserts_loading || matches!(runtime, Some(InsertSlot::Live(handle)) if ed.plugin_busy.contains(&handle.key()));
        slots = slots.child(
            crate::ui::adw::well(SharedString::from(format!("master-insert-{slot}"))).stack(3.0)
                .child(
                    crate::ui::adw::bare("master-insert-parameters", format!("主总线插入 {}，{}，{}", slot + 1, spec.name, state))
                        .flat().size(Size::Card).fill()
                        .authority(mixer_authority(ed))
                        .tooltip("打开插件界面")
                        .child(insert_label(slot, &spec.name, state, warning, th))
                        .on_click(cx.listener(move |ed, _: &Activation, _, cx| {
                            ed.open_master_insert_editor(slot, cx);
                            cx.stop_propagation();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(3.0))
                        .px(px(3.0))
                        .pb(px(3.0))
                        .child(
                            master_insert_bypass_button(ed, slot, spec, "master-insert-bypass", cx),
                        )
                        .child(
                            route_button("master-insert-remove", "移除", false).authority(mixer_authority(ed))
                                .disabled(busy)
                                .on_click(cx.listener(move |ed, _: &Activation, _, cx| {
                                    if !busy { ed.remove_master_insert(slot, cx); }
                                    cx.stop_propagation();
                                })),
                        ),
                ),
        );
    }
    if phone {
        let none = specs.is_empty();
        let add = route_button("add-master-insert", "效果", false).aria_label("主总线插入效果…").authority(mixer_authority(ed))
            .on_click(cx.listener(|ed, event: &Activation, window, cx| {
                master_plugin_picker(ed, event.position(), window, cx);
                cx.stop_propagation();
            }));
        let strip = PhoneStrip {
            head: div().h(gpui::rems(1.75)).flex_none().flex().items_center().text_sm().font_weight(FontWeight::SEMIBOLD).child("主总线").into_any_element(),
            effects: div().w_full().flex_shrink(1.0).min_h_0().flex().flex_col().gap(px(4.0)).when(!none, |d| d.child(slots)).child(add).into_any_element(),
            pan: PhoneStrip::pan(master.pan_permille, master_pan_control(entity.clone(), master.pan_permille).into_any_element(), th),
            fader: master_fader(entity.clone(), master.gain_millidecibels).into_any_element(),
            meter: ed.playback.anchor(crate::clock::Surface::Master).into_any_element(),
            gain: crate::ui_controls::numeric_readout(ed, NumericId::MasterGainDb, CommandArg::None, "mix-master-gain", cx).into_any_element(),
            switches: toggle_button(ed, ToggleTarget::MasterMute, "M", "master-mute", cx).aria_label("主总线静音").into_any_element(),
        };
        return crate::ui::adw::card("mixer-master", 6.0).w(px(PhoneStrip::width(ed))).flex_none().h_full()
            .inset(10.0, 10.0, 10.0, 10.0).children(strip.parts(ed.on_side));
    }
    if specs.is_empty() {
        slots = slots.child(div().px(px(6.0)).py(px(4.0)).text_xs().text_color(th.text_tertiary).child("无主总线插入"));
    }

    crate::ui::adw::card("mixer-master", 6.0)
        .w(px(STRIP_W + 12.0))
        .h_full()
        .inset(10.0, 10.0, 10.0, 10.0)
        .child(
            div()
                .flex()
                .h(gpui::rems(1.75))
                .flex_none()
                .items_center()
                .justify_between()
                .child(div().id("master-title").text_sm().font_weight(FontWeight::SEMIBOLD).child("主总线")
                    .tooltip(|_, cx| crate::ui::adw::tooltip("立体声输出 · 软削波保护".into(), cx)))
                .child(
                    crate::ui::adw::badge("peak", clipped).font_features(crate::theme::tabular_figures())
                        .child(peak_str),
                ),
        )
        .children([slots.into_any_element(),
                route_button("add-master-insert", "插入效果…", false).icon("plus").aria_label("主总线插入效果…").authority(mixer_authority(ed))
                    .on_click(cx.listener(|ed, _: &Activation, window, cx| {
                        master_plugin_picker(ed, window.mouse_position(), window, cx);
                        cx.stop_propagation();
                    })).into_any_element(),
                numeric_pill(ed, NumericId::MasterPan, CommandArg::None, "mix-master-pan", true, cx).into_any_element(),
                div().h(px(22.0)).flex_none().child(master_pan_control(entity.clone(), master.pan_permille)).into_any_element(),
                div().flex_1().min_h(px(96.0)).flex().gap(px(4.0))
                    .child(div().flex_1().child(master_fader(entity.clone(), master.gain_millidecibels)))
                    .child(div().w(px(24.0)).h_full().child(ed.playback.anchor(crate::clock::Surface::Master))).into_any_element(),
                numeric_pill(ed, NumericId::MasterGainDb, CommandArg::None, "mix-master-gain", true, cx).into_any_element()])
        .child(
            div()
                .flex()
                .gap(px(4.0))
                .child(
                    toggle_button(ed, ToggleTarget::MasterMute,
                        "M", "master-mute", cx).aria_label("主总线静音")
                    .flex_1(),
                )
                .child(
                    toggle_button(ed, ToggleTarget::MasterAutomation, "A", "master-auto", cx).aria_label("主总线自动化")
                    .flex_1(),
                )
                .child(selectable_command_button(ed, AppCommand::ExportAudio, if ed.export_busy { "导出中" } else { "导出…" }, "export-wav", None, cx)
                    .aria_label("导出 WAV…").tooltip("导出 WAV…").flex_none()),
        )
}

fn master_plugin_picker(ed: &mut Editor, anchor: gpui::Point<gpui::Pixels>, window: &mut gpui::Window, cx: &mut Context<Editor>) {
    let mut items = ed
        .plugin_catalog()
        .into_iter()
        .map(|plugin| {
            MenuItem::action(
                format!("{} · {}", plugin.name, plugin.format.tag().to_uppercase()),
                AppCommand::AddMasterInsert { format: plugin.format.tag().into(), id: plugin.id },
            )
        })
        .collect::<Vec<_>>();
    if items.is_empty() {
        items.push(MenuItem::disabled("没有可用插件；请检查插件宿主"));
    }
    items.push(MenuItem::separator());
    items.push(MenuItem::action("重新扫描插件", AppCommand::RescanPlugins));
    ed.show_menu(anchor, items, window, cx);
}

fn strip(
    ed: &Editor,
    entity: &Entity<Editor>,
    index: usize,
    id: TrackId,
    header: verdant_domain::TrackHeader,
    source: &CollectionHandle,
    authority: &UiAuthority,
    cx: &mut Context<Editor>,
) -> impl IntoElement {
    let th = ed.theme;
    let color = th.track(header.color.as_deref());
    let selected = ed.session.track == id;
    let track_peaks = ed.meters.get(index).copied().unwrap_or((0.0, 0.0));
    let (peak_str, clipped) = peak_db_label(track_peaks);
    let header_menu = id.clone();
    let select = source.clone(); let select_auth = authority.clone();
    let menu = source.clone(); let menu_auth = authority.clone();
    let phone = ed.width_class == crate::ui_controls::WidthClass::Phone;
    let specs = ed.insert_specs(&id);
    let mut slots = viewport("insert-slots", "轨道插入效果器", ScrollAxis::Vertical).flex().flex_col().gap(px(3.0))
        .map(|slots| if phone { slots.flex_shrink(1.0).min_h_0().max_h(px(108.0)) } else { slots.h(px(108.0)).flex_none() });
    for (slot, spec) in specs.iter().enumerate() {
        let runtime = ed.inserts.get(&id).and_then(|s| s.get(slot));
        let (state, warning) = insert_state(ed.inserts_loading, runtime, spec);
        let (open_track, menu_track) = (id.clone(), id.clone());
        let live = matches!(runtime, Some(InsertSlot::Live(_)));
        let spec_bypass = spec.bypass;
        let expected_key = ed.live_insert(&id, slot).map(|handle| handle.key());
        let menu_editor = entity.downgrade();
        slots = slots.child(
            crate::ui::adw::bare(SharedString::from(format!("insert-{slot}")), format!("插入 {}，{}，{}", slot + 1, spec.name, state))
                .variant(Variant::Default).size(Size::Card).fill()
                .authority(mixer_authority(ed))
                .tooltip("打开插件界面。右键可旁通或移除")
                .child(insert_label(slot, &spec.name, state, warning, th))
                .on_click(cx.listener(move |ed, _: &Activation, _, cx| {
                    if expected_key.is_none_or(|key| ed.live_insert(&open_track, slot).is_some_and(|handle| handle.key() == key)) && ed.select_track(open_track.clone(), cx) {
                        ed.open_insert_editor(&open_track, slot, cx);
                    }
                    cx.stop_propagation();
                }))
                .on_context_menu(move |position, window, cx| {
                    let _ = menu_editor.update(cx, |ed, cx| {
                        let items = vec![
                            MenuItem::action(
                                if spec_bypass { "启用插件" } else { "旁通插件" },
                                AppCommand::BypassInsert { track: menu_track.clone(), slot, expected_key },
                            ),
                            MenuItem::action("打开插件界面", AppCommand::OpenInsertEditor { track: menu_track.clone(), slot, expected_key })
                                .enabled(live),
                            MenuItem::separator(),
                            MenuItem::action("移除插件", AppCommand::RemoveInsert { track: menu_track.clone(), slot, expected_key }),
                        ];
                        ed.show_menu(position, items, window, cx);
                    });
                }),
        );
    }
    if specs.is_empty() {
        slots = slots.child(div().px(px(6.0)).py(px(4.0)).text_xs().text_color(th.text_tertiary).child("无插入效果"));
    }

    let row = crate::ui::adw::row(SharedString::from(format!("mixer-track-{id}")), crate::ui::adw::List::Strips, header.name.clone())
        .selected(selected).w(px(if phone { PhoneStrip::width(ed) } else { STRIP_W })).flex_none().h_full()
        .aria_position_in_set(index+1).aria_size_of_set(ed.project().tracks.len())
        .on_press(move |_, window, cx| {
            if window.default_prevented() { return; }
            select.select_and_focus(index, false, &select_auth, window, cx);
            window.prevent_default(); cx.stop_propagation();
        })
        .on_context_menu(move |position, window, cx| { menu.context_at(index, Some(position), false, &menu_auth, window, cx); });
    if phone {
        let (menu_track, effects_track) = (id.clone(), id.clone());
        let strip = PhoneStrip {
            // The name opens the menu of its track.
            head: crate::ui::adw::bare("track-menu", format!("{}：轨道菜单", header.name)).authority(mixer_authority(ed)).w_full().min_w_0()
                .child(div().w_full().h(gpui::rems(1.75)).min_w_0().flex().items_center().gap(px(6.0))
                    .child(crate::ui::adw::dot("strip-dot", color))
                    .child(div().flex_1().min_w_0().truncate().text_sm().font_weight(FontWeight::SEMIBOLD).child(header.name.clone())))
                .on_click(cx.listener(move |ed, event: &Activation, window, cx| {
                    ed.track_menu(menu_track.clone(), event.position(), window, cx);
                    cx.stop_propagation();
                })).into_any_element(),
            // The chain has a page of its own.
            effects: route_button("open-effects", "效果", false).w_full().aria_label(format!("{}：效果器链", header.name)).authority(mixer_authority(ed))
                .when(!specs.is_empty(), |button| button.child(div().text_sm().text_color(th.text_secondary).child(specs.len().to_string())))
                .on_click(cx.listener(move |ed, _: &Activation, window, cx| {
                    if ed.select_track(effects_track.clone(), cx) { ed.show_bottom(crate::editor::Bottom::Devices, window, cx); }
                    cx.stop_propagation();
                })).into_any_element(),
            pan: PhoneStrip::pan(header.pan_permille, pan_control(entity.clone(), id.clone(), header.pan_permille).into_any_element(), th),
            fader: fader(entity.clone(), id.clone(), header.gain_millidecibels).into_any_element(),
            meter: ed.playback.anchor(crate::clock::Surface::Meter(index)).into_any_element(),
            gain: crate::ui_controls::numeric_readout(ed, NumericId::TrackGainDb, CommandArg::Track(id.clone()), format!("mix-gain-{id}"), cx).into_any_element(),
            switches: div().w_full().flex().gap(px(4.0))
                .child(toggle_button(ed, ToggleTarget::TrackMute(id.clone()), "M", format!("mix-mute-{id}"), cx).flex_1())
                .child(toggle_button(ed, ToggleTarget::TrackSolo(id.clone()), "S", format!("mix-solo-{id}"), cx).flex_1()).into_any_element(),
        };
        return row.children(strip.parts(ed.on_side));
    }
    row.child(
            div()
                .flex()
                .h(gpui::rems(1.75))
                .flex_none()
                .items_center()
                .gap(px(5.0))
                .child(crate::ui::adw::dot("strip-dot", color))
                .child(div().flex_1().min_w_0().truncate().text_sm().font_weight(FontWeight::SEMIBOLD).child(header.name.clone()))
                .child(
                    crate::ui::adw::badge("peak", clipped).font_features(crate::theme::tabular_figures())
                        .child(peak_str),
                )
                .child(
                    crate::ui::adw::icon_button("track-menu", "menu", format!("{}：轨道菜单", header.name)).compact().authority(mixer_authority(ed))
                        .on_click(cx.listener(move |ed, event: &Activation, window, cx| {
                            ed.track_menu(header_menu.clone(), event.position(), window, cx);
                            cx.stop_propagation();
                        })),
                ),
        )
        .children([slots.into_any_element(),
                selectable_command_button(ed, AppCommand::PluginAdd { track: id.clone(), slot: specs.len() }, "插入效果…", SharedString::from(format!("add-insert-{id}")), None, cx).icon("plus").into_any_element(),
                numeric_pill(ed, NumericId::TrackPan, CommandArg::Track(id.clone()), format!("mix-pan-{id}"), true, cx).into_any_element(),
                div().h(px(22.0)).flex_none().child(pan_control(entity.clone(), id.clone(), header.pan_permille)).into_any_element(),
                div().flex_1().min_h(px(96.0)).flex().gap(px(4.0))
                    .child(div().flex_1().child(fader(entity.clone(), id.clone(), header.gain_millidecibels)))
                    .child(div().w(px(24.0)).h_full().child(ed.playback.anchor(crate::clock::Surface::Meter(index)))).into_any_element(),
                numeric_pill(ed, NumericId::TrackGainDb, CommandArg::Track(id.clone()), format!("mix-gain-{id}"), true, cx).into_any_element()])
        .child(
            div()
                .flex()
                .gap(px(4.0))
                .child(toggle_button(ed, ToggleTarget::TrackMute(id.clone()), "M", format!("mix-mute-{id}"), cx).flex_1())
                .child(
                    toggle_button(ed, ToggleTarget::TrackSolo(id.clone()), "S", format!("mix-solo-{id}"), cx)
                        .flex_1(),
                )
                .child(
                    toggle_button(ed, ToggleTarget::TrackAutomation(id.clone()), "A", format!("mix-auto-{id}"), cx)
                    .flex_1(),
                ),
        )
}

fn route_button(key: &'static str, label: &'static str, selected: bool) -> Button {
    crate::ui::adw::button(key, label).compact().selected(selected)
}

/// The decibels beside a fader.
fn fader_scale(way: impl Fn(f64) -> f64, th: Theme) -> impl IntoElement {
    use crate::ui::adw::{FADER_AT, FADER_END};
    div().absolute().top(px(FADER_END)).bottom(px(FADER_END)).left_0().w(gpui::relative(FADER_AT))
        .children([("+6", 6.0), ("0", 0.0), ("−6", -6.0), ("−12", -12.0), ("−24", -24.0), ("−48", -48.0)].map(|(label, db)| {
            div().absolute().top(gpui::relative(way(db * 1000.0) as f32)).right(px(14.0)).mt(px(-6.0)).h(px(12.0))
                .flex().items_center().gap(px(4.0)).text_size(px(9.0)).line_height(px(12.0))
                .text_color(if db == 0.0 { th.text_secondary } else { th.text_tertiary })
                .child(label)
                .child(crate::ui::adw::tick(label, db == 0.0))
        }))
}

/// Fader/pan geometry is native; the compiled control owns every edit phase,
/// keyboard and assistive route. MixerDrag remains only an audio preview buffer.
fn mixer_scalar(editor: Entity<Editor>, track: Option<TrackId>, control: MixerControl, raw: i32) -> impl IntoElement {
    let pan = control == MixerControl::Pan;
    let value = raw as f64 / if pan { 10.0 } else { 1000.0 };
    let label = match (track.is_some(), pan) {
        (true, true) => "轨道声像", (true, false) => "轨道推子", (false, true) => "主声像", (false, false) => "主推子",
    };
    let mut spec = Spec::slider(value, if pan { -100.0 } else { -96.0 }, if pan { 100.0 } else { 6.0 }, label);
    spec.step = if pan { 1.0 } else { 0.5 };
    spec.fine_step = if pan { 0.1 } else { 0.1 };
    spec.default_value = 0.0;
    spec.preview_echo = true;
    spec.mixer_preview = true;
    let key = SharedString::from(format!("mixer-scalar-{:?}-{}", track, if pan { "pan" } else { "gain" }));
    let visual_editor = editor.clone();
    let valid_track = track.clone();
    scalar(editor, key, spec,
        move |sample, bounds, initial| {
            if pan {
                let delta = sample.total_delta.x / (f64::from(bounds.size.width) - 16.0).max(1.0) * 200.0;
                Sample { value: ((initial + delta) * 10.0).round() / 10.0,
                    fine: ((initial + delta * 0.1) * 10.0).round() / 10.0, jump: false }
            } else {
                let delta = -sample.total_delta.y / (f64::from(bounds.size.height) - 14.0).max(1.0);
                let origin = fader_pos((initial * 1000.0).round() as i32);
                Sample { value: fader_mdb(origin + delta) as f64 / 1000.0,
                    fine: fader_mdb(origin + delta * 0.25) as f64 / 1000.0, jump: false }
            }
        },
        move |display, _, _, cx| {
            use crate::ui::adw::{Shape, scale};
            if pan {
                let at = (display.value / 100.0 + 1.0) / 2.0;
                scale(Shape::Slider, at).fill(at, 0.5).state(display).into_any_element()
            } else {
                let way = |mdb: f64| 1.0 - fader_pos(mdb.round() as i32);
                let at = way(display.value * 1000.0);
                scale(Shape::Fader, at).fill(at, 1.0).state(display)
                    .child(fader_scale(way, visual_editor.read(cx).theme)).into_any_element()
            }
        },
        move |ed, event, _, cx| {
            let raw = (event.value * if pan { 10.0 } else { 1000.0 }).round() as i32;
            let owned = if let Some(track) = &track { ed.interaction.mixer_drag().is_some_and(|d| &d.track == track && d.control == control) }
                else { ed.interaction.master_drag().is_some_and(|d| d.control == control) };
            match event.kind {
                EventKind::Start => {
                    if let Some(track) = &track { ed.begin_mixer_drag(control, track, 0.0, event.value); }
                    else { ed.begin_master_drag(control, 0.0, event.value); }
                }
                EventKind::Preview | EventKind::Commit if owned => {
                    if track.is_some() {
                        ed.update_mixer_drag(|header| if pan { header.pan_permille = raw; } else { header.gain_millidecibels = raw; });
                        if event.kind == EventKind::Commit { ed.end_mixer_drag(cx); }
                    } else {
                        ed.update_master_drag(|settings| if pan { settings.pan_permille = raw; } else { settings.gain_millidecibels = raw; });
                        if event.kind == EventKind::Commit { ed.end_master_drag(cx); }
                    }
                }
                EventKind::Commit => {
                    if let Some(track) = &track { ed.edit_header(track, label, cx,
                        |header| if pan { header.pan_permille = raw; } else { header.gain_millidecibels = raw; }); }
                    else { ed.edit_master_bus(label, cx,
                        |settings| if pan { settings.pan_permille = raw; } else { settings.gain_millidecibels = raw; }); }
                }
                EventKind::Cancel if owned => {
                    if track.is_some() {
                        if matches!(ed.interaction, crate::editor::ActiveInteraction::MixerDrag(_)) {
                            ed.interaction = crate::editor::ActiveInteraction::None;
                        }
                    } else if matches!(ed.interaction, crate::editor::ActiveInteraction::MasterDrag(_)) {
                        ed.interaction = crate::editor::ActiveInteraction::None;
                    }
                    ed.sync_mixer();
                }
                _ => {},
            }
            cx.notify();
        }).valid_when(move |ed| {
            valid_track.as_ref().is_none_or(|track| ed.project().track(track).is_some())
                && ed.interaction.mixer_drag().is_none_or(|drag| valid_track.as_ref() == Some(&drag.track) && drag.control == control)
                && ed.interaction.master_drag().is_none_or(|drag| valid_track.is_none() && drag.control == control)
        })
}
fn pan_control(editor: Entity<Editor>, id: TrackId, pan: i32) -> impl IntoElement { mixer_scalar(editor, Some(id), MixerControl::Pan, pan) }
fn fader(editor: Entity<Editor>, id: TrackId, mdb: i32) -> impl IntoElement { mixer_scalar(editor, Some(id), MixerControl::Fader, mdb) }
fn master_pan_control(editor: Entity<Editor>, pan: i32) -> impl IntoElement { mixer_scalar(editor, None, MixerControl::Pan, pan) }
fn master_fader(editor: Entity<Editor>, mdb: i32) -> impl IntoElement { mixer_scalar(editor, None, MixerControl::Fader, mdb) }

#[cfg(test)]
mod pointer_boundary_tests {
    use super::*;
    use crate::native_test_support::{drag_to, press, release};
    use gpui::{AppContext, Render, TestAppContext, Window, WindowHandle, size};

    struct Harness { editor: Entity<Editor>, master: bool, control: MixerControl }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let ed = self.editor.read(cx);
            let track = ed.session.track.clone();
            let raw = if self.master {
                let settings = ed.master_bus();
                if self.control == MixerControl::Pan { settings.pan_permille } else { settings.gain_millidecibels }
            } else {
                let header = ed.interaction.mixer_drag().filter(|drag| drag.track == track)
                    .map(|drag| drag.header.clone()).unwrap_or_else(|| ed.project().track(&track).unwrap().header());
                if self.control == MixerControl::Pan { header.pan_permille } else { header.gain_millidecibels }
            };
            let control = match (self.master, self.control) {
                (false, MixerControl::Pan) => pan_control(self.editor.clone(), track, raw).into_any_element(),
                (false, MixerControl::Fader) => fader(self.editor.clone(), track, raw).into_any_element(),
                (true, MixerControl::Pan) => master_pan_control(self.editor.clone(), raw).into_any_element(),
                (true, MixerControl::Fader) => master_fader(self.editor.clone(), raw).into_any_element(),
            };
            div().size_full().child(div().w(px(140.0)).h(px(120.0)).child(control))
                .child(gpui::canvas(|_, _, _| {}, |_, _, window, _| {
                    window.on_mouse_event(|_: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Bubble { cx.stop_propagation(); }
                    });
                }).size(px(0.0)))
        }
    }
    fn open(cx: &mut TestAppContext, master: bool, control: MixerControl) -> WindowHandle<Harness> {
        let window = cx.open_window(size(px(320.0), px(200.0)), |window, cx| Harness {
            editor: cx.new(|cx| Editor::for_native_test(crate::native_test_support::instrument_project(), window, cx)), master, control,
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        window
    }
    fn scalar_key(host: &Harness, cx: &App) -> String {
        let ed = host.editor.read(cx);
        let track = (!host.master).then(|| ed.session.track.clone());
        let pan = host.control == MixerControl::Pan;
        format!("mixer-scalar-{:?}-{}", track, if pan { "pan" } else { "gain" })
    }
    fn snap(host: &Harness, window: &Window, cx: &App) -> crate::ui::scalar::TestScalarSnapshot {
        crate::ui::scalar::test_scalar_snapshot(window, &scalar_key(host, cx), cx)
            .expect("mounted production mixer scalar")
    }
    fn down(window: WindowHandle<Harness>, cx: &mut TestAppContext) {
        let bounds = window.update(cx, |host, window, cx| snap(host, window, cx).bounds).unwrap();
        assert!(bounds.size.width >= px(139.) && bounds.size.height >= px(119.), "canvas-only scalar root must fill the actual mixer control: {bounds:?}");
        press(window, bounds.center(), cx);
        window.update(cx, |host, window, cx| {
            assert_eq!(snap(host, window, cx).phase, "armed", "the compiled source owns press admission");
            let ed = host.editor.read(cx);
            assert!(if host.master { ed.interaction.master_drag().is_some() } else { ed.interaction.mixer_drag().is_some() });
            assert!(window.captured_hitbox().is_some());
        }).unwrap();
    }
    #[gpui::test]
    fn all_mixer_controls_discard_outside_motion_or_terminal_sample(cx: &mut TestAppContext) {
        for master in [false, true] { for control in [MixerControl::Pan, MixerControl::Fader] { for terminal in [false, true] {
            let window = open(cx, master, control);
            down(window, cx);
            drag_to(window, point(px(100.0), px(30.0)), false, cx);
            let outside = point(px(-20.0), px(60.0));
            if terminal { release(window, outside, false, cx); } else { drag_to(window, outside, false, cx); }
            window.update(cx, |_, window, _| assert!(window.captured_hitbox().is_none(), "outside motion cancels before a leave/up event")).unwrap();
            release(window, point(px(100.0), px(30.0)), false, cx);
            window.update(cx, |host, window, cx| {
                let ed = host.editor.read(cx);
                assert!(ed.interaction.mixer_drag().is_none() && ed.interaction.master_drag().is_none());
                let s = snap(host, window, cx);
                assert_eq!(s.phase, "idle");
                assert_eq!(s.value, 0.);
                assert_eq!(host.editor.read(cx).revision().get(), 0);
            }).unwrap();
        } } }
    }
    #[gpui::test]
    fn all_mixer_controls_commit_the_in_window_up_sample_outside_the_control(cx: &mut TestAppContext) {
        for master in [false, true] { for control in [MixerControl::Pan, MixerControl::Fader] {
            let window = open(cx, master, control);
            down(window, cx);
            release(window, point(px(240.0), px(170.0)), false, cx);
            window.update(cx, |host, window, cx| {
                assert_eq!(host.editor.read(cx).revision().get(), 1, "a stopped bubble cannot discard the valid terminal sample");
                assert_eq!(snap(host, window, cx).phase, "idle");
                let ed = host.editor.read(cx);
                let (gain, pan) = if host.master {
                    let master = ed.master_bus(); (master.gain_millidecibels, master.pan_permille)
                } else {
                    let track = ed.project().track(&ed.session.track).unwrap(); (track.gain_millidecibels, track.pan_permille)
                };
                assert_eq!(if control == MixerControl::Pan { pan } else { gain },
                    if control == MixerControl::Pan { 1000 } else { -96_000 }, "the in-window final sample reaches the domain boundary exactly once");
                assert!(ed.interaction.mixer_drag().is_none() && ed.interaction.master_drag().is_none());
                assert!(window.captured_hitbox().is_none());
            }).unwrap();
        } }
    }

    #[gpui::test]
    fn pan_previews_survive_quantized_repaint_and_commit_once(cx: &mut TestAppContext) {
        for master in [false, true] { for fine in [false, true] {
            let window = open(cx, master, MixerControl::Pan);
            down(window, cx);
            crate::native_test_support::frames(window, cx);
            for x in [80.0, 95.0] {
                window.update(cx, |_, window, cx| {
                    window.dispatch_event(gpui::PlatformInput::MouseMove(MouseMoveEvent {
                        position: point(px(x), px(60.0)), pressed_button: Some(MouseButton::Left),
                        modifiers: gpui::Modifiers { shift: fine, ..Default::default() }, ..Default::default()
                    }), cx);
                    cx.notify();
                }).unwrap();
                crate::native_test_support::frames(window, cx);
                window.update(cx, |host, window, cx| {
                    let s = snap(host, window, cx);
                    assert_eq!(s.phase, "dragging", "integer audio preview must remain the current gesture after repaint");
                    let ed = host.editor.read(cx);
                    let raw = if master { ed.interaction.master_drag().expect("master preview survives").settings.pan_permille }
                        else { ed.interaction.mixer_drag().expect("track preview survives").header.pan_permille };
                    assert_eq!(s.value, raw as f64 / 10.0);
                    assert_eq!(ed.revision().get(), 0, "preview does not write an undo step");
                }).unwrap();
            }
            window.update(cx, |_, window, cx| {
                window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
                    position: point(px(95.0), px(60.0)), button: MouseButton::Left,
                    modifiers: gpui::Modifiers { shift: fine, ..Default::default() }, ..Default::default()
                }), cx);
                assert!(window.captured_hitbox().is_none());
            }).unwrap();
            window.update(cx, |host, window, cx| {
                let ed = host.editor.read(cx);
                assert_eq!(ed.revision().get(), 1, "one completed drag creates one transaction");
                let raw = if master { crate::mix::MasterBusSettings::from_project(ed.project()).pan_permille }
                    else { ed.project().track(&ed.session.track).unwrap().header().pan_permille };
                assert_eq!(raw, if fine { 40 } else { 403 });
                assert!(ed.interaction.mixer_drag().is_none() && ed.interaction.master_drag().is_none());
                assert!(window.captured_hitbox().is_none());
                cx.notify();
            }).unwrap();
            crate::native_test_support::frames(window, cx);
            window.update(cx, |host, window, cx| {
                assert_eq!(snap(host, window, cx).phase, "idle");
                assert_eq!(host.editor.read(cx).revision().get(), 1);
            }).unwrap();
        } }
    }
}

#[cfg(test)]
mod collection_native_tests {
    use super::*;
    use gpui::{AppContext, Render, TestAppContext, Window, size};

    struct Harness { editor: Entity<Editor> }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = self.editor.clone();
            entity.update(cx, |ed, cx| mixer(ed, &entity, cx).into_any_element())
        }
    }
    #[gpui::test]
    fn mixer_collection_selects_reveals_and_opens_context_on_its_actual_horizontal_engine(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(620.), px(560.)), |window, cx| {
            let mut project = verdant_domain::Project::new_empty();
            project.tracks = (0..8).map(|index| verdant_domain::Track::new(&format!("Mixer {index}"), "teal")).collect();
            let editor = cx.new(|cx| Editor::for_native_test(project, window, cx));
            Harness { editor }
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        window.update(cx, |_, window, cx| {
            crate::ui::collection::test_collection_handle(window, "混音轨道", cx).unwrap().focus_self(window, cx);
        }).unwrap();
        cx.simulate_keystrokes(window.into(), "end");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, window, cx| {
            let ed = host.editor.read(cx);
            assert_eq!(ed.session.track, ed.project().tracks[7].id);
            let scroll = crate::ui::collection::test_collection_scroll(window, "混音轨道", cx).unwrap();
            assert!(scroll.offset().x < px(-100.));
        }).unwrap();
        cx.simulate_keystrokes(window.into(), "home");
        crate::native_test_support::frames(window, cx);
        cx.simulate_keystrokes(window.into(), "right");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, cx| {
            let ed = host.editor.read(cx);
            assert_eq!(ed.session.track, ed.project().tracks[1].id, "one native arrow selects exactly one source row");
        }).unwrap();
        cx.simulate_keystrokes(window.into(), "menu");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, _, cx| assert!(host.editor.read(cx).interaction.menu().is_some(), "source keyboard context uses the selected track")).unwrap();
    }
}

#[cfg(test)]
mod escape_route_tests {
    use super::*;
    use gpui::{AppContext, TestAppContext, size};

    #[gpui::test]
    fn native_editor_escape_cancels_mixer_contact_before_late_release(cx: &mut TestAppContext) {
        let mut previous_window: Option<gpui::WindowHandle<Editor>> = None;
        for (master, replace_capture) in [(false, false), (true, false), (false, true)] {
            let mut project = crate::native_test_support::instrument_project();
            project.tracks.truncate(1);
            let note = verdant_domain::Note::new(0, 480, 60);
            let selected = note.id.clone();
            project.tracks[0].notes.push(note);
            let window = cx.open_window(size(px(1300.0), px(900.0)), |window, cx| {
                let bindings = crate::shortcuts::bindings(cx);
                cx.bind_keys(bindings);
                let mut editor = Editor::for_native_test(project, window, cx);
                editor.session.selection.insert(selected.clone());
                editor.bottom = crate::editor::Bottom::Mixer;
                editor.needs_fit = false;
                editor
            });
            cx.update_window(window.into(), |_, window, _| window.activate_window()).unwrap();
            crate::native_test_support::frames(window, cx);
            let (key, initial_revision) = window.update(cx, |editor, _, _| {
                let track = (!master).then(|| editor.session.track.clone());
                (format!("mixer-scalar-{:?}-pan", track), editor.revision().get())
            }).unwrap();
            let (accepted, start) = cx.update_window(window.into(), |_, window, cx| {
                let s = crate::ui::scalar::test_scalar_snapshot(window, &key, cx).expect("one Mixer slider");
                let accepted = s.value;
                let start = s.bounds.center();
                (accepted, start)
            }).unwrap();
            crate::native_test_support::press(window, start, cx);
            crate::native_test_support::drag_to(window, start + point(px(22.0), px(0.0)), false, cx);
            cx.update_window(window.into(), |_, window, cx| {
                assert!(window.captured_hitbox().is_some());
                let s = crate::ui::scalar::test_scalar_snapshot(window, &key, cx).unwrap();
                assert_eq!(s.phase, "dragging");
                assert_ne!(s.value, accepted);
            }).unwrap();
            crate::native_test_support::frames(window, cx);
            let contact = window.update(cx, |editor, _, _| {
                assert!(editor.has_proto_pointer_contact());
                assert!(if master { editor.interaction.master_drag().is_some() } else { editor.interaction.mixer_drag().is_some() });
                assert_eq!(editor.revision().get(), initial_revision, "preview never writes the project");
                assert!(editor.session.selection.contains(&selected));
                editor.proto_pointer_contact.as_ref().and_then(std::rc::Weak::upgrade).unwrap()
            }).unwrap();
            if let Some(other) = previous_window {
                cx.update_window(other.into(), |_, window, cx| {
                    assert!(!contact.cancel_in_window(window, cx), "another window cannot cancel this contact");
                }).unwrap();
                assert!(contact.is_active());
                window.update(cx, |_, window, cx| {
                    assert_eq!(crate::ui::scalar::test_scalar_snapshot(window, &key, cx).unwrap().phase, "dragging");
                }).unwrap();
            }
            let replacement = replace_capture.then(|| cx.update_window(window.into(), |_, window, cx| {
                crate::host_pointer::OwnedPointerCapture::acquire(window.captured_hitbox().unwrap(), window, cx)
            }).unwrap());
            cx.simulate_keystrokes(window.into(), "escape");
            crate::native_test_support::frames(window, cx);
            cx.update_window(window.into(), |_, window, cx| {
                let s = crate::ui::scalar::test_scalar_snapshot(window, &key, cx).unwrap();
                assert_eq!(s.phase, "idle", "production Mixer Escape must cancel the authored interaction");
                assert_eq!(s.value, accepted);
                assert!(!contact.cancel_in_window(window, cx), "an idle contact does not claim another Escape");
                if let Some(replacement) = replacement {
                    assert!(replacement.is_current(window, cx), "cancel preserves a newer capture of the same hitbox");
                    replacement.release(window, cx);
                } else {
                    assert!(window.captured_hitbox().is_none(), "cancel releases its owned capture before MouseUp");
                }
                window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
                    position: start + point(px(22.0), px(0.0)), button: MouseButton::Left, ..Default::default()
                }), cx);
            }).unwrap();
            crate::native_test_support::frames(window, cx);
            window.update(cx, |editor, _, _| {
                assert!(editor.interaction.mixer_drag().is_none() && editor.interaction.master_drag().is_none());
                assert!(!editor.has_proto_pointer_contact());
                assert_eq!(editor.revision().get(), initial_revision, "Escape and late MouseUp cannot commit");
                assert!(editor.session.selection.contains(&selected), "cancelling a live contact preserves note selection");
            }).unwrap();
            cx.simulate_keystrokes(window.into(), "escape");
            window.update(cx, |editor, _, _| {
                assert!(editor.session.selection.is_empty(), "an inactive contact falls through to the existing Escape action");
            }).unwrap();
            previous_window = Some(window);
        }
    }
}

#[cfg(test)]
mod source_toggle_tests {
    use super::*;
    use gpui::{AppContext, Render, Subscription, TestAppContext, Window, size};

    struct Harness { editor: Entity<Editor>, target: ToggleTarget, _changed: Subscription }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let target = self.target.clone();
            self.editor.update(cx, |ed, cx| {
                toggle_button(ed, target, "Source mixer switch", "source-mixer-switch", cx)
                    .w(px(220.)).into_any_element()
            })
        }
    }
    fn click_source(window: &mut Window, cx: &mut App) {
        let bounds = crate::ui::test_press::bounds(window, "Source mixer switch", cx)
            .expect("production mixer switch");
        let pos = bounds.center();
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: pos, button: MouseButton::Left, click_count: 1, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: pos, button: MouseButton::Left, click_count: 1, ..Default::default()
        }), cx);
    }
    #[gpui::test]
    fn mixer_switches_accept_the_source_proposal_and_reject_retired_document_callbacks(cx: &mut TestAppContext) {
        for family in 0..5 {
            let window = cx.open_window(size(px(300.), px(160.)), |window, cx| {
                let editor = cx.new(|cx| Editor::for_native_test(verdant_domain::Project::new_empty(), window, cx));
                let track = editor.read(cx).session.track.clone();
                let target = match family { 0 => ToggleTarget::TrackMute(track), 1 => ToggleTarget::TrackSolo(track),
                    2 => ToggleTarget::TrackAutomation(track), 3 => ToggleTarget::MasterMute, _ => ToggleTarget::MasterAutomation };
                let changed = cx.observe(&editor, |_, _, cx| cx.notify());
                Harness { editor, target, _changed: changed }
            });
            window.update(cx, |_, window, _| window.activate_window()).unwrap();
            crate::native_test_support::frames(window, cx);
            window.update(cx, |host, window, cx| {
                assert_eq!(host.target.current(host.editor.read(cx)), Some(false));
                click_source(window, cx);
            }).unwrap();
            crate::native_test_support::frames(window, cx);
            let revision = window.update(cx, |host, window, cx| {
                assert_eq!(host.target.current(host.editor.read(cx)), Some(true), "source true reaches family {family}");
                let revision = host.editor.read(cx).revision().get();
                assert_eq!(revision, if family == 2 || family == 4 { 0 } else { 1 });
                host.editor.update(cx, |ed, _| ed.document_generation += 1);
                click_source(window, cx);
                revision
            }).unwrap();
            crate::native_test_support::frames(window, cx);
            window.update(cx, |host, _, cx| {
                assert_eq!(host.target.current(host.editor.read(cx)), Some(true), "old document response cannot write family {family}");
                assert_eq!(host.editor.read(cx).revision().get(), revision);
            }).unwrap();
            window.update(cx, |_, window, _| window.remove_window()).unwrap(); cx.run_until_parked();
        }
    }
}
