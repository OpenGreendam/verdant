//! Native file dialogs and durable window preferences. Documents and recovery
//! logs belong to ProjectPersistence; preferences never live in the install prefix.

use std::path::{Path, PathBuf};
#[cfg(any(not(target_os = "android"), test))]
use gpui::{AppContext, IntoElement, Render, div, prelude::*};
use gpui::{App, Bounds, Context, Point, Size, Window, px};
use crate::editor::Editor;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub window: Option<[f32; 4]>,
    pub maximized: bool,
    pub last_project_dir: Option<String>,
    pub last_export_dir: Option<String>,
    pub device: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

pub fn state_dir() -> PathBuf {
    verdant_backend::platform::state_dir()
}

pub fn load_prefs() -> Prefs {
    let path = state_dir().join("prefs.json");
    match std::fs::read(&path) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(p) => p,
            Err(e) => { eprintln!("verdant: invalid {}: {e}", path.display()); Prefs::default() }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Prefs::default(),
        Err(e) => { eprintln!("verdant: cannot read {}: {e}", path.display()); Prefs::default() }
    }
}

pub fn save_prefs(p: &Prefs) -> Result<(), String> {
    use std::io::Write;
    let dir = state_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("prefs.json");
    let tmp = dir.join(format!("prefs.{}.tmp", std::process::id()));
    let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(tmp, path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    std::fs::File::open(&dir).and_then(|f| f.sync_all()).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn render_cache_dir() -> PathBuf {
    if cfg!(any(windows, target_os = "macos")) { verdant_backend::platform::cache_dir().join("render-cache") }
    else { state_dir().join("render-cache") }
}

/// The desktop opens and saves native `.verp` documents.
pub const NATIVE_EXTENSION: &str = verdant_domain::io::PROJECT_EXTENSION;

/// The application version recorded as the creator of a newly created native
/// document. It describes the producing application, not the document schema.
pub const CREATOR_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Extension key holding the creator version of a native document.
pub const CREATOR_EXTENSION: &str = "verdant.created_with";

/// True for the native project suffix.
pub fn is_native_project_path(path: &Path) -> bool {
    verdant_domain::io::has_project_extension(path)
}

/// An extensionless save destination gains the native project suffix.
pub fn native_save_path(path: &Path) -> Result<PathBuf, String> {
    verdant_domain::io::project_output_path(path).map_err(|error| error.to_string())
}

/// Record the creator version of a newly created native document. Ordinary
/// saves keep the recorded creator of the opened document.
pub fn stamp_creator(project: &mut verdant_domain::Project) {
    project.extensions.insert(CREATOR_EXTENSION.into(), serde_json::json!(CREATOR_VERSION));
}

/// The creator version recorded in a native document. Documents written
/// before the marker existed carry none and stay openable.
pub fn creator_version(project: &verdant_domain::Project) -> Option<String> {
    project.extensions.get(CREATOR_EXTENSION).and_then(|value| value.as_str()).map(str::to_string)
}

/// A document created by a newer application may contain content this build
/// cannot represent. Versions compare as real SemVer; an unreadable marker
/// counts as newer, so the user decides instead of the file being rewritten.
fn creator_is_newer(creator: &str, allowed: &str) -> bool {
    match (semver::Version::parse(creator), semver::Version::parse(allowed)) {
        (Ok(creator), Ok(allowed)) => creator.cmp_precedence(&allowed).is_gt(),
        _ => true,
    }
}

pub(crate) fn creator_requiring_approval(project: &verdant_domain::Project, allowed_creator: Option<&str>) -> Option<String> {
    creator_version(project).filter(|creator| {
        allowed_creator != Some(creator.as_str()) && creator_is_newer(creator, CREATOR_VERSION)
    })
}

/// The outcome of opening a native document: the document with its recovery
/// report, or the creator version that needs a user decision first.
pub enum NativeOpen {
    Opened(verdant_domain::ProjectPersistence, verdant_domain::RecoveryReport),
    Newer(String),
}

/// Open a native document under the creator-version gate. The gate is
/// evaluated before the recovery log is opened, so a refused document leaves
/// both the document and its journal untouched. `allowed_creator` approves
/// exactly the creator string shown in a prior confirmation.
pub fn open_native_project(path: &Path, allowed_creator: Option<&str>) -> Result<NativeOpen, String> {
    verdant_domain::io::require_project_path(path).map_err(|error| error.to_string())?;
    let mut newer: Option<String> = None;
    let mut gate = |project: &verdant_domain::Project| -> bool {
        newer = creator_requiring_approval(project, allowed_creator);
        newer.is_none()
    };
    match verdant_domain::ProjectPersistence::open_if(path, &mut gate) {
        Ok(Some((persistence, report))) => Ok(NativeOpen::Opened(persistence, report)),
        Ok(None) => Ok(NativeOpen::Newer(newer.unwrap_or_else(|| CREATOR_VERSION.to_string()))),
        Err(error) => Err(error.to_string()),
    }
}

pub fn newer_project_warning(path: &Path, creator: &str) -> String {
    format!("{}\n创建版本：{creator}\n当前版本：{CREATOR_VERSION}\n此工程来自更新版本或无法识别的版本。部分内容可能无法正确显示或保存；是否仍然打开？", path.display())
}

/// Save As suggests the native project suffix.
pub(crate) fn project_suggested_name(path: Option<&Path>) -> String {
    let stem = path.and_then(Path::file_stem).and_then(|name| name.to_str()).unwrap_or("project");
    format!("{stem}.{NATIVE_EXTENSION}")
}

pub(crate) fn untitled_working_path(state: &Path) -> PathBuf {
    state.join("untitled/project.verp")
}

/// Shared by the menu and command-line opening paths. A foreign score becomes
/// a separate recoverable native document; its input bytes are never saved over.
pub(crate) fn import_score_document(path: &Path, format: verdant_exchange::Format, documents: &Path)
    -> Result<(verdant_domain::ProjectPersistence, serde_json::Value, PathBuf), String>
{
    let bytes = read_bounded(path, verdant_exchange::Limits::default().max_file_bytes)?;
    let source_name = path.file_name().map(|name| name.to_string_lossy().to_string());
    let (mut project, report) = crate::menu::import_score_bytes(format, &bytes, source_name)?;
    if project.tracks.len() > verdant_audio::MAX_TRACKS {
        return Err(format!("此乐谱含 {} 轨，当前混音器上限为 {}；未截断轨道", project.tracks.len(), verdant_audio::MAX_TRACKS));
    }
    verdant_domain::TempoMap::new(&project.tempo_map, project.ppq).map_err(|error| error.to_string())?;
    verdant_domain::MeterMap::new(&project.time_signatures, project.ppq)?;
    stamp_creator(&mut project);
    let working = documents.join(format!("imported-{}.verp", verdant_domain::NoteId::generate()));
    let store = verdant_domain::ProjectStore::new(project);
    verdant_service::media::copy_project_assets(&store, path, &working).map_err(|error| error.to_string())?;
    let persistence = verdant_domain::ProjectPersistence::create_from_store(&working, store).map_err(|error| error.to_string())?;
    Ok((persistence, report, working))
}

pub fn import_project_document(path: &Path, documents: &Path)
    -> Result<(verdant_domain::ProjectPersistence, serde_json::Value, PathBuf), String>
{
    let format = import_project_format(path)?;
    import_score_document(path, format, documents)
}

fn import_project_format(path: &Path) -> Result<verdant_exchange::Format, String> {
    crate::menu::file_format(path)?.ok_or_else(|| ".verp 工程请使用「打开」".to_owned())
}

pub struct StartupDocument {
    pub persistence: verdant_domain::ProjectPersistence,
    pub recovery: verdant_domain::RecoveryReport,
    pub project_path: Option<PathBuf>,
    #[allow(dead_code)]
    pub new_demo: bool,
    pub import_report: Option<String>,
}

pub enum StartupOpen {
    Opened(StartupDocument),
    Newer { path: PathBuf, creator: String },
}

pub fn open_startup_document(explicit: Option<&Path>, state: &Path, auditions: &[crate::auditions::AuditionProject], allowed_creator: Option<&str>)
    -> Result<StartupOpen, String>
{
    if let Some(path) = explicit {
        return match open_native_project(path, allowed_creator)? {
            NativeOpen::Opened(persistence, recovery) => {
                let project_path = crate::demos::save_destination(persistence.project(), Some(path), &state.join("documents"));
                Ok(StartupOpen::Opened(StartupDocument { persistence, recovery, project_path, new_demo:false, import_report:None }))
            }
            NativeOpen::Newer(creator) => Ok(StartupOpen::Newer { path:path.to_path_buf(), creator }),
        };
    }
    let working = untitled_working_path(state);
    let source = crate::demos::startup_source(working.exists(), false, !auditions.is_empty());
    let (persistence, recovery) = if source == crate::demos::StartupSource::Existing {
        match open_native_project(&working, allowed_creator)? {
            NativeOpen::Opened(persistence, recovery) => (persistence, recovery),
            NativeOpen::Newer(creator) => return Ok(StartupOpen::Newer { path: working, creator }),
        }
    } else {
        let mut project = if source == crate::demos::StartupSource::Audition {
            verdant_domain::ProjectPersistence::read_saved(&auditions[0].path).map_err(|error| error.to_string())?
        } else { crate::demos::default_project() };
        stamp_creator(&mut project);
        let store = verdant_domain::ProjectStore::new(project);
        if source == crate::demos::StartupSource::Audition {
            verdant_service::media::copy_project_assets(&store, &auditions[0].path, &working).map_err(|error| error.to_string())?;
        }
        (verdant_domain::ProjectPersistence::create_from_store(&working, store).map_err(|error| error.to_string())?, Default::default())
    };
    let project_path = crate::demos::save_destination(persistence.project(), explicit, &state.join("documents"));
    Ok(StartupOpen::Opened(StartupDocument { persistence, recovery, project_path, new_demo: source == crate::demos::StartupSource::Builtin, import_report: None }))
}

/// What a message calls a project. The path of a file inside an Android app says nothing.
pub(crate) fn shown_path(path: &Path) -> String {
    let name = path.file_name().filter(|_| cfg!(target_os = "android"));
    name.map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().into_owned())
}

/// A new local copy for a document of the Android system. The address of the document stands
/// beside the copy, so that saving reaches the document after a restart too.
#[cfg(any(target_os = "android", test))]
pub(crate) fn create_linked_copy(state: &Path, name: &str, uri: &str) -> std::io::Result<PathBuf> {
    let folder = state.join("linked").join(verdant_domain::NoteId::generate().to_string());
    std::fs::create_dir_all(&folder)?;
    let copy = folder.join(project_suggested_name(Some(Path::new(name))));
    std::fs::write(folder.join("document.uri"), uri)?;
    Ok(copy)
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn linked_document(copy: &Path) -> Option<String> {
    std::fs::read_to_string(copy.parent()?.join("document.uri")).ok()
}

/// Android ends apps at will, so the next start opens the project that was open.
#[cfg(any(target_os = "android", test))]
pub(crate) fn remember_current_document(state: &Path, path: &Path) {
    if let Err(error) = std::fs::write(state.join("current-document"), path.to_string_lossy().as_bytes()) {
        eprintln!("verdant: the open project is not remembered: {error}");
    }
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn current_document(state: &Path) -> Option<PathBuf> {
    let path = PathBuf::from(std::fs::read_to_string(state.join("current-document")).ok()?);
    (path.is_file() && path != untitled_working_path(state)).then_some(path)
}

/// Opens a document of the Android system through a local copy.
#[cfg(target_os = "android")]
pub(crate) fn open_linked_document(ed: &mut Editor, uri: &str, window: &mut Window, cx: &mut Context<Editor>) {
    let name = crate::android::document_name(uri).unwrap_or_else(|| "project.verp".into());
    let copied = create_linked_copy(&state_dir(), &name, uri).map_err(|error| error.to_string())
        .and_then(|copy| crate::android::read_saf_uri_to_path(uri, &copy).map(|_| copy));
    match copied {
        Ok(copy) => ed.open_project_path(copy, window, cx),
        Err(error) => { ed.notice(format!("读取工程失败：{error}")); cx.notify(); }
    }
}

/// Keeps the untitled project under another name, so that a new one can take its place.
#[cfg(any(target_os = "android", test))]
pub fn set_untitled_aside(state: &Path) -> Result<(), String> {
    let working = untitled_working_path(state);
    let Some(folder) = working.parent().filter(|folder| folder.exists()) else { return Ok(()) };
    let aside = state.join(format!("untitled-aside-{}", chrono::Utc::now().timestamp_millis()));
    std::fs::rename(folder, aside).map_err(|error| error.to_string())
}

pub fn remembered_bounds(prefs: &Prefs, cx: &App) -> gpui::WindowBounds {
    match prefs.window {
        Some([x, y, w, h]) if [x, y, w, h].iter().all(|v| v.is_finite()) && w >= 640.0 && h >= 400.0 => {
            let b = Bounds::new(Point::new(px(x), px(y)), Size::new(px(w), px(h)));
            if prefs.maximized { gpui::WindowBounds::Maximized(b) } else { gpui::WindowBounds::Windowed(b) }
        }
        _ => gpui::WindowBounds::Windowed(Bounds::centered(None, gpui::size(px(1480.), px(920.)), cx)),
    }
}

pub fn capture_bounds(prefs: &mut Prefs, window: &Window) {
    match window.window_bounds() {
        gpui::WindowBounds::Windowed(b) | gpui::WindowBounds::Maximized(b) => {
            prefs.window = Some([b.origin.x.as_f32(), b.origin.y.as_f32(), b.size.width.as_f32(), b.size.height.as_f32()]);
            prefs.maximized = matches!(window.window_bounds(), gpui::WindowBounds::Maximized(_));
        }
        gpui::WindowBounds::Fullscreen(_) => {}
    }
}

/// Call after constructing an editor or replacing its project. Periodic
/// autosave already checkpoints the sidecar every 45 seconds in the slow pump;
/// opening that sidecar must also offer a deliberate accept/discard choice.
/// Human-readable age of a timestamp: "刚刚", "5 分钟前", "3 小时前",
/// "昨天 14:05" or a full local date. Future times (clock skew) read "刚刚".
pub(crate) fn relative_time_text(at_ms: i64, now_ms: i64) -> String {
    use chrono::{Local, TimeZone};
    let seconds = (now_ms - at_ms).max(0) / 1000;
    let local = Local.timestamp_millis_opt(at_ms).single();
    let clock = local.map(|t| t.format("%H:%M").to_string()).unwrap_or_default();
    match seconds {
        0..60 => "刚刚".into(),
        60..3600 => format!("{} 分钟前（{clock}）", seconds / 60),
        3600..86_400 => format!("{} 小时前（{clock}）", seconds / 3600),
        86_400..172_800 => format!("昨天 {clock}"),
        _ => local.map(|t| t.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_else(|| "未知时间".into()),
    }
}

/// The dialog shows the file name (not a long path that overflows the
/// native prompt), how long ago the autosave happened and what each choice does.
pub(crate) fn recovery_prompt_detail(path: &Path, report: &verdant_domain::RecoveryReport, now_ms: i64) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
    let edits = report.recovered_revision.saturating_sub(report.saved_revision);
    format!(
        "「{name}」的自动保存（{}）比上次手动保存多 {edits} 步编辑。放弃则回到手动保存的版本。",
        relative_time_text(report.recovered_at_ms, now_ms),
    )
}

pub fn prompt_recovery(ed: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    let Some(report) = ed.persistence.pending_recovery() else { return };
    let path = ed.persistence.project_path().to_path_buf();
    // Android ends an app whenever it likes, so there a project simply goes on where it was.
    if cfg!(target_os = "android") {
        ed.persistence.accept_recovery();
        ed.recovered = None;
        ed.ensure_vowel_onset_alignment(cx);
        cx.notify();
        return;
    }
    let generation = ed.document_generation;
    let revision = ed.revision();
    let detail = recovery_prompt_detail(&path, report, chrono::Utc::now().timestamp_millis());
    let answer = window.prompt(
        gpui::PromptLevel::Warning,
        "发现较新的自动保存，是否恢复？",
        Some(&detail),
        &["恢复", "放弃"],
        cx,
    );
    cx.spawn_in(window, async move |this, cx| {
        let answer = answer.await;
        let _ = cx.update(|window, cx| this.update(cx, |ed, cx| {
            if ed.persistence.project_path() != path.as_path() || ed.document_generation != generation || ed.revision() != revision || ed.persistence.pending_recovery().is_none() {
                ed.notice("工程已改变，未应用恢复选择；恢复日志仍保留");
                cx.notify();
                return;
            }
            match answer {
                Ok(0) => {
                    ed.persistence.accept_recovery();
                    ed.recovered = None;
                    ed.notice("已恢复自动保存和撤销历史；手动保存的工程文件未被覆盖");
                    ed.ensure_vowel_onset_alignment(cx);
                }
                Ok(1) => ed.discard_project_recovery(window, cx),
                _ => ed.notice("尚未选择恢复方式；自动保存和手动保存的工程文件均已保留"),
            }
            cx.notify();
        }));
    }).detach();
}

pub fn open_project_dialog(ed: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    ed.end_lyric(true, None, window, cx);
    #[cfg(target_os = "android")]
    {
        let task = crate::android::pick_document(&["application/octet-stream", "*/*"], cx);
        cx.spawn_in(window, async move |this, cx| {
            let picked = task.await;
            let _ = cx.update(|window, cx| this.update(cx, |ed, cx| match picked {
                Ok(Some(uri)) => open_linked_document(ed, &uri, window, cx),
                Ok(None) => {}
                Err(e) => { ed.notice(format!("打开对话框失败：{e}")); cx.notify(); }
            }));
        }).detach();
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true, directories: false, multiple: false,
            prompt: Some("打开 Verdant 工程（.verp）".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let picked = rx.await.map_err(|e| e.to_string()).and_then(|result| result.map_err(|e| e.to_string()));
            let _ = cx.update(|window, cx| this.update(cx, |ed, cx| match picked {
                Ok(Some(mut paths)) => if let Some(path) = paths.pop() { ed.open_project_path(path, window, cx); },
                Ok(None) => {},
                Err(e) => { ed.notice(format!("打开对话框失败：{e}")); cx.notify(); }
            }));
        }).detach();
    }
}

pub fn save_as_dialog(ed: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    ed.end_lyric(true, None, window, cx);
    let suggested = project_suggested_name(ed.project_path.as_deref());
    #[cfg(target_os = "android")]
    {
        let task = crate::android::create_document(&suggested, "application/octet-stream", cx);
        cx.spawn(async move |this, cx| {
            let picked = task.await;
            let _ = this.update(cx, |ed, cx| match picked {
                Ok(Some(uri)) => {
                    let name = crate::android::document_name(&uri).unwrap_or(suggested);
                    match create_linked_copy(&state_dir(), &name, &uri) {
                        Ok(copy) => ed.save_project_as(copy, cx),
                        Err(error) => { ed.notice(format!("保存失败：{error}")); cx.notify(); }
                    }
                }
                Ok(None) => {}
                Err(e) => { ed.notice(format!("保存对话框失败：{e}")); cx.notify(); }
            });
        }).detach();
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let dir = ed.project_path.as_deref().and_then(Path::parent).map(Path::to_path_buf)
            .or_else(|| ed.prefs.last_project_dir.as_ref().map(PathBuf::from)).unwrap_or_else(|| PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            let picked = rx.await.map_err(|e| e.to_string()).and_then(|result| result.map_err(|e| e.to_string()));
            let _ = this.update(cx, |ed, cx| match picked {
                Ok(Some(path)) => ed.save_project_as(path, cx),
                Ok(None) => {},
                Err(e) => { ed.notice(format!("保存对话框失败：{e}")); cx.notify(); }
            });
        }).detach();
    }
}

/// Native project-copy export and offline WAV export are separate actions.
pub fn export_dialog(ed: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    export_picker(ed, false, window, cx);
}

pub fn export_audio_dialog(ed: &mut Editor, window: &mut Window, cx: &mut Context<Editor>) {
    export_picker(ed, true, window, cx);
}

fn export_picker(ed: &mut Editor, audio: bool, window: &mut Window, cx: &mut Context<Editor>) {
    ed.end_lyric(true, None, window, cx);
    let native_name = project_suggested_name(ed.project_path.as_deref());
    let suggested = if audio { Path::new(&native_name).with_extension("wav").to_string_lossy().to_string() } else { native_name };
    #[cfg(target_os = "android")]
    {
        let mime = if audio { "audio/wav" } else { "application/octet-stream" };
        let task = crate::android::create_document(&suggested, mime, cx);
        let suggested_name = suggested.clone();
        cx.spawn(async move |this, cx| {
            let picked = task.await;
            let _ = this.update(cx, |ed, cx| match picked {
                Ok(Some(uri)) => {
                    let staged = crate::android::staged_cache_path("saf-export", &suggested_name);
                    if let Some(parent) = staged.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if audio {
                        ed.pending_saf_audio_export = Some((staged.clone(), uri));
                        ed.export_audio(staged, cx);
                    } else {
                        ed.pending_saf_project_export = Some((staged.clone(), uri));
                        ed.export_project(&staged, cx);
                    }
                    cx.notify();
                }
                Ok(None) => {}
                Err(e) => { ed.notice(format!("导出对话框失败：{e}")); cx.notify(); }
            });
        }).detach();
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let extension = if audio { "wav" } else { verdant_domain::io::PROJECT_EXTENSION };
        let dir = ed.prefs.last_export_dir.as_ref().map(PathBuf::from)
            .or_else(|| ed.project_path.as_deref().and_then(Path::parent).map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            let picked = rx.await.map_err(|e| e.to_string()).and_then(|result| result.map_err(|e| e.to_string()));
            let _ = this.update(cx, |ed, cx| match picked {
                Ok(Some(mut path)) => {
                    if path.extension().is_none() { path.set_extension(extension); }
                    ed.prefs.last_export_dir = path.parent().map(|p| p.display().to_string());
                    if audio { ed.export_audio(path, cx); } else { ed.export_project(&path, cx); }
                }
                Ok(None) => {},
                Err(e) => { ed.notice(format!("导出对话框失败：{e}")); cx.notify(); }
            });
        }).detach();
    }
}


