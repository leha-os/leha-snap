//! Platform abstraction layer for native OS capture, GDI+ rendering, OCR, clipboard, and windowing.

#[cfg(target_os = "windows")]
pub mod win32_ffi;

#[cfg(target_os = "windows")]
pub mod gdiplus;

#[cfg(target_os = "windows")]
pub mod win32_app;

#[cfg(not(target_os = "windows"))]
pub fn run_gui(_immediate_capture: bool, _open_settings: bool) -> Result<(), String> {
    eprintln!(
        "{} v{} ({})",
        crate::version::APP_NAME,
        crate::version::APP_VERSION,
        crate::version::APP_COPYRIGHT
    );
    eprintln!("Native Win32 desktop overlay is available on Windows builds.");
    eprintln!("On Linux/macOS, open LEHA-Snap-Studio.html in your browser or use CLI flags (--help).");
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn run_gui(immediate_capture: bool, open_settings: bool) -> Result<(), String> {
    win32_app::run(immediate_capture, open_settings)
}
