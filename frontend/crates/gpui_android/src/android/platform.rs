use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use gpui::{
    Action, ActivityGuard, AnyWindowHandle, BackgroundExecutor, ClipboardItem, CursorStyle, DummyKeyboardMapper, ForegroundExecutor,
    GestureTuning, Keymap, Menu, MenuItem, PathPromptOptions, Platform, PlatformDisplay, PlatformGestures, PlatformInfo,
    PlatformKeyboardLayout, PlatformKeyboardMapper, PlatformTextSystem, PlatformWindow, ScrollPhysics, Task, ThermalState,
    WindowAppearance, WindowKind, WindowParams, popup::PopupNotSupportedError,
};
use gpui_wgpu::{CosmicTextSystem, GpuContext};
use ndk::native_window::NativeWindow;

use super::{
    dispatcher::{AndroidDispatcher, TaskQueue, run_main_thread_tasks},
    jni_bridge,
    window::{AndroidDisplay, AndroidWindow, AndroidWindowState, appearance},
};
use crate::clipboard::{ClipboardBackend, FallbackClipboard, read_with_fallback, write_with_fallback};
use crate::saf;

/// How long the event loop sleeps between frame requests while a window is visible.
/// GPUI skips frames that have nothing to draw.
const FRAME_INTERVAL: Duration = Duration::from_micros(16_667);

struct AndroidGestures;

impl PlatformGestures for AndroidGestures {
    fn tuning(&self) -> GestureTuning {
        GestureTuning { scroll_physics: ScrollPhysics::android(), ..GestureTuning::default() }
    }
}

struct AndroidKeyboardLayout;

impl PlatformKeyboardLayout for AndroidKeyboardLayout {
    fn id(&self) -> &str {
        "android"
    }

    fn name(&self) -> &str {
        "Android"
    }
}

#[derive(Default)]
struct PlatformCallbacks {
    quit: Option<Box<dyn FnMut() -> bool>>,
    open_urls: Option<Box<dyn FnMut(Vec<String>)>>,
    reopen: Option<Box<dyn FnMut()>>,
    memory_warning: Option<Box<dyn FnMut()>>,
    app_menu_action: Option<Box<dyn FnMut(&dyn Action)>>,
    will_open_app_menu: Option<Box<dyn FnMut()>>,
    validate_app_menu_command: Option<Box<dyn FnMut(&dyn Action) -> bool>>,
    keyboard_layout_change: Option<Box<dyn FnMut()>>,
    thermal_state_change: Option<Box<dyn FnMut()>>,
}

struct AndroidClipboardBackend {
    app: AndroidApp,
}

impl ClipboardBackend for AndroidClipboardBackend {
    fn read(&self) -> Option<ClipboardItem> {
        jni_bridge::read_clipboard_text(&self.app).map(ClipboardItem::new_string)
    }

    fn write(&self, item: ClipboardItem) {
        if let Some(text) = item.text()
            && let Err(error) = jni_bridge::write_clipboard_text(&self.app, &text)
        {
            log::warn!("failed to write Android clipboard: {error:#}");
        }
    }
}

/// The GPUI platform for an Android `NativeActivity`.
///
/// Create it inside `android_main` and run the application there: that thread becomes
/// GPUI's main thread, and [`Platform::run`] drives the activity's event loop. Windows
/// can only be opened from the `run` callback onwards, once the activity has a native
/// window; an Android activity has exactly one.
pub struct AndroidPlatform {
    app: AndroidApp,
    dispatcher: Arc<AndroidDispatcher>,
    background_executor: BackgroundExecutor,
    foreground_executor: ForegroundExecutor,
    main_queue: Arc<TaskQueue>,
    text_system: Arc<dyn PlatformTextSystem>,
    gpu_context: GpuContext,
    display: Rc<AndroidDisplay>,
    native_window: RefCell<Option<NativeWindow>>,
    window: RefCell<Option<(AnyWindowHandle, Rc<AndroidWindowState>)>>,
    quit_requested: Cell<bool>,
    callbacks: RefCell<PlatformCallbacks>,
    gestures: Rc<AndroidGestures>,
    clipboard_fallback: FallbackClipboard,
    keep_screen_on_guards: Arc<AtomicUsize>,
    next_saf_stage_id: AtomicU64,
}

