//! JNI bindings for Android SDK services (`ClipboardManager`, `Intent`,
//! `ContentResolver`, `ApplicationInfo`, directories) and the optional
//! `dev.opengreendam.verdant.VerdantActivity` Java subclass.

use std::{
    collections::{HashMap, VecDeque},
    ffi::c_void,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

use android_activity::AndroidApp;
use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use jni::{
    Env, EnvUnowned, NativeMethod,
    errors::LogErrorAndDefault,
    jni_str,
    objects::{JByteArray, JClass, JObject, JObjectArray, JString},
    refs::{Global, LoaderContext, Reference},
    sys::{jint, jlong, jobject},
    vm::JavaVM,
};

use crate::ime::{ImeCommand, ImeQueue};

const INTENT_FLAG_ACTIVITY_NEW_TASK: jint = 0x1000_0000;
const CHUNK_SIZE: usize = 64 * 1024;

jni::bind_java_type! {
    pub(crate) JFile => java.io.File,
    methods {
        fn get_absolute_path() -> JString,
    }
}

jni::bind_java_type! {
    pub(crate) JApplicationInfo => android.content.pm.ApplicationInfo,
    fields {
        native_library_dir {
            name = "nativeLibraryDir",
            sig = JString,
        },
    }
}

jni::bind_java_type! {
    pub(crate) JUri => android.net.Uri,
    methods {
        static fn parse(uri_string: JString) -> JUri,
    }
}

jni::bind_java_type! {
    pub(crate) JIntent => android.content.Intent,
    type_map {
        JUri => android.net.Uri,
    },
    constructors {
        fn new_action_uri(action: JString, uri: JUri),
    },
    fields {
        #[allow(non_snake_case)]
        static ACTION_VIEW: JString,
    },
    methods {
        fn add_flags(flags: jint) -> JIntent,
    }
}

jni::bind_java_type! {
    pub(crate) JInputStream => java.io.InputStream,
    methods {
        fn read(buffer: jbyte[]) -> jint,
        fn close(),
    }
}

jni::bind_java_type! {
    pub(crate) JOutputStream => java.io.OutputStream,
    methods {
        fn write(buffer: jbyte[], off: jint, len: jint),
        fn flush(),
        fn close(),
    }
}

jni::bind_java_type! {
    pub(crate) JCursor => android.database.Cursor,
    methods {
        fn move_to_first() -> bool,
        fn get_column_index(column_name: JString) -> jint,
        fn get_string(column_index: jint) -> JString,
        fn close(),
    }
}

jni::bind_java_type! {
    pub(crate) JContentResolver => android.content.ContentResolver,
    type_map {
        JUri => android.net.Uri,
        JInputStream => java.io.InputStream,
        JOutputStream => java.io.OutputStream,
        JCursor => android.database.Cursor,
    },
    methods {
        fn open_input_stream(uri: JUri) -> JInputStream,
        fn open_output_stream(uri: JUri, mode: JString) -> JOutputStream,
        fn query(
            uri: JUri,
            projection: JString[],
            selection: JString,
            selection_args: JString[],
            sort_order: JString
        ) -> JCursor,
    }
}

jni::bind_java_type! {
    pub(crate) JContext => android.content.Context,
    type_map {
        JFile => java.io.File,
        JApplicationInfo => android.content.pm.ApplicationInfo,
        JContentResolver => android.content.ContentResolver,
        JIntent => android.content.Intent,
    },
    fields {
        #[allow(non_snake_case)]
        static CLIPBOARD_SERVICE: JString,
    },
    methods {
        fn get_system_service(service_name: JString) -> JObject,
        fn get_files_dir() -> JFile,
        fn get_cache_dir() -> JFile,
        fn get_application_info() -> JApplicationInfo,
        fn get_content_resolver() -> JContentResolver,
        fn start_activity(intent: JIntent),
    }
}

jni::bind_java_type! {
    pub(crate) JActivity => android.app.Activity,
    type_map {
        JContext => android.content.Context,
    },
    is_instance_of {
        context: JContext,
    }
}

jni::bind_java_type! {
    pub(crate) JClipItem => "android.content.ClipData$Item",
    type_map {
        JContext => android.content.Context,
    },
    methods {
        fn coerce_to_text(context: JContext) -> JCharSequence,
    }
}

jni::bind_java_type! {
    pub(crate) JClipData => android.content.ClipData,
    type_map {
        JClipItem => "android.content.ClipData$Item",
    },
    methods {
        static fn new_plain_text(label: JCharSequence, text: JCharSequence) -> JClipData,
        fn get_item_count() -> jint,
        fn get_item_at(index: jint) -> JClipItem,
    }
}

jni::bind_java_type! {
    pub(crate) JClipboardManager => android.content.ClipboardManager,
    type_map {
        JClipData => android.content.ClipData,
    },
    methods {
        fn has_primary_clip() -> bool,
        fn get_primary_clip() -> JClipData,
        fn set_primary_clip(clip: JClipData),
    }
}

jni::bind_java_type! {
    pub(crate) JCharSeqExt => java.lang.CharSequence,
    methods {
        fn to_string() -> JString,
    }
}

jni::bind_java_type! {
    pub(crate) JVerdantActivity => dev.opengreendam.verdant.VerdantActivity,
    methods {
        fn set_keep_screen_on(keep_on: bool),
        fn set_dark_system_bars(dark: bool),
        fn request_insets(),
        fn show_soft_keyboard(),
        fn hide_soft_keyboard(),
        fn update_ime_editor_info(input_type: jint, options: jint),
        fn update_text_input_state(
            text: JString,
            sel_start: jint,
            sel_end: jint,
            comp_start: jint,
            comp_end: jint
        ),
        fn open_document(request_id: jlong, mime_types: JString[], allow_multiple: bool),
        fn create_document(request_id: jlong, default_name: JString, mime_type: JString),
    }
}

/// Pending SAF requests awaiting `VerdantActivity.onActivityResult`.
#[derive(Default)]
struct SafState {
    next_id: AtomicU64,
    open_waiters: Mutex<HashMap<u64, oneshot::Sender<Result<Option<Vec<String>>>>>>,
    create_waiters: Mutex<HashMap<u64, oneshot::Sender<Result<Option<String>>>>>,
    open_urls: Mutex<VecDeque<String>>,
    wake: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl SafState {
    fn global() -> &'static Self {
        static STATE: OnceLock<SafState> = OnceLock::new();
        STATE.get_or_init(|| SafState {
            next_id: AtomicU64::new(1),
            open_waiters: Mutex::default(),
            create_waiters: Mutex::default(),
            open_urls: Mutex::default(),
            wake: Mutex::default(),
        })
    }

    fn set_waker(&self, waker: Arc<dyn Fn() + Send + Sync>) {
        *self.wake.lock().unwrap() = Some(waker);
    }

    fn clear_waker(&self) {
        *self.wake.lock().unwrap() = None;
    }

    fn wake(&self) {
        if let Some(waker) = self.wake.lock().unwrap().as_ref() {
            waker();
        }
    }
}

pub(crate) fn set_wakers(app: &AndroidApp) {
    let waker = app.create_waker();
    ImeQueue::global().set_waker({
        let waker = waker.clone();
        move || waker.wake()
    });
    SafState::global().set_waker(Arc::new(move || waker.wake()));
}

pub(crate) fn clear_wakers() {
    ImeQueue::global().clear_waker();
    SafState::global().clear_waker();
}

/// What covers the window, in pixels of the device.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CoveredEdges {
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) right: i32,
    pub(crate) bottom: i32,
    /// How far the keyboard reaches up from the bottom.
    pub(crate) keyboard: i32,
}