pub(crate) fn read_bounded(path:&Path,maximum:usize)->Result<Vec<u8>,String>{
    use std::io::Read;
    let metadata=std::fs::metadata(path).map_err(|e|e.to_string())?;
    if !metadata.is_file()||metadata.len()>maximum as u64{return Err(format!("文件须为不超过 {} MiB 的普通文件",maximum/1024/1024));}
    let file=std::fs::File::open(path).map_err(|e|e.to_string())?;let mut bytes=Vec::with_capacity(metadata.len()as usize);
    file.take(maximum as u64+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>maximum{return Err("文件超出导入大小限制".into());}Ok(bytes)
}
pub(crate) fn atomic_bytes(path:&Path,bytes:&[u8])->Result<(),String>{
    use std::io::Write;
    let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name=path.file_name().ok_or("路径缺少文件名")?.to_string_lossy();let temporary=parent.join(format!(".{name}.{}.tmp",verdant_domain::NoteId::generate()));
    let result=(||{let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|e|e.to_string())?;
        file.write_all(bytes).map_err(|e|e.to_string())?;file.sync_all().map_err(|e|e.to_string())?;drop(file);std::fs::rename(&temporary,path).map_err(|e|e.to_string())?;Ok(())})();
    if result.is_err(){let _=std::fs::remove_file(&temporary);}result
}

