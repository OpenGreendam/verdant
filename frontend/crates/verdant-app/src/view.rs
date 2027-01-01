//! Application chrome and native DAW/SVS layout. Time-dependent LCD, meters and
//! playheads are retained child entities; this view paints editing state.

use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, IntoElement, Render, Role,
    SharedString, Stateful, StyleRefinement, WeakEntity, Window, div, prelude::*, px, svg,
};
use verdant_audio::{DeviceStatus, OutputKind, Transport};
use verdant_backend::adapter::NoteSupport;
use verdant_backend::params::{self, Param, Support};
use verdant_backend::Severity;
use verdant_domain::model::VibratoPreset;

use crate::assets::icon;
use crate::automation_lane::{AUTO_LANE_H, automation_curve_canvas, automation_header};
use crate::commands::{
    AppCommand, CommandArg as Arg, NumericId as Num, SelectId,
};
use crate::dialogs::{audio_clip_inspector_section, modal_dialog_layer};
use crate::menu::MenuItem;
use crate::disclosures::i18n::{self, Surface};
use crate::editor::{Bottom, Editor, LaneTool, Tool, WorkerStatus};
use crate::phoneme_lane::{PHONEME_LANE_H, timeline_phoneme_lane};
use crate::theme::Theme;
use crate::ui::adw::{Button, Edge, Edged as _, Variant};
use crate::ui::Activation;
use crate::ui::scroll;
use crate::ui_controls::{
    RightDockTab, SplitterKind, WidthClass,
    generated_select_button, horizontal_timeline_bar, icon_command_button,
    numeric_pill, route_short_name, select_button, selectable_command_button,
    splitter_bar,
};

fn select_parameter_lane(ed:&mut Editor,param:Param,window:&mut Window,cx:&mut Context<Editor>) {
    ed.cancel_edits(verdant_session::CancelReason::Escape,window,cx);ed.point_selection.clear();
    if let Some(slot)=ed.integrations.lanes.iter().position(|value|*value==param) {ed.integrations.active_panel=slot;}
    else {let slot=ed.integrations.active_panel.min(ed.integrations.lanes.len()-1);ed.integrations.lanes[slot]=param;}
    ed.param=param;cx.notify();
}

const RULER_H: f32 = 24.0;
const KEYS_W: f32 = 52.0;

struct DiagnosticRow<'a> {
    track: &'a verdant_domain::TrackId,
    diagnostic: &'a verdant_backend::Diagnostic,
    approximations: Option<usize>,
}

fn is_note_approximation(diagnostic: &verdant_backend::Diagnostic) -> bool {
    diagnostic.severity == Severity::Warning && diagnostic.code == "W_PHONEME_APPROXIMATION"
        && diagnostic.note_id.is_some()
}

/// Preserve source order within each severity. Count every diagnostic represented
/// by a visible row, including entries grouped after the row limit.
fn prioritized_diagnostics(
    plans: &[verdant_backend::PhrasePlan],
    limit: usize,
) -> (Vec<DiagnosticRow<'_>>, usize) {
    let mut visible = Vec::new();
    let mut omitted = plans.iter().map(|plan| plan.diagnostics.len()).sum::<usize>();
    'severity: for severity in [Severity::Error, Severity::Warning] {
        for plan in plans {
            let mut grouped = false;
            for diagnostic in plan.diagnostics.iter().filter(|d| d.severity == severity) {
                if visible.len() == limit {
                    break 'severity;
                }
                let approximations = if is_note_approximation(diagnostic) {
                    if grouped {
                        continue;
                    }
                    grouped = true;
                    Some(plan.diagnostics.iter().filter(|d| is_note_approximation(d)).count())
                } else {
                    None
                };
                omitted -= approximations.unwrap_or(1);
                visible.push(DiagnosticRow { track: &plan.track, diagnostic, approximations });
            }
        }
    }
    (visible, omitted)
}

fn device_status_text(status: DeviceStatus) -> String {
    match status {
        DeviceStatus::Starting => "正在初始化音频输出…".to_string(),
        DeviceStatus::Running(info) => match info.kind {
            OutputKind::Device { name, channels, format } => {
                format!("设备运行中 · {name} ({channels}ch {format})")
            }
            OutputKind::SilentClock { reason } => format!("静默时钟运行中 · {reason}"),
        },
        DeviceStatus::Recovering { device, attempt } => {
            format!("设备 {device} 断开，正在尝试第 {attempt} 次重连…")
        }
        DeviceStatus::Failed(err) => format!("设备故障 ({:?}) · {}", err.kind, err.message),
    }
}

/// Timeline layout and drawing, cached independently of the surrounding controls.
pub struct StaticEditor {
    editor: WeakEntity<Editor>,
}

impl StaticEditor {
    pub fn new(editor: WeakEntity<Editor>, cx: &mut Context<Self>) -> Self {
        if let Some(owner) = editor.upgrade() {
            cx.observe(&owner, |_, _, cx| cx.notify()).detach();
        }
        Self { editor }
    }
}

impl Render for StaticEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(editor) = self.editor.upgrade() else {
            return div().into_any_element();
        };
        editor.update(cx, |ed, cx| ed.bottom_content(window, cx))
    }
}

#[derive(Clone, Copy)]
enum ChromePane {
    ControlBar,
    PropertyDock,
    Arrangement,
}

struct ChromeView {
    editor: WeakEntity<Editor>,
    pane: ChromePane,
}

impl Render for ChromeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(editor) = self.editor.upgrade() else { return div().into_any_element() };
        editor.update(cx, |ed, cx| match self.pane {
            ChromePane::ControlBar => ed.control_bar(cx).into_any_element(),
            ChromePane::PropertyDock => ed.right_synthv_dock(cx).into_any_element(),
            ChromePane::Arrangement => ed.arrangement_content(cx),
        })
    }
}

pub(crate) struct ChromeViews {
    control_bar: Entity<ChromeView>,
    property_dock: Entity<ChromeView>,
    arrangement: Entity<ChromeView>,
}

impl ChromeViews {
    pub(crate) fn new(editor: WeakEntity<Editor>, cx: &mut Context<Editor>) -> Self {
        let mut view = |pane| cx.new(|cx: &mut Context<ChromeView>| {
            if let Some(owner) = editor.upgrade() {
                cx.observe(&owner, |_, _, cx| cx.notify()).detach();
            }
            ChromeView { editor: editor.clone(), pane }
        });
        Self {
            control_bar: view(ChromePane::ControlBar),
            property_dock: view(ChromePane::PropertyDock),
            arrangement: view(ChromePane::Arrangement),
        }
    }

    pub(crate) fn invalidate_arrangement(&self, cx: &mut Context<Editor>) {
        self.arrangement.update(cx, |_, cx| cx.notify());
    }
}

fn cached_view<V: Render>(view: &Entity<V>, style: StyleRefinement, a11y: bool) -> AnyElement {
    if a11y { view.clone().into_any_element() } else { view.clone().cached(style).into_any_element() }
}


fn toggle(id: &'static str, icon: &'static str, name: &'static str, active: bool) -> crate::ui::adw::Button {
    crate::ui::adw::icon_button(id, icon, name).compact().variant(Variant::Segment).selected(active)
}

pub fn command_button(
    ed: &Editor,
    cmd: AppCommand,
    label: impl Into<SharedString>,
    key: impl Into<gpui::ElementId>,
    cx: &mut Context<Editor>,
) -> Button {
    selectable_command_button(ed, cmd, label, key, None, cx)
}

fn command_icon(
    ed: &Editor,
    cmd: AppCommand,
    name: &'static str,
    label: impl Into<SharedString>,
    key: &'static str,
    active: Option<bool>,
    cx: &mut Context<Editor>,
) -> Button {
    crate::ui_controls::bind_command_action(ed, cmd, crate::ui::adw::icon_button(key, name, label).compact(), active, cx)
}

pub fn numeric_field(ed: &Editor, id: Num, arg: Arg, key: impl Into<SharedString>, cx: &mut Context<Editor>) -> Stateful<Div> {
    numeric_pill(ed, id, arg, key, false, cx)
}

/// The 46 px top bar every pane shares, so pane dividers line up.
pub(crate) const PANE_HEADER_H: f32 = 46.0;

pub(crate) fn pane_header(id: &'static str) -> crate::ui::adw::Surface {
    crate::ui::adw::bar(id, false).h(px(PANE_HEADER_H)).w_full().min_w_0().inset(0., 8., 0., 8.).line(6.)
}

/// libadwaita preferences group (AdwPreferencesGroup): a heading over a
/// boxed list. Each child becomes a row of the rounded card, with a hairline
/// between rows. Builder methods mirror `Div`, so call sites read the same.
pub(crate) struct Group {
    title: SharedString,
    /// Each row and whether it is flush (draws its own full-width padding,
    /// like an AdwComboRow) instead of being padded by the card.
    rows: Vec<(AnyElement, bool)>,
    th: Theme,
}

pub(crate) fn section(title: &str, th: Theme) -> Group {
    Group { title: title.to_string().into(), rows: Vec::new(), th }
}

impl Group {
    pub(crate) fn child(mut self, row: impl IntoElement) -> Self {
        self.rows.push((row.into_any_element(), false));
        self
    }
    /// A full-width row that pads itself, so its leading icon lines up with
    /// the content of the padded rows around it.
    pub(crate) fn flush_child(mut self, row: impl IntoElement) -> Self {
        self.rows.push((row.into_any_element(), true));
        self
    }
}

impl IntoElement for Group {
    type Element = AnyElement;
    fn into_element(self) -> Self::Element {
        let th = self.th;
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .mx(px(12.0))
            .mt(px(18.0))
            // The heading starts on the card's edge (AdwPreferencesGroup).
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(th.text).child(self.title))
            .child(crate::ui::adw::card("group", 0.0)
                .children(self.rows.into_iter().enumerate().map(|(i, (row, flush))| {
                    div().min_h(px(50.0)).flex().flex_col().justify_center().gap(px(8.0))
                        .when(!flush, |d| d.px(px(12.0)).py(px(8.0)))
                        .child(row)
                        .when(i > 0, |d| d.edge(("group-line", i), Edge::Top))
                })))
            .into_any_element()
    }
}

/// AdwActionRow: title on the left, value (dimmed) on the right.
fn row(name: &str, value: impl Into<SharedString>, th: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .text_sm()
        .child(div().flex_1().min_w_0().truncate().text_color(th.text).child(name.to_string()))
        .child(div().max_w(px(150.0)).flex_none().truncate().text_color(th.text_secondary).child(value.into()))
}

/// AdwSwitchRow: title (and optional subtitle) with a switch; the whole row toggles.
pub(crate) fn switch_row(ed: &Editor, cmd: AppCommand, key: &'static str, title: &str, subtitle: Option<String>, on: bool, cx: &mut Context<Editor>) -> Button {
    let th = ed.theme;
    let on = ed.source_command_selection(&cmd).unwrap_or(on);
    let row = crate::ui::adw::bare(key, title.to_string())
        .fill()
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_sm().text_color(th.text).child(title.to_string()))
            .children(subtitle.map(|s| div().text_xs().text_color(th.text_secondary).child(s))))
        .child(crate::ui::adw::switch(on));
    crate::ui_controls::bind_command_action(ed, cmd, row, Some(on), cx)
}

fn support_text(support: Support) -> String {
    match support {
        Support::Synthesis(s) | Support::PostProcess(s) => s.to_string(),
        Support::Unsupported(s) => format!("当前路线不可渲染：{s}（数据仍会保留）"),
    }
}

/// The width of the tabs at the right of a phone that lies on its side.
/// The tools over a page of a phone: a control of 38 with the same space all around.
const PHONE_TOOLS_H: f32 = 52.0;
const NAV_RAIL_WIDTH: f32 = 72.0;
/// The parameter lane of a phone on its side, where the notes must stay in view above it.
const SIDE_LANE_H: f32 = 84.0;

/// Where the tabs of the main views are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Switcher {
    TitleBar,
    BottomBar,
    Rail,
}

