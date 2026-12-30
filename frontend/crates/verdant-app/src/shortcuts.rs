//! Declarative keyboard shortcut table & discoverable platform-aware cheat sheet.
//! All application shortcuts directly emit [`crate::commands::AppCommand`].

use std::cell::RefCell;

use gpui::{
    Action, App, AppContext, Bounds, Context, IntoElement, KeyBinding,
    KeyBindingContextPredicate, Render, Role, SharedString, Window, WindowBounds, WindowHandle, WindowOptions,
    div, prelude::*, px, size, svg,
};
use verdant_domain::editing::Interpolation;
use verdant_exchange::Format;

use crate::commands::AppCommand;
use crate::editor::integrations::IntegrationAction;
use crate::editor::{Bottom, Tool};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    App,
    Document,
    Workspace,
    Arrange,
    Roll,
    Notes,
    Timeline,
    Escape,
    Text,
    Lyric,
}

impl Scope {
    fn predicate(self) -> &'static str {
        match self {
            Self::App => "Verdant",
            Self::Document => "Verdant && !LyricEditor && !TextPrompt",
            Self::Workspace => "(Arrange || PianoRoll || Mixer || NoteTable) && !LyricEditor && !TextPrompt",
            Self::Arrange => "Arrange && !LyricEditor && !TextPrompt",
            Self::Roll => "PianoRoll && !LyricEditor && !TextPrompt",
            Self::Notes => "(PianoRoll || NoteTable) && !LyricEditor && !TextPrompt",
            Self::Timeline => "(Arrange || PianoRoll || Mixer) && !LyricEditor && !TextPrompt",
            Self::Escape => "(Arrange || PianoRoll || Mixer || NoteTable || TimelineScrollbar) && !NoteTablePoint && !LyricEditor && !TextPrompt",
            Self::Text => "LyricEditor || TextPrompt",
            Self::Lyric => "LyricEditor",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::App => "应用",
            Self::Document => "应用（文本输入外）",
            Self::Workspace => "工作区",
            Self::Arrange => "轨道区",
            Self::Roll => "钢琴卷帘",
            Self::Notes => "钢琴卷帘 / 音符表",
            Self::Timeline => "轨道区 / 卷帘 / 混音器",
            Self::Escape => "工作区（控制点外）",
            Self::Text => "歌词 / 文本框",
            Self::Lyric => "歌词框",
        }
    }
}

struct Shortcut {
    keys: &'static str,
    group: &'static str,
    label: &'static str,
    scope: Scope,
    target: ShortcutTarget,
}