/// The last report of the activity, and whether the window has yet to hear of it.
static COVERED: Mutex<(Option<CoveredEdges>, bool)> = Mutex::new((None, false));

/// `None` on an activity or a version of Android that reports nothing.
pub(crate) fn covered_edges() -> Option<CoveredEdges> {
    COVERED.lock().unwrap().0
}

pub(crate) fn take_covered_edges_changed() -> bool {
    std::mem::take(&mut COVERED.lock().unwrap().1)
}

pub(crate) fn drain_open_urls() -> Vec<String> {
    SafState::global().open_urls.lock().unwrap().drain(..).collect()
}

fn clear_exception(env: &mut Env<'_>, err: jni::errors::Error) -> anyhow::Error {
    if matches!(err, jni::errors::Error::JavaException) {
        let throwable = env.exception_catch();
        if let Err(ex) = throwable {
            return anyhow!("Java exception: {ex:?}");
        }
    }
    anyhow!("JNI error: {err:?}")
}

fn with_activity<T>(
    app: &AndroidApp,
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> Result<T>,
) -> Result<T> {
    let raw_vm = app.vm_as_ptr();
    let raw_activity = app.activity_as_ptr();
    if raw_vm.is_null() || raw_activity.is_null() {
        return Err(anyhow!("Android activity or JavaVM is unavailable"));
    }
    // SAFETY: `vm_as_ptr()` and `activity_as_ptr()` are valid for the lifetime of `app`.
    let vm = unsafe { JavaVM::from_raw(raw_vm.cast()) };
    vm.attach_current_thread(|env| -> Result<T> {
        let raw_obj = raw_activity as jobject;
        // SAFETY: `activity_as_ptr` returns an unowned global reference valid while `app` lives.
        let activity = unsafe { env.as_cast_raw::<Global<JObject<'static>>>(&raw_obj) }
            .map_err(|err| clear_exception(env, err))?;
        f(env, activity.as_ref())
    })
}

fn try_verdant_activity<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
) -> Option<JVerdantActivity<'local>> {
    let loader = LoaderContext::FromObject(activity);
    let _api = JVerdantActivityAPI::get(env, &loader).ok()?;
    let local = env.new_local_ref(activity).ok()?;
    JVerdantActivity::cast_local(env, local).ok()
}

