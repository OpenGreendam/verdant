//! Android `NativeActivity` entry point, SAF helpers, window insets / back-key
//! integration, and keep-screen-on management for `verdant-app`.

use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use gpui::{
    App, BackGestureEvent, BackGesturePhase, Context, Entity, IntoElement, Render, Task, Window,
    WindowOptions, div, prelude::*,
};
use gpui_android::AndroidPlatform;
use verdant_backend::WorkerConfig;

use crate::editor::Editor;

thread_local! {
    static ANDROID_PLATFORM: RefCell<Option<Rc<AndroidPlatform>>> = const { RefCell::new(None) };
}

static NEXT_STAGE_ID: AtomicU64 = AtomicU64::new(1);

fn with_platform<R>(f: impl FnOnce(&AndroidPlatform) -> Result<R, String>) -> Result<R, String> {
    ANDROID_PLATFORM.with(|slot| {
        let borrow = slot.borrow();
        let platform = borrow
            .as_deref()
            .ok_or_else(|| "Android 平台尚未初始化".to_owned())?;
        f(platform)
    })
}

/// Returns the app-private cache directory or falls back to `files_dir/cache`.
pub fn cache_dir() -> PathBuf {
    with_platform(|p| {
        Ok(p.app_cache_dir()
            .or_else(|| p.app_files_dir().map(|d| d.join("cache")))
            .unwrap_or_else(std::env::temp_dir))
    })
    .unwrap_or_else(|_| std::env::temp_dir())
}

/// Allocates a unique staging path under `cache_dir()/<subdir>/<id>-<leaf>`.
pub fn staged_cache_path(subdir: &str, filename: &str) -> PathBuf {
    // A file of an earlier run must not be taken for this one.
    let id = format!("{}-{}", chrono::Utc::now().timestamp_millis(), NEXT_STAGE_ID.fetch_add(1, Ordering::Relaxed));
    let leaf = Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "." && *s != "..")
        .unwrap_or("document");
    cache_dir().join(subdir).join(format!("{id}-{leaf}"))
}

/// Toggles `FLAG_KEEP_SCREEN_ON` on the Android activity window.
pub fn set_keep_screen_on(keep_on: bool) {
    let _ = with_platform(|p| {
        p.set_keep_screen_on(keep_on);
        Ok(())
    });
}

/// Launches Android SAF `ACTION_OPEN_DOCUMENT` for one document matching `mime_types`.
pub fn pick_document(
    mime_types: &[&str],
    cx: &App,
) -> Task<Result<Option<String>, String>> {
    let rx = with_platform(|p| Ok(p.pick_document(mime_types)));
    cx.background_spawn(async move {
        let inner = rx?;
        match inner.await {
            Ok(Ok(val)) => Ok(val),
            Ok(Err(err)) => Err(format!("{err:#}")),
            Err(_) => Err("SAF 文件选择器已取消".to_owned()),
        }
    })
}

/// Launches Android SAF `ACTION_CREATE_DOCUMENT` save picker.
pub fn create_document(
    default_name: &str,
    mime_type: &str,
    cx: &App,
) -> Task<Result<Option<String>, String>> {
    let rx = with_platform(|p| Ok(p.create_document(default_name, mime_type)));
    cx.background_spawn(async move {
        let inner = rx?;
        match inner.await {
            Ok(Ok(val)) => Ok(val),
            Ok(Err(err)) => Err(format!("{err:#}")),
            Err(_) => Err("SAF 保存对话框已取消".to_owned()),
        }
    })
}

/// What the system calls a document.
pub fn document_name(uri: &str) -> Option<String> {
    with_platform(|p| Ok(p.saf_display_name(uri))).ok().flatten()
}

/// Streams a SAF `content://` URI into an app-private path via `ContentResolver`.
pub fn read_saf_uri_to_path(uri: &str, dest_path: &Path) -> Result<u64, String> {
    with_platform(|p| p.read_saf_uri_to_path(uri, dest_path).map_err(|e| format!("{e:#}")))
}

/// Streams an app-private file into a SAF `content://` URI via `ContentResolver`.
pub fn write_path_to_saf_uri(src_path: &Path, uri: &str) -> Result<u64, String> {
    with_platform(|p| p.write_path_to_saf_uri(src_path, uri).map_err(|e| format!("{e:#}")))
}

/// Root view wrapper on Android that applies `WindowInsets` (`safe_area` + `ime`)
/// around [`Editor`] and routes predictive back gestures.
pub struct AndroidShell {
    editor: Entity<Editor>,
    /// Whether the symbols of the status bar are for a dark background.
    dark_bars: Option<bool>,
}