pub fn export_score_dialog(ed:&mut Editor,format:verdant_exchange::Format,window:&mut Window,cx:&mut Context<Editor>){
    if !ed.commit_pending_lyric(cx)||!ed.flush_insert_states(cx){return;}
    let project=ed.store().snapshot();
    if format==verdant_exchange::Format::Ust&&project.tracks.len()>1{
        // UST carries one vocal lane, so the exported track is an explicit choice.
        let items=project.tracks.iter().enumerate().map(|(index,track)|crate::menu::MenuItem::action(format!("{} · 第 {} 轨",track.name,index+1),crate::commands::AppCommand::Integration(crate::editor::integrations::IntegrationAction::ExportScoreTrack(format,index)))).collect::<Vec<_>>();
        ed.show_menu(window.mouse_position(),items,window,cx);return;
    }
    export_score_with(ed,format,None,window,cx);
}

/// True when an imported VSQX carried a real voice table, so a VSQX export can
/// reuse that licensed metadata instead of inventing a compID.
fn has_vsqx_voice_table(project:&verdant_domain::Project)->bool{
    project.extensions.get("exchange_vsqx").and_then(|value|value.get("voices")).is_some()
}

pub fn export_score_with(ed:&mut Editor,format:verdant_exchange::Format,track:Option<usize>,window:&mut Window,cx:&mut Context<Editor>){
    if !ed.commit_pending_lyric(cx)||!ed.flush_insert_states(cx){return;}
    let project=ed.store().snapshot();let mut options=verdant_exchange::ExportOptions::default();
    if let Some(index)=track{options.track=Some(index);}
    if format==verdant_exchange::Format::Ust&&options.track.is_none(){options.track=ed.track_index(&ed.session.track);}
    if let Some(value)=project.extensions.get("vocaloid_voice"){match serde_json::from_value(value.clone()){Ok(voice)=>options.vocaloid_voice=Some(voice),Err(error)=>{ed.notice(format!("Vocaloid 元数据无效：{error}"));cx.notify();return;}}}
    // Keep the selected UST lane and admitted voice metadata across the options
    // window. The snapshot also prevents a later track reorder changing its meaning.
    let generation=ed.document_generation;
    #[cfg(target_os = "android")]
    {
        if format == verdant_exchange::Format::Ust && options.track.is_none() && !project.tracks.is_empty() {
            options.track = Some(0);
        }
        continue_score_export(ed, format, project, options, generation, window, cx);
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let tracks=project.tracks.iter().map(|t|t.name.clone()).collect();
        let (send,receive)=async_channel::bounded(1);
        let inner=crate::windows::InnerOptions{own_header:true,..crate::windows::InnerOptions::new("score-export",format!("导出 {}",score_format_name(format)),580.,560.)};
        crate::windows::embed(cx.weak_entity(),inner,cx,move|frame,window,cx|{
            cx.new(|cx|ScoreExportDialog{frame,..ScoreExportDialog::new(format,options,tracks,send,window,cx)})
        });
        cx.spawn_in(window,async move|this,cx|{
            if let Ok(options)=receive.recv().await{
                let _=cx.update(|window,cx|this.update(cx,|ed,cx|continue_score_export(ed,format,project,options,generation,window,cx)));
            }
        }).detach();
    }
}