/// Registers JNI native callbacks on `dev.opengreendam.verdant.VerdantActivity` when the
/// running Activity subclasses it. Plain `NativeActivity` hosts skip registration cleanly.
pub(crate) fn register_verdant_activity_natives(app: &AndroidApp) {
    let result = with_activity(app, |env, activity| {
        let loader = LoaderContext::FromObject(activity);
        let Ok(class) = loader.load_class(env, jni_str!("dev.opengreendam.verdant.VerdantActivity"), false)
        else {
            return Ok(());
        };
        let is_verdant = env
            .is_instance_of(activity, &class)
            .map_err(|err| clear_exception(env, err))?;
        if !is_verdant {
            return Ok(());
        }
        // SAFETY: Each signature matches the corresponding `private static native` method in
        // `VerdantActivity.java` and each Rust callback uses `extern "system"` with `EnvUnowned`.
        let methods = unsafe {
            [
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeCommitText"),
                    jni_str!("(Ljava/lang/String;)V"),
                    native_on_ime_commit_text as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeSetComposingText"),
                    jni_str!("(Ljava/lang/String;I)V"),
                    native_on_ime_set_composing_text as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeSetComposingRegion"),
                    jni_str!("(II)V"),
                    native_on_ime_set_composing_region as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeFinishComposingText"),
                    jni_str!("()V"),
                    native_on_ime_finish_composing_text as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeDeleteSurroundingText"),
                    jni_str!("(II)V"),
                    native_on_ime_delete_surrounding_text as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeEditorAction"),
                    jni_str!("(I)V"),
                    native_on_ime_editor_action as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnImeKeyEvent"),
                    jni_str!("(IIII)V"),
                    native_on_ime_key_event as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnSafDocumentPicked"),
                    jni_str!("(J[Ljava/lang/String;)V"),
                    native_on_saf_document_picked as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnSafDocumentCreated"),
                    jni_str!("(JLjava/lang/String;)V"),
                    native_on_saf_document_created as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnOpenUrl"),
                    jni_str!("(Ljava/lang/String;)V"),
                    native_on_open_url as *mut c_void,
                ),
                NativeMethod::from_raw_parts(
                    jni_str!("nativeOnInsets"),
                    jni_str!("(IIIII)V"),
                    native_on_insets as *mut c_void,
                ),
            ]
        };
        unsafe { env.register_native_methods(&class, &methods) }
            .map_err(|err| clear_exception(env, err))?;
        if let Some(verdant) = try_verdant_activity(env, activity) {
            verdant.request_insets(env).map_err(|e| clear_exception(env, e))?;
        }
        Ok(())
    });
    if let Err(error) = result {
        log::debug!("VerdantActivity JNI registration skipped: {error:#}");
    }
}

fn activity_context<'local>(env: &mut Env<'local>, activity: &JObject<'_>) -> Result<JContext<'local>> {
    let local = match env.new_local_ref(activity) {
        Ok(local) => local,
        Err(err) => return Err(clear_exception(env, err)),
    };
    match JContext::cast_local(env, local) {
        Ok(ctx) => Ok(ctx),
        Err(err) => Err(clear_exception(env, err)),
    }
}

pub(crate) fn app_files_dir(app: &AndroidApp) -> Option<PathBuf> {
    if let Some(path) = app.internal_data_path() {
        return Some(path);
    }
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let file = ctx.get_files_dir(env).map_err(|e| clear_exception(env, e))?;
        let path = file.get_absolute_path(env).map_err(|e| clear_exception(env, e))?;
        path.try_to_string(env).map(PathBuf::from).map_err(|e| clear_exception(env, e))
    })
    .ok()
}

pub(crate) fn app_cache_dir(app: &AndroidApp) -> Option<PathBuf> {
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let file = ctx.get_cache_dir(env).map_err(|e| clear_exception(env, e))?;
        let path = file.get_absolute_path(env).map_err(|e| clear_exception(env, e))?;
        path.try_to_string(env).map(PathBuf::from).map_err(|e| clear_exception(env, e))
    })
    .ok()
}