impl AndroidPlatform {
    /// `default_font` is a family that the application registers. Text that names no family takes
    /// it. The fonts of the system are not loaded, and GPUI stops the process without a face.
    pub fn new(app: AndroidApp, default_font: &str) -> Self {
        jni_bridge::register_verdant_activity_natives(&app);
        jni_bridge::set_wakers(&app);
        let (dispatcher, main_queue) = AndroidDispatcher::new(app.create_waker());
        let dispatcher = Arc::new(dispatcher);
        Self {
            dispatcher: dispatcher.clone(),
            background_executor: BackgroundExecutor::new(dispatcher.clone()),
            foreground_executor: ForegroundExecutor::new(dispatcher),
            main_queue,
            text_system: Arc::new(CosmicTextSystem::new(default_font)),
            gpu_context: Rc::new(RefCell::new(None)),
            display: Rc::new(AndroidDisplay { size: Cell::default() }),
            native_window: RefCell::default(),
            window: RefCell::default(),
            quit_requested: Cell::new(false),
            callbacks: RefCell::default(),
            gestures: Rc::new(AndroidGestures),
            clipboard_fallback: FallbackClipboard::default(),
            keep_screen_on_guards: Arc::new(AtomicUsize::new(0)),
            // The copies of an earlier run may still be in use.
            next_saf_stage_id: AtomicU64::new(
                std::time::UNIX_EPOCH.elapsed().map_or(1, |time| time.as_millis() as u64),
            ),
            app,
        }
    }

    /// The activity this platform runs in, for application code that needs JNI or
    /// Android paths.
    pub fn android_app(&self) -> &AndroidApp {
        &self.app
    }

    /// Returns the app-private files directory (`internal_data_path` or `Context.getFilesDir()`).
    pub fn app_files_dir(&self) -> Option<PathBuf> {
        jni_bridge::app_files_dir(&self.app)
    }

    /// Returns the app-private cache directory (`Context.getCacheDir()`).
    pub fn app_cache_dir(&self) -> Option<PathBuf> {
        jni_bridge::app_cache_dir(&self.app)
    }

    /// Returns the directory containing unpacked native shared libraries
    /// (`ApplicationInfo.nativeLibraryDir`).
    pub fn native_lib_dir(&self) -> Option<PathBuf> {
        jni_bridge::native_lib_dir(&self.app)
    }

    /// Toggles `WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON` for the activity window.
    pub fn set_keep_screen_on(&self, keep_on: bool) {
        jni_bridge::set_keep_screen_on(&self.app, keep_on);
    }

    /// Chooses the symbols of the system bars for a dark or a light window.
    pub fn set_dark_system_bars(&self, dark: bool) {
        jni_bridge::set_dark_system_bars(&self.app, dark);
    }

    /// Launches Android's Storage Access Framework document picker (`ACTION_OPEN_DOCUMENT`)
    /// for a single document matching `mime_types` (extensions or MIME strings).
    pub fn pick_document(&self, mime_types: &[&str]) -> oneshot::Receiver<Result<Option<String>>> {
        let (tx, rx) = oneshot::channel();
        let multi_rx = self.pick_documents(mime_types, false);
        self.background_executor
            .spawn(async move {
                let result = match multi_rx.await {
                    Ok(Ok(Some(mut uris))) => Ok(uris.drain(..).next()),
                    Ok(Ok(None)) => Ok(None),
                    Ok(Err(err)) => Err(err),
                    Err(canceled) => Err(anyhow!("SAF pick_document channel canceled: {canceled}")),
                };
                let _ = tx.send(result);
            })
            .detach();
        rx
    }

    /// Launches Android's Storage Access Framework document picker (`ACTION_OPEN_DOCUMENT`).
    pub fn pick_documents(
        &self,
        mime_types: &[&str],
        allow_multiple: bool,
    ) -> oneshot::Receiver<Result<Option<Vec<String>>>> {
        jni_bridge::pick_documents(&self.app, mime_types, allow_multiple)
    }