fn continue_score_export(ed:&mut Editor,format:verdant_exchange::Format,project:std::sync::Arc<verdant_domain::Project>,mut options:verdant_exchange::ExportOptions,generation:u64,window:&mut Window,cx:&mut Context<Editor>){
    if format==verdant_exchange::Format::Vsqx && options.vocaloid_voice.is_none()
        && !(options.preserve_extensions && has_vsqx_voice_table(&project))
    {
        if ed.document_generation!=generation { return; }
        let (send,receive)=async_channel::bounded(1);
        let purpose=crate::editor::integrations::IntegrationPrompt::VsqxExportSinger(send);
        ed.prompt_text("VSQX 导出 · 真实 16 字符 compID | 歌手名称 | 语言 0..127 | 程序 0..127",crate::editor::PromptPurpose::Integration(purpose),"",window,cx);
        cx.spawn_in(window,async move |this,cx| {
            // Closing or cancelling the prompt drops its sender and the pending export.
            let Ok(voice)=receive.recv().await else { return; };
            options.vocaloid_voice=Some(voice);
            let _=cx.update(|window,cx|this.update(cx,|ed,cx| {
                if ed.document_generation==generation { pick_score_export(ed,format,project,options,generation,window,cx); }
            }));
        }).detach();
        return;
    }
    pick_score_export(ed,format,project,options,generation,window,cx);
}

