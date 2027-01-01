//! The root view state. Owns the single-writer `ProjectStore`, the
//! `EditorSession`, the render scheduler + worker connection and the audio
//! control handle, and wires them together. GPUI rendering lives in
//! `view.rs` / `roll.rs`; this file is behaviour.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, AppContext, Context, FocusHandle, Window};
use verdant_audio::device::{DeviceEvent, DeviceSelection, OutputEngine};
use verdant_audio::{Control, OutputInfo, Timeline, Transport};
#[cfg(test)]
use verdant_audio::Clip;
use verdant_backend::adapter::{self, normalize_pinyin};
use verdant_backend::cache::ArtifactCache;
use verdant_backend::params::{self, Param};
use verdant_backend::{Action, PhrasePlan, RenderScheduler, Route, WorkerClient, WorkerConfig, WorkerEvent, WorkerMessage};
use verdant_domain::model::{Note, Project, Track, TrackHeader};
use verdant_domain::persistence::ProjectPersistence;
use verdant_domain::{
    Command, CommandBatch, NoteId, ProjectStore, Pronunciation, PronunciationSource, Revision, TRACK_COLORS, TempoMap, TrackId,
    Vibrato,
};
use verdant_session::{EditorSession, Effect, LyricOutcome, LyricSession, LyricTarget, Viewport, parse_lyric_input};

use crate::theme::Theme;

#[path = "plugin_ui.rs"]
mod plugin_ui;
#[path = "phonemes.rs"]
mod phonemes;
#[path = "curves.rs"]
pub(crate) mod curves;
#[path = "project_audio.rs"]
pub(crate) mod project_audio;
#[path = "integrations.rs"]
pub(crate) mod integrations;
#[path = "voice_ui.rs"]
pub(crate) mod voice_ui;
#[path = "workflow.rs"]
pub(crate) mod workflow;
pub use workflow::{PromptPurpose, TextPrompt};

/// Mutually exclusive modal overlays, inline text sessions, and active drags on `Editor`.
#[derive(Default)]
pub enum ActiveInteraction {
    #[default]
    None,
    Menu(crate::menu::OpenMenu),
    TextPrompt(TextPrompt),
    Modal(crate::dialogs::ModalDialog),
    Lyric(LyricSession),
    NoteCreation(workflow::NoteCreation),
    LaneStroke(LaneStroke),
    MixerDrag(MixerDrag),
    MasterDrag(MasterMixerDrag),
    DeviceDrag(crate::devices::DeviceDrag),
    ArrangeDrag(crate::arrange::RegionDrag),
}

impl ActiveInteraction {
    #[allow(dead_code)]
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn is_modal(&self) -> bool {
        matches!(self, Self::Menu(_) | Self::TextPrompt(_) | Self::Modal(_))
    }

    pub fn is_drag(&self) -> bool {
        matches!(
            self,
            Self::NoteCreation(_)
                | Self::LaneStroke(_)
                | Self::MixerDrag(_)
                | Self::MasterDrag(_)
                | Self::DeviceDrag(_)
                | Self::ArrangeDrag(_)
        )
    }

