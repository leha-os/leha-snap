<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/logo-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/branding/logo-light.png">
    <img alt="LEHA Snap Logo" src="assets/branding/logo-light.png" width="520">
  </picture>
</p>

<p align="center">
  <strong>120 FPS Frosted-Glass Native Rust Screenshot, Window Snap &amp; OCR Studio</strong><br/>
  Version <strong>1.2.1</strong> &bull; Per-Monitor DPI v2 1:1 Sharpness &bull; Hover Window Capture &bull; Native Offline OCR &bull; EN/VI
</p>

---

## Screenshots

### Hero Showcase — Dark

![LEHA Snap Hero Showcase Dark](assets/screenshots/01-hero-showcase-dark.png)

### Hero Showcase — Light

![LEHA Snap Hero Showcase Light](assets/screenshots/02-hero-showcase-light.png)

### Toolbar Anatomy — Floating Dock

![LEHA Snap Toolbar Anatomy](assets/screenshots/03-toolbar-anatomy-pro.png)

### Hover Window Capture & OCR

![LEHA Snap Hover Window Capture and OCR](assets/screenshots/04-feature-hover-window-ocr.png)

### Batch Capture & Scrolling Capture

![LEHA Snap Batch and Scrolling Capture](assets/screenshots/05-feature-batch-scrolling.png)

### LEHA Rounded Settings

![LEHA Rounded Settings](assets/screenshots/06-feature-settings.png)

### Pin & Magnifier

![LEHA Snap Pin and Magnifier](assets/screenshots/07-feature-pin-magnifier.png)

---

## Key Features

- **1:1 Native Physical-Pixel Sharpness & 120 FPS Frosted-Glass UI:** Embedded Per-Monitor DPI v2 manifest (`PerMonitorV2`), persistent hardware double-buffered `DibSurface` pipeline, live 2x-downsampled LEHA frosted-glass blur, anti-aliased GDI+ LEHA vector icons, and smooth animations.
- **Distinctive Original 4-Zone LEHA Floating Dock:** Ergonomic original layout organizing Smart Pro Tools (`OCR`, `Pin`, `Batch`, `Settings`), Callouts (`#1`, `Arrow`, `Text`, `Highlighter`), Shapes/Privacy (`Rect`, `Oval`, `Line`, `Pen`, `Mosaic`, `Move`), and History/Output (`Undo`, `Redo`, `Save`, `Copy CTA`, `Close`), paired with a floating Style Sub-Capsule featuring a left-aligned Size Stepper, 7 jewel swatches, and a 1-click `EN/VI` language switcher.
- **Smart Hover Window Capture (`Ctrl+Shift+W`) & Click-to-Snap:** Enumerates visible desktop windows in exact Z-order via DWM extended frame bounds (`dwmapi.dll`), highlights the window under your cursor in real time with its title and exact pixel dimensions, and captures it cleanly with a single click.
- **Native Offline OCR (`Ctrl+Shift+O` or Dock `OCR`):** Recognizes text inside any selected region using built-in Windows 10/11 OCR (`Windows.Media.Ocr.OcrEngine`) in a background worker thread and automatically copies Unicode text directly to your clipboard.
- **One-Key Full-Page Scrolling Capture (`Ctrl+Shift+L`):** Automatically targets the current monitor's work area (excluding the taskbar), scrolls smoothly in 2-phase settled steps, and stitches a crisp 1:1 full-page image.
- **Batch Multi-Capture & Paste All (`Ctrl+Shift+B`):** Floating glass Batch Pill accumulates Region, Window, Fullscreen, Edited, or Scrolling shots and syncs the clipboard so a single `Ctrl+V` pastes everything — switchable between `Files` (`CF_HDROP`) and `Strip` (`CF_DIB`).
- **LEHA Rounded Settings Window (`EN/VI`):** Frameless layered rounded glass preferences window with LEHA window-control close button, 8 customizable global hotkeys, 5 independent live size steppers (`Toolbar`, `Text`, `Auto-Number`, `Stroke`, `Mosaic`), and **Start with Windows** enabled by default (`HKCU\...\Run`).
- **Multi-DPI Windows Installer:** Bundles native `100%`, `150%`, `200%`, and `250%` DPI wizard banners so the installer sidebar renders razor-sharp on 2K/3K/4K displays.

---

## Default Global Hotkeys (All Customizable)

| Action | Default Shortcut |
| :--- | :--- |
| Region/Window Capture + Floating Dock | `Ctrl+Shift+A` |
| Quick Region Capture + Instant Auto-Copy | `Ctrl+Shift+Q` |
| Window Under Mouse Capture | `Ctrl+Shift+W` |
| Fullscreen Capture + Floating Dock | `Ctrl+Shift+F` |
| Instant Fullscreen Capture + Auto-Copy | `Ctrl+Shift+C` |
| OCR Region + Auto-Copy Text | `Ctrl+Shift+O` |
| Toggle Batch Multi-Capture & Paste All | `Ctrl+Shift+B` |
| Scrolling Full-Page Capture (Current Screen) | `Ctrl+Shift+L` |

### Overlay Shortcuts

| Action | Shortcut |
| :--- | :--- |
| Copy Selection to Clipboard | `Enter`, `Ctrl+C`, or `Double-Click` |
| Save Selection as Lossless PNG | `Ctrl+S` |
| Pin Floating Screenshot on Screen | `Ctrl+P` |
| Adjust Active Tool Size (Text/Number/Stroke/Blur) | `Mouse Wheel` or `[`/`]` |
| Adjust Floating Dock Scale (`70%–160%`) | `Ctrl+Mouse Wheel` or `Ctrl+Plus/Minus` |
| Toggle Pixel Magnifier/Copy HEX Color | `M`/`Alt+C` |
| Undo/Redo Annotation | `Ctrl+Z`/`Ctrl+Y` |
| Cancel & Close Overlay | `Esc` or `Right-Click` |

---

## Download & Install

> Verify file integrity using `SHA256SUMS.txt`.

1. **Windows Installer (Recommended):** Download `LEHA-Snap-Setup-1.2.1.exe` from [GitHub Releases](https://github.com/leha-os/leha-snap/releases/latest) and run the installer.
2. **Windows Portable:** Download `LEHA-Snap-1.2.1-portable.zip`, extract, and launch `leha-snap.exe`.
3. **Instant Offline Studio (Any OS):** Double-click `LEHA-Snap-Studio.html` to open directly in Edge, Chrome, or Firefox.

---

## How to Build from Source

### Windows (One-Click Automated Build)
Double-click **`BUILD-WINDOWS.bat`**. The script automatically handles spaced usernames, runs `cargo test`, builds `leha-snap-1.2.1.exe`, packages the Portable ZIP & Inno Setup EXE, and writes `dist\SHA256SUMS.txt`.

### Linux/macOS
```bash
chmod +x build-unix.sh
./build-unix.sh
```

---

## License & Copyright

Copyright © 2026 Le Ha.  
Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE) and [NOTICE](NOTICE) for full terms.
