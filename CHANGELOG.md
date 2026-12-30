# Changelog

All notable changes to **LEHA Snap** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [1.3.4] - 2026-12-30

### Fixed
- **Razor-Sharp Native ClearType Typography (`src/platform/win32_ffi.rs`, `src/platform/gdiplus.rs`, `src/platform/win32_app.rs`):** Replaced legacy GDI+ `DrawString` and the unsupported `Segoe UI Variable Text` optical master with native Win32 `CreateFontW("Segoe UI", CLEARTYPE_QUALITY)` + `DrawTextW` (`DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX`) paired with alpha-preserving `with_layered_cleartype_text` on opaque obsidian cards (`alpha = 255`), eliminating soft/thin glyphs and background text bleed-through in Settings, Tray Menu, HUD Toasts, Batch Pill, Scroll HUD, and Overlay.
- **Zero-Clipping HUD Toast Layout:** Expanded HUD toast geometry (`416x64` at 1x DPI) with single-line vertical centering and automatic ellipsis truncation so long OCR/status messages never wrap onto a clipped second line.
- **1-Click Vietnamese OCR Onboarding & Direct Installer Fallback:** Automatically prompts once on first `Alt+O` if Tesseract 5 + `tessdata_best/vie.traineddata` is not yet installed (preventing silent `[en-US]` garbled Vietnamese output), and adds a direct official UB-Mannheim GitHub installer fallback to `INSTALL-VI-OCR.bat` / `launch_vi_ocr_installer` if `winget` is unavailable.

## [1.3.3] - 2026-12-30

### Fixed
- **Pixel-Perfect Continuous Full-Page Stitching (`src/canvas.rs`):** Upgraded `ScrollingStitcher` with:
  - **Interior Safe Cut Line (`cut_y = sy2 - safe_bot`):** Every scroll step appends strictly from `[cut_y - dy .. cut_y]` inside the pristine middle of the viewport so floating bottom buttons, shadows, and tooltips never repeat down the stitched page (they appear once at the true bottom on `finalize()`).
  - **Dominant Contiguous Viewport Detection (`detect_dominant_scroll_viewport`):** Finds the largest active horizontal/vertical band (`>= 22%` of peak activity) so stray sidebar hover highlights or clock updates never cause fixed left/right sidebars to be duplicated.
  - **Exhaustive 1-Pixel 1D Row-Fingerprint Sweep + Seam Continuity Verification:** Evaluates every single integer scroll delta `dy` (step `1px`, zero coarse skipping) via 16-bin luminance+edge row fingerprints, then verifies the top 12 candidates with dense 2D RGB/edge matching and 4-row seam continuity at `cut_y`.
- **DWM-Excluded Scroll HUD & Adaptive Smooth-Scroll Settle (`src/platform/win32_ffi.rs`, `src/platform/win32_app.rs`):** Applies `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` to the scroll HUD so it never ghosts into captured frames, settles cursor position before Frame 0, and uses an adaptive wheel step (`-120` to `-360`, starting at `-240`) with `420ms` inertia settle for `>55%` frame overlap across all DPI settings.

## [1.3.2] - 2026-12-30

### Fixed
- **High-Accuracy Vietnamese OCR (`src/platform/win32_ffi.rs`):** Windows built-in `Windows.Media.Ocr` does not ship a Vietnamese (`vi-VN`) recognizer pack, causing Vietnamese diacritics to be mangled by the English recognizer. Upgraded `run_windows_native_ocr` to invoke **Tesseract 5 LSTM (`vie+eng`, `--oem 1 --psm 6 --dpi 300`)** directly from Rust using the high-accuracy `tessdata_best` Vietnamese model and reading UTF-8 output files directly (eliminating PowerShell console codepage mojibake).
- **Diacritic-Safe Image Preprocessing (`preprocess_image_for_ocr`):** Tuned contrast (`1.16`) and gentle 3x3 unsharp sharpening (`1/3`) with `32px` padding so Vietnamese stacked tone marks remain crisp and distinct.

### Added
- **1-Click Vietnamese OCR Auto-Setup (`INSTALL-VI-OCR.bat`, `scripts/install-vi-ocr.ps1`, and Settings `Install VI OCR...` button):** Automatically installs Tesseract 5 via `winget` (if missing), downloads official `tessdata_best/vie.traineddata` and `eng.traineddata` into `%LOCALAPPDATA%\LEHA-Snap\ocr\tessdata`, and shows live `VI OCR: Ready` status in Settings.