impl Editor {
    fn control_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.theme;
        let class = self.width_class;
        let (medium_up, phone) = (class >= WidthClass::Medium, class == WidthClass::Phone);
        let chrome = self.window_chrome;
        let bar_h = self.bar_height();
        let captions = crate::window_chrome::caption_buttons(chrome, bar_h, th, cx);
        let playing = self.audio.transport() == Transport::Playing;
        let pb = self.playback_settings();
        let recording = self.integrations.recording.is_some();
        let total = self.scheduler.wanted().len();
        let ready = self.scheduler.summary().get("ready").copied().unwrap_or(0);
        let errors = self.plans.iter().flat_map(|p| &p.diagnostics).filter(|d| d.severity == Severity::Error).count();
        let voice = match (&self.worker_status, self.scheduler.capabilities.as_ref()) {
            (_, Some(c)) if c.test_double => "协议测试替身 · 非声库".to_string(),
            (_, Some(c)) => self.active_track()
                .and_then(|track| verdant_backend::adapter::desktop_voice(self.project(), track, c).ok().flatten())
                .map(|(_, voice)| voice.display_name.clone())
                .unwrap_or_else(|| "尚无已校验的桌面声库".into()),
            (WorkerStatus::Exited(s), _) => format!("后端已退出：{s}"),
            (WorkerStatus::SpawnFailed(s), _) => format!("后端无法启动：{s}"),
            _ => "正在连接后端…".into(),
        };
        let subtitle = match self.scheduler.active() {
            Some(job) => format!("渲染中 · {} ({ready}/{total})", job.display_state()),
            None if total > 0 && ready < total => format!("{voice} · {ready}/{total} 就绪"),
            None => voice.clone(),
        };
        let (runtime_label, runtime_color) = if self.scheduler.active().is_some() {
            ("渲染中".to_string(), th.accent)
        } else if errors > 0 {
            (format!("{errors} 处错误"), th.error)
        } else if matches!(self.worker_status, WorkerStatus::Exited(_) | WorkerStatus::SpawnFailed(_)) {
            ("后端离线".to_string(), th.error)
        } else if self.scheduler.capabilities.as_ref().is_some_and(|c| c.test_double) {
            ("测试替身".to_string(), th.warning)
        } else if voice.starts_with("尚无") || voice.starts_with("正在连接") {
            ("未就绪".to_string(), th.warning)
        } else {
            ("就绪".to_string(), th.success)
        };