pub(crate) fn native_lib_dir(app: &AndroidApp) -> Option<PathBuf> {
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let info = ctx.get_application_info(env).map_err(|e| clear_exception(env, e))?;
        let dir = info.native_library_dir(env).map_err(|e| clear_exception(env, e))?;
        dir.try_to_string(env).map(PathBuf::from).map_err(|e| clear_exception(env, e))
    })
    .ok()
}

/// `AndroidApp::set_window_flags` is not used here. It waits for a lock that the event loop holds
/// while it gives a touch or a key to the application, so that call would never return.
pub(crate) fn set_keep_screen_on(app: &AndroidApp, keep_on: bool) {
    let _ = with_activity(app, |env, activity| {
        if let Some(verdant) = try_verdant_activity(env, activity) {
            verdant
                .set_keep_screen_on(env, keep_on)
                .map_err(|e| clear_exception(env, e))?;
        }
        Ok(())
    });
}

/// Chooses the symbols of the status and the navigation bar for what the window paints behind them.
pub(crate) fn set_dark_system_bars(app: &AndroidApp, dark: bool) {
    let result = with_activity(app, |env, activity| {
        if let Some(verdant) = try_verdant_activity(env, activity) {
            verdant.set_dark_system_bars(env, dark).map_err(|e| clear_exception(env, e))?;
        }
        Ok(())
    });
    if let Err(error) = result {
        log::warn!("failed to style the system bars: {error:#}");
    }
}

pub(crate) fn show_soft_keyboard(app: &AndroidApp) {
    let used_verdant = with_activity(app, |env, activity| {
        if let Some(verdant) = try_verdant_activity(env, activity) {
            verdant.show_soft_keyboard(env).map_err(|e| clear_exception(env, e))?;
            Ok(true)
        } else {
            Ok(false)
        }
    })
    .unwrap_or(false);
    if !used_verdant {
        app.show_soft_input(true);
    }
}

pub(crate) fn hide_soft_keyboard(app: &AndroidApp) {
    let used_verdant = with_activity(app, |env, activity| {
        if let Some(verdant) = try_verdant_activity(env, activity) {
            verdant.hide_soft_keyboard(env).map_err(|e| clear_exception(env, e))?;
            Ok(true)
        } else {
            Ok(false)
        }
    })
    .unwrap_or(false);
    if !used_verdant {
        app.hide_soft_input(false);
    }
}

pub(crate) fn sync_text_input_state(
    app: &AndroidApp,
    text: &str,
    sel_start: usize,
    sel_end: usize,
    comp_start: Option<usize>,
    comp_end: Option<usize>,
) {
    let _ = with_activity(app, |env, activity| {
        if let Some(verdant) = try_verdant_activity(env, activity) {
            let jtext = JString::from_str(env, text).map_err(|e| clear_exception(env, e))?;
            let cs = comp_start.map_or(-1, |v| v as jint);
            let ce = comp_end.map_or(-1, |v| v as jint);
            verdant
                .update_text_input_state(env, &jtext, sel_start as jint, sel_end as jint, cs, ce)
                .map_err(|e| clear_exception(env, e))?;
        }
        Ok(())
    });
}

pub(crate) fn open_url(app: &AndroidApp, url: &str) -> Result<()> {
    if url.trim().is_empty() {
        return Err(anyhow!("cannot open empty URL"));
    }
    if app.vm_as_ptr().is_null() || app.activity_as_ptr().is_null() {
        return Err(anyhow!("Android activity is unavailable"));
    }
    let app_clone = app.clone();
    let url = url.to_owned();
    app.run_on_java_main_thread(Box::new(move || {
        if let Err(error) = with_activity(&app_clone, |env, activity| {
            let ctx = activity_context(env, activity)?;
            let action = JIntent::ACTION_VIEW(env).map_err(|e| clear_exception(env, e))?;
            let jurl = JString::from_str(env, &url).map_err(|e| clear_exception(env, e))?;
            let uri = JUri::parse(env, &jurl).map_err(|e| clear_exception(env, e))?;
            let intent = JIntent::new_action_uri(env, &action, &uri).map_err(|e| clear_exception(env, e))?;
            let _ = intent.add_flags(env, INTENT_FLAG_ACTIVITY_NEW_TASK).map_err(|e| clear_exception(env, e))?;
            ctx.start_activity(env, &intent).map_err(|e| clear_exception(env, e))?;
            Ok(())
        }) {
            log::warn!("failed to open URL {url:?}: {error:#}");
        }
    }));
    Ok(())
}