#[derive(Clone, Copy)]
enum ShortcutTarget {
    Application(fn() -> AppCommand),
    #[allow(dead_code)]
    NativeText(TextCommand),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextCommand {
    Submit,
    Advance,
    Retreat,
    Cancel,
    Undo,
    Redo,
    Space,
    Backspace,
    Delete,
    Left,
    Right,
    SelectLeft,
    SelectRight,
    Home,
    End,
    SelectAll,
    Paste,
}

macro_rules! shortcut {
    ($group:literal, ($keys:literal, $scope:ident, $label:literal, text::$command:ident)) => {
        Shortcut {
            keys: $keys,
            group: $group,
            label: $label,
            scope: Scope::$scope,
            target: ShortcutTarget::NativeText(TextCommand::$command),
        }
    };
    ($group:literal, ($keys:literal, $scope:ident, $label:literal, $cmd:expr)) => {
        Shortcut {
            keys: $keys,
            group: $group,
            label: $label,
            scope: Scope::$scope,
            target: ShortcutTarget::Application(|| $cmd),
        }
    };
}

macro_rules! shortcuts {
    ($($group:literal => [$($entry:tt),* $(,)?]),* $(,)?) => {
        static SHORTCUTS: &[Shortcut] = &[$($(shortcut!($group, $entry)),*),*];
    };
}

shortcuts![
    "应用与工程" => [
        ("secondary-z", Document, "撤销", AppCommand::Undo),
        ("secondary-shift-z", Document, "重做", AppCommand::Redo),
        ("secondary-y", Document, "重做", AppCommand::Redo),
        ("secondary-shift-h", App, "撤销历史…", AppCommand::ShowHistory),
        ("secondary-n", App, "新建工程", AppCommand::NewProject),
        ("secondary-o", App, "打开工程…", AppCommand::OpenProject),
        ("secondary-s", App, "存储", AppCommand::Save),
        ("secondary-shift-s", App, "另存为…", AppCommand::SaveAs),
        ("secondary-shift-o", App, "最近工程…", AppCommand::RecentProjects),
        ("secondary-alt-o", App, "恢复工程…", AppCommand::RecoverProjects),
        ("secondary-k f r", App, "还原到手动保存版本", AppCommand::RevertProject),
        ("secondary-shift-e", App, "导出工程…", AppCommand::ExportProject),
        ("secondary-alt-e", App, "导出 WAV（含插件）…", AppCommand::ExportAudio),
        ("secondary-enter", App, "立即渲染", AppCommand::RenderNow),
        ("secondary-.", App, "取消渲染", AppCommand::CancelRender),
        ("secondary-shift-r", App, "自动渲染开关", AppCommand::ToggleAutoRender),
        ("secondary-alt-r", App, "重启后端", AppCommand::StartWorker),
        ("f1", App, "键盘快捷键", AppCommand::ShowShortcuts),
        ("secondary-/", App, "键盘快捷键", AppCommand::ShowShortcuts),
        ("shift-f1", App, "开源软件与研究引用…", AppCommand::ShowDisclosures),
        ("secondary-q", App, "退出 Verdant", AppCommand::Quit),
    ],
    "音符与歌词" => [
        ("secondary-c", Workspace, "复制音符", AppCommand::Copy),
        ("secondary-x", Workspace, "剪切音符", AppCommand::Cut),
        ("secondary-v", Workspace, "粘贴音符", AppCommand::Paste),
        ("secondary-d", Workspace, "复制一份音符", AppCommand::Duplicate),
        ("secondary-a", Notes, "全选音符", AppCommand::SelectAll),
        ("delete", Roll, "删除选中音符", AppCommand::DeleteSelection),
        ("backspace", Roll, "删除选中音符", AppCommand::DeleteSelection),
        ("secondary-shift-j", Workspace, "在播放头分割音符", AppCommand::SplitNotes),
        ("secondary-j", Workspace, "连接音符", AppCommand::JoinNotes),
        ("q", Roll, "量化到当前网格", AppCommand::QuantizeNotes),
        ("alt-q", Roll, "闭合一格内间隙", AppCommand::CloseGaps),
        ("shift-q", Roll, "消除重叠", AppCommand::RemoveOverlaps),
        ("secondary-alt-m", Workspace, "音符静音 / 取消", AppCommand::MuteNotes),
        ("secondary-shift-l", Workspace, "批量歌词…", AppCommand::BatchLyrics(false)),
        ("secondary-k l c", Workspace, "逐字歌词…", AppCommand::BatchLyrics(true)),
        ("secondary-k l left", Workspace, "歌词循环左移", AppCommand::ShiftLyrics(false)),
        ("secondary-k l right", Workspace, "歌词循环右移", AppCommand::ShiftLyrics(true)),
        ("secondary-k l e", Workspace, "同音节延续", AppCommand::ContinueSyllable),
    ],
    "走带与速度" => [
        ("space", Workspace, "播放 / 暂停", AppCommand::TogglePlay),
        ("shift-space", Workspace, "停止", AppCommand::Stop),
        ("home", Timeline, "回到开头", AppCommand::GoToStart),
        ("enter", Arrange, "回到开头", AppCommand::GoToStart),
        (",", Workspace, "向前一小节", AppCommand::BackBar),
        (".", Workspace, "向后一小节", AppCommand::ForwardBar),
        ("secondary-l", Workspace, "循环所选音符", AppCommand::RepeatSelection),
        ("c", Workspace, "循环播放开关", AppCommand::ToggleLoop),
        ("shift-c", Workspace, "节拍器开关", AppCommand::ToggleMetronome),
        ("secondary-k [", Workspace, "播放头设为循环起点", AppCommand::LoopStart(None)),
        ("secondary-k ]", Workspace, "播放头设为循环终点", AppCommand::LoopEnd(None)),
        ("secondary-k c 0", Workspace, "无预备拍", AppCommand::SetCountIn(0)),
        ("secondary-k c 1", Workspace, "一小节预备拍", AppCommand::SetCountIn(1)),
        ("secondary-k c 2", Workspace, "两小节预备拍", AppCommand::SetCountIn(2)),
        ("secondary-k t t", Workspace, "编辑当前位置速度…", AppCommand::EditTempo(None)),
        ("secondary-k t m", Workspace, "编辑当前位置拍号…", AppCommand::EditMeter(None)),
        ("secondary-k t delete", Workspace, "删除当前位置速度事件", AppCommand::DeleteTempo(None)),
        ("secondary-k t backspace", Workspace, "删除当前位置拍号事件", AppCommand::DeleteMeter(None)),
        ("alt-=", Workspace, "速度增加 1 BPM", AppCommand::TempoUp),
        ("alt--", Workspace, "速度减少 1 BPM", AppCommand::TempoDown),
    ],
    "轨道" => [
        ("secondary-alt-n", App, "新建轨道", AppCommand::AddTrack),
        ("secondary-backspace", Document, "删除轨道", AppCommand::DeleteTrack(None)),
        ("up", Arrange, "上一条轨道", AppCommand::PrevTrack),
        ("down", Arrange, "下一条轨道", AppCommand::NextTrack),
        ("m", Workspace, "轨道静音开关", AppCommand::MuteTrack(None)),
        ("s", Workspace, "轨道独奏开关", AppCommand::SoloTrack(None)),
        ("secondary-k t r", Workspace, "重命名轨道…", AppCommand::RenameTrack(None)),
        ("secondary-k t up", Workspace, "轨道上移", AppCommand::MoveTrack(None, -1)),
        ("secondary-k t down", Workspace, "轨道下移", AppCommand::MoveTrack(None, 1)),
        ("secondary-k t d", Workspace, "复制轨道", AppCommand::DuplicateTrack(None)),
    ],
    "显示与工具" => [
        ("i", Workspace, "检查器", AppCommand::ToggleInspector),
        ("e", Workspace, "编辑器", AppCommand::ShowBottom(Bottom::Editor)),
        ("x", Workspace, "混音器", AppCommand::ShowBottom(Bottom::Mixer)),
        ("t", Workspace, "键盘音符表", AppCommand::ShowBottom(Bottom::Table)),
        ("1", Workspace, "指针工具", AppCommand::SetTool(Tool::Pointer)),
        ("2", Workspace, "铅笔工具", AppCommand::SetTool(Tool::Pencil)),
        ("3", Workspace, "橡皮擦工具", AppCommand::SetTool(Tool::Eraser)),
        ("4", Workspace, "音高曲线工具", AppCommand::SetTool(Tool::Pitch)),
    ],
    "钢琴卷帘" => [
        ("left", Roll, "上一个音符", AppCommand::SelectPrev),
        ("right", Roll, "下一个音符", AppCommand::SelectNext),
        ("enter", Roll, "编辑歌词", AppCommand::EditSelectedLyric),
        ("escape", Escape, "取消操作 / 清除选择", AppCommand::Escape),
        ("secondary-left", Roll, "左移一格", AppCommand::NudgeLeft),
        ("secondary-right", Roll, "右移一格", AppCommand::NudgeRight),
        ("secondary-up", Roll, "升高半音", AppCommand::NudgeUp),
        ("secondary-down", Roll, "降低半音", AppCommand::NudgeDown),
        ("secondary-shift-left", Roll, "左移一小节", AppCommand::NudgeLeftBar),
        ("secondary-shift-right", Roll, "右移一小节", AppCommand::NudgeRightBar),
        ("secondary-shift-up", Roll, "升高八度", AppCommand::NudgeUpOctave),
        ("secondary-shift-down", Roll, "降低八度", AppCommand::NudgeDownOctave),
        ("secondary-=", Roll, "放大时间轴", AppCommand::ZoomIn),
        ("secondary--", Roll, "缩小时间轴", AppCommand::ZoomOut),
        ("f", Roll, "跟随播放头", AppCommand::ToggleFollow),
        ("p", Roll, "显示 F0", AppCommand::ToggleF0Overlay),
        ("v", Roll, "颤音开关", AppCommand::ToggleVibrato),
        ("secondary-k v", Roll, "颤音淡入淡出和相位…", AppCommand::VibratoShape),
        ("alt-a", Roll, "显式元音 a", AppCommand::SetVowel("a")),
        ("alt-i", Roll, "显式元音 i", AppCommand::SetVowel("i")),
        ("alt-u", Roll, "显式元音 u", AppCommand::SetVowel("u")),
        ("alt-e", Roll, "显式元音 e", AppCommand::SetVowel("e")),
        ("alt-o", Roll, "显式元音 o", AppCommand::SetVowel("o")),
        ("[", Roll, "网格变粗", AppCommand::GridCoarser),
        ("]", Roll, "网格变细", AppCommand::GridFiner),
    ],
    "参数曲线" => [
        ("secondary-k a a", Workspace, "选择当前参数的全部控制点", AppCommand::SelectPoints),
        ("secondary-k a c", Workspace, "清除控制点选择", AppCommand::ClearPoints),
        ("secondary-k a t", Workspace, "变换控制点…", AppCommand::TransformPoints),
        ("secondary-k a l", Workspace, "线性插值", AppCommand::SetInterpolation(Interpolation::Linear)),
        ("secondary-k a h", Workspace, "保持插值", AppCommand::SetInterpolation(Interpolation::Hold)),
        ("secondary-k a s", Workspace, "余弦插值", AppCommand::SetInterpolation(Interpolation::Cosine)),
        ("secondary-k a m", Workspace, "三次插值", AppCommand::SetInterpolation(Interpolation::Cubic)),
    ],
    "声部音符组" => [
        ("secondary-g", Workspace, "从选中音符创建音符组", AppCommand::CreatePart),
        ("secondary-shift-g", Workspace, "解散音符组（保留音符）", AppCommand::DissolvePart),
        ("secondary-k p r", Workspace, "音符组重命名…", AppCommand::RenamePart),
        ("secondary-k p m", Workspace, "音符组开始位置…", AppCommand::MovePart),
        ("secondary-k p t", Workspace, "裁剪音符组…", AppCommand::TrimPart),
        ("secondary-k p s", Workspace, "在播放头分割音符组", AppCommand::SplitPart(None)),
        ("secondary-k p j", Workspace, "连接右侧音符组", AppCommand::JoinPart),
        ("secondary-k p d", Workspace, "独立复制音符组", AppCommand::DuplicatePart(false)),
        ("secondary-k p l", Workspace, "链接重复音符组", AppCommand::DuplicatePart(true)),
        ("secondary-k p u", Workspace, "取消音符组链接", AppCommand::UnlinkPart),
        ("secondary-k p space", Workspace, "音符组静音开关", AppCommand::MutePart),
        ("secondary-k p delete", Workspace, "删除音符组", AppCommand::DeletePart),
    ],
    "歌手与词典" => [
        ("secondary-k i s", Workspace, "选择轨道歌手…", AppCommand::Integration(IntegrationAction::Singers)),
        ("secondary-k i p", Workspace, "选择读音器…", AppCommand::Integration(IntegrationAction::Phonemizers)),
        ("secondary-k d d", Workspace, "用户读音词典…", AppCommand::Integration(IntegrationAction::Dictionary)),
        ("secondary-k d n", Workspace, "添加词典词条…", AppCommand::Integration(IntegrationAction::AddDictionaryEntry)),
        ("secondary-k d i", Workspace, "导入词典…", AppCommand::Integration(IntegrationAction::ImportDictionary)),
        ("secondary-k d e", Workspace, "导出词典…", AppCommand::Integration(IntegrationAction::ExportDictionary)),
    ],
    "MIDI、音频与自动化" => [
        ("secondary-k r r", Workspace, "MIDI 输入录音…", AppCommand::Integration(IntegrationAction::MidiPorts)),
        ("secondary-k r enter", Workspace, "完成 MIDI 录音", AppCommand::Integration(IntegrationAction::FinishRecording)),
        ("secondary-k r escape", Workspace, "取消 MIDI 录音", AppCommand::Integration(IntegrationAction::CancelRecording)),
        ("secondary-k b i", Workspace, "导入伴奏 / 参考音…", AppCommand::Integration(IntegrationAction::ImportAudio)),
        ("secondary-k b a", Workspace, "授权已保存音频…", AppCommand::Integration(IntegrationAction::AuthorizeAudio)),
        ("secondary-k b b", Workspace, "选择音频片段…", AppCommand::Integration(IntegrationAction::Clips)),
        ("secondary-k b e", Workspace, "编辑音频片段…", AppCommand::Integration(IntegrationAction::EditClip)),
        ("secondary-k b d", Workspace, "复制音频片段", AppCommand::Integration(IntegrationAction::DuplicateClip)),
        ("secondary-k b delete", Workspace, "删除音频片段", AppCommand::Integration(IntegrationAction::DeleteClip)),
        ("secondary-k b r", Workspace, "重新定位音源…", AppCommand::Integration(IntegrationAction::RelinkClip)),
        ("secondary-shift-a", Workspace, "自动化曲线…", AppCommand::Integration(IntegrationAction::Automation)),
    ],
    "导出与交换" => [
        ("secondary-e m", Workspace, "导出 MIDI…", AppCommand::Integration(IntegrationAction::ScoreExport(Format::Midi))),
        ("secondary-e u", Workspace, "导出 UST…", AppCommand::Integration(IntegrationAction::ScoreExport(Format::Ust))),
        ("secondary-e x", Workspace, "导出 USTX…", AppCommand::Integration(IntegrationAction::ScoreExport(Format::Ustx))),
        ("secondary-e s", Workspace, "导出 SVP…", AppCommand::Integration(IntegrationAction::ScoreExport(Format::Svp))),
        ("secondary-e v", Workspace, "导出 VSQX…", AppCommand::Integration(IntegrationAction::ScoreExport(Format::Vsqx))),
        ("secondary-e p", Workspace, "导出 VPR…", AppCommand::Integration(IntegrationAction::ScoreExport(Format::Vpr))),
        ("secondary-e o", Workspace, "音频导出选项…", AppCommand::ExportSettings),
        ("secondary-e r", Workspace, "导入 / 导出报告…", AppCommand::Integration(IntegrationAction::Report)),
    ],
    "辅助显示与试听" => [
        ("secondary-k s s", Workspace, "音阶高亮设置…", AppCommand::Integration(IntegrationAction::Scale)),
        ("secondary-k s o", Workspace, "其他轨道音符叠加", AppCommand::ToggleOtherTracks),
        ("secondary-k s 3", Workspace, "三个参数面板", AppCommand::ToggleThreeLanes),
        ("secondary-k s a", Workspace, "试听所选音高（参考正弦音）", AppCommand::Integration(IntegrationAction::AuditionSelection)),
    ],
    "文本输入" => [
        ("enter", Text, "提交文本", text::Submit),
        ("tab", Lyric, "提交并编辑下一个音符", text::Advance),
        ("shift-tab", Lyric, "提交并编辑上一个音符", text::Retreat),
        ("escape", Text, "取消文本编辑", text::Cancel),
        ("secondary-z", Text, "撤销文本编辑", text::Undo),
        ("secondary-shift-z", Text, "重做文本输入", text::Redo),
        ("secondary-y", Text, "重做文本输入", text::Redo),
        ("space", Text, "输入空格", text::Space),
        ("backspace", Text, "删除前一个字符", text::Backspace),
        ("delete", Text, "删除后一个字符", text::Delete),
        ("left", Text, "光标左移", text::Left),
        ("right", Text, "光标右移", text::Right),
        ("shift-left", Text, "向左扩选文本", text::SelectLeft),
        ("shift-right", Text, "向右扩选文本", text::SelectRight),
        ("home", Text, "文本开头", text::Home),
        ("end", Text, "文本末尾", text::End),
        ("secondary-a", Text, "全选文本", text::SelectAll),
        ("secondary-v", Text, "粘贴文本", text::Paste),
    ],
];

pub fn bindings(cx: &App) -> Vec<KeyBinding> {
    SHORTCUTS
        .iter()
        .filter_map(|s| {
            let ShortcutTarget::Application(command) = s.target else {
                return None;
            };
            let predicate = KeyBindingContextPredicate::parse(s.scope.predicate())
                .expect("static shortcut context");
            Some(
                KeyBinding::load(
                    s.keys,
                    command().boxed_clone(),
                    Some(predicate.into()),
                    false,
                    None,
                    cx,
                )
                .expect("static shortcut keys"),
            )
        })
        .collect()
}

#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn native_text_shortcuts() -> impl Iterator<Item = (TextCommand, &'static str)> {
    SHORTCUTS.iter().filter_map(|shortcut| match shortcut.target {
        ShortcutTarget::NativeText(command) => Some((command, shortcut.keys)),
        ShortcutTarget::Application(_) => None,
    })
}