        // Window title (AdwWindowTitle): the project, and render state as subtitle.
        let title = self.project_path.as_ref()
            .and_then(|p| p.file_stem()).map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "未命名工程".into());
        let dirty = self.store().is_dirty();
        let window_title = crate::ui::adw::bare("window-title", "渲染状态与声库").min_w_0().max_w(px(220.0)).flex_shrink(1.0)
            .child(div().flex().flex_col().items_center().justify_center().min_w_0()
            .child(div().max_w_full().truncate().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(th.text)
                .child(if dirty { format!("• {title}") } else { title }))
            // The chip beside the LCD tells of errors; this line says who sings.
            .child(div().max_w_full().truncate().text_xs().text_color(th.text_secondary).child(subtitle)))
            .on_click(cx.listener(|ed, _, _, cx| ed.open_right_dock(RightDockTab::RenderInserts, cx)));
        let corners = crate::window_chrome::corner_radii(chrome);

        let side = self.on_side;
        let undo = command_icon(self, AppCommand::Undo, "undo-2", format!("撤销 ({})", crate::shortcuts::platform_keys("Ctrl+Z")), "undo", None, cx);
        let redo = command_icon(self, AppCommand::Redo, "redo-2", format!("重做 ({})", crate::shortcuts::platform_keys("Ctrl+Shift+Z")), "redo", None, cx);
        let (first, last) = if side { (None, Some([undo, redo])) } else { (Some([undo, redo]), None) };
        let menu = crate::ui::adw::icon_button("primary-menu", "menu", "主菜单").compact()
            .on_click(cx.listener(move |ed, ev: &Activation, w, cx| {
                ed.main_menu(ev.position(), w, cx)
            }));
        let (menu_first, menu_last) = if side { (Some(menu), None) } else { (None, Some(menu)) };
        let switches = |ed: &Self, cx: &mut Context<Self>| [
            command_icon(ed, AppCommand::ToggleLoop, "repeat", "循环播放", "transport-loop", Some(pb.looping), cx),
            command_icon(ed, AppCommand::ToggleMetronome, "metronome", "节拍器", "transport-click", Some(pb.metronome), cx),
        ];
        let dock = |ed: &Self, cx: &mut Context<Self>| command_icon(ed, AppCommand::ToggleRightDock, "panel-right", "右侧面板", "right-dock-toggle", Some(ed.right_dock_visible()), cx);
        let lcd = || self.playback.anchor(crate::clock::Surface::Lcd);

        let leading = if chrome.leading_inset() > 0.0 { chrome.leading_inset() } else { 6.0 };
        crate::ui::adw::header("header-bar", false)
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .corners(gpui::Corners { top_left: corners.top_left, top_right: corners.top_right, ..Default::default() })
            .h(px(bar_h))
            .line(6.)
            .inset(0., if captions.is_some() { 0. } else { 6. }, 0., leading as f32)
            // Start: views, history, title.
            .when(!phone, |bar| bar.child(self.view_switcher(Switcher::TitleBar, cx)))
            .children(first.into_iter().flatten())
            .children(menu_first)
            .when(medium_up, |bar| bar.child(crate::window_chrome::drag_region("titlebar-drag-title-l", chrome, cx).max_w(px(24.0))).child(window_title))
            // Empty header stretches move the window.
            .when(!phone, |bar| bar.child(crate::window_chrome::drag_region("titlebar-drag-left", chrome, cx)))
            // Centre: transport as one linked group, then the LCD. The short bar of a phone keeps
            // the ground of a group for a choice, so the transport and the clock have none.
            .when(side, |bar| bar.child(div().w(px(6.0)).flex_none()))
            .when(phone && !side, |bar| bar.child(div().flex_1()))
            .child(crate::ui::adw::linked("transport").plain(phone)
            .when(!phone || side, |bar| bar.child(command_icon(self, AppCommand::GoToStart, "skip-back", "回到开头", "go-start", None, cx)))
            .child(command_icon(self, AppCommand::TogglePlay, if playing { "pause" } else { "play" }, "播放 / 暂停 (Space)", "play", Some(playing), cx))
            .when(!phone, |bar| bar.child(command_icon(self, AppCommand::Stop, "square", "停止", "stop", None, cx)))
            .when(!phone || side, |bar| bar.child(
                crate::ui::adw::icon_button("transport-record", "circle-dot", if recording { "完成并提交 MIDI 录音" } else { "选择 MIDI 输入开始录音" })
                    .compact()
                    .selected(recording)
                    .map(|button| if recording { button.variant(Variant::Destructive) } else { button.tint(th.error) })
                    .on_click(cx.listener(move |ed, _, w, cx| {
                        use crate::editor::integrations::IntegrationAction as I;
                        let act = if recording { I::FinishRecording } else { I::MidiPorts };
                        ed.run_command(AppCommand::Integration(act), w, cx);
                    })),
            )))
            // The LCD keeps its full width until phones, where it takes the
            // space that is left and shows the position only.
            .when(!side, |bar| bar.child(div().h(px(36.0)).when(phone, |d| d.w(px(80.0)).flex_none()).when(!phone, |d| d.w(px(252.0)).flex_none())
                .child(lcd())))
            .when(phone && !side, |bar| bar.child(div().flex_1()))
            .when(!phone, |bar| bar.children(switches(self, cx)))
            .when(!phone, |bar| bar.child(crate::window_chrome::drag_region("titlebar-drag-right", chrome, cx)))
            .when(medium_up, |bar| bar.child(
                crate::ui::adw::button("runtime-status", runtime_label).compact()
                    .leading(crate::ui::adw::dot("runtime-tone", runtime_color).mark())
                    .tooltip("渲染状态与声库")
                    .on_click(cx.listener(|ed, _, _, cx| ed.open_right_dock(RightDockTab::RenderInserts, cx)))))
            // End: render (badge carries errors), primary menu, dock.
            .when(!phone, |bar| bar.child(command_icon(self, AppCommand::RenderNow, "audio-waveform", "立即渲染", "render", Some(self.scheduler.active().is_some()), cx)
                .relative()
                .when(errors > 0 && !medium_up, |d| d.aria_label(format!("立即渲染（{errors} 处错误）")).child(
                    crate::ui::adw::dot("render-errors", th.error).mark().absolute().top(px(4.0)).right(px(4.0))))))
            .children(menu_last)
            // A phone on its side has one bar: the tools of the page stand in it.
            .when(side, |bar| bar
                .child(div().h(px(36.0)).w(px(84.0)).flex_none().child(lcd()))
                .child(div().flex_1().min_w_0().h_full().mx(px(6.0)).children(self.page_tools(cx)))
                .children(last.into_iter().flatten()))
            .child(dock(self, cx))
            .children(captions)
            .when(th.pride, |bar| bar.relative().child(
                // Paint only: no hitbox, layout space, label or event handler.
                gpui::canvas(|_, _, _| (), |bounds, (), window, _| {
                    let colors = [0xe40303, 0xff8c00, 0xffed00, 0x008026, 0x004dff, 0x750787];
                    let width = bounds.size.width / colors.len() as f32;
                    for (index, color) in colors.into_iter().enumerate() {
                        let left = width * index as f32;
                        let right = if index == colors.len() - 1 { bounds.size.width } else { width * (index + 1) as f32 };
                        window.paint_quad(gpui::fill(gpui::Bounds::new(
                            gpui::point(bounds.origin.x + left, bounds.origin.y),
                            gpui::size(right - left, bounds.size.height),
                        ), gpui::rgb(color)));
                    }
                }).absolute().top_0().left_0().w_full().h(px(2.0)),
            ))
    }

    /// The main views: a linked group in the title bar (AdwViewSwitcher), or in
    /// narrow windows labelled tabs along the bottom (AdwViewSwitcherBar). On a phone that lies on
    /// its side they stand at the right, where they take no height from the page.
    fn view_switcher(&self, place: Switcher, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let (bar, rail) = (place != Switcher::TitleBar, place == Switcher::Rail);
        /// The title bar names what the lower pane shows. A phone shows one thing at a time, so the
        /// tracks are one of them, and the note table waits in the menu.
        const PHONE: [(&str, &str, &str, &str, Bottom); 4] = [
            ("tracks-toggle", "layers", "轨道", "轨道", Bottom::Hidden),
            ("editor-toggle", "piano", "卷帘", "钢琴卷帘 (E)", Bottom::Editor),
            ("mixer-toggle", "sliders-vertical", "混音", "混音器 (X)", Bottom::Mixer),
            ("devices-toggle", "sliders-horizontal", "效果器", "效果器链", Bottom::Devices),
        ];
        const DESKTOP: [(&str, &str, &str, &str, Bottom); 4] = [
            ("editor-toggle", "piano", "卷帘", "钢琴卷帘 (E)", Bottom::Editor),
            ("mixer-toggle", "sliders-vertical", "混音", "混音器 (X)", Bottom::Mixer),
            ("table-toggle", "keyboard", "音符表", "音符表 (T)", Bottom::Table),
            ("devices-toggle", "sliders-horizontal", "效果器", "效果器链", Bottom::Devices),
        ];
        let th = self.theme;
        let views = if bar { PHONE } else { DESKTOP };
        let tabs = views.into_iter().enumerate().map(|(index, (id, glyph, short, name, view))| {
            let active = self.bottom == view;
            let editor = cx.entity();
            let tab = if bar {
                crate::ui::adw::bare(id, name).tile().variant(Variant::Bare).fill().selected(active).flex_1().when(rail, |tab| tab.w_full())
                    .child(div().w_full().flex().flex_col().items_center().gap(px(3.0))
                        .child(svg().path(icon(glyph)).size(px(18.0)).text_color(if active { th.text } else { th.text_secondary }))
                        .child(div().text_xs().text_color(if active { th.text } else { th.text_secondary }).child(short)))
            } else {
                toggle(id, glyph, name, active)
            };
            tab.role(Role::Tab)
                .navigation(index, views.len(), move |index, window, cx| {
                    editor.update(cx, |ed, cx| ed.show_bottom(views[index].4, window, cx));
                })
                .on_click(cx.listener(move |ed, _, w, cx| ed.show_bottom(view, w, cx)))
        }).collect::<Vec<_>>();
        let chosen = views.iter().position(|view| view.4 == self.bottom);
        let place = if rail {
            div().h_full().w(px(NAV_RAIL_WIDTH)).flex_none().flex().flex_col().justify_center().p(px(4.0))
                .bg(th.headerbar).border_l_1().border_color(th.shade)
                .rounded_br(crate::window_chrome::bottom_corners(self.window_chrome).bottom_right)
                .child(div().relative().w_full().h(px(views.len() as f32 * 62.0)).max_h_full().flex().flex_col()
                    .children(chosen.map(|index| crate::ui::sheet::indicator(index, views.len(), true)))
                    .children(tabs))
        } else if bar {
            div().child(crate::ui::adw::header("view-bar", true).w_full().inset(4., 6., 4., 6.)
                .corners(crate::window_chrome::bottom_corners(self.window_chrome))
                .child(div().relative().w_full().flex()
                    .children(chosen.map(|index| crate::ui::sheet::indicator(index, views.len(), false)))
                    .children(tabs))).w_full().flex_none()
        } else {
            div().flex_none().child(crate::ui::adw::linked("views").children(tabs))
        };
        place.id("view-switcher").role(Role::TabList).aria_label("主要编辑视图")
    }

    /// The current track's voice and language, below the selection in the 属性 panel. Its level,
    /// pan, mute and solo are in the mixer and in the track header.
    fn track_sections(&self, project: &verdant_domain::Project, track: &verdant_domain::Track, cx: &mut Context<Self>) -> Div {
        let th = self.theme;
        let caps = self.scheduler.capabilities.as_ref();
        let rename_id = track.id.clone();

        let instrument = track.instrument().map(|spec| (
            spec.get("name").and_then(serde_json::Value::as_str).unwrap_or("乐器").to_string(),
            spec.get("preset").and_then(serde_json::Value::as_str).filter(|p| !p.is_empty()).map(str::to_string)
                .unwrap_or_else(|| match spec.get("format").and_then(serde_json::Value::as_str) { Some("builtin") | None => "自定义".into(), Some(f) => f.to_uppercase() })));
        let mut track_section = section(if instrument.is_some() { "乐器" } else { "声库与语言" }, th)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(crate::ui::adw::dot("inspector-track", th.track(track.color.as_deref())))
                    .child(div().flex_1().text_sm().font_weight(FontWeight::SEMIBOLD).truncate().child(track.name.clone()))
                    .child(
                        crate::ui::adw::button("insp-rename-track", "重命名")
                            .on_click(cx.listener(move |ed, _, w, cx| {
                                ed.run_command(AppCommand::RenameTrack(Some(rename_id.clone())), w, cx);
                            })),
                    ),
            );
        if let Some((name, preset)) = &instrument {
            track_section = track_section.child(row(name, preset.clone(), th))
                .child(crate::ui::adw::button("insp-open-instrument", "编辑乐器")
                    .on_click(cx.listener(|ed, _, w, cx| {
                        let track = ed.session.track.clone();
                        ed.show_bottom(Bottom::Devices, w, cx);
                        ed.open_builtin_instrument_editor(&track, cx);
                    })));
        } else {
            track_section = track_section.flush_child(self.singer_language_controls(cx));
        }

        if let Some((_, voice)) = caps.filter(|_| instrument.is_none()).and_then(|c| verdant_backend::adapter::desktop_voice(project, track, c).ok().flatten()) {
            track_section = track_section.child(row("当前声源", voice.display_name.clone(), th));
        }

        div().flex().flex_col().child(track_section)
    }

    /// Synthesizer V Studio-style right dock: a vertical bar of panel buttons
    /// at the window edge; each open panel becomes a column, and panels opened
    /// later stack further to the left.
    fn right_synthv_dock(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.theme;
        let project = self.store().snapshot();
        if project.track(&self.session.track).is_none() {
            return div().into_any_element();
        }
        let errors = self.plans.iter().flat_map(|p| &p.diagnostics).filter(|d| d.severity == Severity::Error).count();
        if self.width_class == WidthClass::Phone { return self.property_sheet(&project, cx); }
        let rail = div()
            .id("dock-panels").role(Role::Toolbar).aria_label("面板")
            .w(px(crate::ui_controls::PANEL_RAIL_WIDTH)).h_full().flex_none()
            .flex().flex_col().items_center().gap(px(4.0)).py(px(8.0))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|ed, _, window, _| {
                if ed.interaction.lyric().is_some() { window.prevent_default(); }
            }))
            .children(RightDockTab::ORDER.into_iter().map(|tab| {
                let open = self.layout.panel_open(tab);
                let color = if open { th.text } else { th.text_secondary };
                crate::ui::adw::bare(SharedString::from(format!("dock-panel-{tab:?}")), format!("{}面板", tab.label()))
                    .tile()
                    .role(Role::Switch)
                    .selected(open)
                    .child(div().flex().flex_col().items_center().gap(px(3.0))
                        .child(div().relative()
                            .child(svg().path(icon(tab.icon())).size(px(16.0)).text_color(color))
                            .when(tab == RightDockTab::RenderInserts && errors > 0, |d| d.child(
                                crate::ui::adw::dot("dock-errors", th.error).mark().absolute().top(px(-2.0)).right(px(-6.0)))))
                        .child(div().text_xs().text_color(color).child(tab.label())))
                    .on_click(cx.listener(move |ed, _, _, cx| ed.toggle_right_panel(tab, cx)))
            }))
            .edge("rail-line", Edge::Left);

        let open = self.layout.right_panel_order.into_iter().rev().filter(|tab| self.layout.panel_open(*tab));
        let mut viewport = scroll::viewport("right-dock-scroll", "右侧面板", crate::ui::scroll::ScrollAxis::Horizontal)
            .flex().flex_1().min_w_0().h_full();
        if let Some(index) = open.clone().position(|tab| tab == self.layout.right_dock_tab) {
            viewport = viewport.reveal_item(index, format!("{:?}", self.layout.right_dock_tab));
        }
        let columns = open.map(|tab| {
            let content = self.panel_content(tab, &project, cx);
            div().w(px(self.layout.right_dock_width.min(self.dock_column_max))).h_full().flex_none().flex().flex_col()
                .child(div().h(px(46.0)).flex_none().pl(px(12.0)).pr(px(4.0)).flex().items_center().gap(px(8.0))
                    .edge(SharedString::from(format!("panel-title-line-{tab:?}")), Edge::Bottom)
                    .child(div().flex_1().text_sm().font_weight(FontWeight::SEMIBOLD).child(tab.label()))
                    .child(crate::ui::adw::icon_button(SharedString::from(format!("close-panel-{tab:?}")), "x", format!("关闭{}面板", tab.label())).compact()
                        .on_click(cx.listener(move |ed, _, _, cx| ed.toggle_right_panel(tab, cx)))))
                .child(scroll::viewport(SharedString::from(format!("right-panel-scroll-{tab:?}")), format!("{}面板", tab.label()), crate::ui::scroll::ScrollAxis::Vertical)
                    .flex_1().min_h_0().child(div().pb(px(18.0)).child(content)))
                .edge(SharedString::from(format!("panel-line-{tab:?}")), Edge::Left)
        });

        crate::ui::adw::pane("right-property-dock")
            .corners(crate::window_chrome::pane_corners(self.window_chrome, false))
            .size_full()
            .fill()
            .when(self.layout.right_panels != 0, |d| d.child(viewport.children(columns)))
            .child(rail)
            .into_any_element()
    }

    fn panel_content(&self, tab: RightDockTab, project: &verdant_domain::Project, cx: &mut Context<Self>) -> AnyElement {
        match tab {
            RightDockTab::VoiceTimbre => self.right_dock_properties_panel(project, cx).into_any_element(),
            RightDockTab::RenderInserts => self.right_dock_render_tab(project, cx).into_any_element(),
            RightDockTab::Dictionary => self.right_dock_dictionary_tab(project, cx).into_any_element(),
            RightDockTab::HistorySystem => self.right_dock_settings_tab(cx).into_any_element(),
        }
    }

    /// The panels on a phone: one at a time, under a row of tabs.
    fn property_sheet(&self, project: &verdant_domain::Project, cx: &mut Context<Self>) -> AnyElement {
        const TABS: [RightDockTab; 4] = RightDockTab::ORDER;
        let th = self.theme;
        let shown = self.layout.right_dock_tab;
        let index = TABS.iter().position(|tab| *tab == shown).unwrap_or(0);
        let tabs = TABS.into_iter().enumerate().map(|(index, tab)| {
            let editor = cx.entity();
            let on = tab == shown;
            crate::ui::adw::bare(SharedString::from(format!("sheet-tab-{tab:?}")), tab.label())
                .fill().role(Role::Tab).selected(on).flex_1().h(px(34.0))
                .child(div().w_full().text_sm().text_center().font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(if on { th.text } else { th.text_secondary }).child(tab.label()))
                .navigation(index, TABS.len(), move |index, _, cx| editor.update(cx, |ed, cx| ed.open_right_dock(TABS[index], cx)))
                .on_click(cx.listener(move |ed, _, _, cx| ed.open_right_dock(tab, cx)))
        }).collect::<Vec<_>>();
        div().size_full().flex().flex_col()
            // A sheet from the side has no handle above the tabs.
            .child(div().px(px(10.0)).pb(px(8.0)).when(self.on_side, |d| d.pt(px(8.0))).flex_none().edge("sheet-tabs-line", Edge::Bottom)
                .child(div().id("sheet-tabs").role(Role::TabList).aria_label("面板").relative().flex()
                    .child(crate::ui::sheet::indicator(index, TABS.len(), false)).children(tabs)))
            .child(scroll::viewport("property-sheet-scroll", format!("{}面板", shown.label()), crate::ui::scroll::ScrollAxis::Vertical)
                .flex_1().min_h_0().child(div().pb(px(18.0)).child(self.panel_content(shown, project, cx))))
            .into_any_element()
    }

    /// Properties of the current selection (notes or an audio clip). Shown
    /// at the top of the left inspector only while something is selected, so
    /// the inspector follows what the user is working on.
    fn selection_inspector(&self, track: &verdant_domain::Track, entity: Entity<Self>, cx: &mut Context<Self>) -> Option<Div> {
        if self.session.selection.is_empty() {
            return audio_clip_inspector_section(self, entity, cx);
        }
        let th = self.theme;
        let caps = self.scheduler.capabilities.as_ref();
        let mut notes = section("选中音符", th).child(row("当前选区", format!("{} 个音符", self.session.selection.len()), th));
        let first = self
            .session
            .selection
            .iter()
            .filter_map(|id| self.index.position(id).map(|i| (i, id)))
            .min_by_key(|(i, _)| *i)
            .and_then(|(_, id)| self.index.note(track, id));

        if let Some(note) = first {
            let id = note.id.clone();
            let state = match self.resolved_note_support(note) {
                Some(Ok(NoteSupport::VowelProxy { vowel })) => format!("显式元音代理 /{vowel}/"),
                Some(Ok(NoteSupport::Pinyin(token))) => format!("✓ 可渲染 · {} ({} + {})", token.label_token, token.initial, token.final_),
                Some(Ok(NoteSupport::Phonemes(p))) => format!(
                    "✓ {} · IPA /{}/ · {} 音素{}",
                    p.language,
                    verdant_backend::phonemes::format_canonical(&p.canonical, "ipa").unwrap_or_default(),
                    p.phones.len(),
                    if p.phones.iter().any(|phone| phone.support != "native") { " (近似)" } else { "" }
                ),
                Some(Err(d)) => d.message,
                _ => "等待后端能力声明".into(),
            };
            notes = notes
                .child(row("歌词", if note.lyric.is_empty() { "（空）".into() } else { note.lyric.clone() }, th))
                .child(row("当前读音", verdant_domain::sung_reading(&self.resolved_note(note).pronunciation), th))
                .child(
                    icon_command_button(self, AppCommand::EditLyric(id.clone()), "pencil", "编辑歌词", "edit-lyric", None, cx),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(if self.error_notes.contains(&id) { th.error } else { th.success })
                        .child(state),
                );

            let readings = verdant_domain::sung_readings(&note.lyric);
            if readings.len() > 1 {
                let lyric_base = note.lyric.clone();
                let cur_py = self.resolved_note(note).pronunciation.pinyin;
                notes = notes
                    .child(div().text_xs().text_color(th.text_secondary).child("多音字"))
                    .child(div().flex().flex_wrap().gap(px(4.0)).children(readings.into_iter().enumerate().map(|(ri, py)| {
                        let nid = id.clone();
                        let full = format!("{lyric_base}/{py}");
                        let sung = verdant_domain::without_tone(&py).to_string();
                        let active = verdant_domain::without_tone(&cur_py) == sung;
                        crate::ui::adw::button(SharedString::from(format!("insp-py-{ri}")), sung).selected(active).on_click(cx.listener(
                            move |ed, _, _, cx| {
                                ed.commit_lyric_text(&nid, &full, cx);
                            },
                        ))
                    })));
            }

            if note.pronunciation.alphabet.is_some() {
                notes = notes.child(
                    selectable_command_button(self, AppCommand::TogglePhonemeApproximation(id.clone()), if note.pronunciation.allow_approximation { "跨语言近似映射 · 已允许" } else { "允许跨语言近似映射" }, "phoneme-approximation", Some(note.pronunciation.allow_approximation), cx),
                );
            }
            if let Some(reading) = note.pronunciation.reading_provenance.as_ref().and_then(|value| value.get("reading")) {
                if let Some(original) = reading.get("original_input").and_then(|value| value.as_str()) {
                    notes = notes.child(row("假名来源", original.to_string(), th));
                }
            }

            for (kind, key) in [
                (Num::NotePitchSemitone, "note-pitch"),
                (Num::NoteDetuneCents, "note-detune"),
                (Num::NoteStartTick, "note-start"),
                (Num::NoteDurationTicks, "note-duration"),
            ] {
                notes = notes.child(numeric_field(self, kind, Arg::Note(id.clone()), key, cx));
            }

            if let Some(ns) = caps.and_then(|c| c.native_score.as_ref()) {
                notes = notes.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(div().text_xs().text_color(th.text_secondary).child("元音试音："))
                        .children(ns.english_vowel_proxies.iter().map(|v| {
                            let vowel = v.clone();
                            crate::ui::adw::button(SharedString::from(format!("vowel-{v}")), v.clone()).selected(note.pronunciation.pinyin == *v)
                            .on_click(cx.listener(move |ed, _, _, cx| ed.set_vowel(&vowel, cx)))
                        })),
                );
            }

            let vibrato_on = note.vibrato.is_some();
            let mut mod_sec = section("音高过渡与颤音包络", th)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(4.0))
                        .child(
                            crate::ui::adw::button("vibrato-off", "无颤音").selected(!vibrato_on)
                                .on_click(cx.listener(|ed, _, _, cx| ed.set_vibrato(None, cx))),
                        )
                        .children(VibratoPreset::ALL.into_iter().map(|preset| {
                            crate::ui::adw::button(SharedString::from(format!("insp-vib-{preset:?}")), preset.label())
                                .on_click(cx.listener(move |ed, _, _, cx| ed.apply_vibrato_preset(preset, cx)))
                        }))
                        .child(
                            crate::ui::adw::button("vibrato-envelope-modal", "包络…").icon("sliders-horizontal")
                                .on_click(cx.listener(|ed, _, w, cx| ed.open_vibrato_dialog(w, cx))),
                        ),
                );
            for (kind, key) in [
                (Num::VibratoDepthCents, "vibrato-depth"),
                (Num::VibratoRateHz, "vibrato-rate"),
                (Num::VibratoDelayPercent, "vibrato-delay"),
                (Num::PortamentoMs, "portamento"),
            ] {
                mod_sec = mod_sec.child(numeric_field(self, kind, Arg::None, key, cx));
            }
            let glide_status = match note.portamento_ms {
                None => "自动连音滑音（≤ 80 ms）".to_string(),
                Some(0) => "入音滑音已关闭 (0 ms)".to_string(),
                Some(ms) => format!("手动入音滑音：{ms} ms"),
            };
            mod_sec = mod_sec.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0))
                    .child(div().text_xs().text_color(th.text_secondary).child(glide_status))
                    .child(
                        crate::ui::adw::button("portamento-auto", "重置自动").selected(note.portamento_ms.is_none())
                            .on_click(cx.listener(|ed, _, _, cx| ed.set_portamento(None, cx))),
                    ),
            );

            let reset_velocity = id.clone();
            let mut phone_sec = section("音素时序分配", th)
                .child(numeric_field(self, Num::ConsonantVelocity, Arg::Note(id.clone()), "consonant-velocity", cx))
                .child(div().text_xs().text_color(th.text_secondary).child(
                    self.consonant_velocity_disabled_reason(note)
                        .unwrap_or("值越大拍前辅音越短，元音始终对拍。下方音素表为手工预算，实际变化见计划与波形；默认使用字典设置，未设置时为 64。")))
                .child(crate::ui::adw::button("consonant-velocity-reset", "恢复读音默认 VEL").selected(note.pronunciation.consonant_velocity.is_none())
                    .disabled(note.pronunciation.consonant_velocity.is_none())
                    .on_click(cx.listener(move |ed, _, _, cx| ed.set_consonant_velocity(&reset_velocity, None, cx))))
                .child(crate::lanes::phoneme_panel(self, entity.clone(), cx));
            if note.pronunciation.phoneme_durations_permille.is_some() {
                phone_sec = phone_sec.child(
                    command_button(self, AppCommand::ResetPhonemeDurations(id), "恢复默认音素时序", "reset-phonemes", cx),
                );
            }

            Some(div()
                .flex()
                .flex_col()
                .children(audio_clip_inspector_section(self, entity, cx))
                .child(notes)
                .child(mod_sec)
                .child(phone_sec))
        } else {
            Some(div().flex().flex_col().children(audio_clip_inspector_section(self, entity, cx)).child(notes))
        }
    }

    /// Selection properties, as in Synthesizer V's note properties panel.
    fn right_dock_properties_panel(&self, project: &verdant_domain::Project, cx: &mut Context<Self>) -> Div {
        let Some(track) = project.track(&self.session.track) else { return div() };
        // Selection first while there is one, then the track it belongs to.
        div().flex().flex_col()
            .children(self.selection_inspector(track, cx.entity(), cx))
            .child(self.track_sections(project, track, cx))
    }

    fn right_dock_dictionary_tab(&self, project: &verdant_domain::Project, cx: &mut Context<Self>) -> Div {
        use crate::editor::integrations::IntegrationAction as I;
        let th = self.theme;
        let settings = verdant_backend::phonemizer::settings_from_project(project).unwrap_or_default();
        let name = |id: &str| verdant_backend::phonemizer::capabilities().iter()
            .find(|entry| entry.id == id).map_or_else(|| id.to_string(), |entry| entry.name.to_string());
        fn command(action: I, cx: &mut Context<Editor>) -> impl Fn(&Activation, &mut Window, &mut gpui::App) + 'static {
            cx.listener(move |ed, _, window, cx| ed.run_command(AppCommand::Integration(action.clone()), window, cx))
        }
        // A press edits the entry, the icon at its end removes it.
        let entry = |id: String, text: String, detail: String, edit: I, remove: I, cx: &mut Context<Self>| {
            div().w_full().flex().items_center().pr(px(6.0))
                .child(crate::ui::adw::button(SharedString::from(id.clone()), text.clone()).row().flex_1().min_w_0()
                    .aria_label(format!("编辑 {text}，{detail}"))
                    .child(div().flex_none().text_xs().text_color(th.text_secondary).child(detail))
                    .on_click(command(edit, cx)))
                .child(crate::ui::adw::icon_button(SharedString::from(format!("{id}-remove")), "trash-2", format!("删除 {text}")).flat().compact()
                    .on_click(command(remove, cx)))
        };
        let add = |id: &'static str, text: &'static str, action: I, cx: &mut Context<Self>|
            crate::ui::adw::button(id, text).icon("plus").row().on_click(command(action, cx));

        let reader = section("读音器", th).flush_child(
            crate::ui::adw::button("dock-phonemizer-select", name(&settings.selected)).icon("languages").row().drops()
                .aria_label("默认读音器").on_click(command(I::Phonemizers, cx)));

        let meter = self.meter();
        let mut segments = section("分段读音", th);
        for (key, segment) in &settings.segments {
            let track = project.track(&segment.track).map_or("轨道", |track| track.name.as_str());
            let (from, to) = (meter.position_at(segment.start_tick), meter.position_at(segment.end_tick));
            segments = segments.flush_child(entry(format!("dock-seg-{key}"),
                format!("{track} · {}:{}–{}:{}", from.bar, from.beat, to.bar, to.beat), name(&segment.selected),
                I::EditSegment(key.clone()), I::RemoveSegment(key.clone()), cx));
        }
        segments = segments.flush_child(add("dock-add-segment", "为一段换用读音器…", I::AddSegment, cx));

        let mut words = section("词典", th);
        for (key, phrase) in settings.dictionary.phrases.iter().take(16) {
            words = words.flush_child(entry(format!("dock-dict-p-{key}"), phrase.lyrics.join(""), "词组".into(),
                I::EditDictionaryEntry(key.clone(), true), I::RemoveDictionaryEntry(key.clone(), true), cx));
        }
        for (key, _) in settings.dictionary.lyrics.iter().take(16) {
            words = words.flush_child(entry(format!("dock-dict-l-{key}"), key.clone(), "单字".into(),
                I::EditDictionaryEntry(key.clone(), false), I::RemoveDictionaryEntry(key.clone(), false), cx));
        }
        words = words.flush_child(add("dock-add-dict", "添加词条…", I::AddDictionaryEntry, cx));

        div().flex().flex_col().child(reader).child(segments).child(words)
    }

    fn right_dock_render_tab(&self, project: &verdant_domain::Project, cx: &mut Context<Self>) -> Div {
        let th = self.theme;
        let total = self.scheduler.wanted().len();
        let ready = self.scheduler.summary().get("ready").copied().unwrap_or(0);

        let mut diagnostics = section("渲染", th)
            .child(row("乐句", format!("{ready} / {total} 已就绪"), th))
            .flush_child(
                icon_command_button(self, AppCommand::RenderNow, "audio-waveform", "重新渲染全部", "dock-render-now", None, cx).row(),
            );

        let opening_vowel_is_late = self.plans.iter().filter_map(|plan| plan.phrases.first())
            .filter(|phrase| phrase.start_seconds == 0.0)
            .filter_map(|phrase| phrase.score.phoneme_timing.as_ref()?.notes.first())
            .any(|note| note.nucleus_delay_seconds > 0.0);
        if opening_vowel_is_late {
            diagnostics = diagnostics.child(
                crate::ui::adw::button("shift-one-bar", "为曲首辅音留一小节前奏（所有音符后移）")
                    .on_click(cx.listener(|ed, _, _, cx| ed.shift_notes_one_bar(cx))),
            );
        }
        let (all_diags, omitted_diags) = prioritized_diagnostics(&self.plans, 14);
        let fault = match &self.worker_status {
            WorkerStatus::Exited(reason) | WorkerStatus::SpawnFailed(reason) => Some(format!("合成引擎没有运行：{reason}")),
            _ => (0..total).find_map(|slot| match self.scheduler.slot_status(slot) {
                Some(verdant_backend::SlotStatus::Failed { message }) => Some(format!("渲染失败：{message}")),
                _ => None,
            }),
        };
        if let Some(fault) = fault {
            diagnostics = diagnostics.child(div().text_xs().text_color(th.error).child(fault));
        } else if all_diags.is_empty() {
            diagnostics = diagnostics.child(div().text_xs().text_color(th.success).child("全部轨道预检通过"));
        }
        for (i, row) in all_diags.into_iter().enumerate() {
            let diag_track = verdant_domain::TrackId::clone(row.track);
            let d = row.diagnostic;
            let note_id = d.note_id.clone();
            let track_name = self.project().track(&diag_track).map(|t| t.name.clone()).unwrap_or_default();
            let is_err = d.severity == Severity::Error;
            let (message, location) = match row.approximations {
                Some(count) => (format!("{count} 处采用跨语言近似读音"), "定位首个受影响音符"),
                None => (d.message.clone(), "定位"),
            };
            let action_label = if row.approximations.is_some() {
                format!("{track_name}：{message}（{location}）")
            } else {
                message.clone()
            };
            diagnostics = diagnostics.flush_child(
                crate::ui::adw::bare(SharedString::from(format!("diagnostic-{i}")), action_label)
                    .row()
                    .icon("circle-alert").tint(if is_err { th.error } else { th.warning })
                    .tooltip(location)
                    .child(div().flex_1().min_w_0().py(px(8.0)).flex().flex_col().gap(px(2.0))
                        .child(div().text_sm().child(message))
                        .child(div().text_xs().text_color(th.text_secondary).child(track_name)))
                    .on_click(cx.listener(move |ed, _, _, cx| {
                        if ed.interaction.lyric().is_some() {
                            ed.notice("歌词编辑进行中；请先确认或取消歌词，再定位诊断");
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        if !ed.select_track(diag_track.clone(), cx) {
                            cx.stop_propagation();
                            return;
                        }
                        if let Some(id) = &note_id {
                            ed.session.selection = [id.clone()].into();
                            if let Some(n) = ed.active_track().and_then(|t| ed.index.note(t, id)).cloned() {
                                ed.session.viewport.reveal(&n);
                            }
                        }
                        ed.bottom = Bottom::Editor;
                        cx.notify();
                    })),
            );
        }

        if omitted_diags > 0 {
            diagnostics = diagnostics.child(div().text_xs().text_color(th.text_secondary)
                .child(format!("另有 {omitted_diags} 条诊断；当前优先显示阻断错误")));
        }

        if !self.integrations.report.is_empty() {
            diagnostics = diagnostics.child(section("最近导入 / 导出报告（只读）", th)
                .child(div().text_xs().text_color(th.text_secondary).child(self.integrations.report.clone())));
        }

        let output_transients = project.render_preferences.output_transients.as_ref();
        let sound = section("声音", th)
            .child(row("引擎", route_short_name(self.route()), th))
            .child(switch_row(self, AppCommand::ToggleOutputTransients, "output-transients", "柔化尾辅音",
                output_transients.map(|d| if d.strength == 0. || d.max_attenuation_db == 0. { "旁路".to_string() }
                    else { format!("最多衰减 {:.0} dB", d.max_attenuation_db) }),
                output_transients.is_some(), cx));
        div().flex().flex_col().child(diagnostics).child(sound)
    }

    fn right_dock_settings_tab(&self, cx: &mut Context<Self>) -> Div {
        let th = self.theme;
        let caps = self.scheduler.capabilities.as_ref();

        let appearance = section("外观", th)
            .flush_child(generated_select_button(self, SelectId::AppearanceMode, Arg::None, "dock-appearance-select", cx).row())
            .child(crate::theme::pride_controls(self, cx));

        let dev_summary = match &self.audio_info.kind {
            OutputKind::Device { name, .. } => name.clone(),
            OutputKind::SilentClock { .. } => "静默时钟（不发声）".into(),
        };
        let audio = section("音频输出", th)
            .flush_child(
                select_button("choose-device", Some("volume-2"), dev_summary, "选择音频输出设备").row().on_click(cx.listener(
                    |ed, ev: &Activation, window, cx| {
                        let items = ed.device_menu_items();
                        ed.show_menu(ev.position(), items, window, cx);
                    },
                )),
            )
            .when_some(output_text(self), |card, text| card.child(div().text_xs().text_color(th.text_secondary).child(text)))
            .when(!matches!(self.engine.device_status(), DeviceStatus::Running(_)), |card| card
                .child(div().text_xs().text_color(th.warning).child(device_status_text(self.engine.device_status()))))
            .flush_child(command_button(self, AppCommand::ReopenDevice, "重新连接", "recover-device", cx).icon("reset").row());

        let mut backend = section("合成后端", th)
            .flush_child(command_button(self, AppCommand::StartWorker, "重启后端", "restart-worker", cx).icon("reset").row());
        if let Some(caps) = caps {
            backend = backend.child(row("后端进程", caps.engine.clone(), th));
            let (mut bank_total, mut bank_ok) = (0usize, 0usize);
            let mut internal_total = 0usize;
            let mut internal_ok = 0usize;
            for (name, file) in &caps.files {
                if name.starts_with("synthesis:") {
                    internal_total += 1;
                    if file.available {
                        internal_ok += 1;
                    }
                    continue;
                }
                let display_name = match name.as_str() {
                    "model" => "声库模型",
                    "vocoder" => "声码器",
                    "token" => "词表资产",
                    "onnxruntime" => "ONNX 运行时",
                    "worker_binary" => "合成守护进程",
                    // A voice consists of a dozen files. Their names say nothing to a musician.
                    _ => {
                        bank_total += 1;
                        bank_ok += usize::from(file.available);
                        continue;
                    }
                };
                backend = backend.child(row(display_name, if file.available { "已就绪" } else { "未配置" }, th));
            }
            if bank_total > 0 {
                backend = backend.child(row("声库文件", format!("{bank_ok}/{bank_total} 项已就绪"), th));
            }
            if internal_total > 0 {
                backend = backend.child(row("内置管线契约", format!("{internal_ok}/{internal_total} 项通过"), th));
            }
        }

        div().flex().flex_col().child(appearance).child(audio).child(backend)
    }

    fn bar_height(&self) -> f32 {
        if self.on_side { crate::ui_controls::SIDE_BAR_HEIGHT } else { crate::ui_controls::bar_height(self.touch_ui) }
    }

    /// The tools of the open page, for the one bar of a phone that lies on its side.
    fn page_tools(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match self.bottom {
            Bottom::Editor => Some(self.roll_tools(cx)),
            Bottom::Hidden => Some(scroll::viewport("arrange-tools-scroll", "轨道工具栏", crate::ui::scroll::ScrollAxis::Horizontal)
                .size_full().min_w_0().flex().items_center().gap(px(5.0)).children(self.arrange_tools(cx)).into_any_element()),
            _ => None,
        }
    }

    fn arrange_tools(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let phone = self.width_class == WidthClass::Phone;
        let mut tools = Vec::from(crate::editor::integrations::audio_edit_ui::tools(self, cx));
        // Two fingers zoom a phone, and its menu frames everything.
        if !phone {
            tools.push(command_icon(self, AppCommand::FitArrange, "maximize-2", "显示全部", "fit-arrange", None, cx).into_any_element());
        }
        tools.push(crate::ui::adw::button("add-track", "轨道").icon("plus").compact().flat().drops().aria_label("添加轨道")
            .on_click(cx.listener(|ed, event: &Activation, window, cx| {
                let items = vec![
                    MenuItem::action("人声轨", AppCommand::AddTrack),
                    MenuItem::action("乐器轨", AppCommand::AddInstrumentTrack),
                ];
                ed.show_menu(event.position(), items, window, cx);
            })).into_any_element());
        tools
    }

    fn editor_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::adw::bar("editor-header", false).h(px(if self.width_class == WidthClass::Phone { PHONE_TOOLS_H } else { 40.0 })).w_full().min_w_0().child(self.roll_tools(cx))
    }

    fn roll_tools(&self, cx: &mut Context<Self>) -> AnyElement {
        let phone = self.width_class == WidthClass::Phone;
        let ppq = self.project().ppq.max(1);
        let grid = crate::ui_controls::format_musical_ticks(self.session.snap.grid_ticks, ppq, true);

        let tools = scroll::viewport("editor-header-scroll", "钢琴卷帘工具栏", crate::ui::scroll::ScrollAxis::Horizontal)
            .h_full()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .gap(px(5.0))
            .px(px(if self.on_side { 0.0 } else { 8.0 }))
            // Tools: an icon toggle group (labels are the tooltips / names).
            .child(crate::ui::adw::linked("tool-group").role(Role::RadioGroup).aria_label("编辑工具")
                .children([
                    (Tool::Pointer, "mouse-pointer-2", "指针 (V)"),
                    (Tool::Pencil, "pencil", "铅笔 (P)"),
                    (Tool::Eraser, "eraser", "橡皮 (E)"),
                    (Tool::Pitch, "spline", "音高笔"),
                ].into_iter().enumerate().map(|(index, (tool, icon_name, label))| {
                    let on = self.tool == tool; let entity = cx.entity();
                    let button = crate::ui::adw::icon_button(SharedString::from(format!("tool-{icon_name}")), icon_name, label).compact();
                    crate::ui_controls::bind_command_action(self, AppCommand::SetTool(tool), button, Some(on), cx)
                        .variant(Variant::Segment)
                        .role(Role::RadioButton)
                        .navigation(index, 4, move |index, window, cx| {
                            if let Some(t) = [Tool::Pointer, Tool::Pencil, Tool::Eraser, Tool::Pitch].get(index) {
                                entity.update(cx, |ed, cx| ed.run_command(AppCommand::SetTool(*t), window, cx));
                            }
                        })
                })))
            .child(div().flex_1());
        let grid_items = |ed: &Self| vec![
            MenuItem::submenu("网格", crate::ui_controls::grid_preset_items(ed, Num::SnapGridTicks)),
            MenuItem::submenu("新音符长度", crate::ui_controls::grid_preset_items(ed, Num::DefaultNoteTicks)),
        ];
        // What is set once and left alone lives in menus: two, or one where the bar is short.
        if phone {
            tools.child(crate::ui::adw::icon_button("roll-view", "settings", "网格与显示").compact()
                    .on_click(cx.listener(move |ed, event: &Activation, window, cx| {
                        let mut items = grid_items(ed);
                        items.push(MenuItem::separator());
                        items.extend(ed.roll_view_items());
                        ed.show_menu(event.position(), items, window, cx);
                    })))
                .child(crate::ui::adw::icon_button("lane-tray-toggle", "activity", "参数").compact().role(Role::Switch).selected(self.lane_tray)
                    .on_click(cx.listener(|ed, _, _, cx| { ed.lane_tray = !ed.lane_tray; cx.notify(); })))
                .into_any_element()
        } else {
            tools.child(crate::ui::adw::button("roll-grid", format!("网格 {grid}")).compact().flat().drops()
                    .on_click(cx.listener(move |ed, event: &Activation, window, cx| ed.show_menu(event.position(), grid_items(ed), window, cx))))
                .child(crate::ui::adw::button("roll-view", "显示").compact().flat().drops()
                    .on_click(cx.listener(|ed, event: &Activation, window, cx| {
                        let items = ed.roll_view_items();
                        ed.show_menu(event.position(), items, window, cx);
                    })))
                .into_any_element()
        }
    }

    fn lane_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.theme;
        let route = self.route();
        let caps = self.scheduler.capabilities.as_ref();
        let mut tabs = scroll::viewport("lane-tabs-scroll", "参数泳道标签", crate::ui::scroll::ScrollAxis::Horizontal)
            .h_full()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .gap(px(4.0))
            .px(px(8.0));
        // Parameter lanes: one toggle group (AdwToggleGroup).
        let mut group = crate::ui::adw::linked("lane-group").role(Role::TabList).aria_label("参数泳道");
        for (index,(param, has_data)) in params::ALL.into_iter().zip(self.active_param_data()).enumerate() {
            let active = param == self.param;
            let shown = self.integrations.lanes.contains(&param);
            let supported = params::support(param, route, caps).is_effective();
            let text_label = if has_data { format!("{} •", param.short()) } else { param.short().to_string() };
            let mut tab_btn = crate::ui::adw::button(SharedString::from(format!("lane-{}", param.short())), text_label).compact().variant(Variant::Segment).selected(active);
            if !supported && !active {
                tab_btn = tab_btn.text_color(th.text_tertiary);
            }
            // A parameter shown in another lane is marked; clicking it goes there.
            if shown && !active { tab_btn = tab_btn.font_weight(FontWeight::MEDIUM); }
            let entity=cx.entity();
            group=group.child(tab_btn.role(Role::Tab).h(px(24.0)).text_sm()
                .navigation(index,params::ALL.len(),move|index,window,cx| {if let Some(param)=params::ALL.get(index) {
                    entity.update(cx,|ed,cx|select_parameter_lane(ed,*param,window,cx));
                }})
                .on_click(cx.listener(move|ed,_,window,cx|select_parameter_lane(ed,param,window,cx))));
        }
        tabs = tabs.child(group);
        let tabs = tabs.child(div().flex_1())
            .when(self.param == Param::Pit, |d| {
                d.child(generated_select_button(self, SelectId::PitchRangeCents, Arg::None, "pitch-range-select", cx).compact().flat().w(px(104.0)))
            })
            .child(crate::ui::adw::linked("lane-tool-group").role(Role::RadioGroup).aria_label("曲线工具")
                .children([
                    (LaneTool::Pencil, "pencil", "自由绘制", "curve-Pencil"),
                    (LaneTool::Line, "spline", "直线", "curve-Line"),
                    (LaneTool::Eraser, "eraser", "擦除", "curve-Eraser"),
                    (LaneTool::Select, "mouse-pointer-2", "框选点", "curve-Select"),
                ].into_iter().map(|(tool, icon_name, label, key)| {
                    command_icon(self, AppCommand::SetLaneTool(tool), icon_name, label, key, Some(self.lane_tool == tool), cx)
                        .variant(Variant::Segment)
                        .role(Role::RadioButton)
                })))
            .child(crate::ui::adw::icon_button("lane-menu", "menu", "曲线与泳道").compact()
                .on_click(cx.listener(|ed, event: &Activation, window, cx| {
                    let items = vec![
                        MenuItem::action("复制曲线", AppCommand::CopyCurve),
                        MenuItem::action("粘贴曲线", AppCommand::PasteCurve),
                        MenuItem::action("变换点集…", AppCommand::OpenTransformPoints),
                        MenuItem::separator(),
                        MenuItem::action("添加泳道", AppCommand::ToggleThreeLanes),
                        MenuItem::separator(),
                        MenuItem::disabled(support_text(params::support(ed.param, ed.route(), ed.scheduler.capabilities.as_ref()))),
                    ];
                    ed.show_menu(event.position(), items, window, cx);
                })));
        crate::ui::adw::bar("lane-tabs", true).h(px(40.0)).w_full().min_w_0().child(tabs)
    }

    pub fn show_bottom(&mut self, bottom: Bottom, window: &mut Window, cx: &mut Context<Self>) {
        self.end_lyric(true, None, window, cx);
        if self.interaction.lyric().is_some() {
            return;
        }
        self.cancel_edits(verdant_session::CancelReason::Escape, window, cx);
        if self.width_class == WidthClass::Phone {
            // The tabs are pages from the left to the right; pressing the open one keeps it.
            let place = |view| match view {
                Bottom::Hidden => 0, Bottom::Editor => 1, Bottom::Mixer => 2, Bottom::Devices => 3, Bottom::Table => 4,
            };
            if self.bottom == bottom { return; }
            self.page_from = if place(bottom) > place(self.bottom) { 1.0 } else { -1.0 };
            self.bottom = bottom;
        } else {
            self.bottom = if self.bottom == bottom { Bottom::Hidden } else { bottom };
        }
        match self.bottom {
            Bottom::Table => window.focus(&self.focus_table, cx),
            Bottom::Editor => window.focus(&self.focus_roll, cx),
            _ => window.focus(&self.focus_arrange, cx),
        }
        cx.notify();
    }
}

