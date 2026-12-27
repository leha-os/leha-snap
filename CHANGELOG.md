# Changelog

All notable changes to **LEHA Snap** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [1.2.1] - 2026-12-27

### Fixed
- Made `updater::tests::detects_newer_github_release` (`src/updater.rs`) and `version::tests::parses_and_compares_semver` (`src/version.rs`) dynamically compute future semantic versions relative to `SemVer::current()`, fixing the unit test failure where the hardcoded `v1.2.0` fixture matched `APP_VERSION`.

## [1.2.0] - 2026-12-27

### Added
- **Smart Hover Window Capture (`Ctrl+Shift+W`) & Click-to-Snap:** Enumerates visible top-level desktop windows in Z-order using DWM extended frame bounds (`dwmapi.dll`), highlights the window currently under the mouse cursor with its title and exact pixel dimensions, and locks onto it with a single click.
- **Native Offline Windows OCR (`Ctrl+Shift+O` or Dock `OCR` button):** Extracts Unicode text from any selected region using built-in Windows 10/11 WinRT OCR (`Windows.Media.Ocr.OcrEngine`) on a background thread and automatically copies the recognized text to the clipboard with a frosted-glass HUD toast.
- **One-Click Current-Monitor Scrolling Capture (`Ctrl+Shift+L`):** Automatically targets the active monitor's full work area (excluding taskbar) without requiring manual drag selection first, and hides the compact scrolling HUD during each frame grab for spotless 1:1 full-page stitching.
- **Automatic Windows Startup Integration:** Enabled by default (`start_with_windows = true`) via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (dynamically loaded `advapi32.dll`) and Inno Setup startup task, controllable anytime in Settings.
- **macOS-Style Rounded Layered Settings Window & Bilingual `EN/VI` UI:** Upgraded Settings to a frameless `WS_EX_LAYERED` rounded obsidian glass window with soft drop shadow, macOS traffic-light close button, 8 customizable hotkeys, and 1-click `EN/VI` language switching across Tray, Settings, Floating Dock, Batch Pill, and HUD toasts.
- **Distinctive Original 4-Zone LEHA Floating Dock Layout:** Reorganized main dock into Smart Pro Tools (`OCR`, `Pin`, `Batch`, `Settings`), Callouts (`#1`, `Arrow`, `Text`, `Highlighter`), Shapes/Privacy (`Rect`, `Oval`, `Line`, `Pen`, `Mosaic`, `Move`), and History/Output (`Undo`, `Redo`, `Save`, `Copy CTA`, `Close`), with a left-aligned Size Stepper and right-aligned `EN/VI` pill in the style sub-capsule.
- **Retina Multi-DPI Inno Setup Installer Banners:** Redesigned high-contrast luxury Obsidian/Platinum/Champagne installer artwork rendered natively at `100%`, `150%`, `200%`, and `250%` DPI (`164x314` through `410x785`) so the setup wizard sidebar stays razor-sharp on high-DPI displays.

### Changed
- Standardized slash typography across all UI labels, tooltips, and documentation to remove spaces before and after `/` (e.g., `EN/VI`, `Enter/Ctrl+C`, `Undo/Redo`).

## [1.1.1] - 2026-12-27

### Fixed
- Fixed Rust borrow-checker error (`E0503`) in `DibSurface::blit_magnified_from` (`src/platform/win32_ffi.rs`) by reusing the local `dw` width variable while `self.pixel_slice_mut()` is mutably borrowed.
- Fixed Rust type-mismatch errors (`E0308`) in Settings and Tray backup error match arms (`src/platform/win32_app.rs`) where `show_message_box` returned `i32` opposite `show_hud_toast` returning `()`.
- Resolved `dead_code` warning on `PinWindowState.opacity` by displaying a live checkmark (`MF_CHECKED`) next to the active opacity level (`100%`, `80%`, `55%`) in the Pinned Screenshot right-click menu.

## [1.1.0] - 2026-12-27