pub(crate) fn write_clipboard_text(app: &AndroidApp, text: &str) -> Result<()> {
    if app.vm_as_ptr().is_null() || app.activity_as_ptr().is_null() {
        return Err(anyhow!("Android activity is unavailable"));
    }
    let app_clone = app.clone();
    let text = text.to_owned();
    app.run_on_java_main_thread(Box::new(move || {
        if let Err(error) = with_activity(&app_clone, |env, activity| {
            let ctx = activity_context(env, activity)?;
            let service_name = JContext::CLIPBOARD_SERVICE(env).map_err(|e| clear_exception(env, e))?;
            let obj = ctx.get_system_service(env, &service_name).map_err(|e| clear_exception(env, e))?;
            if obj.is_null() {
                return Err(anyhow!("ClipboardManager unavailable"));
            }
            let manager = JClipboardManager::cast_local(env, obj).map_err(|e| clear_exception(env, e))?;
            let label = JString::from_str(env, "text").map_err(|e| clear_exception(env, e))?;
            let value = JString::from_str(env, &text).map_err(|e| clear_exception(env, e))?;
            let label_cs = label.as_char_sequence();
            let value_cs = value.as_char_sequence();
            let clip = JClipData::new_plain_text(env, &label_cs, &value_cs).map_err(|e| clear_exception(env, e))?;
            manager.set_primary_clip(env, &clip).map_err(|e| clear_exception(env, e))?;
            Ok(())
        }) {
            log::warn!("failed to write Android clipboard: {error:#}");
        }
    }));
    Ok(())
}

pub(crate) fn read_clipboard_text(app: &AndroidApp) -> Option<String> {
    if app.vm_as_ptr().is_null() || app.activity_as_ptr().is_null() {
        return None;
    }
    let (tx, rx) = mpsc::sync_channel(1);
    let app_clone = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        let value = with_activity(&app_clone, |env, activity| {
            let ctx = activity_context(env, activity)?;
            let service_name = JContext::CLIPBOARD_SERVICE(env).map_err(|e| clear_exception(env, e))?;
            let obj = ctx.get_system_service(env, &service_name).map_err(|e| clear_exception(env, e))?;
            if obj.is_null() {
                return Ok(None);
            }
            let manager = JClipboardManager::cast_local(env, obj).map_err(|e| clear_exception(env, e))?;
            if !manager.has_primary_clip(env).map_err(|e| clear_exception(env, e))? {
                return Ok(None);
            }
            let clip = manager.get_primary_clip(env).map_err(|e| clear_exception(env, e))?;
            if clip.is_null() || clip.get_item_count(env).map_err(|e| clear_exception(env, e))? <= 0 {
                return Ok(None);
            }
            let item = clip.get_item_at(env, 0).map_err(|e| clear_exception(env, e))?;
            if item.is_null() {
                return Ok(None);
            }
            let cs = item.coerce_to_text(env, &ctx).map_err(|e| clear_exception(env, e))?;
            if cs.is_null() {
                return Ok(None);
            }
            let cs_ext = JCharSeqExt::cast_local(env, cs).map_err(|e| clear_exception(env, e))?;
            let jstr = cs_ext.to_string(env).map_err(|e| clear_exception(env, e))?;
            Ok(Some(jstr.try_to_string(env).map_err(|e| clear_exception(env, e))?))
        })
        .ok()
        .flatten();
        let _ = tx.send(value);
    }));
    rx.recv_timeout(Duration::from_millis(250)).ok().flatten()
}

pub(crate) fn pick_documents(
    app: &AndroidApp,
    mime_types: &[&str],
    allow_multiple: bool,
) -> oneshot::Receiver<Result<Option<Vec<String>>>> {
    let (tx, rx) = oneshot::channel();
    let filters = crate::saf::normalize_mime_filters(mime_types);
    let request_id = SafState::global().next_id.fetch_add(1, Ordering::Relaxed);
    SafState::global().open_waiters.lock().unwrap().insert(request_id, tx);

    let launched = with_activity(app, |env, activity| {
        let verdant = try_verdant_activity(env, activity).ok_or_else(|| {
            anyhow!("SAF picker requires dev.opengreendam.verdant.VerdantActivity")
        })?;
        let array = JObjectArray::<JString>::new(env, filters.len(), JString::null())
            .map_err(|e| clear_exception(env, e))?;
        for (idx, mime) in filters.iter().enumerate() {
            let jmime = JString::from_str(env, mime).map_err(|e| clear_exception(env, e))?;
            array.set_element(env, idx, &jmime).map_err(|e| clear_exception(env, e))?;
        }
        verdant
            .open_document(env, request_id as jlong, &array, allow_multiple)
            .map_err(|e| clear_exception(env, e))?;
        Ok(())
    });

    if let Err(error) = launched
        && let Some(sender) = SafState::global().open_waiters.lock().unwrap().remove(&request_id)
    {
        let _ = sender.send(Err(error));
    }
    rx
}