/// The format of the open device, or why there is none. A silent clock that the user chose needs no reason.
fn output_text(ed: &Editor) -> Option<String> {
    match &ed.audio_info.kind {
        OutputKind::Device { channels, format, .. } => {
            let mut text = format!("{} Hz · {channels} 声道 · {format}", ed.audio_info.device_sample_rate);
            if let Some(frames) = ed.audio_info.buffer_frames { text += &format!(" · 缓冲 {frames} 帧"); }
            let underruns = ed.audio.shared.underruns.load(std::sync::atomic::Ordering::Relaxed);
            if underruns > 0 { text += &format!(" · 断音 {underruns} 次"); }
            Some(text)
        }
        OutputKind::SilentClock { reason } => (reason != "silent clock selected").then(|| reason.clone()),
    }
}

impl Editor {
    /// A phone leaves the width to the time line: a header says which track it is, and no more.
    pub(crate) fn track_header_width(&self) -> f32 {
        if self.on_side { crate::arrange::HEADER_W_SIDE }
        else if self.width_class == WidthClass::Phone { crate::arrange::HEADER_W_PHONE } else { crate::arrange::HEADER_W }
    }

    fn arrange_pane_height(&self) -> f32 {
        let expanded_count = self.project().tracks.iter()
            .filter(|track| self.automation_ui.expanded_tracks.contains(&track.id)).count();
        let rows = expanded_count + usize::from(self.automation_ui.show_master);
        self.layout.arrange_height + 34.0 + rows.min(2) as f32 * AUTO_LANE_H as f32
    }