fn pick_score_export(ed:&mut Editor,format:verdant_exchange::Format,project:std::sync::Arc<verdant_domain::Project>,options:verdant_exchange::ExportOptions,generation:u64,window:&mut Window,cx:&mut Context<Editor>){
    let name=format!("score.{}",format.extension());
    #[cfg(target_os = "android")]
    {
        let _ = ed;
        let mime = match format {
            verdant_exchange::Format::Midi => "audio/midi",
            verdant_exchange::Format::Ustx | verdant_exchange::Format::Svp | verdant_exchange::Format::Ufdata | verdant_exchange::Format::Vsqx => "application/octet-stream",
            _ => "application/octet-stream",
        };
        let task = crate::android::create_document(&name, mime, cx);
        let executor = cx.background_executor().clone();
        cx.spawn_in(window, async move |this, cx| {
            let picked = task.await;
            if let Ok(Some(uri)) = picked {
                let remember_singer = if format == verdant_exchange::Format::Vsqx && !has_vsqx_voice_table(&project)
                    && !project.extensions.contains_key("vocaloid_voice") {
                    options.vocaloid_voice.clone()
                } else { None };
                let staged = crate::android::staged_cache_path("saf-export", &name);
                if let Some(parent) = staged.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let output = staged.clone();
                let result = executor.spawn(async move { export_score_file(format, &project, &options, &output) }).await;
                let _ = cx.update(|_window, cx| this.update(cx, |ed, cx| {
                    if format == verdant_exchange::Format::Vsqx && ed.document_generation != generation { return; }
                    let write_outcome = result.and_then(|report| {
                        crate::android::write_path_to_saf_uri(&staged, &uri)?;
                        let _ = std::fs::remove_file(&staged);
                        Ok(report)
                    });
                    match write_outcome {
                        Ok(report) => {
                            if let Some(voice) = remember_singer {
                                if !has_vsqx_voice_table(ed.project()) && !ed.project().extensions.contains_key("vocaloid_voice") {
                                    use verdant_domain::{Command, CommandBatch};
                                    let value = serde_json::to_value(voice).expect("serializable Vocaloid singer");
                                    ed.commit(ed.revision(), CommandBatch::single("Vocaloid 歌手元数据", Command::SetProjectExtension { key: "vocaloid_voice".into(), value: Some(value) }), cx);
                                }
                            }
                            ed.integrations.report = remember_export_report(&mut ed.prefs, &report);
                            ed.prefs_dirty = true;
                            ed.notice(format!("已导出 {name} · {} 项格式报告（右侧只读面板）", report.issues.len()));
                            ed.show_integration_report(cx);
                        }
                        Err(error) => {
                            let _ = std::fs::remove_file(&staged);
                            ed.notice(format!("乐谱导出失败：{error}"));
                            cx.notify();
                        }
                    }
                }));
            } else if let Err(error) = picked {
                let _ = this.update(cx, |ed, cx| {
                    if format != verdant_exchange::Format::Vsqx || ed.document_generation == generation { ed.notice(error); cx.notify(); }
                });
            }
        }).detach();
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let directory=ed.prefs.last_export_dir.as_ref().map(PathBuf::from).unwrap_or_else(||PathBuf::from("."));
        let rx=cx.prompt_for_new_path(&directory,Some(&name));
        let executor=cx.background_executor().clone();
        cx.spawn_in(window,async move|this,cx|{
            let picked=rx.await.map_err(|e|e.to_string()).and_then(|r|r.map_err(|e|e.to_string()));
            if let Ok(Some(mut path))=picked{
                // An entered singer replaces a discarded source table for this export only.
                let remember_singer=if format==verdant_exchange::Format::Vsqx && !has_vsqx_voice_table(&project)
                    && !project.extensions.contains_key("vocaloid_voice") {
                    options.vocaloid_voice.clone()
                } else { None };
                if path.extension().is_none(){path.set_extension(format.extension());}let output=path.clone();let result=executor.spawn(async move{export_score_file(format,&project,&options,&output)}).await;
                let _=cx.update(|_window,cx|this.update(cx,|ed,cx|{
                    if format==verdant_exchange::Format::Vsqx && ed.document_generation!=generation { return; }
                    match result {
                        Ok(report)=>{
                            if let Some(voice)=remember_singer {
                                if !has_vsqx_voice_table(ed.project()) && !ed.project().extensions.contains_key("vocaloid_voice") {
                                    use verdant_domain::{Command,CommandBatch};
                                    let value=serde_json::to_value(voice).expect("serializable Vocaloid singer");
                                    ed.commit(ed.revision(),CommandBatch::single("Vocaloid 歌手元数据",Command::SetProjectExtension{key:"vocaloid_voice".into(),value:Some(value)}),cx);
                                }
                            }
                            ed.integrations.report=remember_export_report(&mut ed.prefs,&report);ed.prefs.last_export_dir=path.parent().map(|p|p.display().to_string());ed.prefs_dirty=true;ed.notice(format!("已导出 {} · {} 项格式报告（右侧只读面板）",path.display(),report.issues.len()));ed.show_integration_report(cx);
                        }
                        Err(error)=>{ed.notice(format!("乐谱导出失败：{error}"));cx.notify();}
                    }
                }));
            }else if let Err(error)=picked{let _=this.update(cx,|ed,cx|{
                if format!=verdant_exchange::Format::Vsqx || ed.document_generation==generation { ed.notice(error);cx.notify(); }
            });}
        }).detach();
    }
}