impl AndroidShell {
    pub fn new(editor: Entity<Editor>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { editor, dark_bars: None }
    }
}

impl Render for AndroidShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let insets = window.insets().effective();
        let theme = self.editor.read(cx).theme;
        // The edges that the system covers continue the bars of the editor.
        let bg = theme.headerbar;
        if self.dark_bars.replace(theme.dark) != Some(theme.dark) {
            let _ = with_platform(|platform| {
                platform.set_dark_system_bars(theme.dark);
                Ok(())
            });
        }
        let editor = self.editor.clone();
        div()
            .id("verdant-android-shell")
            .size_full()
            .bg(bg)
            .pt(insets.top)
            .pb(insets.bottom)
            .pl(insets.left)
            .pr(insets.right)
            .on_back_gesture(move |event: &BackGestureEvent, window, cx| {
                if matches!(event.phase, BackGesturePhase::Committed) {
                    handle_back_action(&editor, window, cx);
                }
            })
            .child(self.editor.clone())
    }
}

fn handle_back_action(editor: &Entity<Editor>, window: &mut Window, cx: &mut App) {
    let handled = editor.update(cx, |ed, cx| ed.handle_android_back(window, cx));
    if !handled {
        let can_quit = editor.update(cx, |ed, cx| ed.shutdown(cx));
        if can_quit {
            cx.quit();
        }
    }
}

/// The voice of the package, which the renderer reads from a directory. It is unpacked once for each
/// voice, and takes its name when it is complete.
fn unpack_resources(app: &gpui_android::AndroidApp, files_dir: &Path) -> std::io::Result<Option<PathBuf>> {
    const POLICY: &str = "share/BUNDLE-POLICY.json";
    const VOICE: &str = "share/bundled-voice";
    let Some(identity) = verdant_worker::bundled_voice::compiled_policy_sha256() else { return Ok(None) };
    let root = files_dir.join("share");
    let directory = root.join(identity);
    if directory.is_dir() {
        return Ok(Some(directory));
    }
    let _ = std::fs::remove_dir_all(&root);
    let stage = root.join("unpacking");
    std::fs::create_dir_all(stage.join("bundled-voice"))?;
    gpui_android::copy_asset(app, POLICY, &stage.join("BUNDLE-POLICY.json"))?;
    for name in gpui_android::asset_names(app, VOICE)? {
        gpui_android::copy_asset(app, &format!("{VOICE}/{name}"), &stage.join("bundled-voice").join(&name))?;
    }
    std::fs::rename(stage, &directory)?;
    Ok(Some(directory))
}

fn configure_android_paths(app: &gpui_android::AndroidApp) -> (PathBuf, PathBuf, Option<PathBuf>) {
    // Android names them through the link `/data/user/0`, and some checks refuse a path with a link.
    let real = |path: PathBuf| path.canonicalize().unwrap_or(path);
    let files_dir = gpui_android::app_files_dir(app)
        .map_or_else(|| std::env::temp_dir().join("verdant-files"), real);
    let cache_dir = gpui_android::app_cache_dir(app)
        .map_or_else(|| files_dir.join("cache"), real);
    let native_lib_dir = gpui_android::native_lib_dir(app);

    let state_dir = files_dir.join("state");
    let data_dir = files_dir.join("data");
    let _ = std::fs::create_dir_all(&state_dir);
    let _ = std::fs::create_dir_all(&data_dir);
    let _ = std::fs::create_dir_all(&cache_dir);

    // SAFETY: `android_main` executes on the single Activity entry thread before
    // `AndroidPlatform::new` spawns any background threads.
    unsafe {
        // The log of the device is all that tells of a crash there.
        std::env::set_var("RUST_BACKTRACE", "1");
        if std::env::var_os("VERDANT_STATE_DIR").is_none() {
            std::env::set_var("VERDANT_STATE_DIR", &state_dir);
        }
        if std::env::var_os("VERDANT_USER_DATA_DIR").is_none() {
            std::env::set_var("VERDANT_USER_DATA_DIR", &data_dir);
        }
        if std::env::var_os("VERDANT_CACHE_DIR").is_none() {
            std::env::set_var("VERDANT_CACHE_DIR", &cache_dir);
        }
        match unpack_resources(app, &files_dir) {
            Ok(Some(resources)) => std::env::set_var("VERDANT_DATA_DIR", resources),
            Ok(None) => {}
            Err(error) => log::error!("the voice of the package could not be unpacked: {error:#}"),
        }
    }
    (state_dir, cache_dir, native_lib_dir)
}