    #[allow(dead_code)]
    pub fn allows_drag(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn allows_surface_start(&self) -> bool {
        matches!(self, Self::None | Self::Lyric(_))
    }

    pub fn allows_device_input(&self) -> bool {
        matches!(self, Self::None | Self::Lyric(_) | Self::DeviceDrag(_))
    }

    pub fn menu(&self) -> Option<&crate::menu::OpenMenu> {
        match self {
            Self::Menu(m) => Some(m),
            _ => None,
        }
    }

    pub fn menu_mut(&mut self) -> Option<&mut crate::menu::OpenMenu> {
        match self {
            Self::Menu(m) => Some(m),
            _ => None,
        }
    }

    pub fn take_menu(&mut self) -> Option<crate::menu::OpenMenu> {
        if matches!(self, Self::Menu(_)) {
            match std::mem::take(self) {
                Self::Menu(m) => Some(m),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn text_prompt(&self) -> Option<&TextPrompt> {
        match self {
            Self::TextPrompt(p) => Some(p),
            _ => None,
        }
    }

    pub fn text_prompt_mut(&mut self) -> Option<&mut TextPrompt> {
        match self {
            Self::TextPrompt(p) => Some(p),
            _ => None,
        }
    }

    pub fn take_text_prompt(&mut self) -> Option<TextPrompt> {
        if matches!(self, Self::TextPrompt(_)) {
            match std::mem::take(self) {
                Self::TextPrompt(p) => Some(p),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn modal(&self) -> Option<&crate::dialogs::ModalDialog> {
        match self {
            Self::Modal(d) => Some(d),
            _ => None,
        }
    }

    pub fn modal_mut(&mut self) -> Option<&mut crate::dialogs::ModalDialog> {
        match self {
            Self::Modal(d) => Some(d),
            _ => None,
        }
    }

    pub fn take_modal(&mut self) -> Option<crate::dialogs::ModalDialog> {
        if matches!(self, Self::Modal(_)) {
            match std::mem::take(self) {
                Self::Modal(d) => Some(d),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn lyric(&self) -> Option<&LyricSession> {
        match self {
            Self::Lyric(l) => Some(l),
            _ => None,
        }
    }

    pub fn lyric_mut(&mut self) -> Option<&mut LyricSession> {
        match self {
            Self::Lyric(l) => Some(l),
            _ => None,
        }
    }

    pub fn take_lyric(&mut self) -> Option<LyricSession> {
        if matches!(self, Self::Lyric(_)) {
            match std::mem::take(self) {
                Self::Lyric(l) => Some(l),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn note_creation(&self) -> Option<&workflow::NoteCreation> {
        match self {
            Self::NoteCreation(n) => Some(n),
            _ => None,
        }
    }

    pub fn note_creation_mut(&mut self) -> Option<&mut workflow::NoteCreation> {
        match self {
            Self::NoteCreation(n) => Some(n),
            _ => None,
        }
    }

    pub fn take_note_creation(&mut self) -> Option<workflow::NoteCreation> {
        if matches!(self, Self::NoteCreation(_)) {
            match std::mem::take(self) {
                Self::NoteCreation(n) => Some(n),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn lane_stroke(&self) -> Option<&LaneStroke> {
        match self {
            Self::LaneStroke(l) => Some(l),
            _ => None,
        }
    }

    pub fn lane_stroke_mut(&mut self) -> Option<&mut LaneStroke> {
        match self {
            Self::LaneStroke(l) => Some(l),
            _ => None,
        }
    }

    pub fn take_lane_stroke(&mut self) -> Option<LaneStroke> {
        if matches!(self, Self::LaneStroke(_)) {
            match std::mem::take(self) {
                Self::LaneStroke(l) => Some(l),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn mixer_drag(&self) -> Option<&MixerDrag> {
        match self {
            Self::MixerDrag(m) => Some(m),
            _ => None,
        }
    }

    pub fn mixer_drag_mut(&mut self) -> Option<&mut MixerDrag> {
        match self {
            Self::MixerDrag(m) => Some(m),
            _ => None,
        }
    }

    pub fn take_mixer_drag(&mut self) -> Option<MixerDrag> {
        if matches!(self, Self::MixerDrag(_)) {
            match std::mem::take(self) {
                Self::MixerDrag(m) => Some(m),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn master_drag(&self) -> Option<&MasterMixerDrag> {
        match self {
            Self::MasterDrag(m) => Some(m),
            _ => None,
        }
    }

    pub fn master_drag_mut(&mut self) -> Option<&mut MasterMixerDrag> {
        match self {
            Self::MasterDrag(m) => Some(m),
            _ => None,
        }
    }

    pub fn take_master_drag(&mut self) -> Option<MasterMixerDrag> {
        if matches!(self, Self::MasterDrag(_)) {
            match std::mem::take(self) {
                Self::MasterDrag(m) => Some(m),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn device_drag(&self) -> Option<&crate::devices::DeviceDrag> {
        match self {
            Self::DeviceDrag(d) => Some(d),
            _ => None,
        }
    }

    pub fn device_drag_mut(&mut self) -> Option<&mut crate::devices::DeviceDrag> {
        match self {
            Self::DeviceDrag(d) => Some(d),
            _ => None,
        }
    }

    pub fn take_device_drag(&mut self) -> Option<crate::devices::DeviceDrag> {
        if matches!(self, Self::DeviceDrag(_)) {
            match std::mem::take(self) {
                Self::DeviceDrag(d) => Some(d),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn arrange_drag(&self) -> Option<&crate::arrange::RegionDrag> {
        match self {
            Self::ArrangeDrag(a) => Some(a),
            _ => None,
        }
    }

    pub fn arrange_drag_mut(&mut self) -> Option<&mut crate::arrange::RegionDrag> {
        match self {
            Self::ArrangeDrag(a) => Some(a),
            _ => None,
        }
    }

    pub fn take_arrange_drag(&mut self) -> Option<crate::arrange::RegionDrag> {
        if matches!(self, Self::ArrangeDrag(_)) {
            match std::mem::take(self) {
                Self::ArrangeDrag(a) => Some(a),
                _ => unreachable!(),
            }
        } else {
            None
        }
    }

    pub fn clear_non_modal(&mut self) {
        if !self.is_modal() {
            *self = Self::None;
        }
    }

    pub fn clear_drag(&mut self) {
        if self.is_drag() {
            *self = Self::None;
        }
    }

    pub fn set(&mut self, next: Self) {
        *self = next;
    }

    pub fn clear_note_creation(&mut self) {
        if matches!(self, Self::NoteCreation(_)) {
            *self = Self::None;
        }
    }

    pub fn clear_lane_stroke(&mut self) {
        if matches!(self, Self::LaneStroke(_)) {
            *self = Self::None;
        }
    }
}

/// Editing tool (Logic's Tool menu / Cubase's tool buttons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pointer,
    Pencil,
    Eraser,
    Pitch,
}

/// What the lower pane shows (Logic: E toggles the editor, X the mixer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bottom {
    Editor,
    Mixer,
    /// Keyboard note table (TODO §3/§5): the AccessKit-bearing surface.
    Table,
    /// The selected track's effect chain as device cards.
    Devices,
    Hidden,
}

/// How pointer strokes in a parameter lane become points (TODO §3 curve
/// tools): freehand pencil, straight line between endpoints, smooth (binomial
/// filtered), eraser. `Paste` applies the curve clipboard; `line`/`smooth`
/// are stroke modes, `copy`/`paste` are actions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LaneTool {
    #[default]
    Pencil,
    Line,
    Smooth,
    Eraser,
    Select,
}

/// Curve clipboard payload. Separate note-relative segments preserve held
/// endpoints, gaps and each note's implicit zero PIT / unity DYN (zero dB).
#[derive(Clone, Debug)]
pub struct CurveClipboard {
    pub param: Param,
    pub ticks: i64,
    pub segments: Vec<CurveSegment>,
}

#[derive(Clone, Debug)]
pub struct CurveSegment {
    /// Offset from the clipboard origin to this source note.
    pub start_tick: i64,
    pub ticks: i64,
    /// Note-relative explicit points in cents / dB; empty means the default.
    pub samples: Vec<(i64, f64)>,
}

// Unified command type lives in `crate::commands::AppCommand`.

/// The toolbar's menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopMenu { File, Edit, Track, VoiceLyrics, ViewTransport }

/// A pencil stroke in a parameter lane, not yet committed.
#[derive(Clone, Debug)]
pub struct LaneStroke {
    pub param: Param,
    pub base: Revision,
    pub pointer: verdant_session::PointerId,
    pub tool: LaneTool,
    pub note: Option<NoteId>,
    pub point: Option<verdant_domain::PointId>,
    pub roll: bool,
    #[allow(dead_code)]
    pub origin_screen: (f64, f64),
    pub axis: Option<bool>,
    /// (absolute tick, value) samples in input order.
    pub samples: Vec<(f64, f64)>,
    pub erase: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixerControl {
    Fader,
    Pan,
}

/// A fader / pan drag in the mixer: previewed on the audio atomics, one
/// transaction on release.
#[derive(Clone, Debug)]
pub struct MixerDrag {
    pub control: MixerControl,
    pub track: TrackId,
    pub header: TrackHeader,
    pub base: Revision,
    /// Pointer coordinate and control value (0…1) at the press.
    #[allow(dead_code)]
    pub origin_pos: f64,
    #[allow(dead_code)]
    pub origin_value: f64,
}

#[derive(Clone, Debug)]
pub struct MasterMixerDrag {
    pub control: MixerControl,
    pub settings: crate::mix::MasterBusSettings,
    pub base: Revision,
    #[allow(dead_code)]
    pub origin_pos: f64,
    #[allow(dead_code)]
    pub origin_value: f64,
}

pub const REPLAN_DEBOUNCE: Duration = Duration::from_millis(180);
pub const VOWEL_PROFILE: &str = "english-vowel-proxy-native-0.2";
pub const PINYIN_PROFILE: &str = verdant_domain::HANZI_PINYIN_PROFILE;

#[derive(Clone, Debug, PartialEq)]
pub enum WorkerStatus {
    NotStarted,
    Starting,
    Ready { session_id: String },
    Exited(String),
    SpawnFailed(String),
}

pub struct Notice {
    pub at: Instant,
    pub text: String,
}

/// Startup/shutdown inputs gathered once in `main`.
#[derive(Clone, Debug)]
pub struct EditorOpts {
    /// Explicit project path (may not exist yet).
    pub project_path: Option<PathBuf>,
    pub audition_projects: Vec<crate::auditions::AuditionProject>,
    /// Persisted preferences (window bounds, recent dirs, device).
    pub prefs: crate::files::Prefs,
    /// Plugin host binary path (packaging: VERDANT_PLUGIN_HOST).
    pub plughost_path: Option<PathBuf>,
}

pub struct Editor {
    /// The only writable store. A document is opened only after recovery and
    /// its durable journal have been admitted successfully.
    pub persistence: ProjectPersistence,
    pub project_path: Option<PathBuf>,
    pub audition_projects: Vec<crate::auditions::AuditionProject>,
    pub session: EditorSession,
    pub(crate) roll_capture: Option<crate::host_pointer::OwnedPointerCapture>,
    pub(crate) roll_surface: Option<crate::host_pointer::SurfaceToken>,
    pub(crate) proto_pointer_contact: Option<std::rc::Weak<crate::ui::knob::Contact>>,
    pub interaction: ActiveInteraction,
    pub focus_roll: FocusHandle,
    pub focus_lyric: FocusHandle,
    pub focus_table: FocusHandle,
    pub(crate) focus_devices: FocusHandle,
    pub focus_menu: FocusHandle,

    pub worker_cfg: WorkerConfig,
    pub worker: Option<WorkerClient>,
    pub worker_gen: u64,
    pub worker_status: WorkerStatus,
    pub worker_workspace: Option<PathBuf>,
    pub scheduler: RenderScheduler,
    pub plans: Vec<PhrasePlan>,
    scheduled_phonemes: phonemes::ScheduledPhonemes,
    pub phrase_slots: HashMap<(TrackId, usize), usize>,
    pub render_audio: HashMap<(TrackId, usize), verdant_backend::VerifiedAudio>,
    pub arrange_cache: crate::arrange::ArrangeCache,
    pub auto_render: bool,
    pub render_armed: bool,
    replan_gen: u64,
    vocal_replan_pending: bool,
    pub malformed: Vec<String>,

    pub audio: Control,
    /// Owns the device/silent-clock driver threads; `audio` stays valid
    /// across device reselection (same Control/RtState).
    pub engine: OutputEngine,
    /// Negotiated mixer/timeline rate for renders (fixed 48k for the engine
    /// lifetime; `device_sample_rate` is only a display fact).
    pub audio_info: OutputInfo,
    phrase_pcm: project_audio::PhrasePcmCache,
    pub(crate) timeline_preroll: Timeline,
    timeline_gen: u64,
    pub timeline_phrases: usize,
    /// Instrument tracks with rendered notes in the current timeline.
    pub timeline_instruments: usize,
    cache_restore_gen: u64,
    cache_restoring: bool,

    pub notices: VecDeque<Notice>,
    /// Changes even when reopening the same persisted project and revision.
    pub(crate) document_generation: u64,
    pub show_f0: bool,
    /// Last shaped lyric line and its bounds, for IME candidate placement.
    pub lyric_line: Option<gpui::ShapedLine>,
    pub lyric_bounds: Option<gpui::Bounds<gpui::Pixels>>,
    /// Fit the viewport to the material on the first laid-out frame.
    pub needs_fit: bool,
    /// Audio clock sampled once per frame so every canvas draws the same playhead.
    pub frame_playhead: f64,
    /// Smooths the buffer-stepped audio clock into a steady playhead.
    pub playhead_smoother: crate::clock::PlayheadSmoother,
    pub ui_font: gpui::SharedString,
    /// Bounded note lookup index for the active track (rebuilt per revision).
    pub index: crate::index::NoteIndex,
    pub language_segments: crate::index::LanguageSegments,
    active_param_data: std::cell::OnceCell<[bool; params::ALL.len()]>,
    phone_budgets: std::cell::RefCell<HashMap<NoteId, Result<verdant_backend::phoneme_timing::PhonemeBudget, String>>>,
    resolved_readings: std::cell::RefCell<Option<verdant_backend::phonemizer::ResolvedTrack>>,
    pub roll_pitch: crate::roll::RenderedPitchCache,
    pub ready_notes: HashSet<NoteId>,
    pub error_notes: HashSet<NoteId>,
    pub playback: crate::clock::PlaybackViews,
    pub static_view: gpui::Entity<crate::view::StaticEditor>,
    pub(crate) chrome: crate::view::ChromeViews,

    pub theme: Theme,
    pub tool: Tool,
    /// Active pointer-mode for curve lanes (pencil/line/smooth/eraser).
    pub lane_tool: LaneTool,
    pub bottom: Bottom,
    /// Current window-width class (updated every render).
    pub width_class: crate::ui_controls::WidthClass,
    /// A phone that lies on its side. Its views are laid out as in GarageBand.
    pub on_side: bool,
    /// The keyboard of the screen leaves so little height that the roll takes all of it.
    pub typing_low: bool,
    /// The widest a panel of the dock may be in this window.
    pub dock_column_max: f32,
    /// The width of the page on a phone: what the window has beside its views.
    pub page_width: f32,
    /// The side panel open as a drawer while panels are not docked.
    pub drawer: Option<crate::ui_controls::Drawer>,
    /// On phones the parameter lanes lie over the roll while they are wanted.
    pub lane_tray: bool,
    /// The side that the page on a phone comes from: -1 for the left, 1 for the right.
    pub page_from: f64,
    /// Touch input has been used: toolbar controls grow to touch size.
    pub touch_ui: bool,
    /// How the toolbar acts as the window title bar (updated every render).
    pub window_chrome: crate::window_chrome::ChromeState,
    /// A press on an empty toolbar area that becomes a window move on drag.
    pub title_drag: bool,
    /// The EQ band shown in the device view's band strip.
    #[allow(dead_code)]
    pub device_band: usize,
    /// The saved insert state each cached parameter list was read against.
    pub device_param_state: HashMap<verdant_plugins::InsertKey, String>,
    /// Curve/handle animations of device editors after parameter changes.
    pub device_anim: HashMap<verdant_plugins::InsertKey, crate::devices::DeviceAnim>,
    /// The system window this editor is drawn in.
    pub(crate) host_window: gpui::AnyWindowHandle,
    pub(crate) inner_windows: crate::windows::InnerWindows,
    pub param: Param,
    /// PIT lane vertical range, ± cents (VOCALOID PBS-like zoom).
    pub pit_range_cents: f64,
    /// Decayed peak meters per track and the master (UI-side ballistics).
    pub meters: Vec<(f32, f32)>,
    pub master_meter: (f32, f32),
    /// Tracks area horizontal view (independent of the editor's zoom).
    pub arrange: Viewport,
    pub arrange_track_height: f64,
    pub needs_arrange_fit: bool,
    pub focus_arrange: FocusHandle,
    /// `Some(true)` dark, `Some(false)` light, `None` follow the system.
    pub appearance_override: Option<bool>,

    // ---- TODO follow-up state -------------------------------------------------
    /// Application preferences (loaded in main, flushed by the slow pump).
    pub prefs: crate::files::Prefs,
    pub(crate) prefs_dirty: bool,
    /// Copied notes for paste (deep copies; ids regenerated on paste).
    pub note_clipboard: Vec<Note>,
    /// Copied lane samples for curve paste.
    pub curve_clipboard: Option<CurveClipboard>,
    /// Keyboard note table cursor (row = position in the track's note order).
    pub table_cursor: usize,
    pub table_anchor: Option<NoteId>,
    pub table_focus: crate::table::TableFocus,
    pub table_scroll: crate::ui::scroll::Port,
    pub point_scroll: crate::ui::scroll::Port,
    pub numeric_preview: Option<(crate::commands::NumericId, crate::commands::CommandArg, f64)>,
    /// Plugin host client and live insert state per track.
    pub plugins: Option<Arc<verdant_plugins::PluginClient>>,
    pub(crate) insert_runtime: plugin_ui::InsertRuntime,
    pub inserts: HashMap<TrackId, Vec<verdant_plugins::InsertSlot>>,
    pub inserts_loading: bool,
    insert_specs_applied: HashMap<TrackId, Vec<verdant_plugins::InsertSpec>>,
    insert_gen: u64,
    pub plugin_params: HashMap<verdant_plugins::InsertKey, Vec<verdant_plugins::ParamDesc>>,
    pub plugin_busy: HashSet<verdant_plugins::InsertKey>,
    plugin_counters: HashMap<verdant_plugins::InsertKey, (u64, u32)>,
    plugin_reconfigure_pending: bool,
    /// Live master-bus insert slots, in persisted spec order.
    pub master_inserts: Vec<verdant_plugins::InsertSlot>,
    pub export_busy: bool,
    pub focus_dialog: FocusHandle,
    pub layout: crate::ui_controls::LayoutPrefs,
    pub automation_ui: crate::automation_lane::AutomationUiState,
    pub selected_part: std::option::Option<std::string::String>,
    pub point_selection: std::collections::BTreeSet<(NoteId, verdant_domain::PointId)>,
    pub export_options: crate::export::ExportOptions,
    pub integrations: integrations::IntegrationState,
    shut_down: bool,
    /// Pending recovery notice text (auto-applied on open; informational).
    pub recovered: Option<String>,
    /// Last time the slow pump ran autosave/prefs flushing.
    last_slow: Instant,
    /// Calendar sampling stays independent of autosave and the frame clock.
    last_pride_check: Instant,
    #[cfg(target_os = "android")]
    pub(crate) pending_saf_audio_export: Option<(PathBuf, String)>,
    #[cfg(target_os = "android")]
    pub(crate) pending_saf_project_export: Option<(PathBuf, String)>,
    #[cfg(target_os = "android")]
    keep_screen_on: bool,
    #[cfg(test)]
    _native_test_document: Option<crate::native_test_support::TestDocument>,
}

impl Editor {
    pub fn new(
        persistence: ProjectPersistence,
        recovery: verdant_domain::RecoveryReport,
        opts: EditorOpts,
        worker_cfg: WorkerConfig,
        (engine, audio): (OutputEngine, Control),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new_with_services(persistence, recovery, opts, worker_cfg, (engine, audio), window, cx, true)
    }

    #[allow(clippy::too_many_arguments)]
    fn new_with_services(
        mut persistence: ProjectPersistence,
        recovery: verdant_domain::RecoveryReport,
        opts: EditorOpts,
        worker_cfg: WorkerConfig,
        (engine, audio): (OutputEngine, Control),
        window: &mut Window,
        cx: &mut Context<Self>,
        start_services: bool,
    ) -> Self {
        let focus_roll = cx.focus_handle();
        let focus_lyric = cx.focus_handle();
        let focus_table = cx.focus_handle();
        let focus_devices = cx.focus_handle();
        cx.on_blur(&focus_devices, window, |this: &mut Self, window, cx| this.cancel_device_drag_in(window.window_handle(), cx)).detach();
        cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if !window.is_window_active() {
                this.close_menu(window, cx);
                this.cancel_edits(verdant_session::CancelReason::FocusLost, window, cx);
            }
        })
        .detach();
        let recovered = recovery_text(&recovery);
        for key in recovery.load.preserved_unknown_keys { eprintln!("verdant: preserving unknown field {key}"); }
        let alignment = if start_services { migrate_vowel_onset_alignment(&mut persistence) } else { Ok(false) };
        let project = persistence.project();
        let project_path = opts.project_path;
        let track = project.tracks.first().map(|t| t.id.clone()).unwrap_or_else(TrackId::generate);
        let mut session = EditorSession::new(track);
        session.viewport.set_quarter_ticks(project.ppq);
        let mut arrange = Viewport { row_height: 64.0, ..Viewport::default() };
        arrange.set_quarter_ticks(project.ppq);
        session.snap.grid_ticks=(project.ppq/4).max(1);
        session.default_note_ticks=(project.ppq/2).max(1);
        if let Some(first) = project.tracks.first().and_then(|t| t.notes.first()) {
            session.viewport.top_pitch = first.midi_note as f64 + 12.0;
        }
        let audio_info = engine.output_info();
        audio.require_callback_budget();
        let playback = crate::clock::PlaybackViews::new(cx.weak_entity(), cx);
        let chrome = crate::view::ChromeViews::new(cx.weak_entity(), cx);
        let owner = cx.weak_entity();
        let static_view = cx.new(|cx| crate::view::StaticEditor::new(owner, cx));
        cx.observe_window_bounds(window, |ed, window, _| {
            crate::files::capture_bounds(&mut ed.prefs, window);
            ed.prefs_dirty = true;
        }).detach();
        // Platform quit is already irrevocable here and GPUI forbids spawning
        // tasks. Normal window/Quit requests must pass shutdown() first.
        if start_services { cx.on_app_quit(|ed, _| {
            if !ed.shut_down {
                eprintln!("verdant: platform quit bypassed final state capture; flushing only committed state");
                if let Err(e) = ed.persistence.autosave() { eprintln!("verdant: final autosave: {e}"); }
                if let Err(e) = crate::files::save_prefs(&ed.prefs) { eprintln!("verdant: final preferences: {e}"); }
                ed.audio.stop();
            }
            async {}
        }).detach(); }
        if start_services {
            let weak = cx.weak_entity();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |ed, cx| {
                    crate::files::capture_bounds(&mut ed.prefs, window);
                    ed.shutdown(cx)
                }).unwrap_or(false)
            });
        }
        #[allow(unused_mut)]
        let mut layout = crate::ui_controls::LayoutPrefs::from_prefs(&opts.prefs);
        #[cfg(target_os = "android")]
        if start_services && !opts.prefs.extra.contains_key(crate::ui_controls::LAYOUT_PREFS_KEY) {
            layout.show_right_dock = false;
        }
        let mut ed = Editor {
            persistence,
            project_path,
            audition_projects: opts.audition_projects,
            session,
            roll_capture: None,
            roll_surface: None,
            proto_pointer_contact: None,
            interaction: ActiveInteraction::None,
            focus_roll,
            focus_lyric,
            focus_table,
            focus_devices,
            focus_menu: cx.focus_handle(),
            worker_cfg,
            worker: None,
            worker_gen: 0,
            worker_status: WorkerStatus::NotStarted,
            worker_workspace: None,
            scheduler: RenderScheduler::new(),
            plans: Vec::new(),
            scheduled_phonemes: Default::default(),
            phrase_slots: HashMap::new(),
            render_audio: HashMap::new(),
            arrange_cache: crate::arrange::ArrangeCache::default(),
            auto_render: true,
            render_armed: true,
            replan_gen: 0,
            vocal_replan_pending: false,
            malformed: Vec::new(),
            audio,
            engine,
            audio_info,
            phrase_pcm: project_audio::PhrasePcmCache::default(),
            timeline_preroll: Timeline::default(),
            timeline_gen: 0,
            timeline_phrases: 0,
            timeline_instruments: 0,
            cache_restore_gen: 0,
            cache_restoring: false,
            notices: VecDeque::new(),
            document_generation: 0,
            show_f0: true,
            lyric_line: None,
            lyric_bounds: None,
            needs_fit: true,
            frame_playhead: 0.0,
            playhead_smoother: Default::default(),
            ui_font: crate::theme::system_ui_font().into(),
            index: crate::index::NoteIndex::default(),
            roll_pitch: crate::roll::RenderedPitchCache::default(),
            language_segments: crate::index::LanguageSegments::default(),
            active_param_data: Default::default(),
            phone_budgets: Default::default(),
            resolved_readings: Default::default(),
            ready_notes: HashSet::new(),
            error_notes: HashSet::new(),
            playback,
            static_view,
            chrome,
            theme: Theme::resolve(window.appearance(), None, &opts.prefs),
            tool: Tool::Pointer,
            lane_tool: LaneTool::default(),
            bottom: Bottom::Editor,
            width_class: Default::default(),
            on_side: false,
            typing_low: false,
            dock_column_max: f32::MAX,
            page_width: 0.0,
            drawer: None,
            lane_tray: false,
            page_from: 0.0,
            // Touch layout: a saved choice, Android tablet default, or VERDANT_TOUCH=1;
            // otherwise the first touch event switches it on.
            touch_ui: opts.prefs.extra.get("touch_layout").and_then(serde_json::Value::as_bool)
                .unwrap_or_else(|| cfg!(target_os = "android") || std::env::var("VERDANT_TOUCH").is_ok_and(|v| v == "1")),
            window_chrome: Default::default(),
            title_drag: false,
            device_band: 2,
            device_param_state: HashMap::new(),
            device_anim: HashMap::new(),
            host_window: window.window_handle(),
            inner_windows: Default::default(),
            param: Param::Pit,
            pit_range_cents: 200.0,
            meters: Vec::new(),
            master_meter: (0.0, 0.0),
            arrange,
            arrange_track_height: 64.0,
            needs_arrange_fit: true,
            focus_arrange: cx.focus_handle(),
            appearance_override: None,
            prefs: opts.prefs,
            prefs_dirty: false,
            note_clipboard: Vec::new(),
            curve_clipboard: None,
            table_cursor: 0,
            table_anchor: None,
            table_focus: crate::table::TableFocus::default(),
            table_scroll: crate::ui::scroll::Port::new(crate::ui::scroll::ScrollAxis::Vertical, cx),
            point_scroll: crate::ui::scroll::Port::new(crate::ui::scroll::ScrollAxis::Vertical, cx),
            numeric_preview: None,
            plugins: None,
            insert_runtime: plugin_ui::InsertRuntime::default(),
            inserts: HashMap::new(),
            inserts_loading: false,
            insert_specs_applied: HashMap::new(),
            insert_gen: 0,
            plugin_params: HashMap::new(),
            plugin_busy: HashSet::new(),
            plugin_counters: HashMap::new(),
            plugin_reconfigure_pending: false,
            master_inserts: Vec::new(),
            export_busy: false,
            focus_dialog: cx.focus_handle(),
            layout,
            automation_ui: crate::automation_lane::AutomationUiState::default(),
            selected_part: None,
            point_selection: Default::default(),
            export_options: crate::export::ExportOptions::default(),
            integrations: integrations::IntegrationState::default(),
            shut_down: false,
            recovered,
            last_slow: Instant::now(),
            last_pride_check: Instant::now(),
            #[cfg(target_os = "android")]
            pending_saf_audio_export: None,
            #[cfg(target_os = "android")]
            pending_saf_project_export: None,
            #[cfg(target_os = "android")]
            keep_screen_on: false,
            #[cfg(test)]
            _native_test_document: None,
        };
        if let Some(value)=ed.prefs.extra.get("audio_export_options"){if let Ok(options)=serde_json::from_value(value.clone()){ed.export_options=options;}}
        ed.restore_media_authorizations();
        ed.sync_index();
        ed.sync_arrange_cache(false);
        ed.sync_mixer();
        if start_services {
            if let Err(error) = alignment { ed.notice(format!("未提交元音对齐拍点：{error}")); }
            ed.start_plugins(opts.plughost_path.as_deref(), cx);
            ed.restore_inserts(cx);
            ed.start_worker(cx);
            ed.spawn_slow_pump(cx);
            crate::files::prompt_recovery(&mut ed, window, cx);
        }
        ed
    }

    /// The real editor/store/input wiring without worker/plugin startup,
    /// timers that persist preferences, recovery dialogs or user-state writes.
    #[cfg(test)]
    pub(crate) fn for_native_test(project: Project, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Springs take real time. A test looks at where things come to rest.
        cx.set_reduce_motion(true);
        let (document, persistence) = crate::native_test_support::TestDocument::create(project);
        let worker = WorkerConfig::native_worker(document.path.join("unused-worker"), document.path.join("worker"), &[]);
        let opts = EditorOpts { project_path: None, audition_projects: Vec::new(), prefs: Default::default(), plughost_path: None };
        let audio = OutputEngine::open(verdant_audio::DeviceSelection::Silent);
        let mut editor = Self::new_with_services(persistence, Default::default(), opts, worker, audio, window, cx, false);
        editor.auto_render = false;
        editor.render_armed = false;
        editor._native_test_document = Some(document);
        editor
    }

    /// Frame all notes: pitch range with margin, first notes to the right edge.
    pub fn fit_view(&mut self) {
        let project = self.store().snapshot();
        let Some(track) = project.track(&self.session.track) else { return };
        let vp = &mut self.session.viewport;
        let notes = &track.notes;
        let (lo, hi, end) =
            notes.iter().fold((127, 0, 0i64), |(lo, hi, end), n| (lo.min(n.midi_note), hi.max(n.midi_note), end.max(n.end_tick())));
        if notes.is_empty() {
            vp.top_pitch = 79.0;
            vp.row_height = 20.0;
            return;
        }
        let rows = (hi - lo + 1) as f64 + 8.0;
        // A finger needs a taller note than a pointer.
        let least = if self.touch_ui { 20.0 } else { 14.0 };
        vp.row_height = (vp.height / rows).clamp(least, 30.0);
        vp.top_pitch = hi as f64 + 1.0 + ((vp.height / vp.row_height) - (hi - lo + 1) as f64) / 2.0;
        if self.width_class == crate::ui_controls::WidthClass::Phone {
            // The whole song on a phone would leave no room for a syllable in a note, so begin at the
            // first note with notes of a width that can be read and touched.
            let start = notes.iter().map(|n| n.start_tick).min().unwrap_or(0) as f64;
            let mut lengths: Vec<_> = notes.iter().map(|n| n.end_tick() - n.start_tick).collect();
            lengths.sort_unstable();
            let common = lengths[lengths.len() / 2].max(1) as f64;
            let (leading, trailing) = (24.0, 24.0);
            let shown = common * (vp.width - leading - trailing).max(1.0) / 44.0;
            // A lone short note keeps a bar around it.
            let bar = (project.ppq.max(1) * 4) as f64;
            vp.fit_ticks(start, (end as f64).min(start + shown).max(start + bar), leading, trailing);
        } else {
            vp.fit_ticks(0.0, end as f64, 40.0, 80.0);
        }
    }

    pub fn project(&self) -> &Project {
        self.store().project()
    }

    pub fn revision(&self) -> Revision {
        self.store().revision()
    }

    /// Pan and zoom redraw the affected viewport. Score edits still notify the editor.
    pub(crate) fn notify_viewport(&self, space: crate::clock::Space, cx: &mut Context<Self>) {
        match space {
            crate::clock::Space::Editor => {
                self.static_view.update(cx, |_, cx| cx.notify());
                self.playback.lcd.update(cx, |_, cx| cx.notify());
            }
            crate::clock::Space::Arrange => self.chrome.invalidate_arrangement(cx),
        }
    }

    pub fn store(&self) -> &ProjectStore {
        self.persistence.store()
    }

    fn sync_index(&mut self) {
        let project = self.store().snapshot();
        let revision = self.revision();
        self.index.sync(&project, &self.session.track, revision);
        self.language_segments.sync(&project, revision);
        self.active_param_data.take();
        self.phone_budgets.get_mut().clear();
        *self.resolved_readings.get_mut() = None;
    }

    pub(crate) fn active_param_data(&self) -> [bool; params::ALL.len()] {
        *self.active_param_data.get_or_init(|| {
            let Some(track) = self.active_track() else { return [false; params::ALL.len()] };
            params::ALL.map(|param| track.notes.iter().any(|note| match param {
                Param::Pit => !note.curves.pitch_millicent_points.is_empty(),
                Param::Vibrato => note.vibrato.as_ref().is_some_and(|v| v.depth_cents > 0),
                Param::Portamento => note.portamento_ms.is_some_and(|ms| ms > 0),
                Param::Dyn => !note.curves.gain_millidecibel_points.is_empty(),
                other => note.curves.expression_points.get(other.short()).is_some_and(|points| !points.is_empty()),
            }))
        })
    }

    fn sync_arrange_cache(&mut self, planned: bool) {
        let project = self.store().snapshot();
        let revision = self.revision();
        self.arrange_cache.rebuild(&project, revision, planned.then_some(self.plans.as_slice()));
    }

    pub fn meter(&self) -> verdant_domain::MeterMap {
        verdant_domain::MeterMap::new(&self.project().time_signatures, self.project().ppq).expect("admitted project meter map")
    }

    pub fn tempo(&self) -> TempoMap {
        TempoMap::new(&self.project().tempo_map, self.project().ppq).unwrap_or_else(|_| TempoMap::constant(120.0))
    }

    /// Route of the track being edited.
    pub fn route(&self) -> Route {
        self.project().track(&self.session.track).map(|t| adapter::desktop_route(self.project(), t, self.scheduler.capabilities.as_ref())).unwrap_or(Route::VerdantVoice)
    }

    pub fn active_track(&self) -> Option<&Track> {
        self.project().track(&self.session.track)
    }

    pub fn track_index(&self, id: &TrackId) -> Option<usize> {
        self.project().tracks.iter().position(|t| &t.id == id)
    }

    #[allow(dead_code)]
    pub fn plan_for(&self, id: &TrackId) -> Option<&PhrasePlan> {
        self.plans.iter().find(|p| &p.track == id)
    }

    #[allow(dead_code)]
    pub fn active_plan(&self) -> Option<&PhrasePlan> {
        self.plan_for(&self.session.track)
    }

    /// Frame the whole song in the tracks area.
    pub fn fit_arrange(&mut self) {
        let end=self.project().tracks.iter().flat_map(|t|t.notes.iter()).map(|n|n.end_tick()).max().unwrap_or(0).max(self.arrange_cache.end_tick()).max(self.project().ppq.saturating_mul(4));
        let vp = &mut self.arrange;
        vp.fit_ticks(0.0, end as f64, 20.0, 60.0);
    }

    pub fn notice(&mut self, text: impl Into<String>) {
        self.notices.push_back(Notice { at: Instant::now(), text: text.into() });
        while self.notices.len() > 6 {
            self.notices.pop_front();
        }
    }

    // ---- transactions ------------------------------------------------------------

    pub fn commit(&mut self, base: Revision, batch: CommandBatch, cx: &mut Context<Self>) -> bool {
        let result = self.persistence.commit(base, batch);
        match result {
            Ok(Some(_)) => {
                self.after_change(cx);
                true
            }
            Ok(None) => false,
            Err(e) => {
                self.notice(format!("未提交：{e}"));
                cx.notify();
                false
            }
        }
    }

    pub(crate) fn is_modal_active(&self) -> bool {
        self.interaction.is_modal()
    }

    pub(crate) fn is_other_pointer_active(&self) -> bool {
        self.has_proto_pointer_contact()
            || !self.interaction.allows_surface_start()
            || self.session.pointer_owner().is_some()
    }

    pub(crate) fn allows_device_input(&self) -> bool {
        self.session.pointer_owner().is_none() && self.interaction.allows_device_input()
    }

    pub(crate) fn allows_scalar_edit(&self, _mixer_preview: bool) -> bool {
        self.session.pointer_owner().is_none()
            && !matches!(
                self.interaction,
                ActiveInteraction::Menu(_) | ActiveInteraction::TextPrompt(_)
            )
    }

    pub(crate) fn allows_control_start(&self) -> bool {
        self.session.pointer_owner().is_none()
            && !self.interaction.is_drag()
            && !matches!(
                self.interaction,
                ActiveInteraction::Menu(_) | ActiveInteraction::TextPrompt(_)
            )
            && !self.has_proto_pointer_contact()
    }

    pub(crate) fn active_modal_discriminant(&self) -> Option<std::mem::Discriminant<crate::dialogs::ModalDialog>> {
        self.interaction.modal().map(std::mem::discriminant)
    }

    pub(crate) fn has_control_contact(&self) -> bool {
        self.active_control_contact().is_some()
    }

    pub(crate) fn active_control_contact(&self) -> Option<std::rc::Rc<crate::ui::knob::Contact>> {
        self.proto_pointer_contact
            .as_ref()
            .and_then(std::rc::Weak::upgrade)
            .filter(|contact| contact.is_active())
    }

    pub(crate) fn set_control_contact(&mut self, contact: &std::rc::Rc<crate::ui::knob::Contact>) {
        self.proto_pointer_contact = Some(std::rc::Rc::downgrade(contact));
    }

    /// These controls retain previews outside the session gesture machine.
    pub(crate) fn has_control_drag(&self, cx: &Context<Self>) -> bool {
        self.interaction.master_drag().is_some()
            || self.numeric_preview.is_some()
            || self.interaction.device_drag().is_some()
            || crate::ui_controls::has_numeric_scrub(cx.entity().entity_id(), cx)
            || crate::roll::has_extra_drag(cx.entity().entity_id(), cx)
    }

    pub(crate) fn cancel_control_drags(&mut self, cx: &mut Context<Self>) {
        self.cancel_legacy_control_drags(cx);
        self.cancel_device_drag(cx);
    }

    pub(crate) fn cancel_control_drags_in(&mut self, window: gpui::AnyWindowHandle, cx: &mut Context<Self>) {
        self.cancel_legacy_control_drags(cx);
        self.cancel_device_drag_in(window, cx);
    }

    fn cancel_legacy_control_drags(&mut self, cx: &mut Context<Self>) {
        let _ = self.interaction.take_master_drag();
        self.numeric_preview = None;
        let editor = cx.entity().entity_id();
        crate::ui_controls::cancel_numeric_scrub(editor, cx);
        crate::roll::cancel_extra_drag(editor, cx);
    }

    fn after_change(&mut self, cx: &mut Context<Self>) {
        let p = self.store().snapshot();
        let fx = self.session.on_project_changed(&p, self.revision());
        // Undo/redo can remove the active track just like an explicit delete.
        // Keep a surviving selection; otherwise choose before building caches.
        if p.track(&self.session.track).is_none() {
            let next = p.tracks.first().map(|t| t.id.clone()).unwrap_or_else(|| self.session.track.clone());
            self.change_active_track(next);
        }
        self.sync_index();
        self.sync_arrange_cache(false);
        if self.table_anchor.as_ref().is_some_and(|id| !self.index.contains(id)) {
            self.table_anchor = None;
        }
        if self.interaction.lyric().is_some_and(|l| l.track != self.session.track || !self.index.contains(&l.note_id)) {
            let _ = self.interaction.take_lyric();
            self.lyric_line = None;
            self.lyric_bounds = None;
        }
        self.sync_table_cursor();
        self.cancel_control_drags(cx);
        self.interaction.clear_drag();
        for f in fx {
            match f {
                Effect::Notice(n) => self.notice(n),
                Effect::ReleasePointer => self.release_roll_capture_deferred(cx),
                _ => unreachable!("project-change cancellation may only release ownership and report a notice"),
            }
        }
        // Pencil/touch-pitch previews have the same native capture executor,
        // even though their domain geometry is intentionally not a planner.
        self.release_roll_capture_deferred(cx);
        crate::ui::gesture_surface::cancel_from_editor_deferred(cx.entity_id(), cx);
        self.prepare_insert_topology(cx);
        self.sync_mixer();
        // Invalidate the old timeline before insert restoration can prepare a
        // replacement for the held transport, even without worker capabilities.
        self.schedule_replan(cx);
        self.restore_inserts(cx);
        cx.notify();
    }

    pub fn apply_effects(&mut self, fx: Vec<Effect>, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_effects_at(fx, None, window, cx);
    }

    pub(crate) fn apply_pointer_effects(&mut self, fx: Vec<Effect>, hitbox: gpui::HitboxId, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_effects_at(fx, Some(hitbox), window, cx);
    }

    pub(crate) fn capture_roll_pointer(&mut self, hitbox: gpui::HitboxId, window: &mut Window, cx: &mut Context<Self>) {
        self.release_roll_capture(window, cx);
        self.roll_capture = Some(crate::host_pointer::OwnedPointerCapture::acquire(hitbox, window, cx));
    }

    pub(crate) fn release_roll_capture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(capture) = self.roll_capture.take() { capture.release(window, cx); }
    }

    pub(crate) fn release_roll_capture_deferred(&mut self, cx: &mut Context<Self>) {
        if let Some(capture) = self.roll_capture.take() { capture.release_deferred(cx); }
    }

    fn apply_effects_at(&mut self, fx: Vec<Effect>, capture_target: Option<gpui::HitboxId>, window: &mut Window, cx: &mut Context<Self>) {
        for f in fx {
            match f {
                Effect::Commit { base, batch, select_after } => {
                    if self.commit(base, batch, cx) {
                        if let Some(sel) = select_after {
                            self.session.selection = sel.into_iter().collect();
                        }
                    }
                }
                Effect::BeginLyricEdit(id) => self.begin_lyric(id, window, cx),
                Effect::Notice(n) => self.notice(n),
                Effect::CapturePointer => {
                    // Touch has already claimed GPUI's touch arena at the
                    // originating handler. Mouse capture is a separate native
                    // resource and GPUI clears it on every mouse-up, including
                    // a rival mouse release during that touch contact.
                    if self.session.pointer_owner() == Some(verdant_session::PointerId::Mouse) {
                        self.capture_roll_pointer(capture_target.expect("mouse capture requires its originating hitbox"), window, cx);
                    }
                }
                Effect::ReleasePointer => self.release_roll_capture(window, cx),
            }
        }
        self.sync_table_cursor();
        cx.notify();
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if self.interaction.lyric().is_some() {
            return;
        }
        self.cancel_control_drags(cx);
        self.sync_mixer();
        cx.notify();
        // Admit an earlier native-editor edit before history can replace its
        // host. Compare with its live baseline so undoing initial default-state
        // capture does not immediately recapture that same default forever.
        if !self.flush_insert_edits(cx) { return; }
        let result = self.persistence.undo();
        match result {
            Ok(Some(c)) => {
                self.notice(c.label);
                self.after_change(cx);
            }
            Ok(None) => self.notice("没有可撤销的操作"),
            Err(e) => self.notice(e.to_string()),
        }
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if self.interaction.lyric().is_some() {
            return;
        }
        self.cancel_control_drags(cx);
        self.sync_mixer();
        cx.notify();
        // A newly captured edit branches history just like any other edit;
        // unchanged capture leaves the existing redo branch intact.
        if !self.flush_insert_edits(cx) { return; }
        let result = self.persistence.redo();
        match result {
            Ok(Some(c)) => {
                self.notice(c.label);
                self.after_change(cx);
            }
            Ok(None) => self.notice("没有可重做的操作"),
            Err(e) => self.notice(e.to_string()),
        }
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.end_lyric(true, None, window, cx);
        match &self.project_path {
            Some(path) => {
                let path = path.clone();
                self.save_project_as(path, cx);
            }
            // Never persisted before: go through the native save-as dialog.
            None => crate::files::save_as_dialog(self, window, cx),
        }
        cx.notify();
    }

    /// Persist to a `.verp` destination and
    /// update the working copy's home. Plugin insert states are flushed into
    /// the document first so state_b64 survives reopen.
    pub fn save_project_as(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let path = match crate::files::native_save_path(&path) {
            Ok(path) => path,
            Err(error) => { self.notice(format!("保存失败：{error}")); cx.notify(); return; }
        };
        if !self.flush_insert_states(cx) { return; }
        let source_path=self.persistence.project_path().to_path_buf();
        let assets=match verdant_service::media::ProjectAssetCopy::new(self.store(),&source_path,&path){
            Ok(assets)=>assets,
            Err(error)=>{self.notice(format!("保存失败：{error}"));cx.notify();return;}
        };
        self.integrations.media_save_generation=self.integrations.media_save_generation.wrapping_add(1);
        let generation=self.integrations.media_save_generation;
        if !assets.requires_copy(){self.persist_project_as(path,cx);return;}
        let project_id=self.project().project_id.clone();let revision=self.revision();
        self.integrations.media_file_jobs+=1;
        self.notice("正在核对并复制工程相对音频素材…");
        cx.spawn(async move|this,cx|{
            let result=cx.background_spawn(async move{assets.copy().map_err(|error|error.to_string())}).await;
            let _=this.update(cx,|ed,cx|{
                ed.integrations.media_file_jobs=ed.integrations.media_file_jobs.saturating_sub(1);
                if ed.integrations.media_save_generation!=generation{return;}
                if ed.persistence.project_path()!=source_path.as_path()||ed.project().project_id!=project_id||ed.revision()!=revision{
                    ed.notice("工程已改变，本次另存为未写入；请再次保存");cx.notify();return;
                }
                match result{
                    Ok(_)=>ed.persist_project_as(path,cx),
                    Err(error)=>{ed.notice(format!("保存失败：音频素材未能完整迁移：{error}"));cx.notify();}
                }
            });
        }).detach();
        cx.notify();
    }

    fn persist_project_as(&mut self,path:PathBuf,cx:&mut Context<Self>){
        let result = self.persistence.save_as(&path);
        match result {
            Ok(()) => {
                self.project_path = Some(path.clone());
                self.remember_project(&path);
                if let Some(dir) = path.parent() {
                    self.prefs.last_project_dir = Some(dir.display().to_string());
                    self.prefs_dirty = true;
                }
                #[cfg(target_os = "android")]
                crate::files::remember_current_document(&crate::files::state_dir(), &path);
                #[cfg(target_os = "android")]
                if let Some(uri) = crate::files::linked_document(&path) {
                    if let Err(err) = crate::android::write_path_to_saf_uri(&path, &uri) {
                        self.notice(format!("已保存本地副本，但同步至系统位置失败：{err}"));
                        cx.notify();
                        return;
                    }
                }
                self.notice(format!("已保存 {}", crate::files::shown_path(&path)));
            }
            Err(e) => self.notice(format!("保存失败：{e}")),
        }
        cx.notify();
    }

    /// Open a native document after creator-version admission, before any
    /// target journal is opened.
    pub fn open_project_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.open_project_path_allowed(path, None, window, cx);
    }

    fn open_project_path_allowed(&mut self, path: PathBuf, allowed: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = verdant_domain::io::require_project_path(&path) {
            self.notice(error.to_string());
            cx.notify();
            return;
        }
        if !self.commit_pending_lyric(cx) { return; }
        if !self.flush_insert_states(cx) { return; }
        if let Err(e) = self.persistence.autosave() {
            self.notice(format!("当前工程恢复日志保存失败：{e}")); cx.notify(); return;
        }
        enum Opened {
            New(ProjectPersistence, verdant_domain::RecoveryReport),
            Current(verdant_domain::RecoveryReport),
            NeedsApproval(String),
        }
        let opened = if path.canonicalize().is_ok_and(|canonical| canonical == self.persistence.project_path()) {
            let mut newer = None;
            let result = self.persistence.reopen_if(&mut |project| {
                newer = crate::files::creator_requiring_approval(project, allowed);
                newer.is_none()
            });
            match result {
                Ok(Some(report)) => Ok(Opened::Current(report)),
                Ok(None) => Ok(Opened::NeedsApproval(newer.expect("admission rejected a creator version"))),
                Err(error) => Err(error.to_string()),
            }
        } else {
            crate::files::open_native_project(&path, allowed).map(|outcome| match outcome {
                crate::files::NativeOpen::Opened(persistence, report) => Opened::New(persistence, report),
                crate::files::NativeOpen::Newer(creator) => Opened::NeedsApproval(creator),
            })
        };
        let report = match opened {
            Ok(Opened::New(persistence, report)) => {
                self.persistence = persistence;
                report
            }
            Ok(Opened::Current(report)) => report,
            Ok(Opened::NeedsApproval(creator)) => {
                let detail = crate::files::newer_project_warning(&path, &creator);
                let answer = window.prompt(gpui::PromptLevel::Warning, "工程创建版本较新", Some(&detail), &["仍然打开", "取消"], cx);
                cx.spawn_in(window, async move |this, cx| {
                    let answer = answer.await;
                    let _ = cx.update(|window, cx| this.update(cx, |ed, cx| {
                        if matches!(answer, Ok(0)) { ed.open_project_path_allowed(path, Some(&creator), window, cx); }
                        else { ed.notice("已取消打开；目标工程与恢复日志保持原样"); cx.notify(); }
                    }));
                }).detach();
                return;
            }
            Err(e) => {
                self.notice(format!("无法打开 {}：{e}", crate::files::shown_path(&path)));
                return;
            }
        };
        for k in &report.load.preserved_unknown_keys {
            eprintln!("verdant: preserving unknown field {k}");
        }
        self.finish_project_opened(report, window, cx);
        if let Some(dir) = path.parent() {
            self.prefs.last_project_dir = Some(dir.display().to_string());
            self.prefs_dirty = true;
        }
        self.remember_project(&path);
        self.notice(format!("已打开 {}", crate::files::shown_path(&path)));
        cx.notify();
    }

    /// Open an editable built-in as a separate, recoverable working copy.
    /// Selecting an example never overwrites the current document or turns
    /// its internal working path into the destination for the user's Save.
    fn open_builtin_example(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let result = (|| -> Result<(), String> {
            let example = crate::demos::find(id).ok_or_else(|| format!("未知内建示例：{id}"))?;
            if !self.commit_pending_lyric(cx) || !self.flush_insert_states(cx) {
                return Err("当前编辑尚未提交".into());
            }
            self.persistence.autosave().map_err(|error| error.to_string())?;
            let persistence = crate::demos::create_working_copy(id, &crate::files::state_dir().join("documents"))?;
            let path = persistence.project_path().to_path_buf();
            self.replace_project_opened(persistence, Default::default(), window, cx);
            self.remember_project(&path);
            // Explicit example selection keeps its authored sound.
            self.notice(format!("已打开内建示例：{} · {}；保存时可选择自己的工程路径", example.title, example.attribution));
            Ok(())
        })();
        if let Err(error) = result { self.notice(format!("打开示例失败：{error}")); }
        cx.notify();
    }

    /// Swap in a project whose `ProjectPersistence` is already open (the
    /// journal is replayed and bound — no re-open needed).
    pub(crate) fn replace_project_opened(&mut self, persistence: ProjectPersistence, report: verdant_domain::RecoveryReport, window: &mut Window, cx: &mut Context<Self>) {
        self.persistence = persistence;
        self.finish_project_opened(report, window, cx);
    }

    pub(crate) fn discard_project_recovery(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.persistence.discard_recovery() {
            Ok(true) => {
                // The lease and restored saved state already belong to this editor.
                let project_path = self.project_path.clone();
                self.notice("已放弃恢复，打开最后手动保存的版本；工程文件未被覆盖");
                self.finish_project_opened(Default::default(), window, cx);
                self.project_path = project_path;
            }
            Ok(false) => {}
            Err(error) => self.notice(format!("无法放弃恢复：{error}")),
        }
    }

    fn finish_project_opened(&mut self, report: verdant_domain::RecoveryReport, window: &mut Window, cx: &mut Context<Self>) {
        self.document_generation = self.document_generation.wrapping_add(1);
        #[cfg(target_os = "android")]
        {
            crate::files::remember_current_document(&crate::files::state_dir(), self.persistence.project_path());
            self.pending_saf_audio_export = None;
            self.pending_saf_project_export = None;
        }
        self.interaction = ActiveInteraction::None;
        self.device_anim.clear();
        self.close_inner_windows(window, cx);
        let track = self.persistence.project().tracks.first().map(|t| t.id.clone()).unwrap_or_else(TrackId::generate);
        self.cancel_edits(verdant_session::CancelReason::ProjectChanged, window, cx);
        self.stop_insert_transport();
        self.audio.stop();
        self.audio.set_timeline(Timeline::new(self.audio_info.sample_rate, Vec::new()));
        self.timeline_gen += 1;
        self.timeline_phrases = 0;
        self.render_armed = self.auto_render;
        self.replan_gen += 1;
        self.vocal_replan_pending = false;
        self.scheduler = RenderScheduler::new();
        self.roll_pitch = crate::roll::RenderedPitchCache::default();
        self.plans.clear();
        self.scheduled_phonemes.clear();
        self.phrase_slots.clear();
        self.render_audio.clear();
        self.ready_notes.clear();
        self.error_notes.clear();
        self.phrase_pcm = project_audio::PhrasePcmCache::default();
        self.timeline_preroll = Timeline::default();
        self.cache_restore_gen += 1;
        self.cache_restoring = false;
        self.automation_ui = crate::automation_lane::AutomationUiState::default();
        self.selected_part = None;
        self.point_selection.clear();
        self.cancel_midi_recording("工程切换，MIDI 录音已取消");
        self.integrations.selected_clip=None;let clipboard=self.integrations.audio_edit.clipboard.take();self.integrations.audio_edit=Default::default();self.integrations.audio_edit.clipboard=clipboard;self.integrations.timeline_preparation=Default::default();self.integrations.media_ready=false;self.integrations.media_previews.clear();self.integrations.media_save_generation=self.integrations.media_save_generation.wrapping_add(1);
        self.project_path = crate::demos::save_destination(self.persistence.project(), Some(self.persistence.project_path()),
            &crate::files::state_dir().join("documents"));
        self.session = EditorSession::new(track);
        let quarter_ticks = self.project().ppq;
        self.session.viewport.set_quarter_ticks(quarter_ticks);
        self.arrange.set_quarter_ticks(quarter_ticks);
        self.session.snap.grid_ticks=(self.project().ppq/4).max(1);
        self.session.default_note_ticks=(self.project().ppq/2).max(1);
        self.needs_fit = true;
        self.needs_arrange_fit = true;
        self.table_cursor = 0;
        self.table_anchor = None;
        self.table_focus = crate::table::TableFocus::default();
        self.recovered = recovery_text(&report);
        self.insert_specs_applied.clear();
        self.index = crate::index::NoteIndex::default();
        self.language_segments = crate::index::LanguageSegments::default();
        self.sync_index();
        self.sync_arrange_cache(false);
        self.prepare_insert_topology(cx);
        self.restore_inserts(cx);
        self.sync_mixer();
        self.ensure_vowel_onset_alignment(cx);
        self.start_worker(cx);
        window.focus(&self.focus_roll, cx);
        cx.notify();
        crate::files::prompt_recovery(self, window, cx);
    }

    /// Makes room for consonants that would start before the song does:
    /// every note on every track moves one bar later, as one undoable edit.
    pub(crate) fn shift_notes_one_bar(&mut self, cx: &mut Context<Self>) {
        let bar = self.meter().bar_ticks_at(0).max(1);
        let commands = match verdant_domain::parts::lead_in_commands(self.project(), bar) {
            Ok(commands) => commands,
            Err(error) => { self.notice(format!("无法后移音符：{error}")); cx.notify(); return; }
        };
        if commands.is_empty() { return; }
        let batch = CommandBatch { label: "所有音符后移一小节".into(), commands };
        if self.commit(self.revision(), batch, cx) {
            self.notice("所有音符已后移一小节，辅音有了起唱空间");
        }
    }

    /// Apply the migration to an already-mounted editor and refresh its plan.
    pub(crate) fn ensure_vowel_onset_alignment(&mut self, cx: &mut Context<Self>) {
        match migrate_vowel_onset_alignment(&mut self.persistence) {
            Ok(true) => self.after_change(cx),
            Ok(false) => {}
            Err(error) => { self.notice(format!("未提交元音对齐拍点：{error}")); cx.notify(); }
        }
    }

    /// File → export a native `.verp` project copy.
    pub fn export_project(&mut self, dest: &Path, cx: &mut Context<Self>) {
        let dest = match crate::files::native_save_path(dest) {
            Ok(path) => path,
            Err(error) => { self.notice(format!("导出失败：{error}")); cx.notify(); return; }
        };
        if !self.flush_insert_states(cx) { return; }
        let source_path=self.persistence.project_path().to_path_buf();
        let assets=match verdant_service::media::ProjectAssetCopy::current(self.project(),&source_path,&dest){
            Ok(assets)=>assets,
            Err(error)=>{self.notice(format!("导出失败：{error}"));cx.notify();return;}
        };
        if assets.requires_copy(){
            let project_id=self.project().project_id.clone();let revision=self.revision();
            self.integrations.media_file_jobs+=1;
            self.notice("正在核对并复制导出工程的相对音频素材…");
            cx.spawn(async move|this,cx|{
                let result=cx.background_spawn(async move{assets.copy().map_err(|error|error.to_string())}).await;
                let _=this.update(cx,|ed,cx|{
                    ed.integrations.media_file_jobs=ed.integrations.media_file_jobs.saturating_sub(1);
                    if ed.persistence.project_path()!=source_path.as_path()||ed.project().project_id!=project_id||ed.revision()!=revision{
                        ed.notice("工程已改变，本次工程副本未导出；请再次导出");cx.notify();return;
                    }
                    match result{
                        Ok(_)=>ed.finish_project_export(&dest,cx),
                        Err(error)=>{ed.notice(format!("导出失败：音频素材未能完整迁移：{error}"));cx.notify();}
                    }
                });
            }).detach();
            cx.notify();return;
        }
        self.finish_project_export(&dest,cx);
    }

    fn finish_project_export(&mut self,dest:&Path,cx:&mut Context<Self>){
        match self.persistence.export_project(&dest) {
            Ok(()) => {
                #[cfg(target_os = "android")]
                if let Some((staged, uri)) = self.pending_saf_project_export.take() {
                    if staged == dest {
                        match crate::android::write_path_to_saf_uri(&staged, &uri) {
                            Ok(_) => self.notice("已导出 Verdant 工程副本 (.verp)"),
                            Err(err) => self.notice(format!("导出写入系统位置失败：{err}")),
                        }
                        let _ = std::fs::remove_file(&staged);
                        cx.notify();
                        return;
                    }
                    self.pending_saf_project_export = Some((staged, uri));
                }
                self.notice(format!("已导出 {}", dest.display()));
            }
            Err(e) => {
                #[cfg(target_os = "android")]
                if self.pending_saf_project_export.as_ref().is_some_and(|(staged, _)| staged == dest) {
                    self.pending_saf_project_export = None;
                }
                self.notice(format!("导出失败：{e}"));
            }
        }
        cx.notify();
    }

    // ---- note clipboard -----------------------------------------------------

    /// Copy the selection (deep copies; ids regenerate on paste).
    pub fn copy_notes(&mut self, cx: &mut Context<Self>) {
        let sel = self.selected_notes();
        if sel.is_empty() {
            self.notice("先选择音符");
            return;
        }
        self.note_clipboard = sel;
        self.notice(format!("已复制 {} 个音符", self.note_clipboard.len()));
        cx.notify();
    }

    /// Cut = copy + one delete batch (one undo).
    pub fn cut_notes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copy_notes(cx);
        if self.note_clipboard.is_empty() {
            return;
        }
        let p = self.store().snapshot();
        let fx = self.session.delete_selection(&p, self.revision());
        self.apply_effects(fx, window, cx);
    }

    /// Paste the note clipboard on the active track at `at_tick` (snapped to
    /// grid; ids regenerate — same rule as alt-drag duplicate: a cancelled
    /// paste leaves nothing).
    pub fn paste_notes_at(&mut self, at_tick: i64, cx: &mut Context<Self>) {
        if self.note_clipboard.is_empty() {
            self.notice("剪贴板为空");
            return;
        }
        let track = self.session.track.clone();
        let Some(t) = self.project().track(&track) else { return };
        let base = self.note_clipboard.iter().map(|n| n.start_tick).min().unwrap_or(at_tick);
        let anchor = self.session.snap.floor(at_tick as f64).max(0);
        let dt = anchor - base;
        let mut notes: Vec<Note> = Vec::with_capacity(self.note_clipboard.len());
        let mut new_ids = Vec::with_capacity(self.note_clipboard.len());
        for n in &self.note_clipboard {
            let mut c = n.clone();
            c.id = NoteId::generate();
            c.start_tick = (n.start_tick + dt).max(0);
            new_ids.push(c.id.clone());
            notes.push(c);
        }
        // Reject ids already present (paranoia; generate() should never hit).
        if notes.iter().any(|n| t.note(&n.id).is_some()) {
            self.notice("粘贴失败：id 冲突");
            return;
        }
        if self.commit(
            self.revision(),
            CommandBatch::single(format!("粘贴 {} 个音符", notes.len()), Command::InsertNotes { track, notes }),
            cx,
        ) {
            self.session.selection = new_ids.into_iter().collect();
        }
    }

    /// Duplicate the selection in place (+1 grid step right; one batch).
    pub fn duplicate_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids = self.session.selection_in_order(self.project());
        if ids.is_empty() {
            self.notice("先选择音符");
            return;
        }
        let track = self.session.track.clone();
        let new_ids: Vec<NoteId> = ids.iter().map(|_| NoteId::generate()).collect();
        let dt = self.session.snap.grid_ticks.max(1);
        let cmd = Command::DuplicateNotes { track, source_ids: ids, new_ids: new_ids.clone(), delta_tick: dt, delta_semitones: 0 };
        if self.commit(self.revision(), CommandBatch::single("复制一份", cmd), cx) {
            self.session.selection = new_ids.into_iter().collect();
        }
        let _ = window;
    }

    // ---- curve clipboard ----------------------------------------------------

    /// Copy the selected notes' curves without interpolating across notes.
    pub fn copy_curve(&mut self, cx: &mut Context<Self>) {
        let Some(track) = self.active_track().cloned() else { return };
        let param = self.param;
        if param == Param::Vibrato {
            self.notice("VIB 是逐音符深度设置；POR 可复制音符起点值，其余参数可复制曲线");
            return;
        }
        let (lo, hi) = self
            .session
            .selection_in_order(self.project())
            .iter()
            .filter_map(|id| track.note(id))
            .fold((i64::MAX, i64::MIN), |(a, b), n| (a.min(n.start_tick), b.max(n.end_tick())));
        if lo > hi {
            self.notice("先选择含曲线的音符");
            return;
        }
        let mut segments = Vec::new();
        for n in track.notes_in_range(lo, hi).filter(|n| self.session.selection.contains(&n.id)) {
            let samples = param.samples(n);
            segments.push(CurveSegment { start_tick: n.start_tick - lo, ticks: n.duration_tick, samples });
        }
        let ticks = hi - lo;
        let points: usize = segments.iter().map(|s| s.samples.len()).sum();
        let segment_count = segments.len();
        self.curve_clipboard = Some(CurveClipboard { param, ticks, segments });
        self.notice(if param == Param::Portamento { format!("已复制 POR 音符起点值（{segment_count} 个音符）") }
            else { format!("已复制 {} 曲线（{} 点）", param.short(), points) });
        cx.notify();
    }

    /// Paste the curve clipboard at `at_tick`: rebased onto notes it
    /// intersects, replacing their curve points inside the pasted span (one
    /// transaction across all touched notes). Bypassed destination regions
    /// reject the complete paste so their retained values stay intact.
    pub fn paste_curve_at(&mut self, at_tick: i64, cx: &mut Context<Self>) {
        let Some(cb) = self.curve_clipboard.clone() else {
            self.notice("曲线剪贴板为空");
            return;
        };
        if !verdant_backend::params::support(cb.param, self.route(), self.scheduler.capabilities.as_ref()).is_effective() {
            self.notice(format!("当前后端不能执行 {} 参数，未粘贴曲线", cb.param.short()));
            cx.notify();
            return;
        }
        let Some(track) = self.active_track().cloned() else { return };
        let (lo, hi) = (at_tick, at_tick.saturating_add(cb.ticks));
        let mut commands = Vec::new();
        for n in track.notes_in_range(lo, hi) {
            let spans: Vec<_> = cb.segments.iter().filter_map(|segment| {
                let origin = at_tick.saturating_add(segment.start_tick);
                let from = origin.max(n.start_tick);
                let to = origin.saturating_add(segment.ticks).min(n.end_tick());
                (from < to).then_some((segment, origin, from - n.start_tick, to - n.start_tick))
            }).collect();
            if spans.is_empty() {
                continue;
            }
            if self.region_lane_disabled(n, cb.param) {
                self.notice(format!("目标音符已旁路 {} 区域，未粘贴曲线", cb.param.short()));
                cx.notify();
                return;
            }
            if cb.param == Param::Portamento {
                // A destination note has one POR event. Use the first source
                // note overlapping it, including a paste begun mid-note.
                // Imported clipboard vertices after its onset are not events.
                let value = cb.param.interpolate(&spans[0].0.samples, 0.);
                let points = verdant_backend::params::portamento_points_for_value(n, value);
                commands.push(Command::SetExpressionCurve { track: track.id.clone(), note_id: n.id.clone(), parameter: "POR".into(), points });
                continue;
            }
            let original = cb.param.samples(n);
            let mut fresh = BTreeMap::new();
            // Guard untouched ticks on either side, including clipboard gaps.
            // Paste values below take priority if an adjacent segment owns one.
            for &(_, _, from, to) in &spans {
                for tick in [from.checked_sub(1).filter(|t| *t >= 0), to.checked_add(1).filter(|t| *t <= n.duration_tick)].into_iter().flatten() {
                    if !original.iter().any(|p| p.0 == tick) {
                        fresh.insert(tick, cb.param.interpolate(&original, tick as f64));
                    }
                }
            }
            for &(segment, origin, from, to) in &spans {
                let source_tick = |tick| n.start_tick + tick - origin;
                let value = |tick| cb.param.interpolate(&segment.samples, source_tick(tick) as f64);
                fresh.insert(from, value(from));
                for &(tick, value) in &segment.samples {
                    let tick = origin + tick - n.start_tick;
                    if tick > from && tick < to { fresh.insert(tick, value); }
                }
                // Curves are piecewise linear: retain exact vertices and the
                // clipped endpoint, without a lossy fixed-15-tick resampling.
                // Inside one destination note, a source boundary is a step on
                // the integer tick grid rather than a ramp across both notes.
                fresh.insert(to - 1, value(to - 1));
                fresh.insert(to, value(to));
            }
            let keep = |tick: i64| !fresh.contains_key(&tick) && !spans.iter().any(|&(_, _, from, to)| {
                tick >= from && tick <= to
            });
            match cb.param {
                Param::Pit => {
                    let mut pts: Vec<_> = n.curves.pitch_millicent_points.iter().filter(|p| keep(p.tick)).cloned().collect();
                    pts.extend(fresh.iter().map(|(t, v)| verdant_domain::model::PitchPoint {
                        id: verdant_domain::PointId::generate(),
                        tick: *t,
                        millicents: (v * 1000.0).round() as i64,
                        unknown: Default::default(),
                    }));
                    commands.push(Command::SetPitchCurve { track: track.id.clone(), note_id: n.id.clone(), points: pts });
                }
                Param::Dyn => {
                    let mut pts: Vec<_> = n.curves.gain_millidecibel_points.iter().filter(|p| keep(p.tick)).cloned().collect();
                    pts.extend(fresh.iter().map(|(t, v)| verdant_domain::model::GainPoint {
                        id: verdant_domain::PointId::generate(),
                        tick: *t,
                        millidecibels: (v * 1000.0).round() as i64,
                        unknown: Default::default(),
                    }));
                    commands.push(Command::SetGainCurve { track: track.id.clone(), note_id: n.id.clone(), points: pts });
                }
                p if p.is_expression() => {
                    let mut pts: Vec<_> = n.curves.expression(p.short()).iter().filter(|p| keep(p.tick)).cloned().collect();
                    pts.extend(fresh.iter().map(|(t, v)| verdant_domain::model::ExpressionPoint {
                        id: verdant_domain::PointId::generate(), tick: *t,
                        value: v.round().clamp(0., 127.) as u8, unknown: Default::default(),
                    }));
                    commands.push(Command::SetExpressionCurve { track: track.id.clone(), note_id: n.id.clone(), parameter: p.short().into(), points: pts });
                }
                _ => {}
            }
        }
        if commands.is_empty() {
            self.notice("粘贴范围内没有音符");
            return;
        }
        self.commit(self.revision(), CommandBatch { label: format!("粘贴 {} 曲线", cb.param.short()), commands }, cx);
    }

    // ---- context menu dispatch ------------------------------------------------

    /// Every menu entry resolves here; all actions are real callbacks.
    /// Unified GPUI action dispatcher for the application root.
    pub fn on_app_command(&mut self, command: &crate::commands::AppCommand, window: &mut Window, cx: &mut Context<Self>) {
        self.run_command(command.clone(), window, cx);
    }

    pub fn run_command(&mut self, action: crate::commands::AppCommand, window: &mut Window, cx: &mut Context<Self>) {
        use crate::commands::{AppCommand as C, SelectTarget as _};
        let active_tick = || self.tempo().tick_at(self.playhead_seconds()) as i64;
        let snapped_tick = || self.session.snap.snap(self.tempo().tick_at(self.playhead_seconds())).max(0);
        match action {
            C::NewProject => {
                if let Err(error) = self.new_document(window, cx) {
                    self.notice(error);
                }
            }
            C::OpenProject => crate::files::open_project_dialog(self, window, cx),
            C::FileMenu => self.file_menu(window, cx),
            C::RecentProjects => self.recent_menu(false, window, cx),
            C::RecoverProjects => self.recent_menu(true, window, cx),
            C::RevertProject => {
                if let Err(error) = self.revert_document(window, cx) {
                    self.notice(error);
                }
            }
            C::OpenRecent(path) => self.open_project_path(path, window, cx),
            C::Save => self.save(window, cx),
            C::SaveAs => crate::files::save_as_dialog(self, window, cx),
            C::ExportProject => crate::files::export_dialog(self, window, cx),
            C::ExportAudio => crate::files::export_audio_dialog(self, window, cx),
            C::ExportSettings => self.export_settings_menu(window, cx),
            C::ExportSetting(setting) => self.apply_export_setting(setting, window, cx),
            C::ImportScore(format) => self.run_file_action(crate::menu::FileAction::Import(format), window, cx),
            C::ExportScore(format) => self.run_file_action(crate::menu::FileAction::Export(format), window, cx),
            C::ChooseExample | C::AuditionProjects => self.audition_picker(window, cx),
            C::OpenBuiltinExample(id) => self.open_builtin_example(&id, window, cx),
            C::ExampleCredits => {
                if let Some(detail) = crate::demos::credit_text(self.project()) {
                    let response = window.prompt(gpui::PromptLevel::Info, "示例署名与来源", Some(&detail), &["关闭"], cx);
                    cx.spawn(async move |_, _| { let _ = response.await; }).detach();
                } else {
                    self.notice("当前工程没有内建示例的署名记录");
                }
            }
            C::OpenAudition(path) => {
                if crate::files::is_native_project_path(&path) {
                    self.open_project_path(path, window, cx);
                } else {
                    self.import_project_path(path, window, cx);
                }
            }
            C::ShowHistory => self.show_history_panel(window, cx),
            C::ShowShortcuts => crate::shortcuts::open(cx.weak_entity(), cx),
            C::ShowDisclosures => crate::disclosures::open(cx.weak_entity(), cx),
            C::Quit => {
                if self.shutdown(cx) {
                    cx.quit();
                }
            }
            C::Undo => self.undo(cx),
            C::Redo => self.redo(cx),
            cmd @ (C::Cut | C::Copy | C::Paste | C::DeleteSelection | C::SelectAll | C::Duplicate)
                if self.focus_arrange.contains_focused(window, cx) =>
            {
                use integrations::audio_edit_ui::AudioUiAction as A;
                let action = match cmd {
                    C::Cut => A::Cut,
                    C::Copy => A::Copy,
                    C::Paste => A::Paste,
                    C::DeleteSelection => A::Delete,
                    C::SelectAll => A::SelectAll,
                    _ => A::Duplicate,
                };
                if let Err(error) = self.run_audio_ui(action, window, cx) {
                    self.notice(error);
                    cx.notify();
                }
            }
            C::Cut => self.cut_notes(window, cx),
            C::Copy => self.copy_notes(cx),
            C::Paste => self.paste_notes_at(active_tick(), cx),
            C::PasteAtTick(t) => self.paste_notes_at(t, cx),
            C::Duplicate => self.duplicate_selection(window, cx),
            C::DeleteSelection => {
                let p = self.store().snapshot();
                let fx = self.session.delete_selection(&p, self.revision());
                self.apply_effects(fx, window, cx);
            }
            C::SelectAll => {
                let p = self.store().snapshot();
                self.session.select_all(&p);
            }
            C::EditLyric(id) => self.begin_lyric(id, window, cx),
            C::EditSelectedLyric => {
                if let Some(id) = self.session.selection.iter().next().cloned() {
                    self.begin_lyric(id, window, cx);
                }
            }
            C::AddNoteAt(tick, midi) => {
                let mut n = Note::new(
                    self.session.snap.floor(tick as f64).max(0),
                    self.session.default_note_ticks,
                    midi.clamp(0, 127),
                );
                n.lyric = verdant_session::NEW_LYRIC.into();
                let id = n.id.clone();
                let track = self.session.track.clone();
                if self.commit(
                    self.revision(),
                    CommandBatch::single("插入音符", Command::InsertNotes { track, notes: vec![n] }),
                    cx,
                ) {
                    self.session.selection = [id.clone()].into();
                    self.begin_lyric(id, window, cx);
                }
            }
            C::SplitNotes => {
                let t = snapped_tick();
                self.run_split(t, cx);
            }
            C::SplitAt(tick) => self.run_split(tick, cx),
            C::JoinNotes => self.run_join(cx),
            C::QuantizeNotes => self.run_quantize(cx),
            C::CloseGaps => self.run_cleanup(false, cx),
            C::RemoveOverlaps => self.run_cleanup(true, cx),
            C::MuteNotes => self.run_mute_notes(cx),
            C::BatchLyrics(character) => self.run_batch_lyrics(character, window, cx),
            C::ShiftLyrics(right) => {
                if let Err(error) = self.shift_lyrics(right, cx) {
                    self.notice(error);
                }
            }
            C::ConvertPhonemes => {
                if let Err(error) = self.convert_phonemes(cx) {
                    self.notice(error);
                }
            }
            C::ContinueSyllable => {
                if let Err(error) = self.continue_syllable(cx) {
                    self.notice(error);
                }
            }
            C::VibratoShape | C::OpenVibratoDialog => self.open_vibrato_dialog(window, cx),
            C::ToggleVibrato => {
                let on = self.selected_notes().first().is_some_and(|n| n.vibrato.is_some());
                self.set_vibrato(if on { None } else { Some(Vibrato::DEFAULT) }, cx);
            }
            C::SetVowel(v) => self.set_vowel(v, cx),
            C::SetTrackLanguage { track, language } => self.set_track_language(&track, language, cx),
            C::NudgeLeft => self.nudge_notes(-self.session.snap.grid_ticks.max(1), 0, window, cx),
            C::NudgeRight => self.nudge_notes(self.session.snap.grid_ticks.max(1), 0, window, cx),
            C::NudgeUp => self.nudge_notes(0, 1, window, cx),
            C::NudgeDown => self.nudge_notes(0, -1, window, cx),
            C::NudgeLeftBar => self.nudge_notes(self.bar_nudge_delta(false), 0, window, cx),
            C::NudgeRightBar => self.nudge_notes(self.bar_nudge_delta(true), 0, window, cx),
            C::NudgeUpOctave => self.nudge_notes(0, 12, window, cx),
            C::NudgeDownOctave => self.nudge_notes(0, -12, window, cx),
            C::SelectPrev => {
                let project = self.store().snapshot();
                self.session.step_selection(&project, false);
            }
            C::SelectNext => {
                let project = self.store().snapshot();
                self.session.step_selection(&project, true);
            }
            C::Escape => {
                if let Some(contact) = self.active_control_contact()
                    && !self.is_modal_active()
                {
                    self.proto_pointer_contact = None;
                    self.cancel_edits(verdant_session::CancelReason::Escape, window, cx);
                    window.defer(cx, move |w, cx| {
                        contact.cancel_in_window(w, cx);
                    });
                    return;
                }
                if self.interaction.menu().is_some() {
                    self.close_menu(window, cx);
                } else if self.interaction.modal().is_some() {
                    self.close_modal_dialog(false, window, cx);
                } else if self.session.gesture.is_some()
                    || self.interaction.is_drag()
                    || self.has_control_drag(cx)
                    || crate::ruler_navigation::is_active(cx.entity_id(), cx)
                {
                    self.cancel_edits(verdant_session::CancelReason::Escape, window, cx);
                } else if !self.lower_sheet() {
                    self.session.selection.clear();
                }
            }
            C::SetTool(tool) => self.tool = tool,
            C::SetLaneTool(tool) => {
                if matches!(self.interaction, ActiveInteraction::LaneStroke(_)) {
                    self.cancel_edits(verdant_session::CancelReason::Escape, window, cx);
                }
                self.lane_tool = tool;
            }
            C::CopyCurve => self.copy_curve(cx),
            C::PasteCurve => self.paste_curve_at(active_tick(), cx),
            C::PasteCurveAt(t) => self.paste_curve_at(t, cx),
            C::SelectPoints => {
                self.point_selection = self
                    .selected_notes()
                    .iter()
                    .flat_map(|n| self.param.point_samples(n).into_iter().map(|(id, _, _)| (n.id.clone(), id)))
                    .collect();
            }
            C::ClearPoints => self.point_selection.clear(),
            C::TransformPoints | C::OpenTransformPoints => self.open_transform_points_dialog(window, cx),
            C::OpenScaleDialog => self.open_scale_dialog(window, cx),
            C::SetInterpolation(mode) => {
                let mut notes = self.selected_notes();
                for n in &mut notes {
                    n.curves.set_interpolation(self.param.short(), mode);
                }
                self.replace_selected_notes("曲线插值", notes, cx);
            }
            C::TogglePhonemeLane => {
                self.layout.show_phoneme_lane = !self.layout.show_phoneme_lane;
                self.layout.store(&mut self.prefs);
                self.prefs_dirty = true;
            }
            C::ToggleTempoLane => {
                self.layout.show_tempo_lane = !self.layout.show_tempo_lane;
                self.layout.store(&mut self.prefs);
                self.prefs_dirty = true;
            }
            C::ToggleOtherTracks => self.integrations.other_tracks = !self.integrations.other_tracks,
            C::ToggleThreeLanes => self.add_lane(None, cx),
            C::ToggleF0Overlay => self.show_f0 = !self.show_f0,
            C::ResetPhonemeDurations(id) => self.reset_phoneme_durations(&id, cx),
            C::TogglePhonemeApproximation(id) => self.toggle_phoneme_approximation(&id, cx),
            C::TogglePhonemeTiming => {
                let settings = if self.project().render_preferences.phoneme_timing.is_some() {
                    None
                } else {
                    Some(verdant_domain::PhonemeTimingSettings::vowel_anchor_v1())
                };
                self.commit(self.revision(), CommandBatch::single("元音对拍", Command::SetPhonemeTiming { settings }), cx);
            }
            C::ToggleOutputTransients => {
                let settings = if self.project().render_preferences.output_transients.is_some() {
                    None
                } else {
                    Some(verdant_domain::OutputTransientsSettings::phoneme_output_envelope_v1())
                };
                self.commit(self.revision(), CommandBatch::single("最终辅音约束", Command::SetOutputTransients { settings }), cx);
            }
            C::CreatePart => self.run_part_op(workflow::PartOp::Create, window, cx),
            C::CreatePartAt(track, tick) => crate::arrange::create_part_at(self, &track, tick as f64, window, cx),
            C::SelectPart(id) => self.run_part_op(workflow::PartOp::Select(id), window, cx),
            C::RenamePart => self.run_part_op(workflow::PartOp::Rename, window, cx),
            C::MovePart => self.run_part_op(workflow::PartOp::Move, window, cx),
            C::TrimPart => self.run_part_op(workflow::PartOp::Trim, window, cx),
            C::SplitPart(tick) => self.run_part_op(workflow::PartOp::Split(tick.unwrap_or_else(snapped_tick)), window, cx),
            C::JoinPart => self.run_part_op(workflow::PartOp::Join, window, cx),
            C::DissolvePart => self.run_part_op(workflow::PartOp::Dissolve, window, cx),
            C::DuplicatePart(linked) => self.run_part_op(workflow::PartOp::Duplicate(linked), window, cx),
            C::UnlinkPart => self.run_part_op(workflow::PartOp::Unlink, window, cx),
            C::MutePart => self.run_part_op(workflow::PartOp::Mute, window, cx),
            C::DeletePart => self.run_part_op(workflow::PartOp::Delete, window, cx),
            C::TogglePlay => self.toggle_play(cx),
            C::Stop => self.stop(cx),
            C::GoToStart => self.seek_tick(0.0),
            C::SeekTick(t) => self.seek_tick(t as f64),
            C::BackBar => {
                let tick = self.tempo().tick_at(self.playhead_seconds());
                let target = crate::clock::bar_navigation_tick(&self.meter(), tick, false);
                self.seek_tick(target as f64);
            }
            C::ForwardBar => {
                let tick = self.tempo().tick_at(self.playhead_seconds());
                let target = crate::clock::bar_navigation_tick(&self.meter(), tick, true);
                self.seek_tick(target as f64);
            }
            C::RepeatSelection => self.run_repeat_selection(cx),
            C::ToggleLoop => {
                let anchor = self.playback_settings().loop_start.max(0);
                let length = self.meter().bar_ticks_at(anchor);
                self.edit_playback("循环播放", cx, |s| {
                    if s.loop_end <= s.loop_start {
                        s.loop_end = s.loop_start + length;
                    }
                    s.looping = !s.looping;
                });
            }
            C::LoopStart(tick) => {
                let t = tick.unwrap_or_else(snapped_tick);
                self.edit_playback("循环起点", cx, |s| {
                    s.loop_start = t;
                    if s.loop_end <= t {
                        s.loop_end = t + 1;
                    }
                });
            }
            C::LoopEnd(tick) => {
                let t = tick.unwrap_or_else(snapped_tick);
                self.edit_playback("循环终点", cx, |s| s.loop_end = t);
            }
            C::ToggleMetronome => self.edit_playback("节拍器", cx, |s| s.metronome = !s.metronome),
            C::SetCountIn(bars) => self.edit_playback("预备拍", cx, |s| s.count_in_bars = bars),
            C::ToggleExportClick => self.edit_playback("导出节拍器", cx, |s| s.export_click = !s.export_click),
            C::TempoUp => self.nudge_tempo(1.0, cx),
            C::TempoDown => self.nudge_tempo(-1.0, cx),
            C::EditTempo(tick) => {
                let t = tick.unwrap_or_else(snapped_tick);
                let bpm = self.tempo().bpm_at(t);
                self.prompt_text(format!("tick {t} 的速度（BPM）"), PromptPurpose::Tempo(t), &format!("{bpm}"), window, cx);
            }
            C::DeleteTempo(tick) => {
                let t = tick.unwrap_or_else(snapped_tick);
                self.commit(self.revision(), CommandBatch::single("删除速度事件", Command::SetTempoEvent { tick: t, micro_bpm: None }), cx);
            }
            C::EditMeter(tick) => {
                let t = tick.unwrap_or_else(snapped_tick);
                let m = self.meter();
                let sig = m.signature_at(t);
                self.prompt_text(format!("tick {t} 的拍号（例如 3/4）"), PromptPurpose::Meter(t), &format!("{}/{}", sig.numerator, sig.denominator), window, cx);
            }
            C::DeleteMeter(tick) => {
                let t = tick.unwrap_or_else(snapped_tick);
                self.commit(self.revision(), CommandBatch::single("删除拍号事件", Command::SetTimeSignatureEvent { tick: t, numerator: None, denominator: 4 }), cx);
            }
            C::GoToBar => self.prompt_text("跳转到小节（从 1 开始）", PromptPurpose::GoToBar, "", window, cx),
            C::SetGridTicks { snap, ticks } => {
                if snap {
                    self.session.snap.grid_ticks = ticks.max(0);
                } else {
                    self.session.default_note_ticks = ticks.max(1);
                }
            }
            C::GridFiner => {
                self.session.snap.grid_ticks = (self.session.snap.grid_ticks / 2).max((self.project().ppq / 32).max(1));
            }
            C::GridCoarser => {
                self.session.snap.grid_ticks = (self.session.snap.grid_ticks * 2).min(self.meter().bar_ticks_at(self.tempo_event_tick()));
            }
            C::ToggleInspector => self.toggle_properties_panel(cx),
            C::ShowProperties => self.open_right_dock(crate::ui_controls::RightDockTab::VoiceTimbre, cx),
            C::ToggleRightDock => self.toggle_right_dock(cx),
            C::ShowBottom(bottom) => self.show_bottom(bottom, window, cx),
            C::ToggleFollow => crate::clock::toggle_follow(self, cx),
            C::ToggleTouchLayout => {
                self.touch_ui = !self.touch_ui;
                self.prefs.extra.insert("touch_layout".into(), serde_json::Value::Bool(self.touch_ui));
                self.prefs_dirty = true;
            }
            C::OpenMenu(menu) => self.open_top_menu(menu, window.mouse_position(), window, cx),
            C::ZoomIn => crate::ui::gesture_surface::zoom(self, false, true, window, cx),
            C::ZoomOut => crate::ui::gesture_surface::zoom(self, false, false, window, cx),
            C::FitView => self.fit_view(),
            C::FitArrange => self.fit_arrange(),
            C::SetSelect { id, arg, option } => self.set_select(id, arg, option, window, cx),
            C::AddTrack => self.add_track(cx),
            C::AddInstrumentTrack => self.add_instrument_track(cx),
            C::DeleteTrack(id) => self.delete_track(id.unwrap_or_else(|| self.session.track.clone()), cx),
            C::RenameTrack(id) => {
                let id = id.unwrap_or_else(|| self.session.track.clone());
                if let Some(name) = self.project().track(&id).map(|t| t.name.clone()) {
                    self.prompt_text("轨道名称", PromptPurpose::RenameTrack(id), &name, window, cx);
                } else {
                    self.notice("轨道已不存在");
                }
            }
            C::MoveTrack(id, direction) => {
                let id = id.unwrap_or_else(|| self.session.track.clone());
                if let Some(index) = self.track_index(&id) {
                    let dest = (index as isize + direction).clamp(0, self.project().tracks.len() as isize - 1) as usize;
                    self.commit(self.revision(), CommandBatch::single("调整轨道顺序", Command::MoveTrack { track: id, index: dest }), cx);
                } else {
                    self.notice("轨道已不存在");
                }
            }
            C::DuplicateTrack(id) => {
                let id = id.unwrap_or_else(|| self.session.track.clone());
                if let Err(error) = self.duplicate_track(&id, cx) {
                    self.notice(error);
                }
            }
            C::MuteTrack(id) => {
                let id = id.unwrap_or_else(|| self.session.track.clone());
                self.toggle_mute(&id, cx);
            }
            C::SoloTrack(id) => {
                let id = id.unwrap_or_else(|| self.session.track.clone());
                self.toggle_solo(&id, cx);
            }
            C::CycleColor(id) => self.cycle_color(&id, cx),
            C::PrevTrack => self.step_track(-1, cx),
            C::NextTrack => self.step_track(1, cx),
            C::MakeInstrumentTrack { track, instrument } => self.make_instrument_track(&track, instrument, cx),
            C::ToggleTrackAutomation(track) => {
                self.automation_ui.toggle_track(&track);
            }
            C::ToggleMasterMute => self.edit_master_bus("主总线静音", cx, |m| m.muted = !m.muted),
            C::ToggleMasterAutomation => self.automation_ui.show_master = !self.automation_ui.show_master,
            C::SelectAutomationTarget { track, target } => {
                if let Some(tid) = track {
                    self.automation_ui.selected_targets.insert(tid.clone(), target);
                    self.automation_ui.expanded_tracks.insert(tid);
                } else {
                    self.automation_ui.master_target = Some(target);
                    self.automation_ui.show_master = true;
                }
            }
            C::AutomationPointInterp { target, tick, interpolation } => {
                self.set_automation_point_interp(target, tick, interpolation, cx);
            }
            C::DeleteAutomationPoint { target, tick } => self.delete_automation_point(target, tick, cx),
            C::RenderNow => self.render_now(cx),
            C::CancelRender => self.cancel_active(cx),
            C::ToggleAutoRender => {
                self.auto_render = !self.auto_render;
                self.render_armed = self.auto_render;
            }
            C::StartWorker => self.start_worker(cx),
            C::RescanPlugins => self.rescan_plugins(cx),
            C::ChooseDevice(name) => self.choose_device(&name),
            C::ReopenDevice => {
                let selected = self.prefs.device.clone().unwrap_or_default();
                self.choose_device(&selected);
            }
            C::AddMasterInsert { format, id } => self.add_master_insert(&format, &id, cx),
            C::AddInsert { track, format, id } => self.add_insert(&track, &format, &id, cx),
            C::PluginAdd { track, slot } => self.plugin_picker(track, slot, window.mouse_position(), window, cx),
            C::BypassInsert { track, slot, expected_key } => {
                if expected_key.is_none_or(|key| self.live_insert(&track, slot).is_some_and(|handle| handle.key() == key)) {
                    self.toggle_insert_bypass(&track, slot, cx);
                }
            }
            C::RemoveInsert { track, slot, expected_key } => {
                if expected_key.is_none_or(|key| self.live_insert(&track, slot).is_some_and(|handle| handle.key() == key)) {
                    self.remove_insert(&track, slot, cx);
                }
            }
            C::OpenInsertEditor { track, slot, expected_key } => {
                if expected_key.is_none_or(|key| self.live_insert(&track, slot).is_some_and(|handle| handle.key() == key)) {
                    self.open_insert_editor(&track, slot, cx);
                }
            }
            C::SetSidechain { target, slot, expected_key, source } => {
                if expected_key.is_none_or(|key| self.device_target_matches(&target, slot, key)) {
                    self.set_device_sidechain(target, slot, source, cx);
                }
            }
            C::SetInstrumentPreset { track, expected_key, preset } => {
                if self.device_target_matches(&crate::devices::DeviceTarget::Track(track.clone()), crate::instrument::INSTRUMENT_SLOT, expected_key) {
                    self.set_instrument_preset(&track, &preset, cx);
                }
            }
            C::SetHostedInstrument { track, format, id } => self.set_hosted_instrument(&track, &format, &id, cx),
            C::UseBuiltinSynth { track } => self.use_builtin_synth(&track, cx),
            C::UseBuiltinOne { track } => self.use_builtin_one(&track, cx),
            C::SetInsertParams { track, slot, values } => {
                let raw = values.into_iter().map(|w| (w.id, w.value)).collect();
                self.set_track_insert_params(track, slot, raw, cx);
            }
            C::SetDeviceParams { target, slot, expected_key, values } => {
                if expected_key.is_none_or(|key| self.device_target_matches(&target, slot, key)) {
                    let raw = values.into_iter().map(|w| (w.id, w.value)).collect();
                    self.set_device_params(target, slot, raw, cx);
                }
            }
            C::DeviceSuite { target, slot, expected_key, action: suite } => {
                crate::devices::suite::run_command(self, target, slot, expected_key, suite, window, cx);
            }
            C::Integration(integration) => {
                if let Err(error) = self.run_integration(integration, window, cx) {
                    self.notice(error);
                }
            }
        }
        cx.notify();
    }

    fn step_track(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.project().tracks.is_empty() {
            return;
        }
        let index = self.track_index(&self.session.track).unwrap_or(0) as isize;
        let next = (index + delta).clamp(0, self.project().tracks.len() as isize - 1) as usize;
        if !self.select_track(self.project().tracks[next].id.clone(), cx) {
            cx.stop_propagation();
        }
    }

    fn nudge_notes(&mut self, tick: i64, pitch: i32, window: &mut Window, cx: &mut Context<Self>) {
        let project = self.store().snapshot();
        let effects = self.session.nudge_selection(&project, self.revision(), tick, pitch);
        self.apply_effects(effects, window, cx);
    }

    fn run_batch_lyrics(&mut self, character: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.prompt_text(
            if character {
                "逐字填入歌词；空格和标点分隔，读音注释保留"
            } else {
                "歌词按空格和标点分配；用 + 延续前一音节"
            },
            PromptPurpose::Lyrics(character),
            "",
            window,
            cx,
        );
    }

    pub fn set_track_language(&mut self, track: &TrackId, language: Option<String>, cx: &mut Context<Self>) {
        if let Some(lang) = language {
            let result = self
                .scheduler
                .capabilities
                .as_ref()
                .ok_or_else(|| "后端未就绪".to_string())
                .and_then(|caps| crate::voice_presets::language_choice_batch(self.project(), track, Some(&lang), caps));
            match result {
                Ok(batch) => {
                    self.commit(self.revision(), batch, cx);
                }
                Err(error) => {
                    self.notice(error);
                    cx.notify();
                }
            }
        } else {
            self.commit(
                self.revision(),
                CommandBatch::single(
                    "语言跟随读音器",
                    Command::SetTrackData { track: track.clone(), key: "voice_language".into(), value: None },
                ),
                cx,
            );
        }
    }

    // ---- note-table editing -----------------------------------------------------

    /// Step the selected (or given) notes' pitch by `ds` semitones via one
    /// Command::SetPitch batch — the AccessKit Increment/Decrement action.
    #[allow(dead_code)]
    pub fn step_notes_pitch(&mut self, ids: Vec<NoteId>, ds: i32, cx: &mut Context<Self>) {
        let track = self.session.track.clone();
        let Some(t) = self.project().track(&track).cloned() else { return };
        let commands: Vec<Command> = ids
            .iter()
            .filter_map(|id| t.note(id))
            .map(|n| Command::SetPitch {
                track: track.clone(),
                note_id: n.id.clone(),
                midi_note: (n.midi_note + ds).clamp(0, 127),
                detune_millicents: n.detune_millicents,
            })
            .collect();
        if commands.is_empty() {
            return;
        }
        let n = commands.len();
        self.commit(self.revision(), CommandBatch { label: format!("{n} 个音符音高 {ds:+}"), commands }, cx);
    }

    /// Move the table cursor; selection follows the cursor (list semantics).
    #[allow(dead_code)]
    pub fn table_step(&mut self, forward: bool, extend: bool, cx: &mut Context<Self>) {
        let next = if forward { self.table_cursor.saturating_add(1) } else { self.table_cursor.saturating_sub(1) };
        self.table_select(next, extend, cx);
    }

    pub fn table_select(&mut self, index: usize, extend: bool, cx: &mut Context<Self>) {
        let project = self.store().snapshot();
        let Some(track) = project.track(&self.session.track).filter(|t| !t.notes.is_empty()) else { return };
        let index = index.min(track.notes.len() - 1);
        let note = &track.notes[index];
        if extend {
            let anchor_id = self.table_anchor.clone().or_else(|| track.notes.get(self.table_cursor).map(|n| n.id.clone())).unwrap_or_else(|| note.id.clone());
            let anchor = self.index.position(&anchor_id).unwrap_or(index);
            self.session.selection = track.notes[anchor.min(index)..=anchor.max(index)].iter().map(|n| n.id.clone()).collect();
            self.table_anchor = Some(anchor_id);
        } else {
            self.session.selection = [note.id.clone()].into();
            self.table_anchor = Some(note.id.clone());
        }
        self.table_cursor = index;
        self.session.viewport.reveal(note);
        cx.notify();
    }

    /// Keep `table_cursor` aligned with the single selection.
    fn sync_table_cursor(&mut self) {
        if self.session.selection.len() == 1 {
            if let Some(id) = self.session.selection.iter().next() {
                if let Some(i) = self.index.position(id) {
                    self.table_cursor = i;
                }
            }
        }
        let n = self.active_track().map(|t| t.notes.len()).unwrap_or(0);
        self.table_cursor = self.table_cursor.min(n.saturating_sub(1));
    }

    /// Explicit vowel-proxy pronunciation for the selection (one transaction).
    pub fn set_vowel(&mut self, vowel: &str, cx: &mut Context<Self>) {
        let ids = self.session.selection_in_order(self.project());
        if ids.is_empty() {
            self.notice("先选择音符");
            return;
        }
        let track = self.session.track.clone();
        let commands = ids
            .into_iter()
            .map(|id| {
                let consonant_velocity = self.active_track().and_then(|track| self.index.note(track, &id))
                    .and_then(|note| note.pronunciation.consonant_velocity);
                Command::SetPronunciation {
                track: track.clone(),
                note_id: id,
                pronunciation: Pronunciation {
                    pinyin: vowel.to_string(),
                    source: PronunciationSource::Manual,
                    frontend_profile: VOWEL_PROFILE.into(),
                    consonant_velocity,
                    ..Default::default()
                },
            }})
            .collect::<Vec<_>>();
        let n = commands.len();
        self.commit(self.revision(), CommandBatch { label: format!("{n} 个音符设为元音 {vowel}"), commands }, cx);
    }

    // ---- tracks & mixer ------------------------------------------------------------

    /// Reset note-local interaction state before binding the new track's index.
    /// An empty loaded project keeps an unbound session ID until a track exists.
    fn change_active_track(&mut self, id: TrackId) {
        self.session.track = id;
        self.session.selection.clear();
        self.selected_part = None;
        self.interaction.clear_non_modal();
        self.lyric_line = None;
        self.lyric_bounds = None;
        self.numeric_preview = None;
        self.table_cursor = 0;
        self.table_anchor = None;
        self.needs_fit = true;
    }

    /// Callers may move focus or act on the target only after admission.
    pub fn select_track(&mut self, id: TrackId, cx: &mut Context<Self>) -> bool {
        if self.project().track(&id).is_none() {
            return false;
        }
        if self.session.track == id {
            return true;
        }
        if self.session.gesture.is_some() {
            return false;
        }
        if !self.commit_pending_lyric(cx) {
            return false;
        }
        self.cancel_control_drags(cx);
        self.release_roll_capture_deferred(cx);
        crate::ui::gesture_surface::cancel_from_editor_deferred(cx.entity_id(), cx);
        self.interaction.clear_drag();
        self.change_active_track(id);
        self.sync_index();
        self.sync_mixer();
        self.replan(cx);
        cx.notify();
        true
    }

    pub fn edit_header(&mut self, id: &TrackId, label: impl Into<String>, cx: &mut Context<Self>, f: impl FnOnce(&mut TrackHeader)) {
        let Some(t) = self.project().track(id) else { return };
        let mut h = t.header();
        f(&mut h);
        let cmd = Command::SetTrackHeader { track: id.clone(), header: h };
        if self.commit(self.revision(), CommandBatch::single(label, cmd), cx) {
            self.sync_mixer();
        }
    }

    pub fn toggle_mute(&mut self, id: &TrackId, cx: &mut Context<Self>) {
        let on = self.project().track(id).is_some_and(|t| !t.muted);
        self.edit_header(id, if on { "静音" } else { "取消静音" }, cx, |h| h.muted = on);
    }

    pub fn toggle_solo(&mut self, id: &TrackId, cx: &mut Context<Self>) {
        let on = self.project().track(id).is_some_and(|t| !t.solo);
        self.edit_header(id, if on { "独奏" } else { "取消独奏" }, cx, |h| h.solo = on);
    }

    pub fn cycle_color(&mut self, id: &TrackId, cx: &mut Context<Self>) {
        let cur = self.project().track(id).and_then(|t| t.color.clone()).unwrap_or_default();
        let i = TRACK_COLORS.iter().position(|c| *c == cur).map(|i| (i + 1) % TRACK_COLORS.len()).unwrap_or(0);
        self.edit_header(id, "轨道颜色", cx, |h| h.color = Some(TRACK_COLORS[i].into()));
    }

    pub fn add_track(&mut self, cx: &mut Context<Self>) {
        let n = self.project().tracks.len();
        if n >= verdant_audio::MAX_TRACKS {
            self.notice(format!("最多 {} 条轨道", verdant_audio::MAX_TRACKS));
            return;
        }
        let color = TRACK_COLORS[n % TRACK_COLORS.len()];
        let mut track = Track::new(format!("人声 {}", n + 1), color);
        track.render_route = Some(Route::VerdantVoice.as_str().into());
        let id = track.id.clone();
        let index = self.track_index(&self.session.track).map(|i| i + 1).unwrap_or(n);
        if self.commit(self.revision(), CommandBatch::single("新建轨道", Command::AddTrack { index, track }), cx) {
            self.sync_mixer();
            self.select_track(id, cx);
        }
    }

    #[allow(dead_code)]
    pub fn delete_active_track(&mut self, cx: &mut Context<Self>) {
        self.delete_track(self.session.track.clone(), cx);
    }

    fn delete_track(&mut self, id: TrackId, cx: &mut Context<Self>) {
        if self.project().tracks.len() <= 1 {
            self.notice("工程至少保留一条轨道");
            return;
        }
        // Native-editor changes are an earlier edit: capture them before the
        // removal snapshot so the first Undo restores their current state.
        // An unchanged capture adds no history; deletion itself is one batch.
        if !self.flush_insert_states(cx) { return; }
        self.commit(self.revision(), CommandBatch::single("删除轨道", Command::RemoveTrack { track: id }), cx);
    }

    /// Push track and master settings to the audio atomics, applying live
    /// mixer and numeric previews without changing the stored project.
    pub fn sync_mixer(&mut self) {
        let drag = self.interaction.mixer_drag().cloned();
        let any_solo = self.project().tracks.iter().any(|track| track.solo);
        for (i, t) in self.project().tracks.iter().enumerate() {
            let mut h = match &drag {
                Some(d) if d.track == t.id => d.header.clone(),
                _ => t.header(),
            };
            if let Some((id, crate::commands::CommandArg::Track(track), value)) = &self.numeric_preview {
                if track == &t.id {
                    match id {
                        crate::commands::NumericId::TrackGainDb => h.gain_millidecibels = (value * 1000.0).round() as i32,
                        crate::commands::NumericId::TrackPan => h.pan_permille = (value * 10.0).round() as i32,
                        _ => {},
                    }
                }
            }
            self.audio.set_channel(i, crate::mix::channel_settings(&h, any_solo));
        }
        let mut master = self.master_bus();
        if let Some((id, crate::commands::CommandArg::None, value)) = &self.numeric_preview {
            match id {
                crate::commands::NumericId::MasterGainDb => master.gain_millidecibels = (value * 1000.0).round() as i32,
                crate::commands::NumericId::MasterPan => master.pan_permille = (value * 10.0).round() as i32,
                _ => {},
            }
        }
        self.audio.set_master(master.channel_settings());
    }

    pub fn master_bus(&self) -> crate::mix::MasterBusSettings {
        self.interaction.master_drag().map(|d| d.settings).unwrap_or_else(|| crate::mix::MasterBusSettings::from_project(self.project()))
    }

    pub fn edit_master_bus(&mut self, label: impl Into<String>, cx: &mut Context<Self>, f: impl FnOnce(&mut crate::mix::MasterBusSettings)) {
        let mut settings = crate::mix::MasterBusSettings::from_project(self.project());
        f(&mut settings);
        let settings = settings.clamped();
        let cmd = Command::SetProjectExtension {
            key: crate::mix::MASTER_BUS_KEY.into(),
            value: settings.extension_value(),
        };
        if self.commit(self.revision(), CommandBatch::single(label, cmd), cx) {
            self.sync_mixer();
        }
    }

    pub fn begin_master_drag(&mut self, control: MixerControl, origin_pos: f64, origin_value: f64) {
        self.interaction = ActiveInteraction::MasterDrag(MasterMixerDrag {
            control,
            settings: crate::mix::MasterBusSettings::from_project(self.project()),
            base: self.revision(),
            origin_pos,
            origin_value,
        });
    }

    pub fn update_master_drag(&mut self, f: impl FnOnce(&mut crate::mix::MasterBusSettings)) {
        if let Some(d) = self.interaction.master_drag_mut() {
            f(&mut d.settings);
            d.settings = d.settings.clamped();
        }
        self.sync_mixer();
    }

    pub fn end_master_drag(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.interaction.take_master_drag() else { return };
        let cmd = Command::SetProjectExtension {
            key: crate::mix::MASTER_BUS_KEY.into(),
            value: d.settings.clamped().extension_value(),
        };
        self.commit(d.base, CommandBatch::single("调整主总线推子 / 声像", cmd), cx);
        self.sync_mixer();
    }

    pub fn begin_mixer_drag(&mut self, control: MixerControl, id: &TrackId, origin_pos: f64, origin_value: f64) {
        if let Some(t) = self.project().track(id) {
            self.interaction = ActiveInteraction::MixerDrag(
                MixerDrag { control, track: id.clone(), header: t.header(), base: self.revision(), origin_pos, origin_value },
            );
        }
    }

    pub fn update_mixer_drag(&mut self, f: impl FnOnce(&mut TrackHeader)) {
        if let Some(d) = self.interaction.mixer_drag_mut() {
            f(&mut d.header);
        }
        self.sync_mixer();
    }

    pub fn end_mixer_drag(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.interaction.take_mixer_drag() else { return };
        let label = "调整推子 / 声像";
        let cmd = Command::SetTrackHeader { track: d.track.clone(), header: d.header };
        self.commit(d.base, CommandBatch::single(label, cmd), cx);
        self.sync_mixer();
    }

    /// Read peak meters and apply simple ballistics (instant attack, decay).
    pub fn update_meters(&mut self) {
        let n = self.project().tracks.len();
        let (raw, master) = self.audio.take_meters(n);
        self.meters.resize(n, (0.0, 0.0));
        for (m, r) in self.meters.iter_mut().zip(raw) {
            m.0 = r.0.max(m.0 * 0.86);
            m.1 = r.1.max(m.1 * 0.86);
        }
        self.master_meter = (master.0.max(self.master_meter.0 * 0.86), master.1.max(self.master_meter.1 * 0.86));
    }

    // ---- note parameters --------------------------------------------------------------

    pub fn selected_notes(&self) -> Vec<Note> {
        let mut notes: Vec<_> = self.active_track().map(|t| self.session.selection.iter()
            .filter_map(|id| self.index.note(t, id).cloned()).collect()).unwrap_or_default();
        notes.sort_by(|a, b| (a.start_tick, &a.id).cmp(&(b.start_tick, &b.id)));
        notes
    }

    pub fn set_vibrato(&mut self, v: Option<Vibrato>, cx: &mut Context<Self>) {
        let ids = self.session.selection_in_order(self.project());
        if ids.is_empty() {
            return;
        }
        let label = if v.is_some() { "颤音" } else { "移除颤音" };
        let cmd = Command::SetVibrato { track: self.session.track.clone(), note_ids: ids, vibrato: v };
        self.commit(self.revision(), CommandBatch::single(label, cmd), cx);
    }

    pub fn adjust_vibrato(&mut self, f: impl Fn(&mut Vibrato), cx: &mut Context<Self>) {
        let commands = self.selected_notes().into_iter().map(|n| {
            let mut v = n.vibrato.unwrap_or(Vibrato::DEFAULT);
            f(&mut v);
            v.depth_cents = v.depth_cents.min(200);
            v.rate_millihertz = v.rate_millihertz.clamp(1000, 12000);
            v.delay_permille = v.delay_permille.min(1000);
            Command::SetVibrato { track: self.session.track.clone(), note_ids: vec![n.id], vibrato: Some(v) }
        }).collect::<Vec<_>>();
        if !commands.is_empty() { self.commit(self.revision(), CommandBatch { label: "调整颤音".into(), commands }, cx); }
    }

    pub fn set_portamento(&mut self, ms: Option<u32>, cx: &mut Context<Self>) {
        let ids = self.session.selection_in_order(self.project());
        if ids.is_empty() {
            return;
        }
        let cmd = Command::SetPortamento { track: self.session.track.clone(), note_ids: ids, portamento_ms: ms.map(|m| m.min(2000)) };
        self.commit(self.revision(), CommandBatch::single("滑音", cmd), cx);
    }

    /// Commit a pencil/eraser stroke in a numeric curve lane: for every note
    /// the stroke crosses, replace that note's points inside the stroke span
    /// (one transaction for the whole stroke).
    pub fn commit_lane_stroke(&mut self, cx: &mut Context<Self>) {
        let Some(stroke) = self.interaction.take_lane_stroke() else { return };
        if stroke.tool==LaneTool::Select&&stroke.point.is_none(){
            let Some(first)=stroke.samples.first()else{return;};let last=stroke.samples.last().unwrap_or(first);
            let(lo,hi)=(first.0.min(last.0),first.0.max(last.0));let(bottom,top)=(first.1.min(last.1),first.1.max(last.1));
            self.point_selection=self.active_track().into_iter().flat_map(|t|t.notes.iter()).flat_map(|n|stroke.param.point_samples(n).into_iter().filter(move|(_,tick,value)|{let absolute=(n.start_tick+tick)as f64;absolute>=lo&&absolute<=hi&&*value>=bottom&&*value<=top}).map(|(id,_,_)|(n.id.clone(),id))).collect();cx.notify();return;
        }
        if stroke.point.is_some() { self.commit_point_drag(stroke, cx); return; }
        let Some(track) = self.active_track().cloned() else { return };
        if stroke.samples.is_empty() || stroke.base != self.revision() {
            cx.notify();
            return;
        }
        // Line mode reduces the stroke to its endpoints; freehand replaces
        // the samples with a binomial-filtered version (removes hand jitter).
        let mut samples = stroke.samples.clone();
        match stroke.tool {
            LaneTool::Line if samples.len() > 2 => {
                let (a, b) = (samples[0], *samples.last().unwrap());
                samples = vec![a, b];
            }
            LaneTool::Pencil | LaneTool::Smooth if samples.len() > 4 => {
                let mut out = samples.clone();
                for i in 2..samples.len() - 2 {
                    out[i].1 = (samples[i - 2].1 + 4.0 * samples[i - 1].1 + 6.0 * samples[i].1 + 4.0 * samples[i + 1].1 + samples[i + 2].1) / 16.0;
                }
                samples = out;
            }
            _ => {}
        }
        let stroke = LaneStroke { samples, ..stroke };
        let (lo, hi) = stroke.samples.iter().fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s.0), b.max(s.0)));
        let mut commands = Vec::new();
        if stroke.param == Param::Portamento {
            for note in track.notes_in_range(lo.floor() as i64, hi.ceil() as i64 + 1) {
                let Some(value) = crate::curve_span::note_value(&stroke.samples, note.start_tick, note.duration_tick,
                    Param::Portamento.default_value(), stroke.erase) else { continue; };
                let points = verdant_backend::params::portamento_points_for_value(note, value);
                commands.push(Command::SetExpressionCurve { track: track.id.clone(), note_id: note.id.clone(), parameter: "POR".into(), points });
            }
            if !commands.is_empty() {
                self.commit(stroke.base, CommandBatch { label: if stroke.erase { "重置 POR 音符起点值" } else { "设置 POR 音符起点值" }.into(), commands }, cx);
            }
            cx.notify();
            return;
        }
        if stroke.param == Param::Vibrato {
            for n in track.notes_in_range(lo.floor() as i64, hi.ceil() as i64 + 1) {
                let Some(v) = crate::curve_span::note_value(
                    &stroke.samples, n.start_tick, n.duration_tick, 0.0, stroke.erase,
                ) else {
                    continue;
                };
                let base = n.vibrato.clone().unwrap_or(Vibrato::DEFAULT);
                let vib = (v >= 1.0).then_some(Vibrato { depth_cents: v as u32, ..base });
                commands.push(Command::SetVibrato { track: track.id.clone(), note_ids: vec![n.id.clone()], vibrato: vib });
            }
            if !commands.is_empty() {
                let label = format!("{} {}", if stroke.erase { "擦除" } else { "设置" }, stroke.param.short());
                self.commit(stroke.base, CommandBatch { label, commands }, cx);
            }
            cx.notify();
            return;
        }
        for n in track.notes_in_range(lo.floor() as i64, hi.ceil() as i64 + 1).filter(|n| stroke.note.as_ref().is_none_or(|id| id == &n.id)) {
            let rel_lo = (lo - n.start_tick as f64).max(0.0);
            let rel_hi = (hi - n.start_tick as f64).min(n.duration_tick as f64);
            if rel_hi < rel_lo {
                continue;
            }
            let Some(span) = crate::curve_span::prepare_stroke(&stroke.param.samples(n), &stroke.samples,
                n.start_tick, n.duration_tick, stroke.param.default_value(), stroke.erase) else { continue; };
            let fresh = &span.fresh;
            let keep = |tick: i64| span.keeps(tick);
            match stroke.param {
                Param::Pit => {
                    let mut pts: Vec<_> = n.curves.pitch_millicent_points.iter().filter(|p| keep(p.tick)).cloned().collect();
                    pts.extend(fresh.iter().map(|(t, v)| verdant_domain::model::PitchPoint {
                        id: verdant_domain::PointId::generate(),
                        tick: *t,
                        millicents: (v * 1000.0).round() as i64,
                        unknown: Default::default(),
                    }));
                    commands.push(Command::SetPitchCurve { track: track.id.clone(), note_id: n.id.clone(), points: pts });
                }
                Param::Dyn => {
                    let mut pts: Vec<_> = n.curves.gain_millidecibel_points.iter().filter(|p| keep(p.tick)).cloned().collect();
                    pts.extend(fresh.iter().map(|(t, v)| verdant_domain::model::GainPoint {
                        id: verdant_domain::PointId::generate(),
                        tick: *t,
                        millidecibels: (v * 1000.0).round() as i64,
                        unknown: Default::default(),
                    }));
                    commands.push(Command::SetGainCurve { track: track.id.clone(), note_id: n.id.clone(), points: pts });
                }
                p if p.is_expression() => {
                    let mut pts: Vec<_> = n.curves.expression(p.short()).iter().filter(|p| keep(p.tick)).cloned().collect();
                    pts.extend(fresh.iter().map(|(t, v)| verdant_domain::model::ExpressionPoint {
                        id: verdant_domain::PointId::generate(), tick: *t,
                        value: v.round().clamp(0., 127.) as u8, unknown: Default::default(),
                    }));
                    commands.push(Command::SetExpressionCurve { track: track.id.clone(), note_id: n.id.clone(), parameter: p.short().into(), points: pts });
                }
                _ => {}
            }
        }
        if !commands.is_empty() {
            let label = format!("{} {}", if stroke.erase { "擦除" } else { "绘制" }, stroke.param.short());
            self.commit(stroke.base, CommandBatch { label, commands }, cx);
        }
        cx.notify();
    }

    pub fn nudge_tempo(&mut self, delta_bpm: f64, cx: &mut Context<Self>) {
        let tick = self.tempo_event_tick();
        let bpm = (self.tempo().bpm_at(tick) + delta_bpm).clamp(30.0, 300.0);
        self.commit(
            self.revision(),
            CommandBatch::single(format!("速度 {bpm:.0} BPM"), Command::SetTempoEvent { tick, micro_bpm: Some((bpm * 1e6) as u64) }),
            cx,
        );
    }

    // ---- lyric editing (SPEC §7) ---------------------------------------------

    pub fn begin_lyric(&mut self, id: NoteId, window: &mut Window, cx: &mut Context<Self>) {
        self.begin_note_text(LyricTarget::Words, id, window, cx);
    }

    pub fn begin_phonemes(&mut self, id: NoteId, window: &mut Window, cx: &mut Context<Self>) {
        self.begin_note_text(LyricTarget::Phonemes, id, window, cx);
    }

    fn begin_note_text(&mut self, target: LyricTarget, id: NoteId, window: &mut Window, cx: &mut Context<Self>) {
        if self.interaction.lyric().is_some_and(|l| l.note_id == id && l.target == target) {
            return;
        }
        self.end_lyric(true, None, window, cx);
        if self.interaction.lyric().is_some() {
            return;
        }
        let Some(note) = self.active_track().and_then(|t| t.note(&id)).cloned() else { return };
        self.session.viewport.reveal(&note);
        let track = self.session.track.clone();
        self.session.selection = [id.clone()].into();
        self.interaction = ActiveInteraction::Lyric(match target {
            LyricTarget::Words => LyricSession::new(track, id, &note.lyric),
            LyricTarget::Phonemes => LyricSession::phonemes(track, id, &self.phoneme_text(&note)),
        });
        window.focus(&self.focus_lyric, cx);
        cx.notify();
    }

    /// Turn a lyric with its reading (`好/hao3`) into one transaction.
    pub fn commit_lyric_text(&mut self, id: &NoteId, text: &str, cx: &mut Context<Self>) -> bool {
        let track = self.session.track.clone();
        self.commit_note_text(LyricTarget::Words, &track, id, text, cx).is_some()
    }

    /// Commits what an inline box holds. Returns the note that took the end of it, from which Tab goes on.
    fn commit_note_text(&mut self, target: LyricTarget, track: &TrackId, id: &NoteId, text: &str, cx: &mut Context<Self>) -> Option<NoteId> {
        let note = self.project().track(track).and_then(|t| t.note(id)).cloned()?;
        let planned = match target {
            LyricTarget::Words => self.words_batch(track, &note, text),
            LyricTarget::Phonemes => self.phoneme_commands(track, &note, text).map(|commands| (commands, id.clone(), Vec::new())),
        };
        let (commands, last, left) = match planned {
            Ok(planned) => planned,
            Err(reason) => { self.notice(reason); cx.notify(); return None; }
        };
        let label = match target { LyricTarget::Words => "编辑歌词", LyricTarget::Phonemes => "编辑音素" };
        // A normalized no-op is also a successful confirmation. On failure,
        // callers retaining pending text must be able to retry it unchanged.
        match self.persistence.commit(self.revision(), CommandBatch { label: label.into(), commands }) {
            Ok(changed) => {
                if changed.is_some() { self.after_change(cx); }
                if !left.is_empty() { self.notice(format!("后面没有音符了，「{}」没有填入", left.join(" "))); cx.notify(); }
                Some(last)
            }
            Err(e) => { self.notice(format!("未提交：{e}")); cx.notify(); None }
        }
    }

    pub(crate) fn commit_pending_lyric(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(lyric) = self.interaction.take_lyric() else { return true };
        if lyric.state.is_composing() {
            self.interaction = ActiveInteraction::Lyric(lyric);
            self.notice("请先完成歌词输入法组合，再切换轨道或关闭");
            cx.notify();
            return false;
        }
        if self.project().track(&lyric.track).and_then(|t| t.note(&lyric.note_id)).is_none() {
            self.lyric_line = None;
            self.lyric_bounds = None;
            return true;
        }
        if let LyricOutcome::Commit(text) = lyric.clone().confirm() {
            if self.commit_note_text(lyric.target, &lyric.track, &lyric.note_id, &text, cx).is_none() {
                self.interaction = ActiveInteraction::Lyric(lyric);
                return false;
            }
        }
        self.lyric_line = None;
        self.lyric_bounds = None;
        true
    }

    /// Close the lyric editor. `confirm` commits pending text; `advance`
    /// moves on to the next/previous note (Tab / Shift-Tab).
    pub fn end_lyric(&mut self, confirm: bool, advance: Option<bool>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(l) = self.interaction.take_lyric() else { return };
        let mut last = l.note_id.clone();
        if confirm {
            let exists = self.project().track(&l.track).and_then(|t| t.note(&l.note_id)).is_some();
            let rejected = exists && (l.state.is_composing() || match l.clone().confirm() {
                LyricOutcome::Commit(text) => match self.commit_note_text(l.target, &l.track, &l.note_id, &text, cx) {
                    Some(note) => { last = note; false }
                    None => true,
                },
                _ => false,
            });
            if rejected {
                self.interaction = ActiveInteraction::Lyric(l);
                window.focus(&self.focus_lyric, cx);
                cx.notify();
                return;
            }
        }
        self.lyric_line = None;
        self.lyric_bounds = None;
        if let Some(forward) = advance {
            let p = self.store().snapshot();
            let from = if forward { last } else { l.note_id.clone() };
            self.session.selection = [from.clone()].into();
            if let Some(next) = self.session.step_selection(&p, forward) {
                if next != from {
                    self.begin_note_text(l.target, next, window, cx);
                    return;
                }
            }
        }
        window.focus(&self.focus_roll, cx);
        cx.notify();
    }

    // ---- backend ------------------------------------------------------------------

    pub fn start_worker(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.worker.take() {
            w.kill();
        }
        self.worker_gen += 1;
        let generation = self.worker_gen;
        match WorkerClient::spawn(self.worker_cfg.clone(), generation) {
            Ok((client, rx)) => {
                self.worker = Some(client);
                self.worker_status = WorkerStatus::Starting;
                cx.spawn(async move |this, cx| {
                    while let Ok((g, msg)) = rx.recv().await {
                        if this.update(cx, |ed, cx| ed.on_worker_message(g, msg, cx)).is_err() {
                            break;
                        }
                    }
                })
                .detach();
            }
            Err(e) => {
                eprintln!("verdant: the renderer did not start: {e}");
                self.worker_status = WorkerStatus::SpawnFailed(e.to_string());
                self.notice(format!("无法启动后端：{e}"));
            }
        }
    }

    fn send(&mut self, req: verdant_backend::Request) {
        let Some(w) = self.worker.as_ref() else {
            self.notice("后端未连接");
            return;
        };
        if let Err(e) = w.send(&req) {
            self.notice(format!("发送失败：{e}"));
        }
    }

    fn on_worker_message(&mut self, generation: u64, msg: WorkerMessage, cx: &mut Context<Self>) {
        if generation != self.worker_gen {
            return; // late output from a previous worker process
        }
        match msg {
            WorkerMessage::Event(ev) => {
                let mut replan = false;
                match &ev {
                    WorkerEvent::Ready { session_id, workspace } => {
                        self.worker_status = WorkerStatus::Ready { session_id: session_id.clone() };
                        self.worker_workspace = Some(PathBuf::from(workspace));
                        self.send(verdant_backend::Request::capabilities(format!("cap-{generation}")));
                    }
                    WorkerEvent::Capabilities { .. } => replan = true,
                    WorkerEvent::VoiceAdmitted { display_name, reference, .. } => { self.notice(format!("已安装歌手：{display_name}（{reference}）；在歌手菜单中选择后即可合成")); self.send(verdant_backend::Request::capabilities(format!("voices-{}",NoteId::generate()))); },
                    WorkerEvent::Failed { code, message, .. } => self.notice(format!("渲染失败 {code}: {message}")),
                    WorkerEvent::Rejected { code, message, .. } => self.notice(format!("后端拒绝 {code}: {message}")),
                    _ => {}
                }
                let actions = self.scheduler.on_event(ev);
                self.run_actions(actions, cx);
                if replan {
                    self.replan(cx);
                }
                self.pump(cx);
            }
            WorkerMessage::Malformed { line, error } => {
                self.notice(format!("忽略无效后端输出：{error}"));
                self.malformed.push(format!("{error}: {line}"));
            }
            WorkerMessage::Exited { status } => {
                eprintln!("verdant: the renderer stopped: {status}");
                self.scheduler.on_worker_exit(&status);
                self.worker = None;
                self.worker_status = WorkerStatus::Exited(status.clone());
                self.notice(format!("后端进程已退出（{status}），可重启"));
            }
        }
        #[cfg(target_os = "android")]
        self.sync_keep_screen_on();
        cx.notify();
    }

    fn run_actions(&mut self, actions: Vec<Action>, cx: &mut Context<Self>) {
        for a in actions {
            match a {
                Action::Send(req) => self.send(req),
                Action::Verify { job_id, route, wideband, artifacts } => {
                    let Some(ws) = self.worker_workspace.clone() else { continue };
                    let worker_generation = self.worker_gen;
                    // Durable-cache storage persists the same CacheEntry the
                    // scheduler will build in on_verified — capture the slot
                    // fields now while the job record is live.
                    let entry_meta = self.scheduler.job(&job_id).map(|j| {
                        let w = self.scheduler.wanted().iter().find(|w| w.digest == j.digest);
                        (
                            j.digest.clone(),
                            j.revision,
                            w.map(|w| w.phrase.track.clone()),
                            w.map(|w| w.phrase.index),
                            w.map(|w| w.phrase.start_seconds).unwrap_or(0.0),
                            w.map(|w| w.phrase.seconds).unwrap_or(0.0),
                        )
                    });
                    cx.spawn(async move |this, cx| {
                        let cache_dir = crate::files::render_cache_dir();
                        let store_job_id = job_id.clone();
                        let (result, stored) = cx
                            .background_spawn(async move {
                                let result = verdant_backend::artifact::verify_and_decode_with_options(&ws, route, wideband, &artifacts);
                                // Persist verified bytes into the durable
                                // digest cache (blocking FS — background).
                                let stored = match &result {
                                    Ok(audio) => match &entry_meta {
                                        Some((digest, revision, track, phrase_index, start_seconds, seconds)) => {
                                            let store_result = ArtifactCache::open(&cache_dir).and_then(|cache| {
                                                cache
                                                    .store(&verdant_backend::scheduler::CacheEntry {
                                                        digest: digest.clone(),
                                                        job_id: store_job_id.clone(),
                                                        revision: *revision,
                                                        route,
                                                        audio: audio.clone(),
                                                        track: track.clone(),
                                                        phrase_index: *phrase_index,
                                                        start_seconds: *start_seconds,
                                                        seconds: *seconds,
                                                        last_wanted_revision: *revision,
                                                    })
                                                    .map_err(|e| std::io::Error::other(e.to_string()))
                                            });
                                            store_result.err().map(|e| e.to_string())
                                        }
                                        None => None,
                                    },
                                    Err(_) => None,
                                };
                                (result, stored)
                            })
                            .await;
                        let _ = this.update(cx, |ed, cx| {
                            if ed.worker_gen != worker_generation { return; }
                            if let Some(e) = stored {
                                ed.notice(format!("缓存写入失败：{e}"));
                            }
                            if let Err(e) = &result {
                                ed.notice(format!("制品校验失败：{e}"));
                            }
                            ed.scheduler.on_verified(&job_id, result);
                            ed.rebuild_timeline(cx);
                            ed.pump(cx);
                            cx.notify();
                        });
                    })
                    .detach();
                }
            }
        }
    }

    pub fn schedule_replan(&mut self, cx: &mut Context<Self>) {
        // An edit withdraws playable bindings immediately. The debounced plan
        // may reuse only digest-matched content once it has been recomputed.
        self.render_armed |= self.auto_render;
        self.vocal_replan_pending = self.scheduler.capabilities.is_some()
            && self.project().tracks.iter().any(|track| !track.is_instrument() && !track.notes.is_empty());
        self.timeline_gen += 1;
        self.timeline_phrases = 0;
        self.ready_notes.clear();
        self.render_audio.clear();
        self.phrase_pcm = project_audio::PhrasePcmCache::default();
        self.timeline_preroll = Timeline::default();
        self.phrase_slots.clear();
        self.plans.clear();
        self.scheduled_phonemes.clear();
        self.error_notes.clear();
        self.cache_restore_gen += 1;
        self.cache_restoring = false;
        self.scheduler.set_plans(self.revision().get(), &[], self.project().render_preferences.native_seed);
        self.roll_pitch.rebuild(&self.scheduler);
        self.pump(cx);
        self.audio.set_timeline(Timeline::new(self.audio_info.sample_rate, Vec::new()));
        self.replan_gen += 1;
        let g = self.replan_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REPLAN_DEBOUNCE).await;
            let _ = this.update(cx, |ed, cx| {
                if ed.replan_gen == g {
                    ed.replan(cx);
                }
            });
        })
        .detach();
    }

    /// Rehydrate the durable digest cache into the current plan: every wanted
    /// digest that already has verified bytes on disk binds immediately
    /// (digest-matched, so an old revision can never replace current
    /// content). Filesystem I/O runs on the background executor.
    fn restore_cached_renders(&mut self, cx: &mut Context<Self>) {
        let digests: Vec<String> = self
            .scheduler
            .wanted()
            .iter()
            .filter(|w| !self.scheduler.has_digest(&w.digest))
            .map(|w| w.digest.clone())
            .collect();
        if digests.is_empty() {
            self.cache_restoring = false;
            self.pump(cx);
            return;
        }
        self.cache_restoring = true;
        self.cache_restore_gen += 1;
        let generation = self.cache_restore_gen;
        let dir = crate::files::render_cache_dir();
        cx.spawn(async move |this, cx| {
            let entries = cx
                .background_spawn(async move {
                    let cache = match ArtifactCache::open(&dir) {
                        Ok(cache) => cache,
                        Err(e) => return vec![Err(e.to_string())],
                    };
                    let mut out = Vec::new();
                    for d in digests {
                        match cache.restore(&d) {
                            Ok(Some(entry)) => out.push(Ok(entry)),
                            Ok(None) => {}
                            Err(e) => out.push(Err(e.to_string())),
                        }
                    }
                    out
                })
                .await;
            let _ = this.update(cx, |ed, cx| {
                if ed.cache_restore_gen != generation { return; }
                ed.cache_restoring = false;
                let mut n = 0usize;
                for e in entries {
                    match e {
                        Ok(entry) => {
                            ed.scheduler.import_verified(entry);
                            n += 1;
                        }
                        Err(msg) => ed.notice(format!("缓存制品损坏，未播放：{msg}")),
                    }
                }
                if n > 0 {
                    ed.notice(format!("已从缓存恢复 {n} 个乐句"));
                    ed.rebuild_timeline(cx);
                    cx.notify();
                }
                ed.pump(cx);
            });
        })
        .detach();
    }

    pub fn replan(&mut self, cx: &mut Context<Self>) {
        let pending = std::mem::take(&mut self.vocal_replan_pending);
        self.phone_budgets.get_mut().clear();
        let Some(caps) = self.scheduler.capabilities.clone() else {
            self.plans.clear();
            self.scheduled_phonemes.clear();
            // The worker can exit during the debounce. Let insert restoration
            // publish the available local timeline in that case.
            if pending { self.restore_inserts(cx); }
            return;
        };
        let plans = adapter::plan_all_desktop(self.project(), &self.session.track, &caps);
        let project=self.store().snapshot();
        self.scheduler.set_desktop_project_voices(&project);
        self.scheduler.set_plans(self.revision().get(), &plans, project.render_preferences.native_seed);
        self.scheduled_phonemes.rebuild(&plans);
        self.plans = plans;
        self.phrase_slots = self.scheduler.wanted().iter().enumerate().map(|(i, w)| ((w.phrase.track.clone(), w.phrase.index), i)).collect();
        self.sync_arrange_cache(true);
        self.error_notes = self.plans.iter().flat_map(|p| p.diagnostics.iter()).filter(|d| d.severity == verdant_backend::Severity::Error).filter_map(|d| d.note_id.clone()).collect();
        self.restore_cached_renders(cx);
        self.rebuild_timeline(cx);
        cx.notify();
    }

    pub fn render_now(&mut self, cx: &mut Context<Self>) {
        self.scheduler.retry_failed();
        self.render_armed = true;
        if self.worker.is_none() {
            self.start_worker(cx);
            return;
        }
        self.replan(cx);
    }

    /// Send whatever the scheduler wants next. Cancels for superseded jobs are
    /// always sent; new renders only when armed.
    pub fn pump(&mut self, cx: &mut Context<Self>) {
        if self.cache_restoring { return; }
        if !self.render_armed && self.scheduler.active().is_none() {
            return;
        }
        self.scheduler.set_playhead_seconds(self.playhead_seconds());
        let actions = self.scheduler.poll_pending(self.render_armed);
        self.run_actions(actions, cx);
        if self.scheduler.all_ready() && !self.auto_render {
            self.render_armed = false;
        }
        #[cfg(target_os = "android")]
        self.sync_keep_screen_on();
    }

    pub fn cancel_active(&mut self, cx: &mut Context<Self>) {
        self.render_armed = false;
        let jobs: Vec<_> = self.scheduler.active_jobs().map(|job| job.job_id.clone()).collect();
        for job in jobs {
            if let Some(req) = self.scheduler.request_cancel(&job) {
                self.send(req);
            }
        }
        cx.notify();
    }

    // ---- audio --------------------------------------------------------------------

    /// Assemble the playable binding into a device-rate timeline off the UI
    /// thread, then hand it to the audio engine.
    pub fn rebuild_timeline(&mut self,cx:&mut Context<Self>){
        // A withdrawn vocal plan describes neither the active transport's
        // end nor its valid resume position. The replan publishes both.
        if self.held_for_vocal_replan() { return; }
        self.roll_pitch.rebuild(&self.scheduler);
        self.ready_notes=self.scheduler.playable_phrases().into_iter().flat_map(|(phrase,_)|phrase.note_ids.iter().cloned()).collect();
        self.render_audio=self.scheduler.playable_phrases().into_iter().map(|(phrase,entry)|((phrase.track.clone(),phrase.index),entry.audio.clone())).collect();
        let sources = self.scheduler.playable_phrases().into_iter().map(|(phrase, entry)| project_audio::PhraseSource {
            track: phrase.track.clone(),
            start_seconds: phrase.start_seconds,
            note_ids: phrase.note_ids.clone(),
            phoneme_timing: phrase.score.phoneme_timing.clone(),
            audio: entry.audio.clone(),
            playback_key: Some((phrase.index, entry.digest.clone())),
        }).collect::<Vec<_>>();
        let project=self.store().snapshot();let rate=self.audio_info.sample_rate;let policy=self.media_asset_policy();let settings=self.playback_settings();let bindings=self.native_bindings();let callback_budget=self.insert_runtime.callback_budget;
        let planned_end = self.scheduler.wanted().iter().map(|wanted| {
            let phrase = &wanted.phrase;
            ((phrase.start_seconds + phrase.seconds) * f64::from(rate)).ceil() as u64
        }).max().unwrap_or(0);
        let cached = self.phrase_pcm.for_sources(&sources, rate);
        let mut media_cache=std::mem::take(&mut self.integrations.media_cache);let mut media_previews=HashMap::new();
        self.timeline_gen+=1;let generation=self.timeline_gen;self.integrations.timeline_preparation.begin(generation);
        cx.spawn(async move|this,cx|{
            let result=cx.background_spawn(async move{
                let policy=policy?;
                let mut preparation=project_audio::MediaPreparation{cache:&mut media_cache,previews:&mut media_previews};
                let mut prepared=project_audio::prepare_timeline(&project,&sources,policy,rate,cached,Some(&mut preparation))?;
                drop(preparation);
                // Queued phrases occupy time even before they have verified PCM.
                prepared.timeline.length = prepared.timeline.length.max(planned_end);
                let tempo=TempoMap::new(&project.tempo_map,project.ppq).map_err(|e|e.to_string())?;let meter=verdant_domain::MeterMap::new(&project.time_signatures,project.ppq)?;
                let mut end_tick=tempo.tick_at(prepared.timeline.length as f64/rate as f64).ceil()as i64;
                if settings.looping{
                    if settings.loop_start<0||settings.loop_end<=settings.loop_start{return Err("循环播放范围无效".into());}
                    let range=(tempo.sample_at(settings.loop_start,rate).max(0)as u64,tempo.sample_at(settings.loop_end,rate).max(0)as u64);if range.1<=range.0{return Err("循环短于一个音频帧".into());}
                    prepared.timeline.loop_range=Some(range);prepared.timeline.length=prepared.timeline.length.max(range.1);end_tick=end_tick.max(settings.loop_end);
                }
                if settings.metronome{
                    if end_tick==0{for _ in 0..4{end_tick=meter.next_bar(end_tick);}}
                    let clicks=workflow::metronome(&project,&tempo,rate,end_tick)?;prepared.timeline.length=prepared.timeline.length.max(clicks.length);prepared.timeline.metronome=Some(clicks);
                }
                project_audio::bind_native_automation(&project,&mut prepared.timeline,&bindings)?;
                project_audio::extend_realtime_timeline(&mut prepared.timeline,&bindings)?;
                Ok::<_,String>((prepared,media_previews,media_cache))
            }).await;
            let _=this.update(cx,|ed,cx|{if !ed.integrations.timeline_preparation.finish(generation)||ed.timeline_gen!=generation||ed.audio.callback_budget()!=callback_budget||ed.held_for_vocal_replan(){return;}match result{
                Ok((prepared,media_previews,media_cache))=>{ed.integrations.media_cache=media_cache;ed.integrations.media_previews=media_previews;ed.phrase_pcm=prepared.phrase_pcm;ed.timeline_preroll=prepared.preroll;ed.timeline_phrases=prepared.phrase_count;ed.timeline_instruments=prepared.instrument_count;ed.integrations.media_ready=prepared.media_count>0;let revision=ed.audio.set_timeline_for_callback_budget(prepared.timeline,callback_budget);ed.insert_timeline_ready(revision,cx);}
                Err(error)=>{ed.audio.pause();ed.stop_insert_transport();let revision=ed.audio.set_timeline_for_callback_budget(Timeline::new(rate,Vec::new()),callback_budget);ed.timeline_preroll=Timeline::default();ed.timeline_phrases=0;ed.timeline_instruments=0;ed.integrations.media_ready=false;ed.integrations.media_previews.clear();ed.insert_timeline_ready(revision,cx);ed.notice(format!("音频时序 / 资产校验失败：{error}"));}
            }cx.notify();});
        }).detach();
    }

    pub fn toggle_play(&mut self, cx: &mut Context<Self>) {
        if self.integrations.recording.is_some(){if let Err(error)=self.finish_midi_recording(cx){self.notice(format!("MIDI 录音未提交：{error}"));}self.audio.pause();cx.notify();return;}
        if !self.insert_transport_ready(cx) { return; }
        match self.audio.transport() {
            Transport::Playing => self.audio.pause(),
            _ => {
                let wanted = self.scheduler.wanted().len();
                if self.timeline_phrases == 0 && self.timeline_instruments == 0 && !self.integrations.media_ready && !self.playback_settings().metronome {
                    // Never substitute another sound for a missing render.
                    let msg = if wanted == 0 {
                        "没有可渲染的乐句（查看诊断）".to_string()
                    } else {
                        format!("尚无可播放的渲染结果：{wanted} 个乐句待渲染")
                    };
                    self.notice(msg);
                } else {
                    if self.timeline_phrases < wanted {
                        self.notice(format!("部分播放：{}/{} 个乐句已就绪，其余静音", self.timeline_phrases, wanted));
                    }
                    let at_end=self.audio.position()>=self.audio.shared.timeline_len.load(std::sync::atomic::Ordering::Acquire);
                    let fresh=self.audio.transport()==Transport::Stopped||at_end;
                    if at_end{self.seek_tick(0.);}
                    let bars = self.playback_settings().count_in_bars;
                    let count_in = if fresh && bars > 0 {
                        let tempo = self.tempo();
                        let tick = tempo.tick_at(self.playhead_seconds()).round() as i64;
                        workflow::count_in_track(self.project(), &tempo, self.audio_info.sample_rate, tick, bars)
                            .and_then(|clicks| clicks.count_in_pcm())
                            .map(Some)
                    } else { Ok(None) };
                    match count_in {
                        Ok(clicks) => {
                            let preroll = if self.audio.position() == 0 && self.audio.preroll_remaining_frames() == 0 && !self.audio.preroll_completed() {
                                self.timeline_preroll.clone()
                            } else { Timeline::new(self.audio_info.sample_rate, Vec::new()) };
                            if !self.audio.play_with_preroll(preroll, clicks) { self.notice("辅音预滚 / 预备拍队列忙，请重试"); }
                        }
                        Err(error) => self.notice(error),
                    }
                }
            }
        }
        #[cfg(target_os = "android")]
        self.sync_keep_screen_on();
        cx.notify();
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if self.integrations.recording.is_some(){if let Err(error)=self.finish_midi_recording(cx){self.notice(format!("MIDI 录音未提交：{error}"));}}
        self.stop_insert_transport();
        self.audio.stop();
        // A held insert transport must resume at the same loop/project start
        // as the audio engine and the immediately sampled playhead.
        self.seek_insert_transport(self.audio.position());
        self.clock_sample_once();
        #[cfg(target_os = "android")]
        self.sync_keep_screen_on();
        cx.notify();
    }

    /// Close from Verdant's own title-bar button: same checks as the system close
    /// and the Quit action.
    pub fn close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::files::capture_bounds(&mut self.prefs, window);
        // The editor window is the app (as with the Quit action); its tool
        // windows belong to it, so closing it ends the session.
        if self.shutdown(cx) { cx.quit(); }
    }

    /// Add a parameter lane (the first parameter not already shown, or
    /// `param`) and make it the active one.
    pub fn add_lane(&mut self, param: Option<Param>, cx: &mut Context<Self>) {
        let lanes = &mut self.integrations.lanes;
        let Some(param) = param.or_else(|| verdant_backend::params::ALL.into_iter().find(|p| !lanes.contains(p))) else { return };
        if !lanes.contains(&param) { lanes.push(param); }
        self.integrations.active_panel = lanes.iter().position(|p| *p == param).unwrap_or(0);
        self.param = param;
        self.point_selection.clear();
        cx.notify();
    }

    /// Remove a lane; one lane always stays.
    pub fn remove_lane(&mut self, slot: usize, cx: &mut Context<Self>) {
        let lanes = &mut self.integrations.lanes;
        if lanes.len() <= 1 || slot >= lanes.len() { return; }
        lanes.remove(slot);
        self.integrations.active_panel = self.integrations.active_panel.min(lanes.len() - 1);
        self.param = lanes[self.integrations.active_panel];
        self.point_selection.clear();
        cx.notify();
    }

    pub fn right_dock_visible(&self) -> bool {
        if self.width_class.docks_panels() { self.layout.show_right_dock } else { self.drawer == Some(crate::ui_controls::Drawer::Right) }
    }

    /// The 属性 panel replaced the old left inspector, so its toggles land
    /// here and must also reveal a hidden dock.
    pub fn toggle_properties_panel(&mut self, cx: &mut Context<Self>) {
        use crate::ui_controls::RightDockTab;
        if self.right_dock_visible() {
            self.toggle_right_panel(RightDockTab::VoiceTimbre, cx);
        } else {
            self.open_right_dock(RightDockTab::VoiceTimbre, cx);
        }
    }

    pub fn toggle_right_dock(&mut self, cx: &mut Context<Self>) {
        use crate::ui_controls::Drawer;
        if self.width_class.docks_panels() {
            self.layout.show_right_dock = !self.layout.show_right_dock;
            self.layout.store(&mut self.prefs);
            self.prefs_dirty = true;
        } else {
            self.drawer = (self.drawer != Some(Drawer::Right)).then_some(Drawer::Right);
        }
        cx.notify();
    }

    /// Opens or closes one stacked panel of the right dock.
    pub fn toggle_right_panel(&mut self, tab: crate::ui_controls::RightDockTab, cx: &mut Context<Self>) {
        let open = !self.layout.panel_open(tab);
        self.layout.set_panel_open(tab, open);
        if open { self.layout.right_dock_tab = tab; }
        self.layout.store(&mut self.prefs);
        self.prefs_dirty = true;
        cx.notify();
    }

    /// Show `tab` in the right dock (as a drawer in narrow windows).
    pub fn open_right_dock(&mut self, tab: crate::ui_controls::RightDockTab, cx: &mut Context<Self>) {
        self.layout.right_dock_tab = tab;
        self.layout.set_panel_open(tab, true);
        if self.width_class.docks_panels() {
            self.layout.show_right_dock = true;
        } else {
            self.drawer = Some(crate::ui_controls::Drawer::Right);
        }
        self.layout.store(&mut self.prefs);
        self.prefs_dirty = true;
        cx.notify();
    }

    pub fn playhead_seconds(&self) -> f64 {
        if let Some(seconds)=self.recording_seconds(){return seconds;}
        self.audio.position() as f64 / self.audio_info.sample_rate as f64
    }

    pub fn seek_tick(&mut self, tick: f64) {
        self.cancel_midi_recording("播放位置改变，MIDI 录音已取消");
        let s = self.tempo().seconds_at(tick.max(0.0));
        let frame = (s * self.audio_info.sample_rate as f64).round() as u64;
        self.seek_insert_transport(frame);
        self.audio.seek(frame);
        self.clock_sample_once();
    }

    /// Sample the audio atomics once (used after seek/stop so the LCD and
    /// playhead update while stopped).
    fn clock_sample_once(&mut self) {
        self.playhead_smoother.reset();
        self.frame_playhead = self.playhead_seconds();
    }

    /// The native next-frame pump scheduled by `ClockDriver`, before drawing:
    /// meters and playhead sampling. Returns whether the clock driver should
    /// keep animating. `ClockDriver` follows both timeline views after this
    /// pump and invalidates each viewport whose position changed.
    pub fn clock_pump(&mut self, _window: &mut Window, _edcx: &mut Context<Self>) -> bool {
        self.audio.maintain();
        self.update_meters();
        let raw = self.playhead_seconds();
        let smooth = self.audio.transport() == Transport::Playing && self.recording_seconds().is_none();
        self.frame_playhead = self.playhead_smoother.sample(raw, Instant::now(), smooth);
        let playing = self.audio.transport() == Transport::Playing;
        playing || self.meters.iter().any(|m| m.0.max(m.1) > 1e-4) || self.master_meter.0.max(self.master_meter.1) > 1e-4
    }

    /// Non-render upkeep (was `maintain`): notice expiry only; the audio
    /// atomics pumping moved to `clock_pump`.
    pub fn maintain(&mut self, _cx: &mut App) {
        self.audio.maintain();
        let now = Instant::now();
        while self.notices.front().is_some_and(|n| now.duration_since(n.at) > Duration::from_secs(6)) {
            self.notices.pop_front();
        }
    }

    /// Slow timer loop (device events, plugin events, autosave, prefs) —
    /// independent of the frame clock so it also runs while the window is
    /// idle.
    fn spawn_slow_pump(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(300)).await;
                match this.update(cx, |ed, cx| ed.pump_slow(cx)) {
                    Ok(()) => {}
                    Err(_) => break,
                }
            }
        })
        .detach();
    }

    fn pump_slow(&mut self, cx: &mut Context<Self>) {
        if self.last_pride_check.elapsed() >= Duration::from_secs(30) {
            self.last_pride_check = Instant::now();
            let active = crate::theme::PridePreference::from_prefs(&self.prefs)
                .active_on(chrono::Local::now().date_naive());
            if active != self.theme.pride {
                self.theme = self.theme.with_pride(active);
                cx.notify();
            }
        }
        self.pump_midi(cx);
        if self.audio.shared.automation_fault.swap(false,std::sync::atomic::Ordering::AcqRel){
            self.audio.pause();
            let faults=self.inserts.values().flatten().chain(&self.master_inserts).filter_map(|slot|{
                let verdant_plugins::InsertSlot::Live(handle)=slot else{return None;};
                handle.automation_fault_detail().map(|detail|format!("{}: {detail}",handle.spec().name))
            }).collect::<Vec<_>>();
            for fault in &faults{eprintln!("native processing stopped: {fault}");}
            self.notice(if faults.is_empty(){"原生插件自动化处理被拒绝；播放已暂停，请检查插件和事件密度".into()}
                else{format!("原生插件处理已暂停：{}",faults.join("；"))});cx.notify();
        }
        let notices = self.notices.len();
        self.maintain(cx);
        if self.notices.len() != notices { cx.notify(); }
        if self.insert_specs_applied.is_empty() || self.audio.callback_budget()!=self.insert_runtime.callback_budget { self.restore_inserts(cx); }
        // Device events from the audio driver thread.
        for ev in self.engine.drain_events() {
            match ev {
                DeviceEvent::DeviceLost { .. } => self.notice("音频设备已断开，正在恢复…"),
                DeviceEvent::Recovered(_) => {
                    self.audio_info = self.engine.output_info();
                    self.notice("音频设备已恢复");
                }
                DeviceEvent::RecoveryFailed { .. } => self.notice("音频设备恢复失败，使用静默时钟"),
                DeviceEvent::OutputChanged(_) => {
                    // Timeline rate is fixed 48k — no rebuild needed; refresh
                    // the display-side info only.
                    self.audio_info = self.engine.output_info();
                }
                DeviceEvent::Rejected(e) => self.notice(format!("设备切换被拒绝：{e}")),
                DeviceEvent::RouteChanged => self.notice("音频系统已切换当前设备的输出路线"),
                DeviceEvent::RealtimeDenied => self.notice("音频设备仍在工作；系统未授予实时线程优先级"),
                // A dropped block is heard, and there is nothing to do about one of them.
                DeviceEvent::CallbackError { message } => eprintln!("verdant: {message}"),
            }
            cx.notify();
        }
        // Plugin host events.
        if let Some(client) = self.plugins.clone() {
            while let Some(ev) = client.try_recv_event() {
                match ev {
                    // Host retirement is asynchronous. A queued failure from
                    // a replaced/removed instance must not reconfigure its
                    // replacement or report that the current plugin crashed.
                    verdant_plugins::ClientEvent::Crashed { insert, detail }
                        if self.inserts.values().flatten().chain(&self.master_inserts).any(|slot|
                            matches!(slot, verdant_plugins::InsertSlot::Live(handle) if handle.key() == insert)) => {
                        self.plugin_reconfigure_pending = true;
                        self.notice(format!("插件崩溃已旁通：{detail}"));
                        cx.notify();
                    }
                    verdant_plugins::ClientEvent::ScanFinished => cx.notify(),
                    _ => {}
                }
            }
        }
        // Autosave: compact the journal when dirty (Storage contract:
        // autosave() writes the project+undo/redo snapshot atomically; the
        // journal keeps appending per commit).
        let mut plugin_changed = false;
        for slot in self.inserts.values().flatten().chain(&self.master_inserts) {
            if let verdant_plugins::InsertSlot::Live(handle) = slot {
                let counters = (handle.xruns(), handle.latency_samples());
                match self.plugin_counters.insert(handle.key(), counters) {
                    Some(old) if old != counters => {
                        plugin_changed = true;
                        self.plugin_reconfigure_pending |= old.1 != counters.1;
                    }
                    None => plugin_changed = true,
                    _ => {},
                }
            }
        }
        if plugin_changed { cx.notify(); }
        if self.plugin_reconfigure_pending && !self.inserts_loading && self.plugin_busy.is_empty() {
            self.plugin_reconfigure_pending = false;
            if self.flush_insert_states(cx) {
                self.insert_specs_applied.clear();
                self.restore_inserts(cx);
                // Latency can change without changing state or track padding.
                // An asynchronous chain install rebuilds its matching timeline.
                if !self.inserts_loading { self.rebuild_timeline(cx); }
            }
        }
        if self.last_slow.elapsed() >= Duration::from_secs(45) {
            self.last_slow = Instant::now();
            self.flush_insert_states(cx);
            if let Err(e) = self.persistence.autosave() {
                self.notice(format!("自动保存失败：{e}")); cx.notify();
            }
        }
        // Preferences flush (window bounds are captured in `render`).
        if std::mem::take(&mut self.prefs_dirty) {
            if let Err(e) = crate::files::save_prefs(&self.prefs) {
                self.notice(format!("设置保存失败：{e}")); cx.notify();
            }
        }
        #[cfg(target_os = "android")]
        {
            if !self.export_busy
                && let Some((staged, uri)) = self.pending_saf_audio_export.take()
            {
                if staged.is_file() {
                    match crate::android::write_path_to_saf_uri(&staged, &uri) {
                        Ok(_) => self.notice("已导出 WAV 音频文件"),
                        Err(err) => self.notice(format!("WAV 写入系统位置失败：{err}")),
                    }
                    let _ = std::fs::remove_file(&staged);
                }
                cx.notify();
            }
            self.sync_keep_screen_on();
        }
    }

    #[cfg(target_os = "android")]
    fn sync_keep_screen_on(&mut self) {
        let active = self.audio.transport() == Transport::Playing
            || self.scheduler.active().is_some()
            || self.export_busy;
        if active != self.keep_screen_on {
            self.keep_screen_on = active;
            crate::android::set_keep_screen_on(active);
        }
    }

    /// Puts away the uppermost of the panels and the lanes that lie over the page.
    fn lower_sheet(&mut self) -> bool {
        let raised = self.sheet_raised();
        if self.drawer.take().is_none() && raised { self.lane_tray = false; }
        raised
    }

    pub(crate) fn sheet_raised(&self) -> bool {
        self.drawer.is_some() || (self.lane_tray && self.width_class == crate::ui_controls::WidthClass::Phone)
    }

    #[cfg(target_os = "android")]
    pub fn handle_android_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.interaction.menu().is_some() {
            self.close_menu(window, cx);
            return true;
        }
        if self.interaction.text_prompt().is_some() {
            self.finish_prompt(false, window, cx);
            return true;
        }
        if self.interaction.modal().is_some() {
            self.close_modal_dialog(false, window, cx);
            return true;
        }
        if self.interaction.lyric().is_some() {
            self.end_lyric(false, None, window, cx);
            return true;
        }
        if self.lower_sheet() {
            cx.notify();
            return true;
        }
        if self.width_class.docks_panels() && self.layout.show_right_dock {
            self.layout.show_right_dock = false;
            self.layout.store(&mut self.prefs);
            self.prefs_dirty = true;
            cx.notify();
            return true;
        }
        false
    }

    /// Admit a normal close only after pending UI and live insert state have
    /// been captured durably. A rejected close leaves the editor retryable.
    pub fn shutdown(&mut self, cx: &mut Context<Self>) -> bool {
        if self.shut_down { return true; }
        if self.integrations.media_file_jobs!=0 {
            self.notice("工程文件与素材正在保存，请等待完成后重试关闭");cx.notify();return false;
        }
        if !self.plugin_busy.is_empty() || self.inserts_loading {
            self.notice("插件参数或插件链正在提交，请等待完成后重试关闭");
            cx.notify();
            return false;
        }
        if !self.commit_pending_lyric(cx) || !self.flush_insert_states(cx) { return false; }
        if let Err(e) = self.persistence.autosave() {
            self.notice(format!("关闭前保存失败，未关闭：{e}")); cx.notify(); return false;
        }
        if let Err(e) = crate::files::save_prefs(&self.prefs) {
            self.notice(format!("关闭前设置保存失败，未关闭：{e}")); cx.notify(); return false;
        }
        self.shut_down = true;
        self.audio.stop();
        #[cfg(target_os = "android")]
        {
            self.keep_screen_on = false;
            crate::android::set_keep_screen_on(false);
        }
        true
    }

    // ---- audio devices (TODO §4: choose / recover / non-f32 display) ----------

    /// Device picker menu items (mixer status area + choose command). Names
    /// come from the live engine enumeration; empty = system default.
    pub fn device_menu_items(&self) -> Vec<crate::menu::MenuItem> {
        use crate::commands::AppCommand;
        use crate::menu::MenuItem;
        let mut items = vec![MenuItem::action("系统默认输出", AppCommand::ChooseDevice(String::new()))];
        match self.engine.devices() {
            Ok(devs) => {
                for d in devs {
                    let label = if d.is_default { format!("{}（默认）", d.name) } else { d.name.clone() };
                    items.push(MenuItem::action(label, AppCommand::ChooseDevice(d.id.unwrap_or(d.name))));
                }
            }
            Err(e) => items.push(MenuItem::disabled(format!("无法枚举设备：{e}"))),
        }
        items.push(MenuItem::separator());
        items.push(MenuItem::action("重新打开设备", AppCommand::ReopenDevice));
        items
    }

    /// Select a device by name ("" = system default). Hot reselection keeps
    /// the same `Control`/timeline/insert chains (audio contract).
    pub fn choose_device(&mut self, name: &str) {
        let sel = if name.is_empty() { DeviceSelection::Default } else { DeviceSelection::Device(name.to_string()) };
        self.engine.select(sel);
        self.prefs.device = (!name.is_empty()).then(|| name.to_string());
        self.prefs_dirty = true;
    }

}

// Wait for recovery consent before committing the normal undoable edit to
// whichever document the user keeps.
fn migrate_vowel_onset_alignment(persistence: &mut ProjectPersistence) -> Result<bool, verdant_domain::PersistenceError> {
    if persistence.pending_recovery().is_some() || persistence.project().render_preferences.phoneme_timing.is_some() {
        return Ok(false);
    }
    let settings = Some(verdant_domain::PhonemeTimingSettings::vowel_anchor_v1());
    let batch = CommandBatch::single("元音对齐拍点", Command::SetPhonemeTiming { settings });
    persistence.commit(persistence.revision(), batch).map(|commit| commit.is_some())
}

fn recovery_text(report: &verdant_domain::RecoveryReport) -> Option<String> {
    report.recovered_anything().then(|| format!(
        "已恢复自动保存（{}，{} 步编辑）{}{}。最后手动保存的文件未被覆盖。",
        crate::files::relative_time_text(report.recovered_at_ms, chrono::Utc::now().timestamp_millis()), report.replayed_commits,
        if report.torn_tail_bytes > 0 { format!("；丢弃中断尾部 {} 字节", report.torn_tail_bytes) } else { String::new() },
        if report.completed_interrupted_save { "；已完成中断保存的恢复登记" } else { "" },
    ))
}