fn export_score_file(format:verdant_exchange::Format,project:&verdant_domain::Project,options:&verdant_exchange::ExportOptions,path:&Path)->Result<verdant_exchange::ExchangeReport,String>{
    let exported=verdant_exchange::export(format,project,options).map_err(|e|e.to_string())?;
    atomic_bytes(path,&exported.bytes)?;
    Ok(exported.report)
}

/// The complete per-field JSON is both the report dialog's content and the
/// durable preferences value used by “交换报告”; no loss is reduced to a count.
fn remember_export_report(prefs:&mut Prefs,report:&verdant_exchange::ExchangeReport)->String{
    let value=serde_json::to_value(report).expect("exchange report");
    let text=serde_json::to_string_pretty(&value).expect("exchange report text");
    prefs.extra.insert("last_exchange_report".into(),value);
    text
}

#[cfg(any(not(target_os = "android"), test))]
fn score_format_name(format:verdant_exchange::Format)->&'static str{
    use verdant_exchange::Format::*;
    match format{Midi=>"MIDI",Ust=>"UST",Ustx=>"USTX",Svp=>"SVP",Vsqx=>"VSQX",Vpr=>"VPR",Ufdata=>"UtaFormatix Data"}
}

/// Blank MIDI PPQ keeps the exporter's source-resolution policy. An explicit
/// value must fit SMF's metrical division; zero/SMPTE values are never clamped.
#[cfg(any(not(target_os = "android"), test))]
fn resolve_score_options(format:verdant_exchange::Format,mut options:verdant_exchange::ExportOptions,ppq:&str)->Result<verdant_exchange::ExportOptions,String>{
    if format==verdant_exchange::Format::Midi{
        options.midi_ppq=if ppq.trim().is_empty(){None}else{
            Some(ppq.trim().parse::<u16>().ok().filter(|v|(1..=32767).contains(v)).ok_or("MIDI PPQ 须为 1–32767 的整数；留空使用来源分辨率")?)
        };
    }
    Ok(options)
}

#[cfg(any(not(target_os = "android"), test))]
#[derive(Clone,Copy,PartialEq,Eq)]
enum ScoreOptionControl{Utf8,Cp932,Ppq,Preserve,Track(Option<usize>),Cancel,Export}

#[cfg(any(not(target_os = "android"), test))]
struct ScoreExportDialog {
    frame: crate::windows::InnerFrame,
    overlay: Option<(crate::ui::overlay::OverlayHandle, crate::ui::UiAuthority)>,
    options_generation: u64,
    completed: bool,
    format: verdant_exchange::Format,
    options: verdant_exchange::ExportOptions,
    tracks: Vec<String>,
    ppq: gpui::Entity<crate::ui::text_field::Field>,
    controls: Vec<ScoreOptionControl>,
    send: async_channel::Sender<verdant_exchange::ExportOptions>,
    error: Option<String>,
}

#[cfg(any(not(target_os = "android"), test))]
impl ScoreExportDialog {
    fn new(format:verdant_exchange::Format, options:verdant_exchange::ExportOptions, tracks:Vec<String>, send:async_channel::Sender<verdant_exchange::ExportOptions>, window:&mut Window, cx:&mut Context<Self>) -> Self {
        use ScoreOptionControl::*;
        use crate::ui::text_field::{Event, Field, Numeric, Options};
        let mut options = options;
        if format == verdant_exchange::Format::Ust && options.track.is_none() && !tracks.is_empty() {
            options.track = Some(0);
        }
        let mut controls = Vec::new();
        if format == verdant_exchange::Format::Ust { controls.extend([Utf8, Cp932]); }
        if format == verdant_exchange::Format::Midi { controls.push(Ppq); }
        controls.push(Preserve);
        if format != verdant_exchange::Format::Ust { controls.push(Track(None)); }
        controls.extend((0..tracks.len()).map(|i|Track(Some(i))));
        controls.extend([Cancel, Export]);
        let text = options.midi_ppq.map(|p|p.to_string()).unwrap_or_default();
        let ppq = Field::with_options("MIDI PPQ（留空自动）", &text,
            Options { auto_focus: format == verdant_exchange::Format::Midi, select_all: true, submit_on_enter: true, cancel_on_escape: true,
                numeric: Some(Numeric { min:1., max:32767., step:1., default:480. }), ..Default::default() }, window, cx);
        cx.subscribe_in(&ppq, window, |view, _, event, window, cx| {
            match event {
                Event::Submit { .. } => view.request_response("Enter", window, cx),
                Event::Cancel => view.request_response("Escape", window, cx),
                Event::Changed { .. } | Event::CompositionEnd { .. } | Event::Replaced { .. } => { view.error = None; cx.notify(); },
                Event::Failure(error) => { view.error = Some(error.clone()); cx.notify(); },
                _ => {},
            }
        }).detach();
        Self { frame: Default::default(), overlay: None, options_generation: 0, completed: false, format, options, tracks, ppq, controls, send, error:None }
    }