    fn arrangement_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let entity = cx.entity();
        let locale = i18n::current(cx);
        let arrangement_semantics = Surface::Arrangement.semantics(locale);
        self.playback.clear_arrangement_anchors();

        let track_height = self.project().tracks.len() as f64 * self.arrange_track_height;
        let expanded_tracks: Vec<_> = self
            .project()
            .tracks
            .iter()
            .filter(|t| self.automation_ui.expanded_tracks.contains(&t.id))
            .map(|t| (t.id.clone(), self.automation_ui.track_target(&t.id)))
            .collect();
        let auto_count = expanded_tracks.len() + usize::from(self.automation_ui.show_master);
        let content_h = track_height + auto_count as f64 * AUTO_LANE_H;

        let mut auto_rows: Vec<AnyElement> = Vec::with_capacity(auto_count);
        for (tid, target) in expanded_tracks {
            auto_rows.push(
                div()
                    .h(px(AUTO_LANE_H as f32))
                    .flex_none()
                    .flex()
                    .child(automation_header(self, Some(tid), target.clone(), cx))
                    .child(div().flex_1().min_w_0().relative().child(automation_curve_canvas(entity.clone(), target)))
                    .into_any_element(),
            );
        }
        if self.automation_ui.show_master {
            let m_target = self.automation_ui.master_target();
            auto_rows.push(
                div()
                    .h(px(AUTO_LANE_H as f32))
                    .flex_none()
                    .flex()
                    .child(automation_header(self, None, m_target.clone(), cx))
                    .child(div().flex_1().min_w_0().relative().child(automation_curve_canvas(entity.clone(), m_target)))
                    .into_any_element(),
            );
        }