    /// Launches Android's Storage Access Framework document creation dialog
    /// (`ACTION_CREATE_DOCUMENT`).
    pub fn create_document(
        &self,
        default_name: &str,
        mime_type: &str,
    ) -> oneshot::Receiver<Result<Option<String>>> {
        jni_bridge::create_document(&self.app, default_name, mime_type)
    }

    /// The name that the provider of a `content://` URI shows for it.
    pub fn saf_display_name(&self, uri: &str) -> Option<String> {
        jni_bridge::query_saf_display_name(&self.app, uri)
    }

    /// Streams a SAF `content://` URI into an app-private file path via `ContentResolver`.
    pub fn read_saf_uri_to_path(&self, uri: &str, dest_path: &Path) -> Result<u64> {
        jni_bridge::read_saf_uri_to_path(&self.app, uri, dest_path)
    }

    /// Streams an app-private file into a SAF `content://` URI via `ContentResolver`.
    pub fn write_path_to_saf_uri(&self, src_path: &Path, uri: &str) -> Result<u64> {
        jni_bridge::write_path_to_saf_uri(&self.app, src_path, uri)
    }

    /// Reads a SAF `content://` URI completely into memory via `ContentResolver`.
    pub fn read_saf_uri_bytes(&self, uri: &str) -> Result<Vec<u8>> {
        jni_bridge::read_saf_uri_bytes(&self.app, uri)
    }

    /// Writes `data` into a SAF `content://` URI via `ContentResolver`.
    pub fn write_bytes_to_saf_uri(&self, uri: &str, data: &[u8]) -> Result<u64> {
        jni_bridge::write_bytes_to_saf_uri(&self.app, uri, data)
    }

    fn window_state(&self) -> Option<Rc<AndroidWindowState>> {
        self.window.borrow().as_ref().map(|(_, state)| state.clone())
    }

    fn handle_event(&self, event: PollEvent<'_>, on_finish_launching: &mut Option<Box<dyn 'static + FnOnce()>>) {
        let PollEvent::Main(event) = event else {
            return;
        };
        match event {
            MainEvent::InitWindow { .. } => {
                let native_window = self.app.native_window();
                *self.native_window.borrow_mut() = native_window.clone();
                if let (Some(state), Some(native_window)) = (self.window_state(), native_window) {
                    state.surface_created(native_window);
                }
                if self.native_window.borrow().is_some()
                    && let Some(launch) = on_finish_launching.take()
                {
                    launch();
                }
            }
            MainEvent::TerminateWindow { .. } => {
                if let Some(state) = self.window_state() {
                    state.surface_destroyed();
                }
                self.native_window.borrow_mut().take();
            }
            MainEvent::WindowResized { .. } | MainEvent::ConfigChanged { .. } => {
                if let Some(state) = self.window_state() {
                    state.configuration_changed();
                }
            }
            MainEvent::RedrawNeeded { .. } => {
                if let Some(state) = self.window_state() {
                    state.configuration_changed();
                    // Android expects the presentation before the poll callback returns.
                    state.redraw_needed();
                }
            }
            MainEvent::ContentRectChanged { .. } | MainEvent::InsetsChanged { .. } => {
                if let Some(state) = self.window_state() {
                    state.insets_changed();
                }
            }
            MainEvent::GainedFocus => {
                if let Some(state) = self.window_state() {
                    state.set_active(true);
                }
            }
            MainEvent::LostFocus => {
                if let Some(state) = self.window_state() {
                    state.set_active(false);
                }
            }
            MainEvent::LowMemory => {
                let callback = self.callbacks.borrow_mut().memory_warning.take();
                if let Some(mut callback) = callback {
                    callback();
                    self.callbacks.borrow_mut().memory_warning.get_or_insert(callback);
                }
            }
            MainEvent::InputAvailable => self.handle_input(),
            MainEvent::Destroy => self.quit_requested.set(true),
            _ => {}
        }
    }