pub(crate) fn create_document(
    app: &AndroidApp,
    default_name: &str,
    mime_type: &str,
) -> oneshot::Receiver<Result<Option<String>>> {
    let (tx, rx) = oneshot::channel();
    let request_id = SafState::global().next_id.fetch_add(1, Ordering::Relaxed);
    SafState::global().create_waiters.lock().unwrap().insert(request_id, tx);

    let launched = with_activity(app, |env, activity| {
        let verdant = try_verdant_activity(env, activity).ok_or_else(|| {
            anyhow!("SAF create_document requires dev.opengreendam.verdant.VerdantActivity")
        })?;
        let jname = JString::from_str(env, default_name).map_err(|e| clear_exception(env, e))?;
        let jmime = JString::from_str(env, mime_type).map_err(|e| clear_exception(env, e))?;
        verdant
            .create_document(env, request_id as jlong, &jname, &jmime)
            .map_err(|e| clear_exception(env, e))?;
        Ok(())
    });

    if let Err(error) = launched
        && let Some(sender) = SafState::global().create_waiters.lock().unwrap().remove(&request_id)
    {
        let _ = sender.send(Err(error));
    }
    rx
}

pub(crate) fn query_saf_display_name(app: &AndroidApp, uri: &str) -> Option<String> {
    if !crate::saf::is_content_uri(uri) {
        return None;
    }
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let resolver = ctx.get_content_resolver(env).map_err(|e| clear_exception(env, e))?;
        let juri_str = JString::from_str(env, uri).map_err(|e| clear_exception(env, e))?;
        let juri = JUri::parse(env, &juri_str).map_err(|e| clear_exception(env, e))?;
        let col_name = JString::from_str(env, "_display_name").map_err(|e| clear_exception(env, e))?;
        let proj = JObjectArray::<JString>::new(env, 1, &col_name)
            .map_err(|e| clear_exception(env, e))?;
        let cursor = resolver
            .query(env, &juri, &proj, &JString::null(), &JObjectArray::<JString>::null(), &JString::null())
            .map_err(|e| clear_exception(env, e))?;
        if cursor.is_null() {
            return Ok(None);
        }
        let mut out = None;
        if cursor.move_to_first(env).map_err(|e| clear_exception(env, e))? {
            let idx = cursor.get_column_index(env, &col_name).map_err(|e| clear_exception(env, e))?;
            if idx >= 0 {
                let value = cursor.get_string(env, idx).map_err(|e| clear_exception(env, e))?;
                if !value.is_null() {
                    out = Some(value.try_to_string(env).map_err(|e| clear_exception(env, e))?);
                }
            }
        }
        let _ = cursor.close(env);
        Ok(out)
    })
    .ok()
    .flatten()
}

pub(crate) fn read_saf_uri_to_path(app: &AndroidApp, uri: &str, dest_path: &Path) -> Result<u64> {
    if !crate::saf::is_content_uri(uri) {
        return Err(anyhow!("expected a content:// URI, got {uri:?}"));
    }
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let resolver = ctx.get_content_resolver(env).map_err(|e| clear_exception(env, e))?;
        let juri_str = JString::from_str(env, uri).map_err(|e| clear_exception(env, e))?;
        let juri = JUri::parse(env, &juri_str).map_err(|e| clear_exception(env, e))?;
        let stream = resolver.open_input_stream(env, &juri).map_err(|e| clear_exception(env, e))?;
        if stream.is_null() {
            return Err(anyhow!("ContentResolver.openInputStream returned null for {uri}"));
        }

        let copy_result = (|| -> Result<u64> {
            let mut out_file = File::create(dest_path)?;
            let jbuf = JByteArray::new(env, CHUNK_SIZE).map_err(|e| clear_exception(env, e))?;
            let mut rust_buf = vec![0i8; CHUNK_SIZE];
            let mut total = 0u64;
            loop {
                let n = stream.read(env, &jbuf).map_err(|e| clear_exception(env, e))?;
                if n <= 0 {
                    break;
                }
                let len = (n as usize).min(CHUNK_SIZE);
                jbuf.get_region(env, 0, &mut rust_buf[..len])
                    .map_err(|e| clear_exception(env, e))?;
                let bytes: &[u8] = unsafe {
                    std::slice::from_raw_parts(rust_buf.as_ptr() as *const u8, len)
                };
                out_file.write_all(bytes)?;
                total += len as u64;
            }
            out_file.flush()?;
            Ok(total)
        })();

        let _ = stream.close(env);
        copy_result
    })
}