        div()
            .id("arrangement")
            .role(arrangement_semantics.role)
            .aria_label(arrangement_semantics.label)
            .aria_description(arrangement_semantics.description)
            .key_context("Arrange")
            .track_focus(&self.focus_arrange)
            .flex()
            .flex_col()
            .min_h_0()
            .size_full()
            // Pane header (AdwToolbarView top bar): its bottom line meets the
            // inspector's and the dock's.
            .when(!self.on_side, |d| d.child(pane_header("arrange-header").when(self.width_class == WidthClass::Phone, |bar| bar.h(px(PHONE_TOOLS_H))).children(self.arrange_tools(cx))))
            .child(
                div()
                    .h(px(RULER_H))
                    .flex_none()
                    .flex()
                    .child(crate::ui::adw::corner("arrange-corner", false).w(px(self.track_header_width())))
                    .child(
                        div()
                            .flex_1()
                            .relative()
                            .child(crate::roll::ruler(entity.clone(), true))
                            .child(div().absolute().inset_0().child(self.playback.anchor(crate::clock::Surface::ArrangeRuler))),
                    ),
            )
            .child(
                scroll::viewport("arrangement-scroll", "编曲区", crate::ui::scroll::ScrollAxis::Vertical)
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .min_h(px(content_h as f32))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(px(track_height as f32))
                                    .flex_none()
                                    .flex()
                                    .child(crate::arrange::track_headers(self, cx))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .relative()
                                            .child(crate::arrange::region_lanes(entity.clone()))
                                            .child(div().absolute().inset_0().child(self.playback.anchor(crate::clock::Surface::Arrange))),
                                    ),
                            )
                            .children(auto_rows),
                    ),
            )
            // A finger pans and zooms the tracks themselves.
            .when(self.width_class != WidthClass::Phone, |d| d.child(
                div()
                    .flex()
                    .child(crate::ui::adw::bar("arrange-foot", true).w(px(self.track_header_width())).h(px(16.0)))
                    .child(div().flex_1().min_w_0().child(horizontal_timeline_bar(entity.clone(), true, cx))),
            ))
            .into_any_element()
    }

    fn bottom_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let th = self.theme;
        let entity = cx.entity();
        let locale = i18n::current(cx);
        let roll_semantics = Surface::Roll.semantics(locale);
        let lanes_semantics = Surface::Lanes.semantics(locale);
        let mixer_semantics = Surface::Mixer.semantics(locale);
        self.playback.clear_bottom_anchors();
        let slot_count = self.integrations.lanes.len().max(1);
        let lanes_h = if self.on_side { SIDE_LANE_H } else { self.layout.lane_height };
        // Lanes keep usable drawing heights inside one bounded vertical viewport.
        let each_lane_h = if slot_count == 1 { lanes_h } else { (lanes_h / slot_count as f32).max(72.0) };

        let phone = self.width_class == WidthClass::Phone;
        // The tray stands on the bottom of the page, so it covers the strip and the end of the roll.
        let tray_height = 22.0 + 40.0 + lanes_h;
        let covered = |below: f32| px(if phone && self.lane_tray { (tray_height - below).max(0.0) } else { 0.0 });
        // While its own text is edited the strip stays.
        let phonemes = self.layout.show_phoneme_lane && (!self.typing_low
            || self.interaction.lyric().is_some_and(|lyric| lyric.target == verdant_session::LyricTarget::Phonemes));
        let strip = if phonemes { PHONEME_LANE_H } else { 0.0 };
        let bottom = match self.bottom {
            Bottom::Editor => Some({
                let lanes = scroll::viewport("parameter-lanes-scroll", "参数泳道", crate::ui::scroll::ScrollAxis::Vertical)
                        .reveal_item(self.integrations.active_panel, format!("{}:{}:{:?}:{:?}",
                            self.project().project_id, self.document_generation, self.integrations.lanes, self.param))
                        .when(phone, |d| d.flex_1().w_full())
                        .when(!phone, |d| d.h(px(self.layout.lane_height)).max_h(gpui::relative(0.4)).flex_none())
                        .min_h_0()
                        .flex()
                        .flex_col()
                        // Headers scroll the lane stack; canvases retain their
                        // shared timeline wheel/zoom handling.
                        .children((0..slot_count).map(|slot| {
                        let param = self.integrations.lanes.get(slot).copied().unwrap_or(self.param);
                        let active_slot = slot_count > 1 && self.integrations.active_panel == slot;
                        div()
                            .id(("parameter-lane", slot))
                            .role(lanes_semantics.role)
                            .aria_label(lanes_semantics.label)
                            .aria_description(lanes_semantics.description)
                            .h(px(each_lane_h))
                            .flex_none()
                            .flex()
                            .child(
                                crate::ui::adw::lane(("lane-head", slot), active_slot)
                                    .w(px(KEYS_W))
                                    .inset(4., 4., 4., 4.)
                                    .spread()
                                    // The last lane's label sits in the window's bottom-left corner.
                                    .when(slot + 1 == slot_count, |d| d.corners(crate::window_chrome::pane_corners(self.window_chrome, true)))
                                    .child(div().font_weight(FontWeight::MEDIUM).child(param.short()))
                                    .when(slot_count > 1, |d| d.child(crate::ui::adw::icon_button(("remove-lane", slot), "x", format!("移除 {} 泳道", param.short())).mini()
                                        .on_click(cx.listener(move |ed, _, _, cx| ed.remove_lane(slot, cx)))))
                                    .child(div().text_size(px(9.0)).text_color(th.text_tertiary).child(match param {
                                        Param::Pit => format!("±{:.0}¢", self.pit_range_cents),
                                        Param::Dyn => "dB".into(),
                                        Param::Vibrato => "¢".into(),
                                        _ => "0-127".into(),
                                    })),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .relative()
                                    .key_context("EditorLane")
                                    .child(crate::lanes::lane(self, entity.clone(), param, slot))
                                    .when(slot == 0, |d| d.child(div().absolute().inset_0().child(self.playback.anchor(crate::clock::Surface::Lane)))),
                            )
                            .edge(("lane-line", slot), Edge::Top)
                    }));
                let (docked_lanes, tray_lanes) = if phone { (None, Some(lanes)) } else { (Some(lanes), None) };
                let page = div()
                    .relative()
                    .overflow_hidden()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when(!self.typing_low && !self.on_side, |d| d.child(self.editor_header(cx)))
                    // Optional decoupled Global BPM Tempo Strip
                    .when(self.layout.show_tempo_lane && !self.typing_low, |d| {
                        d.child(
                            div()
                                .h(px(46.0))
                                .flex_none()
                                .flex()
                                .child(
                                    crate::ui::adw::lane("tempo-head", false).centre()
                                        .w(px(KEYS_W))
                                        .child(div().font_weight(FontWeight::MEDIUM).text_color(th.accent).child("BPM")),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .relative()
                                        .child(crate::lanes::tempo_lane(entity.clone()))
                                        .child(div().absolute().inset_0().child(self.playback.anchor(crate::clock::Surface::TempoLane))),
                                )
                                .edge("tempo-line", Edge::Bottom),
                        )
                    })
                    // Piano Roll + Keyboard + Ruler
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .child(
                                div()
                                    .w(px(KEYS_W))
                                    .flex_none()
                                    .flex()
                                    .flex_col()
                                    .child(crate::ui::adw::corner("roll-corner", false).h(px(RULER_H)))
                                    .child(div().flex_1().child(crate::roll::keyboard(entity.clone()))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .h(px(RULER_H))
                                            .flex_none()
                                            .relative()
                                            .key_context("EditorLane")
                                            .child(crate::roll::ruler(entity.clone(), false))
                                            .child(div().absolute().inset_0().child(self.playback.anchor(crate::clock::Surface::EditorRuler))),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .relative()
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .id("piano-roll")
                                                    .role(roll_semantics.role)
                                                    .aria_label(roll_semantics.label)
                                                    .aria_description(roll_semantics.description)
                                                    .absolute()
                                                    .inset_0()
                                                    .key_context("PianoRoll")
                                                    .track_focus(&self.focus_roll)
                                                    .child(crate::roll::piano_roll(entity.clone())),
                                            )
                                            .child(div().absolute().inset_0().bottom(covered(strip)).child(self.playback.anchor(crate::clock::Surface::Roll))),
                                    ),
                            ),
                    )
                    // Inline SVS Phoneme Timing Strip (1:1 aligned with Piano Roll!)
                    .when(phonemes, |d| {
                        d.child(
                            div()
                                .h(px(PHONEME_LANE_H))
                                .flex_none()
                                .flex()
                                .child(
                                    crate::ui::adw::lane("phoneme-head", false).centre()
                                        .w(px(KEYS_W))
                                        .child(div().text_color(th.text_secondary).child("音素")),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .relative()
                                        .key_context("EditorLane")
                                        .child(timeline_phoneme_lane(entity.clone()))
                                        .when(!(phone && self.lane_tray), |d| d.child(div().absolute().inset_0().child(self.playback.anchor(crate::clock::Surface::PhonemeLane)))),
                                )
                                .edge("phoneme-line", Edge::Top),
                        )
                    })
                    // Piano Roll Horizontal Scroll / Zoom Bar
                    // A finger pans the roll itself.
                    .when(!phone, |d| d.child(
                        div()
                            .flex_none()
                            .flex()
                            .child(crate::ui::adw::corner("roll-foot", true).w(px(KEYS_W)).h(px(16.0)))
                            .child(div().flex_1().min_w_0().child(horizontal_timeline_bar(entity.clone(), false, cx))),
                    ))
                    .when_some(docked_lanes, |d, lanes| d
                        .child(splitter_bar(entity.clone(), SplitterKind::LaneHeight))
                        .child(self.lane_tabs(cx))
                        .child(lanes))
                    .when_some(tray_lanes, |d, lanes| d.child(
                        crate::ui::sheet::tray("lane-tray", self.lane_tray).left_0().right_0().bottom_0().h(px(tray_height))
                            .on_close({ let entity = entity.clone(); move |_, cx| entity.update(cx, |ed, cx| { ed.lane_tray = false; cx.notify(); }) })
                            .child(self.lane_tabs(cx))
                            .child(lanes)));
                page.into_any_element()
            }),
            Bottom::Mixer => Some(
                div()
                    .id("mixer")
                    .role(mixer_semantics.role)
                    .aria_label(mixer_semantics.label)
                    .aria_description(mixer_semantics.description)
                    .key_context("Mixer")
                    .flex_1()
                    .min_h_0()
                    .child(crate::mixer::mixer(self, &entity, cx))
                    .into_any_element(),
            ),
            Bottom::Table => Some(div().flex_1().min_h_0().child(crate::table::note_table(self, entity.clone(), window, cx)).into_any_element()),
            Bottom::Devices => Some(div().flex_1().min_h_0().child(crate::devices::device_view(self, &entity, window, cx)).into_any_element()),
            Bottom::Hidden => None,
        };

        div().size_full().min_w_0().min_h_0().flex().flex_col().children(bottom).into_any_element()
    }

    fn static_shell(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let entity = cx.entity();
        let a11y = window.is_a11y_active();
        let has_track = self.active_track().is_some();
        let docked = self.width_class.docks_panels();
        let fixed_arrangement = self.bottom != Bottom::Hidden;
        let arrange_height = px(self.arrange_pane_height());
        if !fixed_arrangement {
            self.playback.clear_bottom_anchors();
        }
        let phone = self.width_class == WidthClass::Phone;
        let rail = self.on_side && !self.typing_low;
        if self.typing_low { self.playback.clear_lcd_anchor(); }
        let center = if phone {
            if fixed_arrangement { self.playback.clear_arrangement_anchors(); }
            let full = StyleRefinement::default().size_full();
            let view = if fixed_arrangement { cached_view(&self.static_view, full, a11y) } else { cached_view(&self.chrome.arrangement, full, a11y) };
            div().relative().flex_1().min_w_0().min_h_0().overflow_hidden().child(
                crate::ui::sheet::page(SharedString::from(format!("page-{:?}", self.bottom)), self.page_from).vertical(self.on_side).inset_0()
                    .child(view))
        } else {
            div().flex_1().min_w_0().min_h_0().flex().flex_col()
                .child(
                    div().min_h_0().w_full()
                        .when(fixed_arrangement, |d| d.h(arrange_height).flex_none())
                        .when(!fixed_arrangement, |d| d.flex_1())
                        .child(cached_view(&self.chrome.arrangement, StyleRefinement::default().size_full(), a11y)),
                )
                .when(fixed_arrangement, |d| d
                    .child(splitter_bar(entity.clone(), SplitterKind::ArrangeHeight))
                    .child(div().flex_1().min_w_0().min_h_0().child(cached_view(&self.static_view, StyleRefinement::default().size_full(), a11y))))
        };
        let drawer_open = has_track && self.drawer.is_some();
        let close_drawer = |entity: &Entity<Editor>| { let entity = entity.clone(); move |_: &mut Window, cx: &mut gpui::App| entity.update(cx, |ed, cx| { ed.drawer = None; cx.notify(); }) };
        let floor = crate::window_chrome::bottom_corners(self.window_chrome);
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .when(!self.typing_low, |d| d.child(cached_view(&self.chrome.control_bar, StyleRefinement::default().w_full().h(px(self.bar_height())).flex_none(), a11y)))
            .children(self.recovered.as_ref().map(|text| {
                crate::ui::adw::banner("recovery")
                    .child(div().flex_1().min_w_0().child(text.clone()))
                    .child(crate::ui::adw::button("dismiss-recovery", "知道了").on_click(cx.listener(|ed, _, _, cx| {
                        ed.recovered = None;
                        cx.notify();
                    })))
            }))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(
                        // All playback anchors are laid out by the control bar
                        // and center above. Paint playback/lyrics before drawers,
                        // keeping drawers within the center and off the rails.
                        div().relative().flex_1().min_w_0().min_h_0().flex().child(center)
                            .child(crate::clock::playback_layer(entity.clone(), self.touch_ui))
                            .when(!docked && !phone && has_track, |d| {
                                // Budget the drawer border outside the panel viewport and rail.
                                let (columns, widest) = self.layout.dock_columns(window.viewport_size().width.as_f32());
                                let width = crate::ui_controls::PANEL_RAIL_WIDTH + columns as f32 * self.layout.right_dock_width.min(widest) + 1.0;
                                // The layer above also draws into the title bar, so only the drawer is clipped.
                                d.child(div().absolute().inset_0().overflow_hidden()
                                    .child(crate::ui::sheet::scrim("drawer-scrim", drawer_open).inset_0().on_close(close_drawer(&entity)))
                                    .child(crate::ui::sheet::side("side-drawer", drawer_open).top_0().bottom_0().right_0()
                                        .w(px(width)).max_w(gpui::relative(0.92)).corners(floor)
                                        .child(cached_view(&self.chrome.property_dock, StyleRefinement::default().size_full(), a11y))))
                            }),
                    )
                    .when(docked && has_track && self.layout.show_right_dock, |d| {
                        let (columns, widest) = self.layout.dock_columns(window.viewport_size().width.as_f32());
                        let width = crate::ui_controls::PANEL_RAIL_WIDTH + columns as f32 * self.layout.right_dock_width.min(widest);
                        d.when(columns > 0, |d| d.child(splitter_bar(entity.clone(), SplitterKind::RightDockWidth)))
                            .child(div().w(px(width)).h_full().flex_none()
                                .child(cached_view(&self.chrome.property_dock, StyleRefinement::default().size_full(), a11y)))
                    })
                    .when(rail, |d| d.child(self.view_switcher(Switcher::Rail, cx)))
            )
            .when(phone && !self.on_side, |d| d.child(self.view_switcher(Switcher::BottomBar, cx)))
            .when(phone && has_track, |d| d
                .child(crate::ui::sheet::scrim("sheet-scrim", drawer_open).inset_0().corners(crate::window_chrome::corner_radii(self.window_chrome))
                    .on_close(close_drawer(&entity)))
                // It comes from the long edge: from below, or from the right of a phone on its side.
                .map(|d| if self.on_side {
                    d.child(crate::ui::sheet::side("property-side-sheet", drawer_open).top_0().bottom_0().right_0().w(px(360.0)).max_w(gpui::relative(0.7)).corners(floor)
                        .child(cached_view(&self.chrome.property_dock, StyleRefinement::default().size_full(), a11y)))
                } else {
                    d.child(crate::ui::sheet::bottom("property-sheet", drawer_open).left_0().right_0().bottom_0().h(gpui::relative(0.72)).corners(floor)
                        .on_close(close_drawer(&entity))
                        .child(cached_view(&self.chrome.property_dock, StyleRefinement::default().flex_1().w_full(), a11y)))
                }))
            // No status bar, as in GNOME apps: transient messages are an
            // AdwToast at the bottom centre; project facts live in the title
            // and the system tab.
            .children(self.notices.back().map(|notice| {
                div().absolute().bottom(px(if phone && !rail { 68.0 } else { 18.0 })).left_0().right_0().flex().justify_center()
                    .child(crate::ui::adw::toast("toast-box").max_w(px(560.0)).child(div().id("toast").role(Role::Status).aria_label(notice.text.clone())
                        .min_h(px(22.0)).flex().items_center().gap(px(12.0))
                        .child(div().flex_1().min_w_0().child(notice.text.clone()))
                        .child(crate::ui::adw::icon_button("toast-dismiss", "x", "关闭通知").mini().tint(gpui::rgb(0xffffff))
                            .on_click(cx.listener(|ed, _, _, cx| { ed.notices.clear(); cx.notify(); })))))
            }))
            .into_any_element()
    }
}