### Added
- **Customizable Global Hotkeys & Modern GDI+ Settings Studio:** Live key-combo recording for all 6 global capture hotkeys (`Ctrl+Shift+A/Q/F/C/B/L` by default), live size steppers, toggle switches, reset defaults, and JSON backup/restore — applied instantly without restarting.
- **Live Adjustable UI & Annotation Sizes:** Independent sizing for Toolbar Scale (`70%–160%`), Text Font Size (`12–72px`), Auto-Number Badge Size (`10–42px`), Stroke Thickness (`1–20px`), and Mosaic Blur Block (`4–48px`) in Settings, on the floating sub-capsule stepper, and via Mouse Wheel (`Wheel` for active tool, `Ctrl+Wheel` for toolbar scale).
- **Quick Fullscreen + Floating Toolbar (`Ctrl+Shift+F`):** Captures the full display 1:1 and opens the frosted-glass floating toolbar docked cleanly inside the screen for instant annotation.
- **Instant Fullscreen + Auto-Copy (`Ctrl+Shift+C`):** 1-keystroke native 1:1 fullscreen capture straight to clipboard with a sleek click-through macOS glass HUD toast.
- **Quick Region + Instant Auto-Copy (`Ctrl+Shift+Q`):** Drag and release to immediately copy the selected region to clipboard with zero extra clicks.
- **Batch Multi-Capture & Paste All (`Ctrl+Shift+B`):** Floating draggable glass Batch Pill that collects unlimited Region, Fullscreen, Edited, and Scrolling shots and automatically syncs the clipboard for single-paste batching — switchable with 1 click between **Multi-Files (`CF_HDROP`)** for Zalo/Telegram/Discord/Gmail/Explorer and **Combined Vertical Strip (`CF_DIB`)** for Word/Paint/single-image targets.
- **Auto-Scrolling Full-Page Capture (`Ctrl+Shift+L`):** 2-phase settled wheel scrolling (`SendInput`) paired with a pure-Rust pixel-accurate overlap stitcher (`ScrollingStitcher`) that ignores sticky headers/footers and outputs a razor-sharp 1:1 full-page capture.
- **Always-on-Top Pinned Floating Screenshots (`Ctrl+P`/Pin icon):** Frameless floating pins with drag, mouse-wheel zoom (`35%–250%`), opacity levels, and copy/save/batch context menu.
- **Live Pixel Magnifier Loupe & HEX Color Picker:** Real-time zoomed pixel grid with crosshair, `(X, Y)` coordinates, live color swatch, and `Alt+C` HEX copy (`M` to toggle).

## [1.0.7] - 2026-12-27

### Added
- Embedded Windows Per-Monitor DPI v2 XML Application Manifest, 120 FPS hardware double-buffered `DibSurface` pipeline, live macOS frosted-glass blur via dynamic `gdiplus.dll`, smooth animations, and per-pixel layered glass splash screen.

## [1.0.6] - 2026-12-27
- Fixed Rust borrow-checker error (`E0502`) in `OverlaySession::rebuild_frame`.

## [1.0.5] - 2026-12-27
- Added Per-Monitor DPI scaling, native Segoe UI Unicode rendering, vector toolbar icons, and 8-handle selection resizing.

## [1.0.4] - 2026-12-27
- Separated Windows PowerShell release builder into `scripts/build-windows.ps1`.

## [1.0.3] - 2026-12-27
- Replaced NTFS junctions with physically space-free toolchain & MinGW mirroring in Windows build automation.

## [1.0.2] - 2026-12-27
- Resolved unused-field warnings and added `-I .` to GNU `windres` invocations.

## [1.0.1] - 2026-12-27
- Redesigned **LEHA Snap** brand identity (Obsidian Carbon, Brushed Platinum, Champagne Gold 6-blade optical aperture) and switched WinHTTP to dynamic runtime loading.

## [1.0.0] - 2026-12-27
- Initial release of **LEHA Snap**.