## [1.3.1] - 2026-12-29

### Fixed
- **Seamless Full-Page Scrolling Stitcher (`src/canvas.rs`):** Rebuilt `ScrollingStitcher` with automatic active-viewport detection `(sx1, sy1, sx2, sy2)` so fixed left/right sidebars, browser chrome, and sticky headers are excluded from matching and extended cleanly via per-column median background fill instead of duplicating vertically.
- **Zero Duplicated Sections & Accurate End-of-Page Detection (`src/canvas.rs`):** Replaced naive fixed-strip SAD matching with edge-weighted full-overlap matching (70% edge/text gradient SAD + 30% pixel SAD + exact-match ratio) competing directly against `dy == 0`, eliminating duplicate table/section appends on white web dashboards.
- **Pointer-Targeted Settled Scrolling (`src/platform/win32_app.rs`):** Targets the user's active mouse pointer (with automatic center fallback if parked over a static sidebar), increases browser smooth-scroll settle delay to `380ms`, and expands max capture frames to `36`.

## [1.3.0] - 2026-12-28

### Added
- **Zero-Copy Instant Clipboard Transfer (`DibSurface::copy_rect_directly_to_clipboard`):** Quick Region (`Alt+F8`), Quick Window (`Alt+F7`), Quick Fullscreen (`Alt+F6`), and overlay `Enter`/`Ctrl+C` hide the overlay immediately and transfer pixels straight from DIB memory to `CF_DIB` with zero intermediate heap allocation or blocking animation delay.
- **Quick Window (Auto-Copy) Mode (`Alt+F7`) + Exact 9 Ordered Hotkeys:** Standardized default shortcuts in exact workflow order (`Alt+F8`, `Ctrl+Alt+F8`, `Alt+F7`, `Ctrl+Alt+F7`, `Alt+F6`, `Ctrl+Alt+F6`, `Alt+F9`, `Alt+F10`, `Alt+O`), all fully customizable.
- **Custom Rounded Frosted-Glass Tray Context Menu (`LEHASnapTrayMenu`):** Replaced the legacy Win32 popup menu with a frameless layered obsidian glass menu matching the LEHA Snap executive design language, complete with live hover pills, right-aligned shortcut badges, and quick toggles.
- **Silent Windows Background Service Mode (`hide_tray_icon` + `start_with_windows`):** Allows LEHA Snap to launch automatically with Windows and run invisibly without a tray icon; re-launching `leha-snap.exe` (or passing `--settings`/`--show-tray`) immediately wakes the Preferences window via `WM_OPEN_SETTINGS`.
- **High-Accuracy Pre-Processed Vietnamese/English Offline OCR (`Alt+O`):** Added `preprocess_image_for_ocr` (`2x–3x` bilinear upscale, dark-mode auto-inversion, 3×3 unsharp diacritic sharpening, 28px padding), prioritized Windows `vi-VN`/`vi` WinRT OCR with automatic Tesseract `vie+eng` fallback, cleaned punctuation spacing, and added a 1-click **VI OCR Pack** shortcut in Preferences.
- **Compact Auto-Dismissing Scrolling HUD & Notification Toggle (`show_notifications`):** Shrunk the full-page scrolling indicator, added a smooth 3.2-second auto-dismiss fade after completion, and added a global **HUD Notifications** toggle for completely silent operation.
- **Full 8-Image Original v1.3.0 GitHub Showcase Suite:** Updated `assets/screenshots/` and `README.md` with brand-new original high-resolution visuals showcasing Dark/Light modes, the 4-zone dock anatomy, Hover Window + VI/EN OCR, Batch + Scrolling, Windows-style Preferences + Custom Frosted-Glass Tray Menu, and Pin + 4x Pixel Magnifier.

### Changed
- **Crisp ClearType & Grid-Fitted Typography (`src/platform/gdiplus.rs`):** Switched opaque overlay rendering to `TextRenderingHintClearTypeGridFit` (`5`), layered glass windows to `TextRenderingHintAntiAliasGridFit` (`3`), preferred `Segoe UI Variable Text`, and snapped layout coordinates to whole pixels.
- **Windows-Style Right-Aligned Preferences Header:** Removed the 3 left-side circles in Preferences, placing the LEHA Snap emblem + title on the left and the `EN/VI` switcher + rounded Windows Close button on the top-right.
- Standardized all English and Vietnamese UI terminology into concise, professional technical software copy with zero spaces around `/`.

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
