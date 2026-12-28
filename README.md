<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/logo-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/branding/logo-light.png">
    <img alt="LEHA Snap Logo" src="assets/branding/logo-light.png" width="520">
  </picture>
</p>

<p align="center">
  <strong>Ultra-Lightweight Native Windows Screenshot, Window Snap, VI/EN OCR &amp; Frosted-Glass Annotation Studio</strong><br/>
  Version <strong>1.3.0</strong> &bull; Zero-Copy Instant Clipboard &bull; ClearType Sharp UI &bull; Silent Windows Service Mode &bull; EN/VI
</p>

---

## Interface Showcase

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

---

## Core Engineering Highlights

- **Instant Zero-Copy Clipboard Pipeline:** Quick Region (`Alt+F8`), Quick Window (`Alt+F7`), and Quick Fullscreen (`Alt+F6`) hide the overlay immediately and transfer selected pixels straight from DIBSection memory into `CF_DIB` without intermediate buffer copies or blocking animations.
- **Per-Monitor DPI v2 1:1 Sharpness & ClearType Typography:** Embedded `PerMonitorV2` application manifest, 4-surface hardware `BitBlt` compositor, `TextRenderingHintClearTypeGridFit` on opaque overlays, and `TextRenderingHintAntiAliasGridFit` on layered glass windows.
- **High-Accuracy Offline Vietnamese/English OCR (`Alt+O`):** Automatically upscales small text crops (`2x–3x`), inverts dark-mode UI regions, applies a 3×3 unsharp filter to preserve Vietnamese diacritics, and prioritizes the native Windows Vietnamese OCR engine (`vi-VN`/`vi`) with automatic local Tesseract (`vie+eng`) fallback and punctuation normalization.
- **Custom Frosted-Glass Tray Menu & Windows-Style Rounded Preferences:** Replaces legacy Win32 menus with a frameless rounded obsidian glass popup menu and a rounded layered Preferences window featuring Windows top-right controls, 9 customizable global hotkeys, 5 independent live size steppers, and 1-click `EN/VI` switching.
- **Silent Native Windows Background Service Mode:** Starts automatically with Windows (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), supports hiding the system tray icon cleanly (`Hide Tray Icon`) for a zero-clutter taskbar (re-launching `leha-snap.exe` wakes Preferences instantly), and includes a **HUD Notifications** toggle plus compact auto-dismissing scrolling status pills.

---

## Pro Capabilities

### Smart Hover Window Capture & Native Offline VI/EN OCR
![Hover Window Capture and Offline OCR](assets/screenshots/04-feature-hover-window-ocr.png)

### Batch Multi-Capture Paste All & Auto-Scrolling Full-Page Capture
![Batch Multi-Capture and Scrolling Full-Page](assets/screenshots/05-feature-batch-scrolling.png)

### Preferences Studio & Custom Frosted-Glass Tray Menu
![Preferences Studio and Custom Frosted-Glass Tray Menu](assets/screenshots/06-feature-settings-tray-pro.png)

### Always-on-Top Pinned Screenshots & 4x Pixel Magnifier + HEX Picker
![Pinned Screenshots and Pixel Magnifier](assets/screenshots/07-feature-pin-magnifier.png)

---

## Default Global Hotkeys (Exact Order, Fully Customizable)

| # | Action | Default Shortcut |
| :-: | :--- | :--- |
| 1 | Quick Region (Auto-Copy) | `Alt+F8` |
| 2 | Region + Floating Dock | `Ctrl+Alt+F8` |
| 3 | Quick Window (Auto-Copy) | `Alt+F7` |
| 4 | Window + Floating Dock | `Ctrl+Alt+F7` |
| 5 | Quick Fullscreen (Auto-Copy) | `Alt+F6` |
| 6 | Fullscreen + Floating Dock | `Ctrl+Alt+F6` |
| 7 | Full-Page Scrolling Capture | `Alt+F9` |
| 8 | Batch Capture & Paste All | `Alt+F10` |
| 9 | Quick OCR (Auto-Copy Text) | `Alt+O` |

### Overlay Shortcuts

| Action | Shortcut |
| :--- | :--- |
| Instant Copy Selection to Clipboard | `Enter`, `Ctrl+C`, or `Double-Click` |
| Save Selection as Lossless PNG | `Ctrl+S` |
| Pin Floating Preview on Screen | `Ctrl+P` |
| Adjust Active Tool Size (Font/Number/Stroke/Mosaic) | `Mouse Wheel` or `[`/`]` |
| Adjust Floating Dock Scale (`70%–160%`) | `Ctrl+Mouse Wheel` or `Ctrl+Plus/Minus` |
| Toggle Pixel Magnifier/Copy Pixel HEX | `M`/`Alt+C` |
| Undo/Redo Annotation | `Ctrl+Z`/`Ctrl+Y` |
| Cancel & Dismiss Overlay | `Esc` or `Right-Click` |

---

## Download & Install

Verify file integrity using `SHA256SUMS.txt`.

1. **Windows Installer (Recommended):** Download `LEHA-Snap-Setup-1.3.0.exe` from [GitHub Releases](https://github.com/leha-os/leha-snap/releases/latest) and run setup.
2. **Windows Portable:** Download `LEHA-Snap-1.3.0-portable.zip`, extract, and launch `leha-snap.exe`.
3. **Instant Offline Studio (Any OS):** Open `LEHA-Snap-Studio.html` directly in Edge, Chrome, or Firefox.

---

## Build from Source

### Windows (One-Click Automated Build)
Double-click **`BUILD-WINDOWS.bat`**. The script automatically handles spaced Windows usernames, runs `cargo test`, builds `leha-snap-1.3.0.exe`, packages the Portable ZIP and multi-DPI Inno Setup installer, and generates `dist\SHA256SUMS.txt`.

### Linux
```bash
chmod +x build-unix.sh
./build-unix.sh
```

---

## License & Copyright

Copyright © 2026 Le Ha.  
Licensed under the **Apache License 2.0**. See [LICENSE](LICENSE) and [NOTICE](NOTICE) for full terms.