    fn authority(&self, cx: &Context<Self>) -> crate::ui::UiAuthority {
        crate::ui::UiAuthority::new("score-export", self.options_generation, cx.entity_id().to_string())
            .with_scope("score-export")
    }

    fn complete(&mut self, window: &mut Window, cx: &mut gpui::App) {
        // GPUI marks a window removed before it detaches its native owners.
        // Retire this form synchronously so the rest of a response batch cannot
        // export after cancellation or send a second successful export.
        self.completed = true;
        self.options_generation += 1;
        self.frame.close(window, cx);
    }

    fn accept_selection(&mut self, index: usize, selected: bool, basis: &crate::ui::UiAuthority, cx: &mut Context<Self>) {
        if self.completed
            || self.overlay.as_ref().is_some_and(|(h, _)| h.is_retired())
            || &self.authority(cx) != basis
            || self.ppq.read(cx).is_composing(cx)
        {
            return;
        }
        if self.controls.get(index) != Some(&ScoreOptionControl::Preserve) || self.options.preserve_extensions == selected { return; }
        self.options.preserve_extensions = selected;
        self.options_generation += 1;
        cx.notify();
    }

    fn request_response(&self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.completed { return; }
        if let Some((handle, authority)) = &self.overlay {
            if name == "Escape" {
                handle.cancel(authority, window, cx);
            } else {
                handle.submit(authority, window, cx);
            }
        }
    }

    fn activate(&mut self, control:ScoreOptionControl, window:&mut Window, cx:&mut Context<Self>) {
        use ScoreOptionControl::*;
        if self.completed { return; }
        match control {
            Utf8 => {
                if matches!(self.options.ust_encoding, verdant_exchange::UstEncoding::Utf8) { return; }
                self.options.ust_encoding = verdant_exchange::UstEncoding::Utf8; self.options_generation += 1;
            },
            Cp932 => {
                if matches!(self.options.ust_encoding, verdant_exchange::UstEncoding::Cp932) { return; }
                self.options.ust_encoding = verdant_exchange::UstEncoding::Cp932; self.options_generation += 1;
            },
            Ppq => { self.ppq.update(cx, |field, cx| { field.focus(window, cx); }); },
            Preserve => return, // Controlled selection arrives with its source value.
            Track(track) => {
                if self.options.track == track { return; }
                self.options.track = track; self.options_generation += 1;
            },
            Cancel => { self.complete(window, cx); return; },
            Export => match resolve_score_options(self.format, self.options.clone(), &self.ppq.read(cx).value(cx)) {
                Ok(options) => { if self.send.try_send(options).is_ok() { self.complete(window, cx); return; } self.error = Some("原工程窗口已关闭，请重新导出".into()); },
                Err(error) => self.error = Some(error),
            },
        }
        cx.notify();
    }

    fn control(&self, kind:ScoreOptionControl, label:String, selected:bool, handle:&crate::ui::overlay::OverlayHandle,
        authority:&crate::ui::UiAuthority, cx:&Context<Self>) -> crate::ui::adw::Button {
        use ScoreOptionControl::*;
        use crate::ui::adw;
        let index = self.controls.iter().position(|control|*control == kind).expect("dialog control");
        let id = gpui::SharedString::from(format!("score-option-{index}"));
        let source = handle.clone(); let basis = authority.clone();
        let entity = cx.entity().downgrade();
        let control = match kind {
            Utf8 | Cp932 => adw::segment(id, label, selected).role(gpui::Role::RadioButton),
            Track(_) => adw::button(id, label).flat().row().fill().role(gpui::Role::RadioButton).selected(selected).leading(adw::radio(selected)),
            Preserve => adw::button(id, label).flat().row().fill().role(gpui::Role::CheckBox).selected(selected).leading(adw::check(selected)),
            Export => adw::button(id, label).suggested(),
            _ => adw::button(id, label),
        };
        let mut control = control.authority(authority.clone().with_scope(format!("score-option-{index}")))
            .on_click(move |event, window, cx| {
                if kind == Preserve {
                    let next = event.selected();
                    let _ = entity.update(cx, |view, cx| view.accept_selection(index, next, &basis, cx));
                } else {
                    source.choose(index, &basis, window, cx);
                }
            });
        let group = self.controls.iter().enumerate().filter_map(|(index, candidate)| match (kind, candidate) {
            (ScoreOptionControl::Utf8 | ScoreOptionControl::Cp932, ScoreOptionControl::Utf8 | ScoreOptionControl::Cp932)
                | (ScoreOptionControl::Track(_), ScoreOptionControl::Track(_)) => Some(index), _ => None,
        }).collect::<Vec<_>>();
        if let Some(position) = group.iter().position(|candidate|*candidate == index) {
            let source = handle.clone(); let basis = authority.clone();
            control = control.navigation(position, group.len(), move |position, window, cx| {
                if let Some(index) = group.get(position) { source.choose(*index, &basis, window, cx); }
            });
        }
        if kind != ScoreOptionControl::Cancel {
            let source = handle.clone(); let basis = authority.clone();
            control = control.on_enter(move |window, cx| source.submit(&basis, window, cx));
        }
        control
    }

    /// The two answers sit in the title bar, as in the editor's own dialogs.
    fn title_bar(&self, handle:&crate::ui::overlay::OverlayHandle, authority:&crate::ui::UiAuthority, cx:&Context<Self>) -> gpui::Div {
        use ScoreOptionControl::*;
        div().flex_none().h(px(crate::windows::HEADER)).px(px(6.)).flex().items_center().gap(px(8.))
            .child(div().w(px(132.)).flex().child(self.control(Cancel, "取消".into(), false, handle, authority, cx).tooltip("Esc")))
            .child(self.frame.drag_handle(div()).flex_1().min_w_0().h_full().flex().items_center().justify_center().text_sm().font_weight(gpui::FontWeight::SEMIBOLD)
                .child(format!("导出 {}", score_format_name(self.format))))
            .child(div().w(px(132.)).flex().justify_end().child(self.control(Export, "选择保存位置…".into(), false, handle, authority, cx).tooltip("Enter")))
    }