struct ShortcutRow {
    shortcut: &'static Shortcut,
    keys: gpui::SharedString,
}

fn cheat_sheet(mac: bool) -> Vec<ShortcutRow> {
    SHORTCUTS
        .iter()
        .map(|shortcut| ShortcutRow {
            shortcut,
            keys: display_keys(shortcut.keys, mac).into(),
        })
        .collect()
}

fn display_keys(keys: &str, mac: bool) -> String {
    let mut output = String::with_capacity(keys.len() + 16);
    for (index, mut stroke) in keys.split_whitespace().enumerate() {
        if index > 0 {
            output.push_str(" → ");
        }
        loop {
            if let Some(rest) = stroke.strip_prefix("secondary-") {
                output.push_str(if mac { "⌘+" } else { "Ctrl+" });
                stroke = rest;
            } else if let Some(rest) = stroke.strip_prefix("shift-") {
                output.push_str("Shift+");
                stroke = rest;
            } else if let Some(rest) = stroke.strip_prefix("alt-") {
                output.push_str(if mac { "⌥+" } else { "Alt+" });
                stroke = rest;
            } else {
                break;
            }
        }
        output.push_str(stroke);
    }
    output
}

thread_local! {
    static OPEN: RefCell<Option<WindowHandle<Shortcuts>>> = const { RefCell::new(None) };
}