#[unsafe(no_mangle)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn android_main(app: gpui_android::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("verdant"),
    );

    let (state_dir, cache_dir, native_lib_dir) = configure_android_paths(&app);
    let documents_dir = state_dir.join("documents");
    let audition_dir = state_dir.join("auditions");
    let worker_workspace = cache_dir.join("worker");
    let _ = std::fs::create_dir_all(&documents_dir);
    // The jobs of the last run are of no use, and a new job with the name of an old one is refused.
    let _ = std::fs::remove_dir_all(&worker_workspace);
    let _ = std::fs::create_dir_all(&worker_workspace);

    verdant_service::render::register_in_process_worker();

    let ort_arg = native_lib_dir
        .as_ref()
        .map(|dir| dir.join("libonnxruntime.so"))
        .filter(|path| path.is_file())
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| "libonnxruntime.so".to_owned());

    let registry_arg = state_dir.join("voices.json").to_string_lossy().into_owned();
    let project_root_arg = documents_dir.to_string_lossy().into_owned();
    let extra = [
        "--voice-registry",
        registry_arg.as_str(),
        "--project-root",
        project_root_arg.as_str(),
        "--onnxruntime-library",
        ort_arg.as_str(),
    ];
    let worker_cfg = WorkerConfig::native_worker("in-process-worker", worker_workspace, &extra);

    let audition_projects = if audition_dir.exists() {
        crate::auditions::load_catalog(&audition_dir).unwrap_or_default()
    } else {
        Vec::new()
    };

    let open = || crate::files::open_startup_document(None, &state_dir, &audition_projects, None);
    let document = crate::files::current_document(&state_dir)
        .ok_or_else(String::new)
        .and_then(|path| crate::files::open_startup_document(Some(&path), &state_dir, &audition_projects, None))
        .or_else(|error| {
            if !error.is_empty() { log::error!("failed to open the last project: {error}"); }
            open()
        })
        .or_else(|error| {
            // A project that does not open must not keep the app from opening. It stays beside.
            log::error!("failed to open the startup project: {error}");
            crate::files::set_untitled_aside(&state_dir)?;
            open()
        })
        .unwrap_or_else(|error| panic!("cannot create a project: {error}"));

    let startup = crate::EditorStartup {
        prefs: crate::files::load_prefs(),
        worker: worker_cfg,
        auditions: audition_projects,
        plughost: None,
        appearance: None,
        silent_audio: false,
    };

    let platform = Rc::new(AndroidPlatform::new(app, crate::theme::EMBEDDED_UI));
    ANDROID_PLATFORM.with(|slot| {
        *slot.borrow_mut() = Some(platform.clone());
    });

    // Documents that another app, such as the file manager, asks to open.
    let (document_tx, document_rx) = async_channel::unbounded::<String>();
    let application = gpui::Application::with_platform(platform).with_assets(crate::assets::Assets);
    application.on_open_urls(move |urls| {
        for url in urls { let _ = document_tx.try_send(url); }
    });
    application.run(move |cx: &mut App| {
            crate::open_editor_window(
                cx,
                state_dir,
                None,
                document,
                startup,
                WindowOptions::default(),
            );

            cx.spawn(async move |cx| {
                while let Ok(uri) = document_rx.recv().await {
                    cx.update(|cx| {
                        let Some(window) = cx.windows().into_iter().next() else { return };
                        let _ = window.update(cx, |_, window, cx| {
                            let Some(shell) = window.root::<AndroidShell>().flatten() else { return };
                            let editor = shell.read(cx).editor.clone();
                            editor.update(cx, |ed, cx| crate::files::open_linked_document(ed, &uri, window, cx));
                        });
                    });
                }
            })
            .detach();

            // Intercept Android hardware/gesture back key (`Keycode::Back` -> `"back"`)
            // so open menus, text prompts, modal dialogs, lyric editors, and drawers
            // dismiss before exiting.
            cx.intercept_keystrokes(|event, window, cx| {
                if event.keystroke.key == "back" && event.keystroke.modifiers == gpui::Modifiers::default() {
                    cx.stop_propagation();
                    // The handle of the window cannot be read while the window has the key.
                    let Some(shell) = window.root::<AndroidShell>().flatten() else { return cx.quit() };
                    let editor = shell.read(cx).editor.clone();
                    handle_back_action(&editor, window, cx);
                }
            })
            .detach();
        });
}