pub(crate) fn write_path_to_saf_uri(app: &AndroidApp, src_path: &Path, uri: &str) -> Result<u64> {
    if !crate::saf::is_content_uri(uri) {
        return Err(anyhow!("expected a content:// URI, got {uri:?}"));
    }
    let mut in_file = File::open(src_path)?;
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let resolver = ctx.get_content_resolver(env).map_err(|e| clear_exception(env, e))?;
        let juri_str = JString::from_str(env, uri).map_err(|e| clear_exception(env, e))?;
        let juri = JUri::parse(env, &juri_str).map_err(|e| clear_exception(env, e))?;
        let mode = JString::from_str(env, "wt").map_err(|e| clear_exception(env, e))?;
        let stream = resolver
            .open_output_stream(env, &juri, &mode)
            .map_err(|e| clear_exception(env, e))?;
        if stream.is_null() {
            return Err(anyhow!("ContentResolver.openOutputStream returned null for {uri}"));
        }

        let copy_result = (|| -> Result<u64> {
            let jbuf = JByteArray::new(env, CHUNK_SIZE).map_err(|e| clear_exception(env, e))?;
            let mut rust_buf = vec![0u8; CHUNK_SIZE];
            let mut total = 0u64;
            loop {
                let n = in_file.read(&mut rust_buf)?;
                if n == 0 {
                    break;
                }
                let signed: &[i8] = unsafe {
                    std::slice::from_raw_parts(rust_buf.as_ptr() as *const i8, n)
                };
                jbuf.set_region(env, 0, signed).map_err(|e| clear_exception(env, e))?;
                stream.write(env, &jbuf, 0, n as jint).map_err(|e| clear_exception(env, e))?;
                total += n as u64;
            }
            stream.flush(env).map_err(|e| clear_exception(env, e))?;
            Ok(total)
        })();

        let _ = stream.close(env);
        copy_result
    })
}

pub(crate) fn read_saf_uri_bytes(app: &AndroidApp, uri: &str) -> Result<Vec<u8>> {
    if !crate::saf::is_content_uri(uri) {
        return Err(anyhow!("expected a content:// URI, got {uri:?}"));
    }
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let resolver = ctx.get_content_resolver(env).map_err(|e| clear_exception(env, e))?;
        let juri_str = JString::from_str(env, uri).map_err(|e| clear_exception(env, e))?;
        let juri = JUri::parse(env, &juri_str).map_err(|e| clear_exception(env, e))?;
        let stream = resolver.open_input_stream(env, &juri).map_err(|e| clear_exception(env, e))?;
        if stream.is_null() {
            return Err(anyhow!("ContentResolver.openInputStream returned null for {uri}"));
        }
        let read_result = (|| -> Result<Vec<u8>> {
            let jbuf = JByteArray::new(env, CHUNK_SIZE).map_err(|e| clear_exception(env, e))?;
            let mut rust_buf = vec![0i8; CHUNK_SIZE];
            let mut out = Vec::new();
            loop {
                let n = stream.read(env, &jbuf).map_err(|e| clear_exception(env, e))?;
                if n <= 0 {
                    break;
                }
                let len = (n as usize).min(CHUNK_SIZE);
                jbuf.get_region(env, 0, &mut rust_buf[..len])
                    .map_err(|e| clear_exception(env, e))?;
                let bytes: &[u8] = unsafe {
                    std::slice::from_raw_parts(rust_buf.as_ptr() as *const u8, len)
                };
                out.extend_from_slice(bytes);
            }
            Ok(out)
        })();
        let _ = stream.close(env);
        read_result
    })
}

pub(crate) fn write_bytes_to_saf_uri(app: &AndroidApp, uri: &str, data: &[u8]) -> Result<u64> {
    if !crate::saf::is_content_uri(uri) {
        return Err(anyhow!("expected a content:// URI, got {uri:?}"));
    }
    with_activity(app, |env, activity| {
        let ctx = activity_context(env, activity)?;
        let resolver = ctx.get_content_resolver(env).map_err(|e| clear_exception(env, e))?;
        let juri_str = JString::from_str(env, uri).map_err(|e| clear_exception(env, e))?;
        let juri = JUri::parse(env, &juri_str).map_err(|e| clear_exception(env, e))?;
        let mode = JString::from_str(env, "wt").map_err(|e| clear_exception(env, e))?;
        let stream = resolver
            .open_output_stream(env, &juri, &mode)
            .map_err(|e| clear_exception(env, e))?;
        if stream.is_null() {
            return Err(anyhow!("ContentResolver.openOutputStream returned null for {uri}"));
        }
        let write_result = (|| -> Result<u64> {
            let jbuf = env.byte_array_from_slice(data).map_err(|e| clear_exception(env, e))?;
            stream
                .write(env, &jbuf, 0, data.len() as jint)
                .map_err(|e| clear_exception(env, e))?;
            stream.flush(env).map_err(|e| clear_exception(env, e))?;
            Ok(data.len() as u64)
        })();
        let _ = stream.close(env);
        write_result
    })
}

