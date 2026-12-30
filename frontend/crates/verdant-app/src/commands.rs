//! Unified application command enum, native menu bar, numeric/select metadata,
//! and the undo history panel.
//!
//! Replaces `actions.rs`, `generated/controls.rs`, `MenuAction`, `WorkflowAction`,
//! `WorkflowShortcut`, `FileCommand`, `CommandId`, and `SuiteAction` with one
//! compile-time-exhaustive `AppCommand` GPUI action.

use std::cell::RefCell;
use std::ops::Range;
use std::path::PathBuf;

use gpui::{
    App, AppContext, Bounds, Context, Hsla, IntoElement, Render, Role, SharedString,
    UniformListScrollHandle, WeakEntity, Window, WindowBounds, WindowHandle, WindowOptions, div,
    prelude::*, px, size, uniform_list,
};
#[cfg(not(target_os = "android"))]
use gpui::{Menu, MenuItem as OsMenuItem};
use verdant_domain::automation::{AutomationTarget, Interpolation as AutomationInterpolation};
use verdant_domain::editing::Interpolation;
use verdant_domain::model::{NoteModulationParameter, VibratoPreset};
use verdant_domain::{Command, CommandBatch, NoteId, TrackId, Vibrato};

use crate::devices::DeviceTarget;
use crate::editor::integrations::IntegrationAction;
use crate::editor::{Bottom, Editor, LaneTool, Tool, TopMenu};
use crate::export::ExportSetting;
use crate::ui::collection::{CollectionEvent, CollectionHandle, CollectionMode, CollectionProps, collection, reveal_uniform_item};
use crate::ui::controls::{Action, Activation, action};
use crate::ui::scroll::Engine;
use crate::ui::UiAuthority;

/// Deterministic parameter assignment payload (`Eq`-compatible via bit representation).
#[derive(Clone, Debug)]
pub struct ParamWrite {
    pub id: String,
    pub value: f64,
}

impl ParamWrite {
    pub fn new(id: impl Into<String>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
        }
    }
}

impl PartialEq for ParamWrite {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.value.to_bits() == other.value.to_bits()
    }
}

impl Eq for ParamWrite {}

/// Toolbar/workspace actions scoped to a built-in device card or native window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SuiteCommand {
    Compare(usize),
    CopyComparison,
    Reset,
    Library(String),
    ToggleWetLock,
    SelectBand(usize),
    ToggleSolo(usize),
}

/// The single canonical command type across menus, buttons, toolbar toggles,
/// keyboard shortcuts, device cards, and workflow integrations.
#[derive(Clone, Debug, PartialEq, Eq, gpui::Action)]
#[action(namespace = verdant, no_json)]
pub enum AppCommand {
    // ---- Application & File / Project ----------------------------------------
    NewProject,
    OpenProject,
    FileMenu,
    RecentProjects,
    RecoverProjects,
    RevertProject,
    OpenRecent(PathBuf),
    Save,
    SaveAs,
    ExportProject,
    ExportAudio,
    ExportSettings,
    ExportSetting(ExportSetting),
    ImportScore(verdant_exchange::Format),
    ExportScore(verdant_exchange::Format),
    ChooseExample,
    OpenBuiltinExample(String),
    ExampleCredits,
    OpenAudition(PathBuf),
    AuditionProjects,
    ShowHistory,
    ShowShortcuts,
    ShowDisclosures,
    Quit,