    fn handle_input(&self) {
        let mut events = match self.app.input_events_iter() {
            Ok(events) => events,
            Err(error) => {
                log::error!("failed to read Android input events: {error}");
                return;
            }
        };
        let state = self.window_state();
        while events.next(|event| match &state {
            Some(state) if state.handle_input(event) => InputStatus::Handled,
            _ => InputStatus::Unhandled,
        }) {}
    }
}

impl Drop for AndroidPlatform {
    fn drop(&mut self) {
        jni_bridge::clear_wakers();
        self.dispatcher.shutdown();
    }
}

impl Platform for AndroidPlatform {
    fn platform_info(&self) -> PlatformInfo {
        PlatformInfo { os: gpui::OperatingSystem::Android, target: gpui::PlatformTarget::Native }
    }

    fn background_executor(&self) -> BackgroundExecutor {
        self.background_executor.clone()
    }

    fn foreground_executor(&self) -> ForegroundExecutor {
        self.foreground_executor.clone()
    }

    fn text_system(&self) -> Arc<dyn PlatformTextSystem> {
        self.text_system.clone()
    }

    fn gestures(&self) -> Option<Rc<dyn PlatformGestures>> {
        Some(self.gestures.clone())
    }

    fn run(&self, on_finish_launching: Box<dyn 'static + FnOnce()>) {
        let mut on_finish_launching = Some(on_finish_launching);
        while !self.quit_requested.get() {
            let drawable = self.window_state().is_some_and(|state| state.is_drawable());
            // A prior batch may have left runnable work even with no surface.
            let timeout = if self.main_queue.has_pending() {
                Some(Duration::ZERO)
            } else {
                drawable.then_some(FRAME_INTERVAL)
            };
            self.app.poll_events(timeout, |event| {
                if !self.quit_requested.get() {
                    self.handle_event(event, &mut on_finish_launching);
                }
            });
            if self.quit_requested.get() {
                break;
            }
            if let Some(state) = self.window_state() {
                state.process_ime_commands();
                if jni_bridge::take_covered_edges_changed() {
                    state.insets_changed();
                }
            }
            let open_urls = jni_bridge::drain_open_urls();
            if !open_urls.is_empty() {
                let callback = self.callbacks.borrow_mut().open_urls.take();
                if let Some(mut callback) = callback {
                    callback(open_urls);
                    let mut callbacks = self.callbacks.borrow_mut();
                    if callbacks.open_urls.is_none() {
                        callbacks.open_urls = Some(callback);
                    }
                }
            }
            run_main_thread_tasks(&self.main_queue, || self.quit_requested.get());
            if self.quit_requested.get() {
                break;
            }
            if let Some(state) = self.window_state() {
                state.request_frame();
            }
        }

        if let Some((_, state)) = self.window.borrow_mut().take() {
            state.close();
        }
        let quit = self.callbacks.borrow_mut().quit.take();
        if let Some(mut quit) = quit {
            quit();
        }
        // They may hold channels whose end wakes a task. Once the dispatcher is closed, it would drop
        // that task inside the wake, which then waits for its own lock.
        let callbacks = self.callbacks.take();
        drop(callbacks);
        self.dispatcher.shutdown();
    }

    fn quit(&self) {
        let should_close = self.window_state().is_none_or(|state| state.should_close());
        if should_close {
            self.quit_requested.set(true);
            self.app.create_waker().wake();
        }
    }

    fn restart(&self, _binary_path: Option<PathBuf>, _arguments: Vec<std::ffi::OsString>) {
        log::warn!("restarting is not supported on Android");
    }

    fn activate(&self, _ignoring_other_apps: bool) {}

    fn hide(&self) {}

    fn hide_other_apps(&self) {}

    fn unhide_other_apps(&self) {}

    fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>> {
        vec![self.display.clone()]
    }

    fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        Some(self.display.clone())
    }

    fn on_displays_changed(&self, _callback: Box<dyn FnMut()>) {}

    fn active_window(&self) -> Option<AnyWindowHandle> {
        self.window.borrow().as_ref().map(|(handle, _)| *handle)
    }

    fn open_window(&self, handle: AnyWindowHandle, params: WindowParams) -> Result<Box<dyn PlatformWindow>> {
        match params.kind {
            WindowKind::Normal => {}
            WindowKind::AnchoredPopup(_) => return Err(PopupNotSupportedError.into()),
            WindowKind::PopUp | WindowKind::Floating | WindowKind::Dialog => {
                return Err(anyhow!("an Android activity has a single window; render this inside it instead"));
            }
        }
        if self.window.borrow().is_some() {
            return Err(anyhow!("an Android activity has a single window, and it is already open"));
        }
        let native_window = self
            .native_window
            .borrow()
            .clone()
            .ok_or_else(|| anyhow!("the activity has no native window yet; open windows from the run callback"))?;
        let (window, state) = AndroidWindow::new(handle, self.app.clone(), native_window, self.gpu_context.clone(), self.display.clone())?;
        *self.window.borrow_mut() = Some((handle, state));
        Ok(Box::new(window))
    }

    fn window_appearance(&self) -> WindowAppearance {
        appearance(&self.app)
    }

    fn open_url(&self, url: &str) {
        if let Err(error) = jni_bridge::open_url(&self.app, url) {
            log::warn!("failed to open URL {url:?}: {error:#}");
        }
    }

    fn on_open_urls(&self, callback: Box<dyn FnMut(Vec<String>)>) {
        self.callbacks.borrow_mut().open_urls = Some(callback);
    }

    fn register_url_scheme(&self, _url: &str) -> Task<Result<()>> {
        Task::ready(Err(anyhow!("URL schemes are declared in the Android manifest")))
    }

    fn prompt_for_paths(&self, options: PathPromptOptions) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>> {
        let (sender, receiver) = oneshot::channel();
        if !options.files {
            sender
                .send(Err(anyhow!("Android SAF document picker only supports files, not directories")))
                .ok();
            return receiver;
        }
        let app = self.app.clone();
        let stage_base = self.next_saf_stage_id.fetch_add(1, Ordering::Relaxed);
        let uri_rx = self.pick_documents(&["*/*"], options.multiple);
        self.background_executor
            .spawn(async move {
                let result = match uri_rx.await {
                    Ok(Ok(Some(uris))) => {
                        let Some(cache_dir) = jni_bridge::app_cache_dir(&app)
                            .or_else(|| jni_bridge::app_files_dir(&app))
                        else {
                            let _ = sender.send(Err(anyhow!("Android app cache directory unavailable")));
                            return;
                        };
                        let mut paths = Vec::with_capacity(uris.len());
                        for (idx, uri) in uris.into_iter().enumerate() {
                            let display_name = jni_bridge::query_saf_display_name(&app, &uri);
                            let staged = saf::staged_cache_path(
                                &cache_dir,
                                stage_base.saturating_mul(1000).saturating_add(idx as u64),
                                display_name.as_deref(),
                            );
                            if let Err(err) = jni_bridge::read_saf_uri_to_path(&app, &uri, &staged) {
                                let _ = sender.send(Err(err));
                                return;
                            }
                            paths.push(staged);
                        }
                        Ok(Some(paths))
                    }
                    Ok(Ok(None)) => Ok(None),
                    Ok(Err(err)) => Err(err),
                    Err(canceled) => Err(anyhow!("SAF prompt_for_paths canceled: {canceled}")),
                };
                let _ = sender.send(result);
            })
            .detach();
        receiver
    }

    fn prompt_for_new_path(&self, _directory: &Path, _suggested_name: Option<&str>) -> oneshot::Receiver<Result<Option<PathBuf>>> {
        let (sender, receiver) = oneshot::channel();
        sender
            .send(Err(anyhow!(
                "Android save dialogs produce content:// URIs; use AndroidPlatform::create_document + write_path_to_saf_uri"
            )))
            .ok();
        receiver
    }

    fn can_select_mixed_files_and_dirs(&self) -> bool {
        false
    }

    fn reveal_path(&self, _path: &Path) {}

    fn open_with_system(&self, _path: &Path) {}

    fn on_quit(&self, callback: Box<dyn FnMut() -> bool>) {
        self.callbacks.borrow_mut().quit = Some(callback);
    }

    fn on_reopen(&self, callback: Box<dyn FnMut()>) {
        self.callbacks.borrow_mut().reopen = Some(callback);
    }

    fn on_system_sleep(&self, _callback: Box<dyn FnMut()>) {}

    fn on_system_wake(&self, _callback: Box<dyn FnMut()>) {}

    fn on_memory_warning(&self, callback: Box<dyn FnMut()>) {
        self.callbacks.borrow_mut().memory_warning = Some(callback);
    }

    fn set_menus(&self, _menus: Vec<Menu>, _keymap: &Keymap) {}

    fn set_dock_menu(&self, _menu: Vec<MenuItem>, _keymap: &Keymap) {}

    fn on_app_menu_action(&self, callback: Box<dyn FnMut(&dyn Action)>) {
        self.callbacks.borrow_mut().app_menu_action = Some(callback);
    }

    fn on_will_open_app_menu(&self, callback: Box<dyn FnMut()>) {
        self.callbacks.borrow_mut().will_open_app_menu = Some(callback);
    }

    fn on_validate_app_menu_command(&self, callback: Box<dyn FnMut(&dyn Action) -> bool>) {
        self.callbacks.borrow_mut().validate_app_menu_command = Some(callback);
    }

    fn thermal_state(&self) -> ThermalState {
        ThermalState::Nominal
    }

    fn on_thermal_state_change(&self, callback: Box<dyn FnMut()>) {
        self.callbacks.borrow_mut().thermal_state_change = Some(callback);
    }

    fn prevent_idle_sleep(&self, _reason: &str) -> Task<Result<ActivityGuard>> {
        if self.keep_screen_on_guards.fetch_add(1, Ordering::SeqCst) == 0 {
            jni_bridge::set_keep_screen_on(&self.app, true);
        }
        let app = self.app.clone();
        let guards = self.keep_screen_on_guards.clone();
        Task::ready(Ok(ActivityGuard::new(move || {
            if guards.fetch_sub(1, Ordering::SeqCst) == 1 {
                jni_bridge::set_keep_screen_on(&app, false);
            }
        })))
    }

    fn compositor_name(&self) -> &'static str {
        "Android"
    }

    fn app_path(&self) -> Result<PathBuf> {
        Ok(std::env::current_exe()?)
    }

    fn path_for_auxiliary_executable(&self, name: &str) -> Result<PathBuf> {
        Err(anyhow!("Android apps cannot run auxiliary executables such as {name:?}"))
    }

    fn set_cursor_style(&self, _style: CursorStyle) {}

    fn hide_cursor_until_mouse_moves(&self) {}

    fn is_cursor_visible(&self) -> bool {
        false
    }

    fn should_auto_hide_scrollbars(&self) -> bool {
        true
    }

    fn read_from_clipboard(&self) -> Option<ClipboardItem> {
        let backend = AndroidClipboardBackend { app: self.app.clone() };
        read_with_fallback(Some(&backend), &self.clipboard_fallback)
    }

    fn write_to_clipboard(&self, item: ClipboardItem) {
        let backend = AndroidClipboardBackend { app: self.app.clone() };
        write_with_fallback(Some(&backend), &self.clipboard_fallback, item);
    }

    fn write_credentials(&self, _url: &str, _username: &str, _password: &[u8]) -> Task<Result<()>> {
        Task::ready(Err(anyhow!("credential storage is not implemented on Android yet")))
    }

    fn read_credentials(&self, _url: &str) -> Task<Result<Option<(String, Vec<u8>)>>> {
        Task::ready(Ok(None))
    }

    fn delete_credentials(&self, _url: &str) -> Task<Result<()>> {
        Task::ready(Err(anyhow!("credential storage is not implemented on Android yet")))
    }

    fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout> {
        Box::new(AndroidKeyboardLayout)
    }

    fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper> {
        Rc::new(DummyKeyboardMapper)
    }

    fn on_keyboard_layout_change(&self, callback: Box<dyn FnMut()>) {
        self.callbacks.borrow_mut().keyboard_layout_change = Some(callback);
    }
}