// --- JNI native callbacks invoked from VerdantActivity.java ---

extern "system" fn native_on_ime_commit_text<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
) {
    unowned_env
        .with_env(|env| -> jni::errors::Result<()> {
            let text = if text.is_null() { String::new() } else { text.try_to_string(env)? };
            ImeQueue::global().push(ImeCommand::CommitText(text));
            Ok(())
        })
        .resolve::<LogErrorAndDefault>();
}

extern "system" fn native_on_ime_set_composing_text<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
    new_cursor_position: jint,
) {
    unowned_env
        .with_env(|env| -> jni::errors::Result<()> {
            let text = if text.is_null() { String::new() } else { text.try_to_string(env)? };
            ImeQueue::global().push(ImeCommand::SetComposingText {
                text,
                new_cursor_position,
            });
            Ok(())
        })
        .resolve::<LogErrorAndDefault>();
}

extern "system" fn native_on_ime_set_composing_region<'local>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    start: jint,
    end: jint,
) {
    ImeQueue::global().push(ImeCommand::SetComposingRegion { start, end });
}

extern "system" fn native_on_insets<'local>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
    keyboard: jint,
) {
    *COVERED.lock().unwrap() = (Some(CoveredEdges { left, top, right, bottom, keyboard }), true);
    SafState::global().wake();
}

extern "system" fn native_on_ime_finish_composing_text<'local>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
) {
    ImeQueue::global().push(ImeCommand::FinishComposingText);
}

extern "system" fn native_on_ime_delete_surrounding_text<'local>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    before_length: jint,
    after_length: jint,
) {
    ImeQueue::global().push(ImeCommand::DeleteSurroundingText {
        before_length,
        after_length,
    });
}

extern "system" fn native_on_ime_editor_action<'local>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    action_code: jint,
) {
    ImeQueue::global().push(ImeCommand::EditorAction(action_code));
}

extern "system" fn native_on_ime_key_event<'local>(
    _unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    action: jint,
    key_code: jint,
    meta_state: jint,
    unicode_char: jint,
) {
    ImeQueue::global().push(ImeCommand::KeyEvent {
        action: action as u32,
        key_code: key_code as u32,
        meta_state: meta_state as u32,
        unicode_char,
    });
}

extern "system" fn native_on_saf_document_picked<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    request_id: jlong,
    uris: JObjectArray<'local, JString<'local>>,
) {
    unowned_env
        .with_env(|env| -> jni::errors::Result<()> {
            let mut out = Vec::new();
            if !uris.is_null() {
                let len = uris.len(env)?;
                for idx in 0..len {
                    let item = uris.get_element(env, idx)?;
                    if !item.is_null() {
                        out.push(item.try_to_string(env)?);
                    }
                }
            }
            if let Some(sender) = SafState::global()
                .open_waiters
                .lock()
                .unwrap()
                .remove(&(request_id as u64))
            {
                let result = if out.is_empty() { Ok(None) } else { Ok(Some(out)) };
                let _ = sender.send(result);
                SafState::global().wake();
            }
            Ok(())
        })
        .resolve::<LogErrorAndDefault>();
}

extern "system" fn native_on_saf_document_created<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    request_id: jlong,
    uri: JString<'local>,
) {
    unowned_env
        .with_env(|env| -> jni::errors::Result<()> {
            let result = if uri.is_null() {
                None
            } else {
                Some(uri.try_to_string(env)?)
            };
            if let Some(sender) = SafState::global()
                .create_waiters
                .lock()
                .unwrap()
                .remove(&(request_id as u64))
            {
                let _ = sender.send(Ok(result));
                SafState::global().wake();
            }
            Ok(())
        })
        .resolve::<LogErrorAndDefault>();
}

extern "system" fn native_on_open_url<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    url: JString<'local>,
) {
    unowned_env
        .with_env(|env| -> jni::errors::Result<()> {
            if !url.is_null() {
                let url = url.try_to_string(env)?;
                if !url.is_empty() {
                    SafState::global().open_urls.lock().unwrap().push_back(url);
                    SafState::global().wake();
                }
            }
            Ok(())
        })
        .resolve::<LogErrorAndDefault>();
}