    // ---- Edit / Selection / Notes / Lyrics ----------------------------------
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    PasteAtTick(i64),
    Duplicate,
    DeleteSelection,
    SelectAll,
    EditLyric(NoteId),
    EditSelectedLyric,
    AddNoteAt(i64, i32),
    SplitNotes,
    SplitAt(i64),
    JoinNotes,
    QuantizeNotes,
    CloseGaps,
    RemoveOverlaps,
    MuteNotes,
    BatchLyrics(bool),
    ShiftLyrics(bool),
    ContinueSyllable,
    VibratoShape,
    ToggleVibrato,
    SetVowel(&'static str),
    NudgeLeft,
    NudgeRight,
    NudgeUp,
    NudgeDown,
    NudgeLeftBar,
    NudgeRightBar,
    NudgeUpOctave,
    NudgeDownOctave,
    SelectPrev,
    SelectNext,
    Escape,

    // ---- Tools / Curves / Phonemes / Parts ----------------------------------
    SetTool(Tool),
    SetLaneTool(LaneTool),
    CopyCurve,
    PasteCurve,
    PasteCurveAt(i64),
    SelectPoints,
    ClearPoints,
    TransformPoints,
    SetInterpolation(Interpolation),
    OpenTransformPoints,
    OpenScaleDialog,
    #[allow(dead_code)]
    OpenVibratoDialog,
    TogglePhonemeLane,
    ToggleTempoLane,
    ToggleOtherTracks,
    ToggleThreeLanes,
    ToggleF0Overlay,
    ResetPhonemeDurations(NoteId),
    TogglePhonemeApproximation(NoteId),
    #[allow(dead_code)]
    TogglePhonemeTiming,
    ToggleOutputTransients,
    CreatePart,
    CreatePartAt(TrackId, i64),
    SelectPart(String),
    RenamePart,
    MovePart,
    TrimPart,
    SplitPart(Option<i64>),
    JoinPart,
    DissolvePart,
    DuplicatePart(bool),
    UnlinkPart,
    MutePart,
    DeletePart,

    // ---- Transport / Meter / Tempo / Grid -----------------------------------
    TogglePlay,
    Stop,
    GoToStart,
    SeekTick(i64),
    BackBar,
    ForwardBar,
    RepeatSelection,
    ToggleLoop,
    LoopStart(Option<i64>),
    LoopEnd(Option<i64>),
    ToggleMetronome,
    SetCountIn(u32),
    #[allow(dead_code)]
    ToggleExportClick,
    TempoUp,
    TempoDown,
    EditTempo(Option<i64>),
    DeleteTempo(Option<i64>),
    EditMeter(Option<i64>),
    DeleteMeter(Option<i64>),
    GoToBar,
    SetGridTicks { snap: bool, ticks: i64 },
    GridFiner,
    GridCoarser,

    // ---- View / Layout / Zoom / Select --------------------------------------
    ToggleInspector,
    ShowProperties,
    ToggleRightDock,
    ShowBottom(Bottom),
    ToggleFollow,
    ToggleTouchLayout,
    OpenMenu(TopMenu),
    ZoomIn,
    ZoomOut,
    FitView,
    FitArrange,
    SetSelect {
        id: SelectId,
        arg: CommandArg,
        option: &'static str,
    },

    // ---- Tracks / Mixer / Automation ----------------------------------------
    AddTrack,
    AddInstrumentTrack,
    DeleteTrack(Option<TrackId>),
    RenameTrack(Option<TrackId>),
    MoveTrack(Option<TrackId>, isize),
    DuplicateTrack(Option<TrackId>),
    MuteTrack(Option<TrackId>),
    SoloTrack(Option<TrackId>),
    CycleColor(TrackId),
    SetTrackLanguage {
        track: TrackId,
        language: Option<String>,
    },
    PrevTrack,
    NextTrack,
    MakeInstrumentTrack {
        track: TrackId,
        instrument: bool,
    },
    ToggleTrackAutomation(TrackId),
    #[allow(dead_code)]
    ToggleMasterMute,
    ToggleMasterAutomation,
    SelectAutomationTarget {
        track: Option<TrackId>,
        target: AutomationTarget,
    },
    AutomationPointInterp {
        target: AutomationTarget,
        tick: i64,
        interpolation: AutomationInterpolation,
    },
    DeleteAutomationPoint {
        target: AutomationTarget,
        tick: i64,
    },

    // ---- Engine / Plugins / Audio Devices -----------------------------------
    RenderNow,
    CancelRender,
    ToggleAutoRender,
    StartWorker,
    RescanPlugins,
    ChooseDevice(String),
    ReopenDevice,
    AddMasterInsert {
        format: String,
        id: String,
    },
    #[allow(dead_code)]
    AddInsert {
        track: TrackId,
        format: String,
        id: String,
    },
    PluginAdd {
        track: TrackId,
        slot: usize,
    },
    BypassInsert {
        track: TrackId,
        slot: usize,
        expected_key: Option<verdant_plugins::InsertKey>,
    },
    RemoveInsert {
        track: TrackId,
        slot: usize,
        expected_key: Option<verdant_plugins::InsertKey>,
    },
    OpenInsertEditor {
        track: TrackId,
        slot: usize,
        expected_key: Option<verdant_plugins::InsertKey>,
    },
    SetSidechain {
        target: DeviceTarget,
        slot: usize,
        expected_key: Option<verdant_plugins::InsertKey>,
        source: Option<TrackId>,
    },
    SetInstrumentPreset {
        track: TrackId,
        expected_key: verdant_plugins::InsertKey,
        preset: String,
    },
    SetHostedInstrument {
        track: TrackId,
        format: String,
        id: String,
    },
    UseBuiltinSynth {
        track: TrackId,
    },
    UseBuiltinOne {
        track: TrackId,
    },
    #[allow(dead_code)]
    SetInsertParams {
        track: TrackId,
        slot: usize,
        values: Vec<ParamWrite>,
    },
    SetDeviceParams {
        target: DeviceTarget,
        slot: usize,
        expected_key: Option<verdant_plugins::InsertKey>,
        values: Vec<ParamWrite>,
    },
    #[allow(dead_code)]
    DeviceSuite {
        target: DeviceTarget,
        slot: usize,
        expected_key: Option<verdant_plugins::InsertKey>,
        action: SuiteCommand,
    },

    // ---- Integrations -------------------------------------------------------
    Integration(IntegrationAction),
}

// ---------------------------------------------------------------------------
// Command / Numeric / Select descriptors (consolidated from generated controls)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgKind {
    None,
    Track,
    Note,
    NotePhone,
    TrackSlot,
    Text,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandArg {
    None,
    Track(TrackId),
    Note(NoteId),
    #[allow(dead_code)]
    NotePhone(NoteId, u32),
    #[allow(dead_code)]
    TrackSlot(TrackId, u32),
    #[allow(dead_code)]
    Text(SharedString),
}

impl CommandArg {
    pub fn kind(&self) -> ArgKind {
        match self {
            Self::None => ArgKind::None,
            Self::Track(_) => ArgKind::Track,
            Self::Note(_) => ArgKind::Note,
            Self::NotePhone(_, _) => ArgKind::NotePhone,
            Self::TrackSlot(_, _) => ArgKind::TrackSlot,
            Self::Text(_) => ArgKind::Text,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumericId {
    TrackGainDb,
    TrackPan,
    MasterGainDb,
    MasterPan,
    TempoBpm,
    SnapGridTicks,
    DefaultNoteTicks,
    NoteStartTick,
    NoteDurationTicks,
    NotePitchSemitone,
    NoteDetuneCents,
    VibratoPhaseDegrees,
    PortamentoCurvePercent,
    VibratoRateHz,
    VibratoDepthCents,
    VibratoDelayPercent,
    PortamentoMs,
    PhonemeInitialPercent,
    PhonemeFinalPercent,
    PhonemePercent,
    ConsonantVelocity,
}

#[derive(Clone, Copy, Debug)]
pub struct NumericSpec {
    #[allow(dead_code)]
    pub id: NumericId,
    pub label: &'static str,
    pub arg: ArgKind,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub fine_step: f64,
    pub default: f64,
    pub unit: &'static str,
    pub decimals: usize,
}

impl NumericSpec {
    #[allow(dead_code)]
    pub fn stepped(self, value: f64, direction: f64, fine: bool) -> Option<f64> {
        if !value.is_finite() || !direction.is_finite() {
            return None;
        }
        let step = if fine { self.fine_step } else { self.step };
        let next = (value + direction * step).clamp(self.min, self.max);
        (next != value).then_some(next)
    }
}

pub const NUMERICS: &[NumericSpec] = &[
    NumericSpec { id: NumericId::TrackGainDb, label: "Gain", arg: ArgKind::Track, min: -95.0, max: 6.0, step: 0.5, fine_step: 0.1, default: 0.0, unit: "dB", decimals: 1 },
    NumericSpec { id: NumericId::TrackPan, label: "Pan", arg: ArgKind::Track, min: -100.0, max: 100.0, step: 1.0, fine_step: 0.5, default: 0.0, unit: "%", decimals: 0 },
    NumericSpec { id: NumericId::MasterGainDb, label: "Master Gain", arg: ArgKind::None, min: -96.0, max: 6.0, step: 0.5, fine_step: 0.1, default: 0.0, unit: "dB", decimals: 1 },
    NumericSpec { id: NumericId::MasterPan, label: "Master Pan", arg: ArgKind::None, min: -100.0, max: 100.0, step: 1.0, fine_step: 0.5, default: 0.0, unit: "%", decimals: 0 },
    NumericSpec { id: NumericId::TempoBpm, label: "Tempo", arg: ArgKind::None, min: 40.0, max: 300.0, step: 1.0, fine_step: 0.1, default: 120.0, unit: "bpm", decimals: 1 },
    NumericSpec { id: NumericId::SnapGridTicks, label: "Snap", arg: ArgKind::None, min: 0.0, max: 1920.0, step: 120.0, fine_step: 60.0, default: 240.0, unit: "tick", decimals: 0 },
    NumericSpec { id: NumericId::DefaultNoteTicks, label: "New Note", arg: ArgKind::None, min: 1.0, max: 1920.0, step: 120.0, fine_step: 30.0, default: 480.0, unit: "tick", decimals: 0 },
    NumericSpec { id: NumericId::NoteStartTick, label: "Start", arg: ArgKind::Note, min: 0.0, max: 4294967296.0, step: 120.0, fine_step: 1.0, default: 0.0, unit: "tick", decimals: 0 },
    NumericSpec { id: NumericId::NoteDurationTicks, label: "Length", arg: ArgKind::Note, min: 1.0, max: 4294967296.0, step: 120.0, fine_step: 1.0, default: 480.0, unit: "tick", decimals: 0 },
    NumericSpec { id: NumericId::NotePitchSemitone, label: "Pitch", arg: ArgKind::Note, min: 0.0, max: 127.0, step: 1.0, fine_step: 1.0, default: 60.0, unit: "midi", decimals: 0 },
    NumericSpec { id: NumericId::NoteDetuneCents, label: "Detune", arg: ArgKind::Note, min: -50.0, max: 50.0, step: 1.0, fine_step: 0.1, default: 0.0, unit: "cent", decimals: 1 },
    NumericSpec { id: NumericId::VibratoPhaseDegrees, label: "Vibrato Phase", arg: ArgKind::None, min: 0.0, max: 360.0, step: 1.0, fine_step: 0.1, default: 0.0, unit: "°", decimals: 1 },
    NumericSpec { id: NumericId::PortamentoCurvePercent, label: "Portamento Curve", arg: ArgKind::None, min: -100.0, max: 100.0, step: 5.0, fine_step: 1.0, default: 0.0, unit: "%", decimals: 0 },
    NumericSpec { id: NumericId::VibratoRateHz, label: "Vibrato Rate", arg: ArgKind::None, min: 1.0, max: 12.0, step: 0.1, fine_step: 0.01, default: 5.5, unit: "Hz", decimals: 2 },
    NumericSpec { id: NumericId::VibratoDepthCents, label: "Vibrato Depth", arg: ArgKind::None, min: 0.0, max: 200.0, step: 1.0, fine_step: 0.5, default: 35.0, unit: "cent", decimals: 1 },
    NumericSpec { id: NumericId::VibratoDelayPercent, label: "Vibrato Delay", arg: ArgKind::None, min: 0.0, max: 100.0, step: 5.0, fine_step: 0.1, default: 35.0, unit: "%", decimals: 1 },
    NumericSpec { id: NumericId::PortamentoMs, label: "Portamento", arg: ArgKind::None, min: 0.0, max: 2000.0, step: 20.0, fine_step: 1.0, default: 0.0, unit: "ms", decimals: 0 },
    NumericSpec { id: NumericId::PhonemeInitialPercent, label: "Initial", arg: ArgKind::Note, min: 0.1, max: 99.9, step: 1.0, fine_step: 0.1, default: 22.0, unit: "%", decimals: 1 },
    NumericSpec { id: NumericId::PhonemeFinalPercent, label: "Final", arg: ArgKind::Note, min: 0.1, max: 100.0, step: 1.0, fine_step: 0.1, default: 78.0, unit: "%", decimals: 1 },
    NumericSpec { id: NumericId::PhonemePercent, label: "Phone", arg: ArgKind::NotePhone, min: 0.1, max: 100.0, step: 1.0, fine_step: 0.1, default: 100.0, unit: "%", decimals: 1 },
    NumericSpec { id: NumericId::ConsonantVelocity, label: "Consonant Velocity", arg: ArgKind::Note, min: 0.0, max: 127.0, step: 1.0, fine_step: 1.0, default: 64.0, unit: "/127", decimals: 0 },
];

pub const fn numeric(id: NumericId) -> NumericSpec {
    NUMERICS[id as usize]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericPhase {
    Preview,
    Commit,
}

pub trait NumericTarget: Sized + 'static {
    fn numeric_value(&self, id: NumericId, arg: CommandArg) -> f64;
    fn set_numeric(&mut self, id: NumericId, arg: CommandArg, value: f64, phase: NumericPhase, cx: &mut Context<Self>);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectId {
    AppearanceMode,
    CountInBars,
    PitchRangeCents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectOptionSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub hint: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
pub struct SelectSpec {
    #[allow(dead_code)]
    pub id: SelectId,
    pub label: &'static str,
    pub arg: ArgKind,
    pub default_option: &'static str,
    pub options: &'static [SelectOptionSpec],
}

impl SelectSpec {
    pub fn valid_option(self, option_id: &str) -> Option<SelectOptionSpec> {
        self.options.iter().copied().find(|o| o.id == option_id)
    }

    pub fn option_or_default(self, option_id: &str) -> SelectOptionSpec {
        self.valid_option(option_id)
            .or_else(|| self.valid_option(self.default_option))
            .expect("default option exists")
    }
}

pub const SELECTS: &[SelectSpec] = &[
    SelectSpec {
        id: SelectId::AppearanceMode,
        label: "Appearance",
        arg: ArgKind::None,
        default_option: "system",
        options: &[
            SelectOptionSpec { id: "system", label: "随系统", hint: None },
            SelectOptionSpec { id: "light", label: "浅色", hint: None },
            SelectOptionSpec { id: "dark", label: "深色", hint: None },
        ],
    },
    SelectSpec {
        id: SelectId::CountInBars,
        label: "Count-In",
        arg: ArgKind::None,
        default_option: "off",
        options: &[
            SelectOptionSpec { id: "off", label: "预备关", hint: Some("直接起播") },
            SelectOptionSpec { id: "one", label: "预备1小节", hint: Some("1 小节节拍预备") },
            SelectOptionSpec { id: "two", label: "预备2小节", hint: Some("2 小节节拍预备") },
            SelectOptionSpec { id: "four", label: "预备4小节", hint: Some("4 小节节拍预备") },
        ],
    },
    SelectSpec {
        id: SelectId::PitchRangeCents,
        label: "Pitch Bend Range",
        arg: ArgKind::None,
        default_option: "c200",
        options: &[
            SelectOptionSpec { id: "c100", label: "±100¢", hint: Some("精细半音视图") },
            SelectOptionSpec { id: "c200", label: "±200¢", hint: Some("标准全音视图") },
            SelectOptionSpec { id: "c1200", label: "±1200¢", hint: Some("八度大跨度滑音") },
        ],
    },
];

pub const fn select(id: SelectId) -> SelectSpec {
    SELECTS[id as usize]
}

pub trait SelectTarget: Sized + 'static {
    fn open_select(&mut self, id: SelectId, arg: CommandArg, anchor: gpui::Point<gpui::Pixels>, window: &mut Window, cx: &mut Context<Self>);
    fn set_select(&mut self, id: SelectId, arg: CommandArg, option_id: &'static str, window: &mut Window, cx: &mut Context<Self>);
}

#[allow(dead_code)]
pub fn dispatch_select<T: SelectTarget>(
    target: &mut T,
    id: SelectId,
    arg: CommandArg,
    option_id: &'static str,
    window: &mut Window,
    cx: &mut Context<T>,
) {
    let spec = select(id);
    assert_eq!(spec.arg, arg.kind(), "select argument mismatch");
    let validated = spec.valid_option(option_id).expect("declared select option");
    target.set_select(id, arg, validated.id, window, cx);
}

pub(crate) fn command_surface(
    ed: &Editor,
    cmd: &AppCommand,
    label: impl Into<SharedString>,
    key: impl Into<gpui::ElementId>,
    fg: Hsla,
    bg: Hsla,
    hover: Hsla,
) -> Action {
    let label: SharedString = label.into();
    action(key, label.clone())
        .authority(UiAuthority::for_editor(ed).with_scope(format!("{cmd:?}")))
        .flex()
        .items_center()
        .justify_center()
        .px(px(6.0))
        .py(px(3.0))
        .rounded(px(3.0))
        .text_xs()
        .text_color(fg)
        .bg(bg)
        .hover(move |s| s.bg(hover))
        .child(label)
}

#[allow(dead_code)]
pub(crate) fn command_button(
    ed: &Editor,
    cmd: AppCommand,
    label: impl Into<SharedString>,
    key: impl Into<gpui::ElementId>,
    fg: Hsla,
    bg: Hsla,
    hover: Hsla,
    cx: &mut Context<Editor>,
) -> Action {
    command_surface(ed, &cmd, label, key, fg, bg, hover).on_click(cx.listener(
        move |target, _: &Activation, window, cx| {
            target.run_command(cmd.clone(), window, cx);
        },
    ))
}

pub(crate) fn select_control(
    ed: &Editor,
    id: SelectId,
    arg: CommandArg,
    current_option: &str,
    key: impl Into<gpui::ElementId>,
    fg: Hsla,
    bg: Hsla,
    hover: Hsla,
    cx: &mut Context<Editor>,
) -> Action {
    let spec = select(id);
    assert_eq!(spec.arg, arg.kind(), "select argument mismatch");
    let resolved = spec.option_or_default(current_option);
    action(key, spec.label)
        .authority(UiAuthority::for_editor(ed).with_scope(format!("{id:?}:{arg:?}:{current_option}")))
        .role(Role::ComboBox)
        .flex()
        .items_center()
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(5.0))
        .text_xs()
        .text_color(fg)
        .bg(bg)
        .hover(move |s| s.bg(hover))
        .child(div().flex_1().min_w_0().truncate().child(resolved.label))
        .on_click(cx.listener(move |target, ev: &Activation, window, cx| {
            target.open_select(id, arg.clone(), ev.position(), window, cx);
        }))
}

// ---------------------------------------------------------------------------
// Application keybindings & declarative OS menu bar
// ---------------------------------------------------------------------------

pub fn bind(cx: &mut App) {
    cx.bind_keys(crate::shortcuts::bindings(cx));
}

#[cfg(not(target_os = "android"))]
pub fn menus() -> Vec<Menu> {
    let prefs = crate::files::load_prefs();
    let mut file_items = vec![
        OsMenuItem::action("新建工程", AppCommand::NewProject),
        OsMenuItem::action("最近工程…", AppCommand::RecentProjects),
        OsMenuItem::action("恢复工程…", AppCommand::RecoverProjects),
        OsMenuItem::action("还原到保存版本", AppCommand::RevertProject),
        OsMenuItem::separator(),
        OsMenuItem::action("打开…", AppCommand::OpenProject),
        OsMenuItem::action("存储", AppCommand::Save),
        OsMenuItem::action("另存为…", AppCommand::SaveAs),
        OsMenuItem::separator(),
    ];
    let imports = crate::menu::SCORE_FORMATS
        .map(|(format, name)| OsMenuItem::action(format!("从 {name} 导入…"), AppCommand::ImportScore(format)));
    let exports = crate::menu::SCORE_FORMATS
        .map(|(format, name)| OsMenuItem::action(format!("导出成 {name}…"), AppCommand::ExportScore(format)));
    file_items.push(OsMenuItem::submenu(Menu::new("导入").items(imports)));
    file_items.push(OsMenuItem::submenu(Menu::new("导出").items(exports)));
    file_items.extend([
        OsMenuItem::separator(),
        OsMenuItem::action("导出 Verdant 工程 (.verp)…", AppCommand::ExportProject),
        OsMenuItem::action("导出 WAV（含插件）…", AppCommand::ExportAudio),
        OsMenuItem::separator(),
    ]);
    let recent = crate::menu::recent_project_paths(&prefs);
    if recent.is_empty() {
        file_items.push(OsMenuItem::action("尚无最近文件", AppCommand::FileMenu).disabled(true));
    }
    for path in recent {
        file_items.push(OsMenuItem::action(
            path.display().to_string(),
            AppCommand::OpenRecent(path),
        ));
    }
    file_items.extend([
        OsMenuItem::separator(),
        OsMenuItem::action("完整文件菜单…", AppCommand::FileMenu),
    ]);
    vec![
        Menu {
            name: "Verdant".into(),
            items: vec![
                OsMenuItem::action("键盘快捷键", AppCommand::ShowShortcuts),
                OsMenuItem::action("开源软件与研究引用…", AppCommand::ShowDisclosures),
                OsMenuItem::separator(),
                OsMenuItem::action("退出 Verdant", AppCommand::Quit),
            ],
            disabled: false,
        },
        Menu {
            name: "文件".into(),
            items: file_items,
            disabled: false,
        },
        Menu {
            name: "编辑".into(),
            items: vec![
                OsMenuItem::action("撤销", AppCommand::Undo),
                OsMenuItem::action("重做", AppCommand::Redo),
                OsMenuItem::separator(),
                OsMenuItem::action("剪切音符", AppCommand::Cut),
                OsMenuItem::action("复制音符", AppCommand::Copy),
                OsMenuItem::action("粘贴音符", AppCommand::Paste),
                OsMenuItem::action("复制一份", AppCommand::Duplicate),
                OsMenuItem::action("全选", AppCommand::SelectAll),
                OsMenuItem::action("删除", AppCommand::DeleteSelection),
                OsMenuItem::action("分割音符", AppCommand::SplitNotes),
                OsMenuItem::action("连接音符", AppCommand::JoinNotes),
                OsMenuItem::action("量化音符", AppCommand::QuantizeNotes),
                OsMenuItem::action("音符静音", AppCommand::MuteNotes),
                OsMenuItem::action("批量歌词…", AppCommand::BatchLyrics(false)),
            ],
            disabled: false,
        },
        Menu {
            name: "轨道".into(),
            items: vec![
                OsMenuItem::action("新建轨道", AppCommand::AddTrack),
                OsMenuItem::action("删除轨道", AppCommand::DeleteTrack(None)),
                OsMenuItem::separator(),
                OsMenuItem::action("静音", AppCommand::MuteTrack(None)),
                OsMenuItem::action("独奏", AppCommand::SoloTrack(None)),
            ],
            disabled: false,
        },
        Menu {
            name: "显示".into(),
            items: vec![
                OsMenuItem::action("检查器", AppCommand::ToggleInspector),
                OsMenuItem::action("编辑器", AppCommand::ShowBottom(Bottom::Editor)),
                OsMenuItem::action("混音器", AppCommand::ShowBottom(Bottom::Mixer)),
                OsMenuItem::action("键盘音符表", AppCommand::ShowBottom(Bottom::Table)),
            ],
            disabled: false,
        },
        Menu {
            name: "走带".into(),
            items: vec![
                OsMenuItem::action("播放 / 暂停", AppCommand::TogglePlay),
                OsMenuItem::action("停止", AppCommand::Stop),
                OsMenuItem::action("回到开头", AppCommand::GoToStart),
                OsMenuItem::action("循环选择", AppCommand::RepeatSelection),
                OsMenuItem::action("循环播放", AppCommand::ToggleLoop),
                OsMenuItem::action("节拍器", AppCommand::ToggleMetronome),
            ],
            disabled: false,
        },
        Menu {
            name: "渲染".into(),
            items: vec![
                OsMenuItem::action("立即渲染", AppCommand::RenderNow),
                OsMenuItem::action("取消当前任务", AppCommand::CancelRender),
                OsMenuItem::action("自动渲染", AppCommand::ToggleAutoRender),
                OsMenuItem::separator(),
                OsMenuItem::action("重启后端", AppCommand::StartWorker),
            ],
            disabled: false,
        },
    ]
}

// ---------------------------------------------------------------------------
// Note modulation & vibrato helpers
// ---------------------------------------------------------------------------

fn modulation_parameter(id: NumericId) -> Option<NoteModulationParameter> {
    use NoteModulationParameter as P;
    use NumericId as N;
    match id {
        N::VibratoDelayPercent => Some(P::VibratoStart),
        N::VibratoDepthCents => Some(P::VibratoDepth),
        N::VibratoRateHz => Some(P::VibratoRate),
        N::VibratoPhaseDegrees => Some(P::VibratoPhase),
        N::PortamentoMs => Some(P::PortamentoLength),
        N::PortamentoCurvePercent => Some(P::PortamentoCurve),
        _ => None,
    }
}

fn modulation_batch(
    track: TrackId,
    mut notes: Vec<verdant_domain::Note>,
    parameter: NoteModulationParameter,
    value: f64,
    label: &str,
) -> Result<CommandBatch, &'static str> {
    for note in &mut notes {
        note.set_modulation_value(parameter, value)?;
    }
    match parameter {
        NoteModulationParameter::PortamentoCurve => Ok(CommandBatch::single(
            label,
            Command::ReplaceNotes { track, notes },
        )),
        NoteModulationParameter::PortamentoLength => Ok(CommandBatch::single(
            label,
            Command::SetPortamento {
                track,
                note_ids: notes.into_iter().map(|note| note.id).collect(),
                portamento_ms: Some(value.round() as u32),
            },
        )),
        _ => Ok(CommandBatch {
            label: label.into(),
            commands: notes
                .into_iter()
                .map(|note| Command::SetVibrato {
                    track: track.clone(),
                    note_ids: vec![note.id],
                    vibrato: note.vibrato,
                })
                .collect(),
        }),
    }
}

fn vibrato_preset_batch(
    track: TrackId,
    notes: Vec<verdant_domain::Note>,
    preset: VibratoPreset,
) -> CommandBatch {
    let commands = notes
        .into_iter()
        .map(|note| {
            let mut vibrato = note.vibrato.unwrap_or(Vibrato::DEFAULT);
            preset.apply(&mut vibrato);
            Command::SetVibrato {
                track: track.clone(),
                note_ids: vec![note.id],
                vibrato: Some(vibrato),
            }
        })
        .collect();
    CommandBatch {
        label: preset.label().into(),
        commands,
    }
}

impl Editor {
    pub fn apply_vibrato_preset(&mut self, preset: VibratoPreset, cx: &mut Context<Self>) {
        let notes = self.selected_notes();
        if notes.is_empty() {
            return;
        }
        self.commit(
            self.revision(),
            vibrato_preset_batch(self.session.track.clone(), notes, preset),
            cx,
        );
    }

    pub(crate) fn source_command_selection(&self, cmd: &AppCommand) -> Option<bool> {
        match cmd {
            AppCommand::MuteTrack(Some(id)) => self.project().track(id).map(|track| track.muted),
            AppCommand::SoloTrack(Some(id)) => self.project().track(id).map(|track| track.solo),
            AppCommand::ToggleTrackAutomation(id) => self
                .project()
                .track(id)
                .map(|_| self.automation_ui.expanded_tracks.contains(id)),
            AppCommand::ToggleMasterMute => Some(crate::mix::MasterBusSettings::from_project(self.project()).muted),
            AppCommand::ToggleMasterAutomation => Some(self.automation_ui.show_master),
            AppCommand::TogglePhonemeApproximation(id) => self
                .active_track()
                .and_then(|track| self.index.note(track, id))
                .filter(|note| note.pronunciation.alphabet.is_some())
                .map(|note| note.pronunciation.allow_approximation),
            AppCommand::ToggleLoop => Some(self.playback_settings().looping),
            AppCommand::ToggleMetronome => Some(self.playback_settings().metronome),
            AppCommand::TogglePhonemeLane => Some(self.layout.show_phoneme_lane),
            AppCommand::ToggleTempoLane => Some(self.layout.show_tempo_lane),
            AppCommand::ToggleOtherTracks => Some(self.integrations.other_tracks),
            AppCommand::ToggleF0Overlay => Some(self.show_f0),
            AppCommand::ToggleRightDock => Some(self.right_dock_visible()),
            AppCommand::TogglePhonemeTiming => Some(self.project().render_preferences.phoneme_timing.is_some()),
            AppCommand::ToggleOutputTransients => Some(self.project().render_preferences.output_transients.is_some()),
            _ => None,
        }
    }

    pub(crate) fn accept_source_command_selection(
        &mut self,
        cmd: &AppCommand,
        selected: bool,
        cx: &mut Context<Self>,
    ) {
        if self.source_command_selection(cmd).is_none_or(|current| current == selected) {
            return;
        }
        match cmd {
            AppCommand::MuteTrack(Some(id)) => self.edit_header(id, "轨道静音", cx, |h| h.muted = selected),
            AppCommand::SoloTrack(Some(id)) => self.edit_header(id, "轨道独奏", cx, |h| h.solo = selected),
            AppCommand::ToggleTrackAutomation(id) => {
                if selected {
                    self.automation_ui.expanded_tracks.insert(id.clone());
                } else {
                    self.automation_ui.expanded_tracks.remove(id);
                }
            }
            AppCommand::ToggleMasterMute => {
                self.edit_master_bus("主总线静音", cx, |settings| settings.muted = selected);
            }
            AppCommand::ToggleMasterAutomation => self.automation_ui.show_master = selected,
            AppCommand::TogglePhonemeApproximation(id) => self.set_phoneme_approximation(id, selected, cx),
            AppCommand::ToggleLoop => {
                let anchor = self.playback_settings().loop_start.max(0);
                let length = self.meter().bar_ticks_at(anchor);
                self.edit_playback("循环播放", cx, |settings| {
                    if settings.loop_end <= settings.loop_start {
                        settings.loop_end = settings.loop_start + length;
                    }
                    settings.looping = selected;
                });
            }
            AppCommand::ToggleMetronome => self.edit_playback("节拍器", cx, |s| s.metronome = selected),
            AppCommand::TogglePhonemeLane | AppCommand::ToggleTempoLane => {
                if matches!(cmd, AppCommand::TogglePhonemeLane) {
                    self.layout.show_phoneme_lane = selected;
                } else {
                    self.layout.show_tempo_lane = selected;
                }
                self.layout.store(&mut self.prefs);
                self.prefs_dirty = true;
            }
            AppCommand::ToggleRightDock => {
                if self.right_dock_visible() != selected {
                    self.toggle_right_dock(cx);
                }
            }
            AppCommand::ToggleOtherTracks => self.integrations.other_tracks = selected,
            AppCommand::ToggleF0Overlay => self.show_f0 = selected,
            AppCommand::TogglePhonemeTiming => {
                let settings = selected.then(verdant_domain::PhonemeTimingSettings::vowel_anchor_v1);
                self.commit(self.revision(), CommandBatch::single("元音对拍", Command::SetPhonemeTiming { settings }), cx);
            }
            AppCommand::ToggleOutputTransients => {
                let settings = selected.then(verdant_domain::OutputTransientsSettings::phoneme_output_envelope_v1);
                self.commit(self.revision(), CommandBatch::single("最终辅音约束", Command::SetOutputTransients { settings }), cx);
            }
            _ => return,
        }
        cx.notify();
    }
}

impl NumericTarget for Editor {
    fn numeric_value(&self, id: NumericId, arg: CommandArg) -> f64 {
        use NumericId as N;
        if let Some((pid, parg, value)) = &self.numeric_preview {
            if *pid == id && *parg == arg {
                return *value;
            }
        }
        if let CommandArg::Track(track) = &arg
            && let Some(t) = self.project().track(track)
        {
            return match id {
                N::TrackGainDb => t.gain_millidecibels as f64 / 1000.0,
                N::TrackPan => t.pan_permille as f64 / 10.0,
                _ => numeric(id).default,
            };
        }
        if let CommandArg::Note(note) = &arg
            && let Some(n) = self.active_track().and_then(|t| self.index.note(t, note))
        {
            return match id {
                N::NoteStartTick => n.start_tick as f64,
                N::NoteDurationTicks => n.duration_tick as f64,
                N::NotePitchSemitone => n.midi_note as f64,
                N::NoteDetuneCents => n.detune_millicents as f64 / 1000.0,
                N::ConsonantVelocity => self.consonant_velocity_value(n),
                N::PhonemeInitialPercent | N::PhonemeFinalPercent => self
                    .phoneme_timing(n)
                    .map(|t| {
                        if id == N::PhonemeInitialPercent {
                            if t.labels.len() == 2 {
                                t.weights.first().copied().unwrap_or(0) as f64 / 10.0
                            } else {
                                0.0
                            }
                        } else {
                            t.weights.last().copied().unwrap_or(1000) as f64 / 10.0
                        }
                    })
                    .unwrap_or(0.0),
                _ => numeric(id).default,
            };
        }
        if let CommandArg::NotePhone(note, index) = &arg
            && id == N::PhonemePercent
        {
            return self
                .active_track()
                .and_then(|track| self.index.note(track, note))
                .and_then(|note| self.phoneme_timing(note))
                .and_then(|timing| timing.weights.get(*index as usize).copied())
                .map(|weight| weight as f64 / 10.0)
                .unwrap_or(0.0);
        }
        if let Some(parameter) = modulation_parameter(id) {
            return self
                .session
                .selection_in_order(self.project())
                .first()
                .and_then(|id| self.active_track().and_then(|track| self.index.note(track, id)))
                .map_or(numeric(id).default, |note| note.modulation_value(parameter));
        }
        match id {
            N::MasterGainDb => self.master_bus().gain_millidecibels as f64 / 1000.0,
            N::MasterPan => self.master_bus().pan_permille as f64 / 10.0,
            N::TempoBpm => self.tempo().bpm_at(self.tempo_event_tick()),
            N::SnapGridTicks => self.session.snap.grid_ticks as f64,
            N::DefaultNoteTicks => self.session.default_note_ticks as f64,
            _ => numeric(id).default,
        }
    }

    fn set_numeric(&mut self, id: NumericId, arg: CommandArg, value: f64, phase: NumericPhase, cx: &mut Context<Self>) {
        use NumericId as N;
        let spec = numeric(id);
        if !value.is_finite() || spec.arg != arg.kind() {
            if modulation_parameter(id).is_some() {
                self.numeric_preview = None;
            }
            self.notice("数值或控件参数无效");
            cx.notify();
            return;
        }
        if modulation_parameter(id).is_some() && !(spec.min..=spec.max).contains(&value) {
            self.numeric_preview = None;
            self.notice("颤音或滑音数值超出允许范围");
            cx.notify();
            return;
        }
        if id == N::ConsonantVelocity {
            let reason = match &arg {
                CommandArg::Note(note) => self.active_track().and_then(|track| self.index.note(track, note))
                    .map_or(Some("音符已不存在"), |note| self.consonant_velocity_disabled_reason(note)),
                _ => Some("数值或控件参数无效"),
            };
            if let Some(reason) = reason {
                self.numeric_preview = None;
                self.notice(reason); cx.notify(); return;
            }
        }
        let value = value.clamp(spec.min, spec.max);
        if phase == NumericPhase::Preview {
            self.numeric_preview = Some((id, arg, value));
            self.sync_mixer();
            cx.notify();
            return;
        }
        self.numeric_preview = None;
        let command = match (id, arg) {
            (N::TrackGainDb, CommandArg::Track(track)) => {
                self.edit_header(&track, "轨道增益", cx, |h| h.gain_millidecibels = (value * 1000.0).round() as i32);
                return;
            }
            (N::TrackPan, CommandArg::Track(track)) => {
                self.edit_header(&track, "轨道声像", cx, |h| h.pan_permille = (value * 10.0).round() as i32);
                return;
            }
            (N::MasterGainDb, CommandArg::None) => {
                self.edit_master_bus("主总线增益", cx, |m| m.gain_millidecibels = (value * 1000.0).round() as i32);
                return;
            }
            (N::MasterPan, CommandArg::None) => {
                self.edit_master_bus("主总线声像", cx, |m| m.pan_permille = (value * 10.0).round() as i32);
                return;
            }
            (N::TempoBpm, CommandArg::None) => Command::SetTempoEvent {
                tick: self.tempo_event_tick(),
                micro_bpm: Some((value * 1e6).round() as u64),
            },
            (N::SnapGridTicks, CommandArg::None) => {
                self.session.snap.grid_ticks = value.round() as i64;
                cx.notify();
                return;
            }
            (N::DefaultNoteTicks, CommandArg::None) => {
                self.session.default_note_ticks = value.round() as i64;
                cx.notify();
                return;
            }
            (N::PhonemeInitialPercent | N::PhonemeFinalPercent, CommandArg::Note(note)) => {
                self.set_phoneme_percent(&note, id == N::PhonemeInitialPercent, value, cx);
                return;
            }
            (N::PhonemePercent, CommandArg::NotePhone(note, index)) => {
                self.set_phone_percent(&note, index as usize, value, cx);
                return;
            }
            (N::ConsonantVelocity, CommandArg::Note(note)) => {
                self.set_consonant_velocity(&note, Some(value.round() as u8), cx);
                return;
            }
            (N::NoteStartTick | N::NoteDurationTicks | N::NotePitchSemitone | N::NoteDetuneCents, CommandArg::Note(note)) => {
                let Some(anchor) = self.active_track().and_then(|t| self.index.note(t, &note)).cloned() else {
                    return;
                };
                let selected = if self.session.selection.contains(&note) {
                    self.selected_notes()
                } else {
                    vec![anchor.clone()]
                };
                let (dt, ds) = verdant_domain::command::clamp_group_move(
                    selected.iter(),
                    if id == N::NoteStartTick { value.round() as i64 - anchor.start_tick } else { 0 },
                    if id == N::NotePitchSemitone { value.round() as i32 - anchor.midi_note } else { 0 },
                );
                let commands = selected
                    .into_iter()
                    .map(|n| match id {
                        N::NoteStartTick => Command::SetTiming {
                            track: self.session.track.clone(),
                            note_id: n.id,
                            start_tick: n.start_tick + dt,
                            duration_tick: n.duration_tick,
                        },
                        N::NoteDurationTicks => Command::SetTiming {
                            track: self.session.track.clone(),
                            note_id: n.id,
                            start_tick: n.start_tick,
                            duration_tick: value.round() as i64,
                        },
                        N::NotePitchSemitone => Command::SetPitch {
                            track: self.session.track.clone(),
                            note_id: n.id,
                            midi_note: n.midi_note + ds,
                            detune_millicents: n.detune_millicents,
                        },
                        _ => Command::SetPitch {
                            track: self.session.track.clone(),
                            note_id: n.id,
                            midi_note: n.midi_note,
                            detune_millicents: (value * 1000.0).round() as i32,
                        },
                    })
                    .collect();
                self.commit(self.revision(), CommandBatch { label: spec.label.into(), commands }, cx);
                return;
            }
            (id, CommandArg::None) if modulation_parameter(id).is_some() => {
                let notes = self.selected_notes();
                if notes.is_empty() {
                    return;
                }
                match modulation_batch(self.session.track.clone(), notes, modulation_parameter(id).unwrap(), value, spec.label) {
                    Ok(batch) => {
                        self.commit(self.revision(), batch, cx);
                    }
                    Err(message) => {
                        self.notice(message);
                        cx.notify();
                    }
                }
                return;
            }
            _ => {
                self.notice("控件参数与数值声明不匹配");
                cx.notify();
                return;
            }
        };
        self.commit(self.revision(), CommandBatch::single(spec.label, command), cx);
        self.sync_mixer();
        cx.notify();
    }
}

impl Editor {
    pub fn current_select_option(&self, id: SelectId, arg: &CommandArg) -> &'static str {
        match (id, arg) {
            (SelectId::AppearanceMode, CommandArg::None) => match self.appearance_override {
                Some(true) => "dark",
                Some(false) => "light",
                None => match crate::theme::AppearancePreference::from_prefs(&self.prefs) {
                    crate::theme::AppearancePreference::System => "system",
                    crate::theme::AppearancePreference::Light => "light",
                    crate::theme::AppearancePreference::Dark => "dark",
                },
            },
            (SelectId::CountInBars, CommandArg::None) => match self.playback_settings().count_in_bars {
                1 => "one",
                2 => "two",
                4 => "four",
                _ => "off",
            },
            (SelectId::PitchRangeCents, CommandArg::None) => {
                if (self.pit_range_cents - 100.0).abs() < 1e-6 {
                    "c100"
                } else if (self.pit_range_cents - 1200.0).abs() < 1e-6 {
                    "c1200"
                } else {
                    "c200"
                }
            }
            _ => select(id).default_option,
        }
    }
}

impl SelectTarget for Editor {
    fn open_select(
        &mut self,
        id: SelectId,
        arg: CommandArg,
        anchor: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let spec = select(id);
        let current = self.current_select_option(id, &arg);
        let items = spec
            .options
            .iter()
            .map(|opt| {
                let selected = opt.id == current;
                let mut item = crate::menu::MenuItem::action(
                    opt.label,
                    AppCommand::SetSelect {
                        id,
                        arg: arg.clone(),
                        option: opt.id,
                    },
                )
                .checked(selected);
                if let Some(hint) = opt.hint {
                    item = item.with_hint(hint);
                }
                item
            })
            .collect();
        self.show_menu(anchor, items, window, cx);
    }

    fn set_select(
        &mut self,
        id: SelectId,
        arg: CommandArg,
        option_id: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (id, arg, option_id) {
            (SelectId::AppearanceMode, CommandArg::None, opt) => {
                let pref = match opt {
                    "light" => crate::theme::AppearancePreference::Light,
                    "dark" => crate::theme::AppearancePreference::Dark,
                    _ => crate::theme::AppearancePreference::System,
                };
                self.set_appearance_preference(pref, window, cx);
            }
            (SelectId::CountInBars, CommandArg::None, opt) => {
                let bars = match opt {
                    "one" => 1,
                    "two" => 2,
                    "four" => 4,
                    _ => 0,
                };
                self.run_command(AppCommand::SetCountIn(bars), window, cx);
            }
            (SelectId::PitchRangeCents, CommandArg::None, opt) => {
                self.pit_range_cents = match opt {
                    "c100" => 100.0,
                    "c1200" => 1200.0,
                    _ => 200.0,
                };
                cx.notify();
            }
            _ => {
                self.notice("选择框参数不匹配");
                cx.notify();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Undo History Panel
// ---------------------------------------------------------------------------

thread_local! {
    static HISTORY_WINDOW: RefCell<Option<WindowHandle<HistoryPanel>>> = const { RefCell::new(None) };
}

struct HistoryPanel {
    editor: WeakEntity<Editor>,
    scroll: UniformListScrollHandle,
    selected: usize,
    displayed: Option<(String, verdant_domain::Revision)>,
}

impl Editor {
    /// Opens or focuses the project's undo history window.
    pub fn show_history_panel(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let editor = cx.weak_entity();
        cx.defer(move |cx| {
            let Some(owner) = editor.upgrade() else {
                return;
            };
            if let Some(handle) = HISTORY_WINDOW.with(|open| *open.borrow()) {
                if handle.update(cx, |_, window, _| window.activate_window()).is_ok() {
                    return;
                }
            }
            let bounds = Bounds::centered(None, size(px(440.0), px(560.0)), cx);
            let failed = owner.clone();
            crate::windows::open(
                cx,
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    app_id: Some("verdant".into()),
                    ..Default::default()
                },
                move |window, cx| {
                    window.set_window_title("撤销历史 — Verdant");
                    cx.new(|cx| {
                        cx.observe(&owner, |_, _, cx| cx.notify()).detach();
                        HistoryPanel {
                            editor,
                            scroll: UniformListScrollHandle::new(),
                            selected: 0,
                            displayed: None,
                        }
                    })
                },
                move |result, cx| match result {
                    Ok(handle) => HISTORY_WINDOW.with(|open| *open.borrow_mut() = Some(handle)),
                    Err(error) => failed.update(cx, |ed, cx| {
                        ed.notice(format!("无法打开撤销历史：{error}"));
                        cx.notify();
                    }),
                },
            );
        });
    }

    pub(crate) fn jump_history(
        &mut self,
        project_id: &str,
        base: verdant_domain::Revision,
        position: usize,
        cx: &mut Context<Self>,
    ) {
        if self.project().project_id != project_id || self.revision() != base {
            self.notice("历史记录已变化，请重新选择目标");
            cx.notify();
            return;
        }
        if self.interaction.lyric().is_some() {
            self.notice("请先完成歌词编辑，再跳转历史");
            cx.notify();
            return;
        }
        let current = self.store().undo_depth();
        if position > current + self.store().redo_depth() {
            self.notice("历史目标已不在当前分支中");
            cx.notify();
            return;
        }
        while self.store().undo_depth() != position {
            let before = self.store().undo_depth();
            let revision = self.revision();
            let log_len = self.store().log().len();
            let backwards = position < before;
            if backwards {
                self.undo(cx);
            } else {
                self.redo(cx);
            }
            if self.revision() == revision {
                break;
            }
            let expected = if backwards { before - 1 } else { before + 1 };
            let kind = if backwards {
                verdant_domain::CommitKind::Undo
            } else {
                verdant_domain::CommitKind::Redo
            };
            if self.store().undo_depth() != expected
                || self.store().log().len() != log_len + 1
                || self.store().log().last().map(|commit| commit.kind) != Some(kind)
            {
                self.notice("插件编辑已更新历史，请重新选择目标");
                break;
            }
        }
        cx.notify();
    }
}

impl HistoryPanel {
    fn rows(
        &self,
        range: Range<usize>,
        handle: &CollectionHandle,
        authority: &UiAuthority,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::Stateful<gpui::Div>> {
        let Some(owner) = self.editor.upgrade() else {
            return Vec::new();
        };
        let editor = owner.read(cx);
        let history = editor.store().history();
        let th = editor.theme;
        let cursor = handle.cursor(cx);
        range
            .filter(|position| *position <= history.entries.len())
            .map(|position| {
                let label = if position == 0 {
                    "初始状态".to_string()
                } else {
                    history.entries[position - 1].label.to_string()
                };
                let current = position == history.position;
                let future = position > history.position;
                let click_handle = handle.clone();
                let click_auth = authority.clone();
                let a11y_handle = handle.clone();
                let a11y_auth = authority.clone();
                div()
                    .id(SharedString::from(format!("history-{position}")))
                    .role(Role::ListBoxOption)
                    .aria_label(format!(
                        "{position} · {label}{}",
                        if current {
                            " · 当前状态"
                        } else if future {
                            " · 可重做"
                        } else {
                            ""
                        }
                    ))
                    .aria_selected(current)
                    .aria_position_in_set(position + 1)
                    .aria_size_of_set(history.entries.len() + 1)
                    .when(position == cursor, |row| row.aria_active_descendant())
                    .h(px(34.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .bg(if current {
                        th.selection
                    } else if position == cursor {
                        th.control
                    } else {
                        th.surface
                    })
                    .text_color(if future { th.text_secondary } else { th.text })
                    .hover(|row| row.bg(th.control_pressed))
                    .child(
                        div()
                            .w(px(24.0))
                            .flex_none()
                            .text_xs()
                            .text_color(th.text_secondary)
                            .child(position.to_string()),
                    )
                    .child(div().flex_1().truncate().text_sm().child(label))
                    .child(div().text_xs().child(if current {
                        "当前"
                    } else if future {
                        "重做"
                    } else {
                        ""
                    }))
                    .on_click(move |_, window, cx| {
                        click_handle.focus_self(window, cx);
                        click_handle.choose(position, false, &click_auth, window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_a11y_action(gpui::AccessibleAction::Click, move |_, window, cx| {
                        a11y_handle.focus_self(window, cx);
                        a11y_handle.choose(position, false, &a11y_auth, window, cx);
                    })
            })
            .collect()
    }
}

impl Render for HistoryPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(owner) = self.editor.upgrade() else {
            return div().p(px(16.0)).child("工程窗口已关闭").into_any_element();
        };
        let editor = owner.read(cx);
        let base = editor.revision();
        let project_id = editor.project().project_id.clone();
        let generation = editor.document_generation;
        let count = editor.store().undo_depth() + editor.store().redo_depth();
        let current = editor.store().undo_depth();
        let th = editor.theme;
        let font = editor.ui_font.clone();
        if self
            .displayed
            .as_ref()
            .is_none_or(|(id, revision)| id != &project_id || *revision != base)
        {
            self.selected = current;
            self.displayed = Some((project_id.clone(), base));
        }
        let authority = UiAuthority::new(project_id.clone(), generation, base.to_string());
        let panel = cx.entity();
        let scroll = self.scroll.clone();
        let draw_authority = authority.clone();
        let selected = self.selected;

        let draw = move |handle: &CollectionHandle,
                         focus: &gpui::FocusHandle,
                         engine: Option<crate::ui::scroll::EngineBinding>,
                         window: &mut Window,
                         cx: &mut App| {
            reveal_uniform_item(
                "history-reveal",
                selected,
                &draw_authority,
                count + 1,
                &scroll,
                window,
                cx,
            );
            let h = handle.clone();
            let keyboard = handle.clone();
            let panel = panel.clone();
            let auth = draw_authority.clone();
            let engine = engine.expect("history virtual list engine");
            div()
                .id("history-list-content")
                .track_focus(focus)
                .size_full()
                .on_key_down(move |event, window, cx| {
                    keyboard.handle_key(None, event, window, cx);
                })
                .child(
                    uniform_list("history-rows", count + 1, move |range, _, cx| {
                        panel.update(cx, |view, cx| view.rows(range, &h, &auth, cx))
                    })
                    .track_scroll(&scroll)
                    .size_full()
                    .on_scroll(move |_, window, cx| engine.notify_input(window, cx)),
                )
                .into_any_element()
        };

        let panel = cx.entity().downgrade();
        let sink = move |event: CollectionEvent, window: &mut Window, cx: &mut App| {
            let _ = panel.update(cx, |panel, cx| {
                let Some(editor) = panel.editor.upgrade() else {
                    return;
                };
                let ed = editor.read(cx);
                if ed.project().project_id != project_id
                    || ed.document_generation != generation
                    || ed.revision() != base
                {
                    return;
                }
                match event {
                    CollectionEvent::Close => window.remove_window(),
                    CollectionEvent::Select { index, .. } if index <= count => {
                        panel.selected = index;
                        cx.notify();
                    }
                    CollectionEvent::Activate { index, .. } if index <= count => {
                        panel.selected = index;
                        editor.update(cx, |ed, cx| ed.jump_history(&project_id, base, index, cx));
                        cx.notify();
                    }
                    _ => {}
                }
            });
        };

        let list = collection(
            "history-list",
            CollectionProps {
                mode: CollectionMode::ListBox,
                label: "撤销历史".into(),
                description: "上下键选择历史状态，Home/End 到开头或末尾，Enter 或空格跳转。点击条目立即跳转。".into(),
                cursor: self.selected,
                count: count + 1,
                auto_focus: true,
                authority,
                ..CollectionProps::default()
            },
            std::rc::Rc::new(draw),
            std::rc::Rc::new(sink),
        )
        .scroll_engine(Engine::Uniform(self.scroll.clone()));

        div()
            .id("undo-history")
            .size_full()
            .flex()
            .flex_col()
            .bg(th.surface)
            .text_color(th.text)
            .font_family(font)
            .child(
                div()
                    .p(px(12.0))
                    .text_sm()
                    .child(format!("撤销历史 · {current}/{count}")),
            )
            .child(div().flex_1().min_h_0().child(list))
            .child(
                div()
                    .p(px(12.0))
                    .border_t_1()
                    .border_color(th.shade)
                    .text_xs()
                    .text_color(th.text_secondary)
                    .child("上下键选择，Home/End 到两端，Enter 或空格跳转。点击状态立即跳转；新编辑会清除后续历史。"),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_test_support::{transport_diagnostics, wait_for_transport_ready};
    use gpui::{Entity, TestAppContext};
    use verdant_domain::{ModelDynamicsSettings, PhonemeTimingSettings, Project, ProjectStore, VocalTractSettings};

    fn toggle_phoneme_timing(
        current: Option<&PhonemeTimingSettings>,
    ) -> Option<PhonemeTimingSettings> {
        if current.is_some() {
            None
        } else {
            Some(PhonemeTimingSettings::vowel_anchor_v1())
        }
    }

    #[test]
    fn declared_numeric_bounds_and_fine_steps_are_observed() {
        for spec in NUMERICS {
            assert!(spec.stepped(f64::NAN, 1.0, false).is_none());
            assert!(spec.stepped(spec.max, 1.0, false).is_none());
            assert!(spec.stepped(spec.min, -1.0, true).is_none());
            let coarse = spec.stepped(spec.min, 1.0, false).unwrap();
            let fine = spec.stepped(spec.min, 1.0, true).unwrap();
            assert!(fine <= coarse && coarse <= spec.max);
            assert_eq!(numeric(spec.id).min, spec.min);
        }
    }

    #[test]
    fn declared_select_defaults_and_options_are_observed() {
        for spec in SELECTS {
            assert!(spec.options.len() >= 2);
            let def = spec.valid_option(spec.default_option).expect("default must exist");
            assert_eq!(spec.option_or_default("__missing__").id, def.id);
        }
    }

    #[test]
    fn timing_button_keeps_notes_colour_dynamics_and_seed_and_roundtrips_undo() {
        let mut project = Project::new_empty();
        project.render_preferences.vocal_tract = Some(VocalTractSettings::bilinear_v1(1.125));
        project.render_preferences.model_dynamics = Some(ModelDynamicsSettings::voiced_envelope_v1());
        let original = project.clone();
        let mut store = ProjectStore::new(project);
        let settings = toggle_phoneme_timing(store.project().render_preferences.phoneme_timing.as_ref());
        assert_eq!(settings, Some(PhonemeTimingSettings::vowel_anchor_v1()));
        store
            .apply(
                store.revision(),
                CommandBatch::single("元音对拍", Command::SetPhonemeTiming { settings }),
            )
            .unwrap()
            .unwrap();
        let mut actual = store.project().clone();
        actual.render_preferences.phoneme_timing = None;
        assert_eq!(actual, original);
        assert!(toggle_phoneme_timing(store.project().render_preferences.phoneme_timing.as_ref()).is_none());
        store.undo().unwrap();
        assert_eq!(store.project(), &original);
        store.redo().unwrap();
        assert_eq!(
            store.project().render_preferences.phoneme_timing,
            Some(PhonemeTimingSettings::vowel_anchor_v1())
        );
    }

    #[gpui::test]
    fn history_window_uses_native_collection_selection_before_domain_jump(cx: &mut TestAppContext) {
        let kept = std::rc::Rc::new(RefCell::new(None::<Entity<Editor>>));
        let retain = kept.clone();
        let window = cx.open_window(size(px(440.0), px(560.0)), move |window, cx| {
            let editor = cx.new(|cx| Editor::for_native_test(Project::new_empty(), window, cx));
            editor.update(cx, |ed, cx| {
                for name in ["First edit", "Second edit"] {
                    let track = ed.project().tracks[0].id.clone();
                    let mut header = ed.project().tracks[0].header();
                    header.name = name.into();
                    assert!(ed.commit(
                        ed.revision(),
                        CommandBatch::single(name, Command::SetTrackHeader { track, header }),
                        cx,
                    ));
                }
            });
            *retain.borrow_mut() = Some(editor.clone());
            HistoryPanel {
                editor: editor.downgrade(),
                scroll: UniformListScrollHandle::new(),
                selected: 0,
                displayed: None,
            }
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        wait_for_transport_ready(window, cx, kept.borrow().as_ref().expect("history editor stays alive"));
        cx.simulate_keystrokes(window.into(), "up");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |panel, _, cx| {
                assert_eq!(panel.selected, 1, "one native key traverses one row");
                assert_eq!(panel.editor.upgrade().unwrap().read(cx).store().undo_depth(), 2);
            })
            .unwrap();
        cx.simulate_keystrokes(window.into(), "home");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |panel, _, cx| {
                assert_eq!(panel.selected, 0);
                assert_eq!(
                    panel.editor.upgrade().unwrap().read(cx).store().undo_depth(),
                    2,
                    "selection alone cannot undo"
                );
            })
            .unwrap();
        cx.simulate_keystrokes(window.into(), "enter");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |panel, _, cx| {
                let (depth, diagnostics) = panel.editor.upgrade().unwrap().update(cx, |ed, _| {
                    (ed.store().undo_depth(), transport_diagnostics(ed))
                });
                assert_eq!(
                    depth, 0,
                    "collection activation executes the guarded history transaction: {diagnostics}"
                );
            })
            .unwrap();
    }
}