fn class_is_side(width: f32, height: f32) -> bool { WidthClass::of(width, height) == WidthClass::Phone && width > height }

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.theme = Theme::resolve_appearance(window.appearance(), self.appearance_override, &self.prefs)
            .with_pride(self.theme.pride);
        crate::ui::adw::set_theme(self.theme, self.touch_ui, window.last_input_was_touch());
        #[cfg(not(any(target_os = "macos", windows)))]
        crate::alert::remember_theme(self.theme);
        let chrome = crate::window_chrome::ChromeState::read(window);
        if chrome != self.window_chrome {
            self.window_chrome = chrome;
            cx.notify();
        }
        // Touch layout scales every rem-sized control (≈ +12 %) toward 44 px
        // touch targets; px-sized canvases keep their musical geometry.
        crate::ui::set_popup_owner(self.interaction.menu()
            .filter(|menu| menu.window == window.window_handle()).and_then(|menu| menu.anchor_owner()));
        let rem = px(crate::ui_controls::rem_size(self.touch_ui));
        if window.rem_size() != rem { window.set_rem_size(rem); }
        let viewport = window.viewport_size();
        let insets = window.insets().effective();
        // On its side, a phone loses the edge with the camera.
        let (width, height) = ((viewport.width - insets.left - insets.right).as_f32(), viewport.height.as_f32());
        self.dock_column_max = self.layout.dock_columns(width).1;
        self.page_width = width - if class_is_side(width, height) { NAV_RAIL_WIDTH } else { 0.0 };
        let class = WidthClass::of(width, height);
        let on_side = class_is_side(width, height);
        let typing_low = class == WidthClass::Phone && insets.bottom > px(100.0)
            && height - (insets.top + insets.bottom).as_f32() < 300.0;
        if typing_low != self.typing_low {
            self.typing_low = typing_low;
            cx.notify();
        }
        if (class, on_side) != (self.width_class, self.on_side) {
            // Drawers belong to narrow layouts; docked panels keep their prefs.
            self.width_class = class;
            self.on_side = on_side;
            // Upright, the switches of a track stand below its name.
            self.arrange_track_height = if class == WidthClass::Phone && !on_side { 76.0 } else { 64.0 };
            self.drawer = None;
            // A phone shows a much smaller part of the time line, so what was framed is not in view.
            if class == WidthClass::Phone { self.needs_fit = true; self.needs_arrange_fit = true; }
            cx.notify();
        }
        let th = self.theme;
        let entity = cx.entity();
        let static_content = self.static_shell(window, cx);
        let inner_windows = self.inner_window_layer(window, cx);
        let modal = modal_dialog_layer(self, &entity, cx);
        let text_prompt = crate::lyric_view::prompt_overlay(self, &entity, cx);
        let menu = self.interaction.menu().filter(|menu| menu.window == window.window_handle())
            .map(|menu| crate::menu::context_menu_layer(self, menu, window, cx).into_any_element());
        let root = crate::window_chrome::track_title_drag(div().id("verdant"), cx)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(th.window)
            .text_color(th.text)
            .font(crate::theme::ui_font(self.ui_font.clone()))
            .key_context(if self.sheet_raised() { "Verdant Sheet" } else { "Verdant" })
            .on_action(cx.listener(Editor::on_app_command))
            .child(self.playback.driver.clone())
            .child(static_content)
            .children(inner_windows)
            .children(modal)
            .children(menu)
            .children(text_prompt);
        crate::window_chrome::frame_window(root, chrome, window)
    }
}

#[cfg(test)]
mod prompt_focus_tests {
    use super::*;
    use crate::editor::PromptPurpose;
    use gpui::{AppContext, Context, Render, TestAppContext, size};

    struct Harness { editor: Entity<Editor> }

    impl Render for Harness {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.editor.update(cx, |editor, cx| editor.render(window, cx).into_any_element())
        }
    }

    fn file_identity(path: &std::path::Path) -> (u128, Option<u64>) {
        let metadata = std::fs::metadata(path).unwrap();
        let modified = metadata.modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        #[cfg(unix)]
        let inode = Some(std::os::unix::fs::MetadataExt::ino(&metadata));
        #[cfg(not(unix))]
        let inode = None;
        (modified, inode)
    }

    #[gpui::test]
    fn submitted_prompt_restores_the_devices_save_shortcut(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(1480.0), px(920.0)), |window, cx| {
            let bindings = crate::shortcuts::bindings(cx);
            cx.bind_keys(bindings);
            let editor = cx.new(|cx| Editor::for_native_test(crate::native_test_support::instrument_project(), window, cx));
            editor.update(cx, |ed, _| {
                ed.project_path = Some(ed.persistence.project_path().to_path_buf());
            });
            Harness { editor }
        });
        window.update(cx, |host, window, cx| {
            window.activate_window();
            host.editor.update(cx, |editor, cx| {
                editor.bottom = Bottom::Devices;
                window.focus(&editor.focus_devices, cx);
            });
        }).unwrap();
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, window, cx| {
            assert!(host.editor.read(cx).focus_devices.is_focused(window));
            assert!(window.context_stack().iter().any(|context| {
                context.primary().is_some_and(|entry| entry.key == "Verdant")
            }), "Devices must already dispatch through the app root: {:?}", window.context_stack());
            let track = host.editor.read(cx).session.track.clone();
            host.editor.update(cx, |editor, cx| {
                editor.prompt_text("轨道名称", PromptPurpose::RenameTrack(track), "原名称", window, cx);
            });
        }).unwrap();
        crate::native_test_support::frames(window, cx);
        cx.simulate_input(window.into(), "音😺乐");
        cx.simulate_keystrokes(window.into(), "tab shift-tab enter");
        crate::native_test_support::frames(window, cx);
        window.update(cx, |host, window, cx| {
            let editor = host.editor.read(cx);
            assert!(editor.focus_devices.is_focused(window), "submitting the prompt restores the real Devices focus");
            assert!(!window.context_stack().iter().any(|context| context.primary().is_some_and(|entry| entry.key == "TextPrompt")),
                "the removed prompt must not retain the text key context: {:?}", window.context_stack());
            assert!(window.context_stack().iter().any(|context| context.primary().is_some_and(|entry| entry.key == "Verdant")),
                "the restored focus must be in the rendered dispatch tree: {:?}", window.context_stack());
        }).unwrap();
        // The fixture has an instrument, and a save waits for its chain.
        let editor = window.update(cx, |host, _, _| host.editor.clone()).unwrap();
        crate::native_test_support::wait_for_transport_ready(window, cx, &editor);
        let path = window.update(cx, |host, _, cx| host.editor.read(cx).project_path.clone().unwrap()).unwrap();
        let before = file_identity(&path);
        cx.simulate_keystrokes(window.into(), "secondary-s");
        crate::native_test_support::frames(window, cx);
        let said = editor.update(cx, |editor, _| crate::native_test_support::transport_diagnostics(editor));
        assert_ne!(before, file_identity(&path),
            "The save shortcut after the real prompt round trip atomically replaces the project: {said}");
        let saved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["revision"], 1);
        assert_eq!(saved["tracks"][0]["name"], "音😺乐");
    }
}