pub struct Shortcuts {
    font: gpui::SharedString,
    rows: Vec<ShortcutRow>,
}

pub fn open(cx: &mut App) {
    if let Some(h) = OPEN.with(|o| *o.borrow()) {
        if h.update(cx, |_, window, _| window.activate_window()).is_ok() {
            return;
        }
    }
    let font: gpui::SharedString = crate::theme::system_ui_font(&cx.text_system().all_font_names()).into();
    let bounds = Bounds::centered(None, size(px(760.0), px(700.0)), cx);
    crate::windows::open(
        cx,
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            app_id: Some("verdant".into()),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("键盘快捷键 — Verdant");
            cx.new(|_| Shortcuts {
                font,
                rows: cheat_sheet(cfg!(target_os = "macos")),
            })
        },
        |result, _| {
            if let Ok(h) = result {
                OPEN.with(|o| *o.borrow_mut() = Some(h));
            }
        },
    );
}

impl Render for Shortcuts {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let th = crate::ui::adw::theme();
        crate::ui::scroll::viewport("shortcuts", "键盘快捷键", crate::ui::scroll::ScrollAxis::Vertical)
            .size_full()
            .bg(th.surface)
            .text_color(th.text)
            .font(crate::theme::ui_font(self.font.clone()))
            .flex()
            .flex_col()
            .pb(px(20.0))
            .child(
                div().mx(px(12.0)).mt(px(16.0)).text_sm().text_color(th.text_secondary)
                    .child("箭头表示依次按键：先松开前一组，再按下一键。单字母只在工作区生效；输入法组词时由文本框接管。"),
            )
            .children(self.rows.chunk_by(|a, b| a.shortcut.group == b.shortcut.group).map(|group| {
                group.iter().fold(crate::view::section(group[0].shortcut.group, th), |section, row| {
                    section.child(
                        div()
                            .id(SharedString::from(format!("{}-{}", row.keys, row.shortcut.label)))
                            .role(Role::ListItem)
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .text_sm()
                            .child(div().flex_none().child(row.shortcut.label))
                            .child(div().flex_1().min_w_0().truncate().text_xs().text_color(th.text_secondary).child(row.shortcut.scope.label()))
                            .child(key_caps(&row.keys, th)),
                    )
                })
            }))
    }
}

/// Each key as a cap. An arrow stands between chords that follow one another.
fn key_caps(keys: &str, th: crate::theme::Theme) -> gpui::Div {
    let mut caps = div().flex_none().flex().items_center().gap(px(4.0));
    for (index, chord) in keys.split(" → ").enumerate() {
        if index > 0 {
            caps = caps.child(svg().path(crate::assets::icon("chevron-right")).size(px(12.0)).text_color(th.text_tertiary));
        }
        // A chord of the plus key itself ends in two of them.
        let (held, last) = match chord.strip_suffix('+') {
            Some(rest) => (rest.trim_end_matches('+'), "+"),
            None => chord.rsplit_once('+').unwrap_or(("", chord)),
        };
        for key in held.split('+').filter(|key| !key.is_empty()).chain([last]) {
            let name = if key.chars().count() == 1 { key.to_uppercase() } else { key.to_string() };
            caps = caps.child(
                div().min_w(px(24.0)).h(px(24.0)).px(px(7.0)).flex().items_center().justify_center()
                    .rounded(px(6.0)).bg(th.control).text_xs().child(name),
            );
        }
    }
    caps
}

#[cfg(test)]
#[path = "shortcut_tests.rs"]
mod tests;