    fn native_content(&self, handle:&crate::ui::overlay::OverlayHandle, authority:&crate::ui::UiAuthority, cx:&mut Context<Self>) -> gpui::AnyElement {
        use ScoreOptionControl::*;
        use crate::view::section;
        let th = crate::ui::adw::theme();
        let note = |text: &'static str| div().mx(px(12.)).mt(px(8.)).text_xs().text_color(th.text_secondary).child(text);
        let mut form = div().w_full().flex().flex_col().pb(px(20.));
        if let Some(error) = &self.error { form = form.child(div().mx(px(12.)).mt(px(12.)).text_sm().text_color(th.error).child(error.clone())); }
        if self.format == verdant_exchange::Format::Ust {
            form = form.child(section("文件", th).child(div().flex().items_center().gap(px(12.)).text_sm()
                .child(div().flex_1().child("歌词编码"))
                .child(crate::ui::adw::linked("export-units")
                    .child(self.control(Utf8, "UTF-8".into(), matches!(self.options.ust_encoding,verdant_exchange::UstEncoding::Utf8), handle, authority, cx))
                    .child(self.control(Cp932, "CP932（日文 Windows）".into(), matches!(self.options.ust_encoding,verdant_exchange::UstEncoding::Cp932), handle, authority, cx)))));
        }
        if self.format == verdant_exchange::Format::Midi {
            form = form.child(section("文件", th).child(div().flex().items_center().gap(px(12.)).text_sm()
                    .child(div().flex_1().child("每四分音符的 tick 数（PPQ）")).child(div().w(px(180.)).child(self.ppq.clone()))))
                .child(note("1–32767。留空时沿用来源的分辨率，来源超过 32767 时使用 960。"));
        }
        let ust = self.format == verdant_exchange::Format::Ust;
        let mut tracks = section("轨道", th);
        if !ust { tracks = tracks.flush_child(self.control(Track(None), "全部轨道".into(), self.options.track.is_none(), handle, authority, cx)); }
        for (index,name) in self.tracks.iter().enumerate() {
            tracks = tracks.flush_child(self.control(Track(Some(index)), format!("第 {} 轨 · {}",index+1,name), self.options.track==Some(index), handle, authority, cx));
        }
        form = form.child(tracks);
        if ust { form = form.child(note("UST 文件只能存放一条轨道。")); }
        form.child(section("兼容性", th).flush_child(self.control(Preserve, "保留来源扩展".into(), self.options.preserve_extensions, handle, authority, cx)))
            .child(note("只有兼容的来源字段能随文件保留。导出后会显示逐字段报告，并存入“最近交换报告”。"))
            .into_any_element()
    }
}

#[cfg(any(not(target_os = "android"), test))]
impl Render for ScoreExportDialog {
    fn render(&mut self, _window:&mut Window, cx:&mut Context<Self>) -> impl IntoElement {
        let authority = self.authority(cx);
        let props = crate::ui::overlay::OverlayProps {
            id: gpui::ElementId::Name("score-export-options".into()),
            label: "乐谱导出选项".into(),
            description: gpui::SharedString::default(),
            role: gpui::Role::Dialog,
            open: !self.completed,
            default_choice: self.controls.iter().position(|c| *c == ScoreOptionControl::Export),
            cancel_choice: self.controls.iter().position(|c| *c == ScoreOptionControl::Cancel).unwrap_or(0),
            authority: authority.clone(),
            ..Default::default()
        };
        let entity = cx.entity(); let basis = authority.clone();
        let draw: crate::ui::overlay::Draw = std::rc::Rc::new(move |handle:&crate::ui::overlay::OverlayHandle, _focus:&gpui::FocusHandle, _window:&mut Window, cx:&mut gpui::App| {
            let bar = entity.update(cx, |view, cx| view.title_bar(handle, &basis, cx));
            let handle = handle.clone(); let auth = basis.clone(); let entity = entity.clone();
            let form = entity.update(cx, |view,cx| {
                view.overlay = Some((handle.clone(), auth.clone()));
                view.native_content(&handle,&auth,cx)
            });
            let th = crate::ui::adw::theme();
            div().size_full().flex().flex_col().text_color(th.text).font(crate::theme::window_font()).child(bar)
                .child(crate::ui::scroll::viewport("score-export-form", "导出设置", crate::ui::scroll::ScrollAxis::Vertical).flex_1().min_h_0().child(form))
                .into_any_element()
        });
        let entity = cx.entity().downgrade(); let basis = authority;
        let response: crate::ui::overlay::Response = std::rc::Rc::new(move |index:usize, window:&mut Window, cx:&mut gpui::App| {
            let _ = entity.update(cx, |view,cx| {
                if view.completed || view.authority(cx) != basis || view.ppq.read(cx).is_composing(cx) { return; }
                if let Some(control) = view.controls.get(index).copied() { view.activate(control,window,cx); }
            });
        });
        crate::ui::overlay::overlay(props, draw, response)
    }
}

#[cfg(test)]
#[path="files_export_options_tests.rs"]
mod export_options_tests;

#[cfg(test)]
#[path="files_project_tests.rs"]
mod project_tests;

impl Editor{
    pub fn import_project_path(&mut self,path:PathBuf,window:&mut Window,cx:&mut Context<Self>){
        let format = match import_project_format(&path) {
            Ok(format) => format,
            Err(error) => { self.notice(format!("导入失败：{error}")); cx.notify(); return; }
        };
        if !self.commit_pending_lyric(cx)||!self.flush_insert_states(cx){return;}if let Err(error)=self.persistence.autosave(){self.notice(error.to_string());cx.notify();return;}
        let current_id=self.project().project_id.clone();let base=self.revision();
        let executor=cx.background_executor().clone();
        cx.spawn_in(window,async move|this,cx|{let source=path.clone();let imported=executor.spawn(async move{
            import_score_document(&source,format,&state_dir().join("documents"))
        }).await;
        let _=cx.update(|window,cx|this.update(cx,|ed,cx|{let result=(||->Result<(),String>{let(persistence,report,working)=imported?;if ed.project().project_id!=current_id||ed.revision()!=base{return Err("导入期间当前工程已改变；导入结果保留在恢复工程中，请重新选择打开".into());}
            ed.replace_project_opened(persistence,Default::default(),window,cx);ed.project_path=None;ed.remember_project(&working);ed.integrations.report=serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?;ed.notice(format!("已导入 {}；源文件保持原样，保存时选择 Verdant 工程路径",path.display()));ed.show_integration_report(cx);Ok(())})();if let Err(error)=result{ed.notice(format!("导入失败：{error}"));cx.notify();}}));
        }).detach();
    }
}