#[cfg(test)]
mod right_dock_tests {
    use super::*;
    use gpui::{AppContext, Bounds, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, point, size};
    use crate::native_test_support::{frames, instrument_project};

    fn action_bounds(window: &Window, role: Role, label: &str, cx: &gpui::App) -> Bounds<Pixels> {
        assert_eq!(
            crate::ui::test_press::facts(window, label, cx).map(|p| p.role),
            Some(role),
            "missing action role {role:?} for {label}"
        );
        crate::ui::test_press::bounds(window, label, cx)
            .unwrap_or_else(|| panic!("missing painted action {label}"))
    }

    fn dock_engine(window: &Window, cx: &gpui::App) -> Option<ScrollHandle> {
        scroll::test_viewport_scroll(window, "右侧面板", cx)
    }

    fn has_splitter(window: &Window, cx: &gpui::App) -> bool {
        crate::ui::scalar::test_scalar_info(window, "splitter-right-dock", cx).is_some()
    }

    #[gpui::test]
    fn the_state_of_the_renderer_opens_its_panel(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(1200.0), px(720.0)), |window, cx| Editor::for_native_test(instrument_project(), window, cx));
        window.update(cx, |ed, window, cx| {
            window.activate_window();
            ed.layout.show_right_dock = false;
            ed.layout.set_panel_open(RightDockTab::RenderInserts, false);
            ed.layout.right_dock_tab = RightDockTab::VoiceTimbre;
            cx.notify();
        }).unwrap();
        frames(window, cx);
        window.update(cx, |_, window, cx| {
            let bounds = action_bounds(window, Role::Button, "未就绪", cx);
            assert!(bounds.size.width > px(40.0), "it takes the width of its label");
            let position = bounds.center();
            window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent { position, button: MouseButton::Left, ..Default::default() }), cx);
            window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent { position, button: MouseButton::Left, ..Default::default() }), cx);
        }).unwrap();
        frames(window, cx);
        window.update(cx, |ed, _, _| {
            assert!(ed.right_dock_visible() && ed.layout.panel_open(RightDockTab::RenderInserts));
            assert_eq!(ed.layout.right_dock_tab, RightDockTab::RenderInserts);
        }).unwrap();
    }

    #[gpui::test]
    fn a_phone_keeps_one_page_and_raises_panels_and_lanes_as_sheets(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(390.0), px(844.0)), |window, cx| Editor::for_native_test(instrument_project(), window, cx));
        cx.update(|cx| {
            let bindings = crate::shortcuts::bindings(cx);
            cx.bind_keys(bindings);
        });
        window.update(cx, |ed, window, cx| {
            window.activate_window();
            window.focus(&ed.focus_roll, cx);
        }).unwrap();
        frames(window, cx);
        window.update(cx, |ed, window, cx| {
            ed.show_bottom(Bottom::Editor, window, cx);
            ed.show_bottom(Bottom::Editor, window, cx);
            assert_eq!(ed.bottom, Bottom::Editor, "the open tab stays open");
            ed.lane_tray = true;
            ed.open_right_dock(RightDockTab::Dictionary, cx);
        }).unwrap();
        frames(window, cx);
        window.update(cx, |_, window, cx| {
            let tab = action_bounds(window, Role::Tab, "词典", cx);
            assert!(tab.left() >= px(0.0) && tab.right() <= px(390.0) && tab.top() > px(200.0), "panels rise from the bottom");
        }).unwrap();
        cx.simulate_keystrokes(window.into(), "escape");
        frames(window, cx);
        window.update(cx, |ed, _, _| {
            assert!(ed.drawer.is_none(), "Escape lowers the panels");
            assert!(ed.lane_tray, "and leaves the lanes below them");
        }).unwrap();
    }

    #[gpui::test]
    fn a_phone_on_its_side_has_one_bar_and_panels_from_the_right(cx: &mut TestAppContext) {
        let window = cx.open_window(size(px(740.0), px(360.0)), |window, cx| Editor::for_native_test(instrument_project(), window, cx));
        window.update(cx, |ed, window, cx| {
            window.activate_window();
            ed.show_bottom(Bottom::Editor, window, cx);
        }).unwrap();
        frames(window, cx);
        window.update(cx, |ed, window, cx| {
            assert!(ed.on_side);
            for (role, label) in [(Role::Switch, "参数"), (Role::Button, "网格与显示")] {
                let tool = action_bounds(window, role, label, cx);
                assert!(tool.bottom() <= px(crate::ui_controls::SIDE_BAR_HEIGHT) && tool.right() <= px(740.0), "{label} stands in the one bar: {tool:?}");
            }
            ed.open_right_dock(RightDockTab::Dictionary, cx);
        }).unwrap();
        frames(window, cx);
        window.update(cx, |_, window, cx| {
            let tab = action_bounds(window, Role::Tab, "词典", cx);
            assert!(tab.left() >= px(370.0) && tab.right() <= px(740.0) && tab.top() >= px(4.0), "panels come from the right: {tab:?}");
        }).unwrap();
    }

    #[gpui::test]
    fn native_dock_and_drawer_keep_rail_visible_and_panels_reachable(cx: &mut TestAppContext) {
        for (width, count, whole) in [(800.0, 3, 1.0), (1100.0, RightDockTab::ORDER.len(), 1.0), (1480.0, RightDockTab::ORDER.len(), 2.0)] {
            let window = cx.open_window(size(px(width), px(600.0)), |window, cx| {
                Editor::for_native_test(instrument_project(), window, cx)
            });
            window.update(cx, |_, window, _| window.activate_window()).unwrap();
            frames(window, cx);
            window.update(cx, |ed, _, cx| {
                for tab in RightDockTab::ORDER.into_iter().take(count).skip(1) {
                    ed.open_right_dock(tab, cx);
                }
            }).unwrap();
            frames(window, cx);
            let rail = |window: &Window, cx: &gpui::App| action_bounds(window, Role::Switch, "渲染面板", cx);
            let reopen = |window: &Window, cx: &gpui::App| action_bounds(window, Role::Switch, "属性面板", cx);
            let latest_label = format!("关闭{}面板", RightDockTab::ORDER[count - 1].label());
            let oldest_label = "关闭属性面板";
            let (viewport_bounds, rail_bounds, reopen_bounds, oldest_before) = window.update(cx, |_, window, cx| {
                let engine = dock_engine(window, cx).expect("retained horizontal dock engine");
                let bounds = engine.bounds();
                let rail = rail(window, cx);
                assert!(bounds.right() <= rail.left() && rail.right() <= px(width));
                if count == RightDockTab::ORDER.len() {
                    assert!(bounds.left() >= px(500.0), "keep room for the editor");
                    let column = crate::ui_controls::LayoutPrefs::default().right_dock_width;
                    assert!((bounds.size.width.as_f32() - whole * column).abs() <= 1.0, "panels are shown whole");
                }
                assert_eq!(has_splitter(window, cx), count == RightDockTab::ORDER.len());
                assert!(engine.max_offset().x > px(0.0));
                assert_eq!(engine.offset().x, px(0.0), "latest panel opens at the left of the viewport");
                let latest = action_bounds(window, Role::Button, &latest_label, cx);
                let oldest = action_bounds(window, Role::Button, oldest_label, cx);
                assert!(latest.left() >= bounds.left() && latest.right() <= bounds.right());
                assert!(oldest.left() >= bounds.right(), "oldest panel starts beyond the scroll viewport");
                (bounds, rail, reopen(window, cx), oldest)
            }).unwrap();
            cx.update_window(window.into(), |_, window, cx| {
                window.dispatch_event(gpui::PlatformInput::Scroll(ScrollEvent {
                    position: point(viewport_bounds.center().x, viewport_bounds.top() + px(20.0)),
                    delta: ScrollDelta::Pixels(point(-px(width * 3.0), px(0.0))),
                    ..Default::default()
                }), cx);
            }).unwrap();
            // GPUI adds the wheel delta immediately and clamps it during
            // prepaint, before applying the offset to the panel hitboxes.
            frames(window, cx);
            window.update(cx, |ed, window, cx| {
                let engine = dock_engine(window, cx).expect("retained horizontal dock engine after wheel");
                assert_eq!(engine.bounds(), viewport_bounds, "scrolling keeps the viewport fixed");
                assert_eq!(engine.offset().x, -engine.max_offset().x, "wheel reaches the last column");
                assert_eq!(rail(window, cx), rail_bounds, "scrolling leaves the rail fixed");
                let oldest = action_bounds(window, Role::Button, oldest_label, cx);
                assert!(oldest.left() >= viewport_bounds.left() && oldest.right() <= viewport_bounds.right());
                assert!((oldest.left() - oldest_before.left() + engine.max_offset().x).as_f32().abs() <= 1.0);
                for tab in RightDockTab::ORDER.into_iter().take(count) {
                    ed.toggle_right_panel(tab, cx);
                }
            }).unwrap();
            frames(window, cx);
            window.update(cx, |_, window, cx| {
                assert_eq!(rail(window, cx), rail_bounds, "rail stays at the window edge when every column closes");
                assert!(dock_engine(window, cx).is_none(), "rail-only layout has no panel viewport");
                assert!(!has_splitter(window, cx), "rail-only layout has no resize handle");
                assert_eq!(reopen(window, cx), reopen_bounds);
            }).unwrap();
            cx.update_window(window.into(), |_, window, cx| {
                let position = reopen_bounds.center();
                window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
                    position, button: MouseButton::Left, ..Default::default()
                }), cx);
                window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
                    position, button: MouseButton::Left, ..Default::default()
                }), cx);
            }).unwrap();
            frames(window, cx);
            window.update(cx, |ed, window, cx| {
                assert!(ed.layout.panel_open(RightDockTab::VoiceTimbre), "rail button reopens its panel");
                assert!(!ed.layout.panel_open(RightDockTab::RenderInserts), "the other rail button remains closed");
                assert!(dock_engine(window, cx).is_some(), "reopening restores the panel viewport");
                assert_eq!(rail(window, cx), rail_bounds, "reopening keeps the rail fixed");
                assert_eq!(reopen(window, cx), reopen_bounds);
            }).unwrap();
        }
    }
}

#[cfg(test)]
mod diagnostic_priority_tests {
    use super::prioritized_diagnostics;
    use verdant_backend::{Diagnostic, PhrasePlan, Route, Severity};
    use verdant_domain::{NoteId, TrackId};

    #[test]
    fn groups_approximations_per_track_after_blocking_errors() {
        let warning = |id: NoteId| Diagnostic {
            code: "W_PHONEME_APPROXIMATION", severity: Severity::Warning, note_id: Some(id),
            message: "使用已选择的跨语言近似音素映射".into(), detail: String::new(),
        };
        let mut first = PhrasePlan {
            track: TrackId("low-octaves".into()), route: Route::VerdantVoice,
            phrases: Vec::new(), blocked: Vec::new(),
            diagnostics: (0..20).map(|i| warning(NoteId(format!("approx-{i}")))).collect(),
        };
        first.diagnostics.insert(1, Diagnostic {
            code: "W_OTHER", severity: Severity::Warning, note_id: None,
            message: "另一条提示".into(), detail: String::new(),
        });
        let c7 = NoteId("c7-note".into());
        first.diagnostics.push(Diagnostic {
            code: "E_PITCH_RANGE", severity: Severity::Error, note_id: Some(c7.clone()),
            message: "C7 超出音域".into(), detail: String::new(),
        });
        let c8 = NoteId("c8-note".into());
        let second = PhrasePlan {
            track: TrackId("high-octave".into()), route: Route::VerdantVoice,
            phrases: Vec::new(), blocked: Vec::new(),
            diagnostics: vec![warning(NoteId("other-track".into())), Diagnostic {
                code: "E_PITCH_RANGE", severity: Severity::Error, note_id: Some(c8.clone()),
                message: "C8 超出音域".into(), detail: String::new(),
            }],
        };
        let plans = [first, second];
        let (visible, omitted) = prioritized_diagnostics(&plans, 14);
        assert_eq!(visible.len(), 5);
        assert_eq!(omitted, 0);
        assert_eq!(visible[0].track, &plans[0].track);
        assert_eq!(visible[0].diagnostic.note_id.as_ref(), Some(&c7));
        assert_eq!(visible[1].track, &plans[1].track);
        assert_eq!(visible[1].diagnostic.note_id.as_ref(), Some(&c8));
        assert_eq!(visible[2].track, &plans[0].track);
        assert_eq!(visible[2].approximations, Some(20));
        assert_eq!(visible[2].diagnostic.note_id.as_ref(), Some(&NoteId("approx-0".into())));
        assert_eq!(visible[3].diagnostic.code, "W_OTHER");
        assert_eq!(visible[3].approximations, None);
        assert_eq!(visible[4].track, &plans[1].track);
        assert_eq!(visible[4].approximations, Some(1));

        let (visible, omitted) = prioritized_diagnostics(&plans, 3);
        assert_eq!(visible.len(), 3);
        assert_eq!(visible[2].approximations, Some(20));
        assert_eq!(omitted, 2);
        let (_, omitted) = prioritized_diagnostics(&plans, 2);
        assert_eq!(omitted, 22);
    }
}
