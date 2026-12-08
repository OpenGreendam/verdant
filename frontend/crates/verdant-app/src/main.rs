#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(not(target_os = "android"))]
fn main() {
    verdant_app::run_desktop();
}

#[cfg(target_os = "android")]
fn main() {}
