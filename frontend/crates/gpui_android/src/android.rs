mod dispatcher;
mod jni_bridge;
mod platform;
mod window;

pub use android_activity::AndroidApp;
pub use platform::AndroidPlatform;

use std::{path::PathBuf, rc::Rc};

/// Creates the GPUI application for the activity passed to `android_main`.
///
/// Call it on the `android_main` thread: that thread becomes GPUI's main thread and
/// `Application::run` drives the activity's event loop until it is destroyed.
pub fn application(app: AndroidApp, default_font: &str) -> gpui::Application {
    gpui::Application::with_platform(Rc::new(AndroidPlatform::new(app, default_font)))
}

/// Returns the app-private files directory (`internal_data_path` or `Context.getFilesDir()`).
pub fn app_files_dir(app: &AndroidApp) -> Option<PathBuf> {
    jni_bridge::app_files_dir(app)
}

/// Returns the app-private cache directory (`Context.getCacheDir()`).
pub fn app_cache_dir(app: &AndroidApp) -> Option<PathBuf> {
    jni_bridge::app_cache_dir(app)
}

/// Returns the directory containing unpacked native shared libraries
/// (`ApplicationInfo.nativeLibraryDir`).
pub fn native_lib_dir(app: &AndroidApp) -> Option<PathBuf> {
    jni_bridge::native_lib_dir(app)
}

/// Toggles `WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON` for the activity window.
pub fn set_keep_screen_on(app: &AndroidApp, keep_on: bool) {
    jni_bridge::set_keep_screen_on(app, keep_on);
}

/// The names of the files in a directory of the APK's `assets`.
pub fn asset_names(app: &AndroidApp, directory: &str) -> std::io::Result<Vec<String>> {
    let path = std::ffi::CString::new(directory)?;
    let directory = app.asset_manager().open_dir(&path).ok_or(std::io::ErrorKind::NotFound)?;
    Ok(directory.filter_map(|name| name.into_string().ok()).collect())
}

/// Writes one file of the APK's `assets` to `destination`.
pub fn copy_asset(app: &AndroidApp, asset: &str, destination: &std::path::Path) -> std::io::Result<()> {
    let path = std::ffi::CString::new(asset)?;
    let mut asset = app.asset_manager().open(&path).ok_or(std::io::ErrorKind::NotFound)?;
    let mut file = std::fs::File::create(destination)?;
    std::io::copy(&mut asset, &mut file)?;
    file.sync_all()
}
