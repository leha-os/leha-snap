//! Native Windows desktop runtime for LEHA Snap v1.3.4:
//! - Instant Zero-Copy Quick Clipboard Capture (Region, Window, Fullscreen)
//! - 9 Ordered Customizable Global Hotkeys (Alt+F8/F7/F6/F9/F10/O, Ctrl+Alt+F8/F7/F6)
//! - ClearTypeGridFit & AntiAliasGridFit Crisp Typography
//! - Custom Rounded Frosted-Glass Tray Context Menu & Windows-Control Layered Settings Window (EN/VI)
//! - Silent Background Windows Service Mode (Start with Windows + Optional Hide Tray Icon)
//! - High-Accuracy Pre-Processed Vietnamese/English Offline OCR -> Auto-Copy Text
//! - Compact Auto-Dismissing Full-Page Scrolling HUD + Notification Toggle
//! - Batch Multi-Capture & Paste All (Files/Strip), Always-on-Top Pins & 4x Pixel Magnifier

use std::cell::RefCell;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::Mutex;

use crate::annotations::{Annotation, AnnotationStack, Color, Point, Rect, ToolKind, PALETTE};
use crate::canvas::{stitch_vertical_composite, BgraBuffer, ScrollStepOutcome, ScrollingStitcher};
use crate::config::{
    vk_to_name, AppConfig, HotkeySpec, HK_MOD_ALT, HK_MOD_CONTROL, HK_MOD_SHIFT, HK_MOD_WIN,
};
use crate::i18n::{tr, UiLang};
use crate::png_encoder::save_bgra_as_png;
use crate::updater::{check_for_updates, UpdateStatus};
use crate::version::{APP_COPYRIGHT, APP_LICENSE, APP_NAME, APP_VERSION, RELEASES_PAGE_URL};

use super::gdiplus::GdiPlus;
use super::win32_ffi::*;

const WM_TRAYICON: UINT = WM_USER + 1;
const WM_OCR_COMPLETE: UINT = WM_USER + 2;
const WM_OPEN_SETTINGS: UINT = WM_USER + 3;

// 9 Global Hotkey IDs (exact requested order)
const HK_ID_REGION_QUICK: i32 = 1;
const HK_ID_REGION_EDIT: i32 = 2;
const HK_ID_WINDOW_QUICK: i32 = 3;
const HK_ID_WINDOW_EDIT: i32 = 4;
const HK_ID_FULL_QUICK: i32 = 5;
const HK_ID_FULL_EDIT: i32 = 6;
const HK_ID_SCROLL_CAPTURE: i32 = 7;
const HK_ID_BATCH_TOGGLE: i32 = 8;
const HK_ID_OCR_REGION: i32 = 9;

// Timer IDs
const SPLASH_ANIM_TIMER_ID: usize = 101;
const OVERLAY_ANIM_TIMER_ID: usize = 102;
const HUD_ANIM_TIMER_ID: usize = 103;
const SCROLL_STEP_TIMER_ID: usize = 104;
const SCROLL_AUTOHIDE_TIMER_ID: usize = 105;

// Custom Tray Menu Action IDs
const TM_REGION_QUICK: usize = 1001;
const TM_REGION_EDIT: usize = 1002;
const TM_WINDOW_QUICK: usize = 1003;
const TM_WINDOW_EDIT: usize = 1004;
const TM_FULL_QUICK: usize = 1005;
const TM_FULL_EDIT: usize = 1006;
const TM_SCROLL_CAPTURE: usize = 1007;
const TM_BATCH_TOGGLE: usize = 1008;
const TM_OCR_REGION: usize = 1009;
const TM_SETTINGS: usize = 1010;
const TM_DARK_TOOLBAR: usize = 1011;
const TM_NOTIFS: usize = 1012;
const TM_HIDE_TRAY: usize = 1013;
const TM_TOGGLE_LANG: usize = 1014;
const TM_BACKUP: usize = 1015;
const TM_RESTORE: usize = 1016;
const TM_UPDATES: usize = 1017;
const TM_ABOUT: usize = 1018;
const TM_EXIT: usize = 1019;

// Pin Window Context Menu IDs
const PIN_CMD_COPY: usize = 2001;
const PIN_CMD_SAVE: usize = 2002;
const PIN_CMD_BATCH: usize = 2003;
const PIN_CMD_OCR: usize = 2004;
const PIN_CMD_OP_100: usize = 2005;
const PIN_CMD_OP_80: usize = 2006;
const PIN_CMD_OP_55: usize = 2007;
const PIN_CMD_CLOSE: usize = 2008;

const BTN_COUNT: usize = 19;

const TOOL_TIP_KEYS: [&str; BTN_COUNT] = [
    "tip_move",
    "tip_pen",
    "tip_line",
    "tip_arrow",
    "tip_rect",
    "tip_oval",
    "tip_highlight",
    "tip_text",
    "tip_number",
    "tip_mosaic",
    "tip_undo",
    "tip_redo",
    "tip_copy",
    "tip_save",
    "tip_close",
    "tip_pin",
    "tip_batch",
    "tip_settings",
    "tip_ocr",
];

static OCR_MAILBOX: Mutex<Option<Result<OcrOutput, String>>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptureMode {
    QuickRegionCopy,
    RegionEdit,
    QuickWindowCopy,
    WindowEdit,
    FullscreenEdit,
    OcrRegion,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResizeHandle {
    TopLeft,
    Top,
    TopRight,
    Left,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    Selecting,
    ResizingSelection { handle: ResizeHandle },
    MovingSelection { last: Point },
    Drawing { start: Point },
    MovingAnnotation { index: usize, last: Point },
}

/// Original LEHA Snap 4-Zone Executive Floating Dock Layout.
#[derive(Clone, Copy)]
struct ToolbarLayout {
    main_capsule: Rect,
    sub_capsule: Rect,
    btn_rects: [Rect; BTN_COUNT],
    sep_xs: [i32; 4],
    size_minus: Rect,
    size_label: Rect,
    size_plus: Rect,
    swatch_start_x: i32,
    swatch_step: i32,
    swatch_r: i32,
    lang_pill: Rect,
    sub_cy: i32,
    tip_rect: Rect,
    radius_main: f32,
    radius_sub: f32,
    ui_scale: f32,
}

impl ToolbarLayout {
    fn compute(
        sel_raw: Rect,
        screen_w: i32,
        screen_h: i32,
        ui_scale: f32,
        toolbar_pct: u32,
        slide_offset_y: i32,
    ) -> Option<Self> {
        let sel = sel_raw.normalized();
        if sel.width() < 12 || sel.height() < 12 {
            return None;
        }
        let user_mult = (toolbar_pct.clamp(70, 160) as f32) / 100.0;
        let desired_s = ui_scale * user_mult;
        let max_w = (screen_w - 28).max(460);
        let base_w_at_1x = 836.0_f32;
        let eff_s = desired_s.min((max_w as f32) / base_w_at_1x).max(0.68);
        let sc = |v: f32| -> i32 { (v * eff_s).round().max(1.0) as i32 };

        let pad_x = sc(10.0);
        let pad_y = sc(7.0);
        let btn_w = sc(37.0);
        let btn_h = sc(35.0);
        let btn_gap = sc(4.0);
        let sep_gap = sc(12.0);

        let order: [usize; BTN_COUNT] = [
            18, 15, 16, 17,
            8, 3, 7, 6,
            4, 5, 2, 1, 9, 0,
            10, 11,
            13, 12, 14,
        ];

        let mut cursor_x = pad_x;
        let mut rel_xs = [0i32; BTN_COUNT];
        let mut rel_seps = [0i32; 4];
        let mut sep_idx = 0usize;

        for (slot, &btn_id) in order.iter().enumerate() {
            rel_xs[btn_id] = cursor_x;
            cursor_x += btn_w;
            if slot == 3 || slot == 7 || slot == 13 || slot == 15 {
                rel_seps[sep_idx] = cursor_x + sep_gap / 2;
                sep_idx += 1;
                cursor_x += sep_gap;
            } else if slot + 1 < BTN_COUNT {
                cursor_x += btn_gap;
            }
        }
        let main_w = cursor_x + pad_x;
        let main_h = pad_y * 2 + btn_h;

        let sub_h = sc(38.0);
        let stack_gap = sc(7.0);
        let total_h = main_h + stack_gap + sub_h;
        let margin = sc(12.0);

        let mut x1 = (sel.x2 - main_w).clamp(12, (screen_w - main_w - 12).max(12));
        if sel.width() >= screen_w - 40 {
            x1 = ((screen_w - main_w) / 2).max(12);
        } else if x1 + main_w > screen_w - 12 {
            x1 = 12;
        }

        let mut main_y1 = sel.y2 + margin;
        let mut sub_y1 = main_y1 + main_h + stack_gap;
        if sub_y1 + sub_h > screen_h - 12 {
            let above_sub_y1 = sel.y1 - margin - sub_h;
            let above_main_y1 = above_sub_y1 - stack_gap - main_h;
            if above_main_y1 >= 12 {
                main_y1 = above_main_y1;
                sub_y1 = above_sub_y1;
            } else {
                main_y1 = (sel.y2 - margin - total_h).clamp(12, (screen_h - total_h - 12).max(12));
                sub_y1 = main_y1 + main_h + stack_gap;
            }
        }

        main_y1 += slide_offset_y;
        sub_y1 += slide_offset_y;

        let main_capsule = Rect { x1, y1: main_y1, x2: x1 + main_w, y2: main_y1 + main_h };
        let sub_capsule = Rect { x1, y1: sub_y1, x2: x1 + main_w, y2: sub_y1 + sub_h };

        let mut btn_rects = [Rect { x1: 0, y1: 0, x2: 0, y2: 0 }; BTN_COUNT];
        for i in 0..BTN_COUNT {
            let bx = x1 + rel_xs[i];
            btn_rects[i] = Rect { x1: bx, y1: main_y1 + pad_y, x2: bx + btn_w, y2: main_y1 + pad_y + btn_h };
        }
        let sep_xs = [
            x1 + rel_seps[0],
            x1 + rel_seps[1],
            x1 + rel_seps[2],
            x1 + rel_seps[3],
        ];

        let sub_cy = sub_y1 + sub_h / 2;
        let step_btn_w = sc(24.0);
        let step_btn_h = sc(24.0);
        let step_lbl_w = sc(78.0);
        let step_y1 = sub_cy - step_btn_h / 2;
        let size_minus = Rect { x1: x1 + pad_x, y1: step_y1, x2: x1 + pad_x + step_btn_w, y2: step_y1 + step_btn_h };
        let size_label = Rect { x1: size_minus.x2 + sc(3.0), y1: step_y1, x2: size_minus.x2 + sc(3.0) + step_lbl_w, y2: step_y1 + step_btn_h };
        let size_plus = Rect { x1: size_label.x2 + sc(3.0), y1: step_y1, x2: size_label.x2 + sc(3.0) + step_btn_w, y2: step_y1 + step_btn_h };

        let swatch_r = sc(9.0);
        let swatch_step = sc(26.0);
        let swatch_start_x = size_plus.x2 + sc(20.0) + swatch_r;

        let lang_w = sc(52.0);
        let lang_h = sc(24.0);
        let lang_pill = Rect { x1: sub_capsule.x2 - pad_x - lang_w, y1: sub_cy - lang_h / 2, x2: sub_capsule.x2 - pad_x, y2: sub_cy + lang_h / 2 };

        let tip_x1 = swatch_start_x + (PALETTE.len() as i32) * swatch_step + sc(8.0);
        let tip_rect = Rect { x1: tip_x1, y1: sub_y1 + sc(4.0), x2: lang_pill.x1 - sc(8.0), y2: sub_capsule.y2 - sc(4.0) };

        Some(Self {
            main_capsule,
            sub_capsule,
            btn_rects,
            sep_xs,
            size_minus,
            size_label,
            size_plus,
            swatch_start_x,
            swatch_step,
            swatch_r,
            lang_pill,
            sub_cy,
            tip_rect,
            radius_main: (15.0 * eff_s).max(10.0),
            radius_sub: (12.0 * eff_s).max(9.0),
            ui_scale: eff_s,
        })
    }

    fn contains(&self, x: i32, y: i32) -> bool {
        self.main_capsule.contains(x, y) || self.sub_capsule.contains(x, y)
    }
}

struct SplashState {
    hwnd: HWND,
    x: i32,
    y: i32,
    surface: DibSurface,
    start_ms: u64,
}

struct HudToastState {
    hwnd: HWND,
    x: i32,
    y: i32,
    surface: DibSurface,
    start_ms: u64,
    hold_ms: u64,
}

struct TrayMenuItem {
    cmd_id: usize, // 0 = separator
    label: String,
    hotkey: String,
    checked: bool,
    danger: bool,
    rect: Rect,
}

struct TrayMenuState {
    hwnd: HWND,
    x: i32,
    y: i32,
    total_w: i32,
    total_h: i32,
    pad: i32,
    surface: DibSurface,
    items: Vec<TrayMenuItem>,
    hovered_idx: Option<usize>,
}

struct BatchItem {
    path: PathBuf,
    image: BgraBuffer,
}

struct BatchState {
    hwnd: HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    surface: DibSurface,
    dir: PathBuf,
    items: Vec<BatchItem>,
    dragging: bool,
    drag_offset: Point,
    btn_rects: [Rect; 6],
}

struct PinWindowState {
    hwnd: HWND,
    x: i32,
    y: i32,
    zoom: f32,
    opacity: u8,
    image: BgraBuffer,
    surface: DibSurface,
    dragging: bool,
    drag_offset: Point,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScrollPhase {
    WaitingFirstCapture,
    NeedScroll,
    WaitingSettle,
    DonePreview,
}

struct ScrollSession {
    hud_hwnd: HWND,
    hud_x: i32,
    hud_y: i32,
    hud_surface: DibSurface,
    cap_x: i32,
    cap_y: i32,
    cap_w: u32,
    cap_h: u32,
    wheel_x: i32,
    wheel_y: i32,
    wheel_delta: i32,
    hud_excluded: bool,
    retried_center: bool,
    phase: ScrollPhase,
    same_count: u32,
    done_start_ms: Option<u64>,
    stitcher: Option<ScrollingStitcher>,
    result_img: Option<BgraBuffer>,
    btn_stop_or_save: Rect,
    btn_pin_or_copy: Rect,
    btn_close: Rect,
}

/// Rounded Layered Glass Settings Window with Windows-style right-aligned controls & 9 Hotkeys.
struct SettingsWindowState {
    hwnd: HWND,
    x: i32,
    y: i32,
    total_w: i32,
    total_h: i32,
    pad: i32,
    surface: DibSurface,
    draft: AppConfig,
    recording_slot: Option<usize>, // 0..9
    dragging: bool,
    drag_offset: Point,
    btn_close: Rect,
    btn_lang: Rect,
    hk_rects: [Rect; 9],
    minus_rects: [Rect; 5],
    plus_rects: [Rect; 5],
    toggle_rects: [Rect; 6],
    btn_reset: Rect,
    btn_backup: Rect,
    btn_restore: Rect,
    btn_ocr_lang: Rect,
    btn_save: Rect,
}

struct OverlaySession {
    hwnd: HWND,
    mode: CaptureMode,
    windows: Vec<WindowInfo>,
    hovered_window: Option<usize>,
    surf_orig: DibSurface,
    surf_bright: DibSurface,
    surf_dimmed: DibSurface,
    surf_back: DibSurface,
    dirty_bright: bool,
    needs_compose: bool,
    settings_dirty: bool,
    ui_scale: f32,
    lang: UiLang,
    selection: Option<Rect>,
    active_tool: ToolKind,
    color_index: usize,
    toolbar_scale_pct: u32,
    text_size_px: u32,
    badge_size_px: u32,
    stroke_width_px: u32,
    mosaic_block_size: u32,
    dark_toolbar: bool,
    show_magnifier: bool,
    annotations: AnnotationStack,
    preview: Option<Annotation>,
    drag_mode: DragMode,
    typing_origin: Option<Point>,
    typing_text: String,
    cursor_pt: Point,
    hovered_btn: Option<usize>,
    hovered_tooltip: String,
    open_ms: u64,
    last_tick_ms: u64,
    scrim_progress: f32,
    tb_progress: f32,
    hover_pill_x: f32,
    hover_pill_alpha: f32,
}

struct AppState {
    hinstance: HINSTANCE,
    gp: GdiPlus,
    tray_hwnd: HWND,
    tray_icon_visible: bool,
    vi_ocr_prompted: bool,
    splash: Option<SplashState>,
    hud: Option<HudToastState>,
    tray_menu: Option<TrayMenuState>,
    batch: Option<BatchState>,
    pins: Vec<PinWindowState>,
    scroll: Option<ScrollSession>,
    settings: Option<SettingsWindowState>,
    ui_scale: f32,
    config: AppConfig,
    overlay: Option<OverlaySession>,
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

pub fn run(immediate_capture: bool, open_settings_on_start: bool) -> Result<(), String> {
    unsafe {
        enable_dpi_awareness();

        let mutex_name = to_wide("Global\\LEHA_Snap_SingleInstance_v1");
        let _mutex = CreateMutexW(null_mut(), 1, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Silently wake up the running background instance and open its Settings window!
            let cls = to_wide("LEHASnapTrayHost");
            let existing = FindWindowW(cls.as_ptr(), null());
            if !existing.is_null() {
                PostMessageW(existing, WM_OPEN_SETTINGS, 0, 0);
            } else {
                show_message_box(
                    null_mut(),
                    APP_NAME,
                    "LEHA Snap is already running in the background.",
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            return Ok(());
        }

        let gp = GdiPlus::init()?;
        let primary_h = GetSystemMetrics(SM_CYSCREEN).max(720) as u32;
        let ui_scale = query_ui_scale(primary_h);

        let hinstance = GetModuleHandleW(null());
        register_classes(hinstance)?;

        let tray_class = to_wide("LEHASnapTrayHost");
        let tray_title = to_wide(APP_NAME);
        let tray_hwnd = CreateWindowExW(
            0,
            tray_class.as_ptr(),
            tray_title.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut(),
        );
        if tray_hwnd.is_null() {
            return Err("Failed to create tray host window".to_string());
        }

        let config = AppConfig::load_default();
        let _ = sync_windows_startup(config.start_with_windows);

        let show_splash = !immediate_capture
            && !open_settings_on_start
            && config.show_notifications
            && !config.hide_tray_icon;
        let splash = if show_splash {
            create_glass_splash(hinstance, &gp, ui_scale, &config.hk_region_quick).ok()
        } else {
            None
        };

        if let Some(sp) = &splash {
            ShowWindow(sp.hwnd, SW_SHOWNOACTIVATE);
            SetTimer(sp.hwnd, SPLASH_ANIM_TIMER_ID, 16, null());
        }

        register_all_hotkeys(tray_hwnd, &config);

        let tray_icon_visible = !config.hide_tray_icon;
        if tray_icon_visible {
            add_tray_icon(hinstance, tray_hwnd);
        }

        STATE.with(|cell| {
            *cell.borrow_mut() = Some(AppState {
                hinstance,
                gp,
                tray_hwnd,
                tray_icon_visible,
                vi_ocr_prompted: false,
                splash,
                hud: None,
                tray_menu: None,
                batch: None,
                pins: Vec::new(),
                scroll: None,
                settings: None,
                ui_scale,
                config,
                overlay: None,
            });
        });

        if immediate_capture {
            start_capture_overlay(CaptureMode::RegionEdit);
        } else if open_settings_on_start {
            open_settings_window();
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        unregister_all_hotkeys(tray_hwnd);
        remove_tray_icon(tray_hwnd);
    }
    Ok(())
}

unsafe fn register_classes(hinstance: HINSTANCE) -> Result<(), String> {
    let icon = load_app_icon(hinstance);

    let classes: [(&str, WNDPROC, usize, UINT); 9] = [
        ("LEHASnapTrayHost", tray_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapSplash", splash_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapHud", hud_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapTrayMenu", tray_menu_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapBatch", batch_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapPin", pin_wnd_proc, IDC_SIZEALL, CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS),
        ("LEHASnapScrollHud", scroll_hud_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapSettings", settings_wnd_proc, IDC_ARROW, CS_HREDRAW | CS_VREDRAW),
        ("LEHASnapOverlay", overlay_wnd_proc, IDC_CROSS, CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS),
    ];

    for (name, proc_fn, cursor_id, style) in classes {
        let w_name = to_wide(name);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style,
            lpfnWndProc: Some(proc_fn),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), cursor_id as *const u16),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: w_name.as_ptr(),
            hIconSm: icon,
        };
        if RegisterClassExW(&wc) == 0 {
            return Err(format!("Failed to register window class {}", name));
        }
    }
    Ok(())
}

unsafe fn unregister_all_hotkeys(hwnd: HWND) {
    for id in [
        HK_ID_REGION_QUICK,
        HK_ID_REGION_EDIT,
        HK_ID_WINDOW_QUICK,
        HK_ID_WINDOW_EDIT,
        HK_ID_FULL_QUICK,
        HK_ID_FULL_EDIT,
        HK_ID_SCROLL_CAPTURE,
        HK_ID_BATCH_TOGGLE,
        HK_ID_OCR_REGION,
    ] {
        UnregisterHotKey(hwnd, id);
    }
}

unsafe fn register_all_hotkeys(hwnd: HWND, cfg: &AppConfig) {
    unregister_all_hotkeys(hwnd);
    let pairs: [(i32, &str); 9] = [
        (HK_ID_REGION_QUICK, &cfg.hk_region_quick),
        (HK_ID_REGION_EDIT, &cfg.hk_region_edit),
        (HK_ID_WINDOW_QUICK, &cfg.hk_window_quick),
        (HK_ID_WINDOW_EDIT, &cfg.hk_window_edit),
        (HK_ID_FULL_QUICK, &cfg.hk_full_quick),
        (HK_ID_FULL_EDIT, &cfg.hk_full_edit),
        (HK_ID_SCROLL_CAPTURE, &cfg.hk_scroll_capture),
        (HK_ID_BATCH_TOGGLE, &cfg.hk_batch_toggle),
        (HK_ID_OCR_REGION, &cfg.hk_ocr_region),
    ];
    for (id, raw) in pairs {
        if let Some(spec) = HotkeySpec::parse(raw) {
            RegisterHotKey(hwnd, id, spec.modifiers | MOD_NOREPEAT, spec.vk);
        }
    }
}

unsafe fn load_app_icon(hinstance: HINSTANCE) -> HICON {
    let embedded = LoadIconW(hinstance, 1usize as *const u16);
    if !embedded.is_null() {
        embedded
    } else {
        LoadIconW(null_mut(), IDI_APPLICATION as *const u16)
    }
}

unsafe fn add_tray_icon(hinstance: HINSTANCE, hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as DWORD,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: load_app_icon(hinstance),
        szTip: [0u16; 128],
    };
    let tip = to_wide("LEHA Snap v1.3.4 - Capture, OCR & Annotation Studio");
    let len = tip.len().min(127);
    nid.szTip[..len].copy_from_slice(&tip[..len]);
    Shell_NotifyIconW(NIM_ADD, &mut nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as DWORD,
        hWnd: hwnd,
        uID: 1,
        uFlags: 0,
        uCallbackMessage: 0,
        hIcon: null_mut(),
        szTip: [0u16; 128],
    };
    Shell_NotifyIconW(NIM_DELETE, &mut nid);
}

fn sync_tray_icon_visibility(state: &mut AppState) {
    let want_visible = !state.config.hide_tray_icon;
    if want_visible && !state.tray_icon_visible {
        unsafe { add_tray_icon(state.hinstance, state.tray_hwnd); }
        state.tray_icon_visible = true;
    } else if !want_visible && state.tray_icon_visible {
        unsafe { remove_tray_icon(state.tray_hwnd); }
        state.tray_icon_visible = false;
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

fn current_lang() -> UiLang {
    STATE.with(|c| {
        c.borrow()
            .as_ref()
            .map(|s| UiLang::from_code(&s.config.language))
            .unwrap_or(UiLang::Vi)
    })
}

fn notifications_enabled() -> bool {
    STATE.with(|c| c.borrow().as_ref().map(|s| s.config.show_notifications).unwrap_or(true))
}

// =========================================================================
// 1. FLOATING GLASS SPLASH & COMPACT HUD TOAST NOTIFICATIONS
// =========================================================================

unsafe fn create_glass_splash(
    hinstance: HINSTANCE,
    gp: &GdiPlus,
    ui_scale: f32,
    hotkey_hint: &str,
) -> Result<SplashState, String> {
    let pad = (24.0 * ui_scale).round() as i32;
    let card_w = (400.0 * ui_scale).round() as i32;
    let card_h = (206.0 * ui_scale).round() as i32;
    let total_w = card_w + pad * 2;
    let total_h = card_h + pad * 2;

    let sx = (GetSystemMetrics(SM_CXSCREEN) - total_w) / 2;
    let sy = (GetSystemMetrics(SM_CYSCREEN) - total_h) / 2;

    let cls = to_wide("LEHASnapSplash");
    let title = to_wide(APP_NAME);
    let hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
        cls.as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        sx,
        sy,
        total_w,
        total_h,
        null_mut(),
        null_mut(),
        hinstance,
        null_mut(),
    );
    if hwnd.is_null() {
        return Err("Failed to create layered splash window".to_string());
    }

    let mut surface = DibSurface::new(total_w as u32, total_h as u32)?;
    surface.clear_transparent();

    let fx = pad as f32;
    let fy = pad as f32;
    let fw = card_w as f32;
    let fh = card_h as f32;
    let radius = 20.0 * ui_scale;
    let hk = if hotkey_hint.is_empty() { "Background Service" } else { hotkey_hint };

    gp.with_hdc_layered(surface.hdc, |g| {
        g.draw_soft_shadow(fx, fy, fw, fh, radius, 13.0 * ui_scale, 1.15);
        g.fill_rounded_rect(fx, fy, fw, fh, radius, Color::rgb(14, 17, 24));
        g.stroke_rounded_rect(fx + 0.5, fy + 0.5, fw - 1.0, fh - 1.0, radius, Color::rgba(224, 190, 130, 145), 1.2 * ui_scale);
        g.draw_luxury_emblem(fx + fw * 0.5, fy + 58.0 * ui_scale, 30.0 * ui_scale, 255);
    });

    let x1 = pad;
    let x2 = pad + card_w;
    let y_title = pad + (96.0 * ui_scale).round() as i32;
    let y_sub = pad + (134.0 * ui_scale).round() as i32;
    let y_copy = pad + (168.0 * ui_scale).round() as i32;
    let sub_str = format!("v{} • Ready ({})", APP_VERSION, hk);
    with_layered_cleartype_text(&mut surface, |hdc| {
        draw_cleartype_text(hdc, "LEHA SNAP", Rect { x1, y1: y_title, x2, y2: y_title + (34.0 * ui_scale).round() as i32 }, 25.0 * ui_scale, FW_BOLD, TextAlign::Center, Color::rgb(248, 250, 252));
        draw_cleartype_text(hdc, &sub_str, Rect { x1, y1: y_sub, x2, y2: y_sub + (26.0 * ui_scale).round() as i32 }, 15.0 * ui_scale, FW_SEMIBOLD, TextAlign::Center, Color::rgb(224, 190, 130));
        draw_cleartype_text(hdc, "Copyright © 2026 Le Ha • Apache License 2.0", Rect { x1, y1: y_copy, x2, y2: y_copy + (22.0 * ui_scale).round() as i32 }, 12.5 * ui_scale, FW_NORMAL, TextAlign::Center, Color::rgb(148, 163, 184));
    });
    present_layered_surface(hwnd, sx, sy, &surface, 0);

    Ok(SplashState { hwnd, x: sx, y: sy, surface, start_ms: now_ms() })
}

fn show_hud_toast(title: &str, subtitle: &str, hold_ms: u64, force_show: bool) {
    if !force_show && !notifications_enabled() {
        return;
    }

    let old_hwnd = STATE.with(|cell| {
        cell.borrow_mut().as_mut().and_then(|s| s.hud.take().map(|h| h.hwnd))
    });
    if let Some(h) = old_hwnd {
        unsafe {
            KillTimer(h, HUD_ANIM_TIMER_ID);
            DestroyWindow(h);
        }
    }

    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        let s = state.ui_scale;
        let pad = (16.0 * s).round() as i32;
        let card_w = (416.0 * s).round() as i32;
        let card_h = (64.0 * s).round() as i32;
        let total_w = card_w + pad * 2;
        let total_h = card_h + pad * 2;

        let (scr_w, scr_h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let x = scr_w - total_w - (14.0 * s).round() as i32;
        let y = scr_h - total_h - (50.0 * s).round() as i32;

        let cls = to_wide("LEHASnapHud");
        let w_title = to_wide("LEHA Snap HUD");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                cls.as_ptr(),
                w_title.as_ptr(),
                WS_POPUP,
                x,
                y,
                total_w,
                total_h,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        let Ok(mut surface) = DibSurface::new(total_w as u32, total_h as u32) else {
            unsafe { DestroyWindow(hwnd); }
            return;
        };
        surface.clear_transparent();

        let fx = pad as f32;
        let fy = pad as f32;
        let fw = card_w as f32;
        let fh = card_h as f32;
        let radius = 14.0 * s;

        state.gp.with_hdc_layered(surface.hdc, |g| {
            g.draw_soft_shadow(fx, fy, fw, fh, radius, 9.0 * s, 1.0);
            g.fill_rounded_rect(fx, fy, fw, fh, radius, Color::rgb(15, 19, 28));
            g.stroke_rounded_rect(fx + 0.5, fy + 0.5, fw - 1.0, fh - 1.0, radius, Color::rgba(224, 190, 130, 155), 1.1 * s);
            g.draw_luxury_emblem(fx + 28.0 * s, fy + fh * 0.5, 15.0 * s, 255);
        });

        let tx1 = pad + (52.0 * s).round() as i32;
        let tx2 = pad + card_w - (14.0 * s).round() as i32;
        let ty1 = pad + (9.0 * s).round() as i32;
        let ty2 = pad + (33.0 * s).round() as i32;
        let th = (22.0 * s).round() as i32;
        with_layered_cleartype_text(&mut surface, |hdc| {
            draw_cleartype_text(hdc, title, Rect { x1: tx1, y1: ty1, x2: tx2, y2: ty1 + th }, 15.5 * s, FW_BOLD, TextAlign::Left, Color::rgb(248, 250, 252));
            draw_cleartype_text(hdc, subtitle, Rect { x1: tx1, y1: ty2, x2: tx2, y2: ty2 + th }, 13.5 * s, FW_NORMAL, TextAlign::Left, Color::rgb(224, 190, 130));
        });
        present_layered_surface(hwnd, x, y, &surface, 0);
        unsafe {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetTimer(hwnd, HUD_ANIM_TIMER_ID, 16, null());
        }

        state.hud = Some(HudToastState {
            hwnd,
            x,
            y,
            surface,
            start_ms: now_ms(),
            hold_ms,
        });
    });
}

// =========================================================================
// 2. CUSTOM ROUNDED FROSTED-GLASS TRAY CONTEXT MENU (REPLACES UGLY WIN32 MENU)
// =========================================================================

fn open_custom_tray_menu() {
    close_custom_tray_menu();

    let mut cur = POINT::default();
    unsafe { GetCursorPos(&mut cur); }

    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };

        let s = state.ui_scale;
        let sc = |v: f32| -> i32 { (v * s).round().max(1.0) as i32 };
        let cfg = &state.config;
        let lang = UiLang::from_code(&cfg.language);
        let batch_on = state.batch.is_some();

        let pad = sc(16.0);
        let card_w = sc(336.0);
        let header_h = sc(40.0);
        let row_h = sc(30.0);
        let sep_h = sc(9.0);

        let raw_items: Vec<(usize, String, String, bool, bool)> = vec![
            (TM_REGION_QUICK, tr(lang, "hk_0").to_string(), cfg.hk_region_quick.clone(), false, false),
            (TM_REGION_EDIT, tr(lang, "hk_1").to_string(), cfg.hk_region_edit.clone(), false, false),
            (TM_WINDOW_QUICK, tr(lang, "hk_2").to_string(), cfg.hk_window_quick.clone(), false, false),
            (TM_WINDOW_EDIT, tr(lang, "hk_3").to_string(), cfg.hk_window_edit.clone(), false, false),
            (TM_FULL_QUICK, tr(lang, "hk_4").to_string(), cfg.hk_full_quick.clone(), false, false),
            (TM_FULL_EDIT, tr(lang, "hk_5").to_string(), cfg.hk_full_edit.clone(), false, false),
            (TM_SCROLL_CAPTURE, tr(lang, "hk_6").to_string(), cfg.hk_scroll_capture.clone(), false, false),
            (TM_BATCH_TOGGLE, if batch_on { tr(lang, "tray_batch_stop").to_string() } else { tr(lang, "hk_7").to_string() }, cfg.hk_batch_toggle.clone(), batch_on, false),
            (TM_OCR_REGION, tr(lang, "hk_8").to_string(), cfg.hk_ocr_region.clone(), false, false),
            (0, String::new(), String::new(), false, false),
            (TM_SETTINGS, tr(lang, "tray_settings").to_string(), String::new(), false, false),
            (TM_DARK_TOOLBAR, tr(lang, "tray_dark_bar").to_string(), String::new(), cfg.dark_toolbar, false),
            (TM_NOTIFS, tr(lang, "tray_notifs").to_string(), String::new(), cfg.show_notifications, false),
            (TM_HIDE_TRAY, tr(lang, "tray_hide_tray").to_string(), String::new(), cfg.hide_tray_icon, false),
            (TM_TOGGLE_LANG, tr(lang, "tray_lang").to_string(), lang.badge_label().to_string(), false, false),
            (0, String::new(), String::new(), false, false),
            (TM_BACKUP, tr(lang, "tray_backup").to_string(), String::new(), false, false),
            (TM_RESTORE, tr(lang, "tray_restore").to_string(), String::new(), false, false),
            (TM_UPDATES, tr(lang, "tray_updates").to_string(), String::new(), false, false),
            (TM_ABOUT, tr(lang, "tray_about").to_string(), String::new(), false, false),
            (0, String::new(), String::new(), false, false),
            (TM_EXIT, tr(lang, "tray_exit").to_string(), String::new(), false, true),
        ];

        let mut cy = pad + header_h + sc(4.0);
        let mut items: Vec<TrayMenuItem> = Vec::with_capacity(raw_items.len());
        for (id, label, hotkey, checked, danger) in raw_items {
            let h_it = if id == 0 { sep_h } else { row_h };
            let rect = Rect {
                x1: pad + sc(8.0),
                y1: cy,
                x2: pad + card_w - sc(8.0),
                y2: cy + h_it,
            };
            items.push(TrayMenuItem { cmd_id: id, label, hotkey, checked, danger, rect });
            cy += h_it;
        }

        let card_h = (cy - pad) + sc(8.0);
        let total_w = card_w + pad * 2;
        let total_h = card_h + pad * 2;

        let (scr_w, scr_h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let mut x = cur.x - total_w + pad + sc(16.0);
        let mut y = cur.y - total_h + pad;
        if x < 6 { x = 6; }
        if x + total_w > scr_w - 6 { x = (scr_w - total_w - 6).max(6); }
        if y < 6 { y = (cur.y - pad).clamp(6, (scr_h - total_h - 6).max(6)); }

        let cls = to_wide("LEHASnapTrayMenu");
        let title = to_wide("LEHA Snap Menu");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                x,
                y,
                total_w,
                total_h,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        let Ok(surface) = DibSurface::new(total_w as u32, total_h as u32) else {
            unsafe { DestroyWindow(hwnd); }
            return;
        };

        let mut tm = TrayMenuState {
            hwnd,
            x,
            y,
            total_w,
            total_h,
            pad,
            surface,
            items,
            hovered_idx: None,
        };
        render_tray_menu(&mut tm, &state.gp, s, lang);
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        state.tray_menu = Some(tm);
    });
}

fn close_custom_tray_menu() {
    let h = STATE.with(|c| c.borrow_mut().as_mut().and_then(|s| s.tray_menu.take().map(|m| m.hwnd)));
    if let Some(hwnd) = h {
        unsafe { DestroyWindow(hwnd); }
    }
}

fn render_tray_menu(tm: &mut TrayMenuState, gp: &GdiPlus, s: f32, lang: UiLang) {
    tm.surface.clear_transparent();
    let fx = tm.pad as f32;
    let fy = tm.pad as f32;
    let fw = (tm.total_w - tm.pad * 2) as f32;
    let fh = (tm.total_h - tm.pad * 2) as f32;
    let radius = 16.0 * s;

    let hdr_h = 40.0 * s;
    gp.with_hdc_layered(tm.surface.hdc, |g| {
        g.draw_soft_shadow(fx, fy, fw, fh, radius, 11.0 * s, 1.15);
        g.fill_rounded_rect(fx, fy, fw, fh, radius, Color::rgb(15, 19, 28));
        g.stroke_rounded_rect(fx + 0.5, fy + 0.5, fw - 1.0, fh - 1.0, radius, Color::rgba(224, 190, 130, 145), 1.1);
        g.draw_line(fx + radius, fy + 1.2, fx + fw - radius, fy + 1.2, Color::rgba(255, 255, 255, 65), 1.0);
        g.draw_luxury_emblem(fx + 24.0 * s, fy + hdr_h * 0.5, 11.0 * s, 255);
        g.draw_line(fx + 10.0 * s, fy + hdr_h, fx + fw - 10.0 * s, fy + hdr_h, Color::rgba(255, 255, 255, 26), 1.0);

        for (idx, it) in tm.items.iter().enumerate() {
            let r = it.rect;
            if it.cmd_id == 0 {
                let mid_y = (r.y1 + r.y2) as f32 * 0.5;
                g.draw_line(fx + 12.0 * s, mid_y, fx + fw - 12.0 * s, mid_y, Color::rgba(255, 255, 255, 24), 1.0);
                continue;
            }
            if tm.hovered_idx == Some(idx) {
                let h_bg = if it.danger { Color::rgb(68, 28, 34) } else { Color::rgb(46, 44, 38) };
                g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, 8.0 * s, h_bg);
            }
            if it.checked {
                g.fill_circle(r.x1 as f32 + 12.0 * s, (r.y1 + r.y2) as f32 * 0.5, 3.6 * s, Color::rgb(224, 190, 130));
            }
        }
    });

    let sc = |v: f32| -> i32 { (v * s).round().max(1.0) as i32 };
    let hdr_title = format!("LEHA Snap v{}", APP_VERSION);
    let ox = tm.pad;
    let oy = tm.pad;
    let cw = tm.total_w - tm.pad * 2;
    let hdr_hi = sc(40.0);
    let hovered_idx = tm.hovered_idx;
    let items_ref = &tm.items;

    with_layered_cleartype_text(&mut tm.surface, |hdc| {
        draw_cleartype_text(hdc, &hdr_title, Rect { x1: ox + sc(42.0), y1: oy, x2: ox + cw - sc(74.0), y2: oy + hdr_hi }, 15.0 * s, FW_BOLD, TextAlign::Left, Color::rgb(248, 250, 252));
        draw_cleartype_text(hdc, lang.badge_label(), Rect { x1: ox + cw - sc(72.0), y1: oy, x2: ox + cw - sc(14.0), y2: oy + hdr_hi }, 13.0 * s, FW_BOLD, TextAlign::Right, Color::rgb(224, 190, 130));

        for (idx, it) in items_ref.iter().enumerate() {
            if it.cmd_id == 0 {
                continue;
            }
            let r = it.rect;
            let hovered = hovered_idx == Some(idx);
            let txt_col = if it.danger {
                Color::rgb(248, 113, 113)
            } else if hovered || it.checked {
                Color::rgb(248, 250, 252)
            } else {
                Color::rgb(226, 232, 240)
            };
            let hk_w = if it.hotkey.is_empty() { 0 } else { sc(92.0) };
            let weight = if hovered || it.checked { FW_SEMIBOLD } else { FW_NORMAL };
            draw_cleartype_text(
                hdc,
                &it.label,
                Rect { x1: r.x1 + sc(24.0), y1: r.y1, x2: r.x2 - sc(10.0) - hk_w, y2: r.y2 },
                14.0 * s,
                weight,
                TextAlign::Left,
                txt_col,
            );
            if !it.hotkey.is_empty() {
                draw_cleartype_text(
                    hdc,
                    &it.hotkey,
                    Rect { x1: r.x2 - hk_w - sc(8.0), y1: r.y1, x2: r.x2 - sc(8.0), y2: r.y2 },
                    12.8 * s,
                    FW_SEMIBOLD,
                    TextAlign::Right,
                    if hovered { Color::rgb(224, 190, 130) } else { Color::rgb(148, 163, 184) },
                );
            }
        }
    });
    present_layered_surface(tm.hwnd, tm.x, tm.y, &tm.surface, 255);
}

fn execute_tray_menu_command(cmd: usize) {
    let tray_hwnd = STATE.with(|c| c.borrow().as_ref().map(|s| s.tray_hwnd).unwrap_or(null_mut()));
    match cmd {
        TM_REGION_QUICK => start_capture_overlay(CaptureMode::QuickRegionCopy),
        TM_REGION_EDIT => start_capture_overlay(CaptureMode::RegionEdit),
        TM_WINDOW_QUICK => start_capture_overlay(CaptureMode::QuickWindowCopy),
        TM_WINDOW_EDIT => start_capture_overlay(CaptureMode::WindowEdit),
        TM_FULL_QUICK => capture_fullscreen_instant_copy(),
        TM_FULL_EDIT => start_capture_overlay(CaptureMode::FullscreenEdit),
        TM_SCROLL_CAPTURE => start_scrolling_current_monitor(),
        TM_BATCH_TOGGLE => toggle_batch_mode(),
        TM_OCR_REGION => start_capture_overlay(CaptureMode::OcrRegion),
        TM_SETTINGS => open_settings_window(),
        TM_DARK_TOOLBAR => {
            STATE.with(|c| {
                if let Some(s) = c.borrow_mut().as_mut() {
                    s.config.dark_toolbar = !s.config.dark_toolbar;
                    let _ = s.config.save_default();
                }
            });
        }
        TM_NOTIFS => {
            let enabled = STATE.with(|c| {
                let mut g = c.borrow_mut();
                let s = g.as_mut()?;
                s.config.show_notifications = !s.config.show_notifications;
                let _ = s.config.save_default();
                Some(s.config.show_notifications)
            });
            if enabled == Some(true) {
                show_hud_toast("HUD Notifications", "Notifications enabled", 1400, true);
            }
        }
        TM_HIDE_TRAY => {
            STATE.with(|c| {
                if let Some(s) = c.borrow_mut().as_mut() {
                    s.config.hide_tray_icon = !s.config.hide_tray_icon;
                    let _ = s.config.save_default();
                    sync_tray_icon_visibility(s);
                }
            });
            show_hud_toast(
                "Silent Background Mode",
                "Tray icon hidden • Re-launch LEHA Snap anytime to open Settings",
                2600,
                true,
            );
        }
        TM_TOGGLE_LANG => {
            let badge = STATE.with(|c| {
                let mut g = c.borrow_mut();
                let s = g.as_mut()?;
                let next = UiLang::from_code(&s.config.language).toggle();
                s.config.language = next.code().to_string();
                let _ = s.config.save_default();
                if let Some(b) = s.batch.as_mut() {
                    render_batch_pill(b, &s.gp, s.ui_scale, s.config.batch_paste_files, next);
                }
                if let Some(w) = s.settings.as_mut() {
                    w.draft.language = next.code().to_string();
                    render_settings_window(w, &s.gp, s.ui_scale);
                }
                Some(next.badge_label())
            });
            if let Some(b) = badge {
                show_hud_toast("LEHA Snap", &format!("Language: {}", b), 1300, false);
            }
        }
        TM_BACKUP => {
            let filter = "JSON Settings (*.json)\0*.json\0All Files (*.*)\0*.*\0\0";
            if let Some(path) = save_file_dialog(tray_hwnd, "Export LEHA Snap Settings", filter, "json", "leha-snap-settings.json") {
                let res = STATE.with(|c| {
                    c.borrow()
                        .as_ref()
                        .map(|s| s.config.export_backup(&path))
                        .unwrap_or(Err("State unavailable".to_string()))
                });
                match res {
                    Ok(()) => show_hud_toast("Settings Exported", &path.to_string_lossy(), 1800, false),
                    Err(e) => { show_message_box(tray_hwnd, APP_NAME, &e, MB_OK | MB_ICONWARNING); }
                }
            }
        }
        TM_RESTORE => {
            let filter = "JSON Settings (*.json)\0*.json\0All Files (*.*)\0*.*\0\0";
            if let Some(path) = open_file_dialog(tray_hwnd, "Import LEHA Snap Settings", filter) {
                match AppConfig::import_backup(&path) {
                    Ok(restored) => {
                        STATE.with(|c| {
                            if let Some(s) = c.borrow_mut().as_mut() {
                                s.config = restored;
                                let _ = s.config.save_default();
                                let _ = sync_windows_startup(s.config.start_with_windows);
                                sync_tray_icon_visibility(s);
                                unsafe { register_all_hotkeys(s.tray_hwnd, &s.config); }
                            }
                        });
                        show_hud_toast("Settings Imported", "Preferences & hotkeys applied", 1800, false);
                    }
                    Err(e) => { show_message_box(tray_hwnd, APP_NAME, &e, MB_OK | MB_ICONWARNING); }
                }
            }
        }
        TM_UPDATES => run_update_check_dialog(tray_hwnd),
        TM_ABOUT => show_about_dialog(tray_hwnd),
        TM_EXIT => unsafe { PostQuitMessage(0); },
        _ => {}
    }
}

// =========================================================================
// 3. HIGH-ACCURACY NATIVE OFFLINE VI/EN OCR WORKER
// =========================================================================

fn trigger_ocr_on_image(img: BgraBuffer) {
    let (tray_hwnd_addr, lang) = STATE.with(|c| {
        let g = c.borrow();
        let h = g.as_ref().map(|s| s.tray_hwnd as usize).unwrap_or(0);
        let l = g.as_ref().map(|s| UiLang::from_code(&s.config.language)).unwrap_or(UiLang::Vi);
        (h, l)
    });
    if tray_hwnd_addr == 0 {
        return;
    }

    show_hud_toast(tr(lang, "ocr_running_title"), tr(lang, "ocr_running_sub"), 4500, false);

    std::thread::spawn(move || {
        // Pre-process crop (2x-3x upscale + dark-mode auto-inversion + unsharp mask + 28px padding)
        let enhanced = preprocess_image_for_ocr(&img);
        let tmp_png = env::temp_dir().join(format!("LEHA-Snap-OCR-{}.png", now_ms()));
        let res = match save_bgra_as_png(&tmp_png, enhanced.width, enhanced.height, &enhanced.data) {
            Ok(()) => {
                let out = run_windows_native_ocr(&tmp_png);
                let _ = fs::remove_file(&tmp_png);
                out
            }
            Err(e) => Err(e),
        };
        if let Ok(mut slot) = OCR_MAILBOX.lock() {
            *slot = Some(res);
        }
        unsafe {
            PostMessageW(tray_hwnd_addr as HWND, WM_OCR_COMPLETE, 0, 0);
        }
    });
}

fn handle_ocr_complete(tray_hwnd: HWND) {
    let lang = current_lang();
    let result = OCR_MAILBOX.lock().ok().and_then(|mut g| g.take());
    match result {
        Some(Ok(out)) => {
            let trimmed = out.text.trim();
            if trimmed.is_empty() {
                show_hud_toast(tr(lang, "ocr_empty_title"), tr(lang, "ocr_empty_sub"), 2200, true);
            } else {
                match copy_text_to_clipboard(tray_hwnd, trimmed) {
                    Ok(()) => {
                        let first_line = trimmed.lines().next().unwrap_or("");
                        let short: String = first_line.chars().take(34).collect();
                        let preview = if out.used_vietnamese {
                            format!("[{}] {}", out.lang_tag, short)
                        } else {
                            format!("[{}] {} • Click Install VI OCR in Settings", out.lang_tag, short)
                        };
                        show_hud_toast(tr(lang, "ocr_done_title"), &preview, if out.used_vietnamese { 2200 } else { 3600 }, !out.used_vietnamese);
                        if !out.used_vietnamese {
                            let should_prompt = STATE.with(|c| {
                                let mut g = c.borrow_mut();
                                if let Some(s) = g.as_mut() {
                                    if !s.vi_ocr_prompted {
                                        s.vi_ocr_prompted = true;
                                        return true;
                                    }
                                }
                                false
                            });
                            if should_prompt {
                                let choice = show_message_box(
                                    tray_hwnd,
                                    "LEHA Snap - Vietnamese OCR Setup",
                                    tr(lang, "ocr_install_prompt"),
                                    MB_YESNO | MB_ICONINFORMATION,
                                );
                                if choice == IDYES {
                                    launch_vi_ocr_installer();
                                }
                            }
                        }
                    }
                    Err(e) => show_hud_toast(tr(lang, "ocr_empty_title"), &e, 2200, true),
                }
            }
        }
        Some(Err(err)) => {
            let short: String = err.chars().take(52).collect();
            show_hud_toast(tr(lang, "ocr_empty_title"), &short, 2400, true);
        }
        None => {}
    }
}

// =========================================================================
// 4. BATCH MULTI-CAPTURE & PASTE ALL SYSTEM
// =========================================================================

fn is_batch_active() -> bool {
    STATE.with(|c| c.borrow().as_ref().map(|s| s.batch.is_some()).unwrap_or(false))
}

fn toggle_batch_mode() {
    if is_batch_active() {
        stop_batch_mode();
    } else {
        start_batch_mode();
    }
}

fn start_batch_mode() {
    let dir = env::temp_dir().join(format!("LEHA-Snap-Batch-{}", now_ms()));
    if let Err(e) = fs::create_dir_all(&dir) {
        show_hud_toast("Batch Mode Error", &e.to_string(), 2200, true);
        return;
    }

    let lang = current_lang();
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        if state.batch.is_some() {
            return;
        }
        let s = state.ui_scale;
        let pad = (14.0 * s).round() as i32;
        let pill_w = (470.0 * s).round() as i32;
        let pill_h = (50.0 * s).round() as i32;
        let total_w = pill_w + pad * 2;
        let total_h = pill_h + pad * 2;

        let scr_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let x = scr_w - total_w - (18.0 * s).round() as i32;
        let y = (22.0 * s).round() as i32;

        let cls = to_wide("LEHASnapBatch");
        let title = to_wide("LEHA Snap Batch");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                y,
                total_w,
                total_h,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        let Ok(surface) = DibSurface::new(total_w as u32, total_h as u32) else {
            unsafe { DestroyWindow(hwnd); }
            return;
        };

        let mut batch = BatchState {
            hwnd,
            x,
            y,
            width: total_w,
            height: total_h,
            surface,
            dir,
            items: Vec::new(),
            dragging: false,
            drag_offset: Point { x: 0, y: 0 },
            btn_rects: [Rect { x1: 0, y1: 0, x2: 0, y2: 0 }; 6],
        };
        render_batch_pill(&mut batch, &state.gp, s, state.config.batch_paste_files, lang);
        unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE); }
        state.batch = Some(batch);
    });

    show_hud_toast(tr(lang, "batch_on_title"), tr(lang, "batch_on_sub"), 2000, false);
}

fn stop_batch_mode() {
    let lang = current_lang();
    let info = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        let b = state.batch.take()?;
        Some((b.hwnd, b.items.len()))
    });
    if let Some((hwnd, count)) = info {
        unsafe { DestroyWindow(hwnd); }
        if count > 0 {
            show_hud_toast(&format!("Batch ({} shots)", count), tr(lang, "batch_done_sub"), 2000, false);
        }
    }
}

fn render_batch_pill(batch: &mut BatchState, gp: &GdiPlus, s: f32, files_mode: bool, lang: UiLang) {
    batch.surface.clear_transparent();
    let pad = (14.0 * s).round();
    let fx = pad;
    let fy = pad;
    let fw = (batch.width as f32) - pad * 2.0;
    let fh = (batch.height as f32) - pad * 2.0;
    let radius = 14.0 * s;

    let labels: [String; 6] = [
        "+Region".to_string(),
        "+Full".to_string(),
        if files_mode { tr(lang, "val_files").to_string() } else { tr(lang, "val_strip").to_string() },
        "Copy All".to_string(),
        "Save".to_string(),
        "×".to_string(),
    ];
    let widths: [f32; 6] = [66.0, 50.0, 62.0, 66.0, 46.0, 28.0];
    let bh = 28.0 * s;
    let by = fy + (fh - bh) * 0.5;
    let mut cx = fx + fw - 10.0 * s;

    for i in (0..6).rev() {
        let bw = widths[i] * s;
        cx -= bw;
        batch.btn_rects[i] = Rect {
            x1: cx.round() as i32,
            y1: by.round() as i32,
            x2: (cx + bw).round() as i32,
            y2: (by + bh).round() as i32,
        };
        cx -= 5.0 * s;
    }

    let count_text = format!("Batch: {}", batch.items.len());
    gp.with_hdc_layered(batch.surface.hdc, |g| {
        g.draw_soft_shadow(fx, fy, fw, fh, radius, 8.0 * s, 1.0);
        g.fill_rounded_rect(fx, fy, fw, fh, radius, Color::rgb(15, 19, 28));
        g.stroke_rounded_rect(fx + 0.5, fy + 0.5, fw - 1.0, fh - 1.0, radius, Color::rgba(224, 190, 130, 155), 1.1 * s);
        g.fill_circle(fx + 18.0 * s, fy + fh * 0.5, 5.0 * s, Color::rgb(239, 68, 68));
        for i in 0..6 {
            let r = batch.btn_rects[i];
            let bg = match i {
                3 => Color::rgb(37, 99, 235),
                2 => Color::rgb(52, 46, 36),
                5 => Color::rgb(64, 28, 34),
                _ => Color::rgb(32, 39, 54),
            };
            g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, 8.0 * s, bg);
        }
    });

    let btn_rects = batch.btn_rects;
    let cnt_rect = Rect {
        x1: (fx + 30.0 * s).round() as i32,
        y1: fy.round() as i32,
        x2: (fx + 114.0 * s).round() as i32,
        y2: (fy + fh).round() as i32,
    };
    with_layered_cleartype_text(&mut batch.surface, |hdc| {
        draw_cleartype_text(hdc, &count_text, cnt_rect, 14.5 * s, FW_BOLD, TextAlign::Left, Color::rgb(248, 250, 252));
        for i in 0..6 {
            let fg = match i {
                3 => Color::rgb(255, 255, 255),
                2 => Color::rgb(224, 190, 130),
                5 => Color::rgb(248, 113, 113),
                _ => Color::rgb(241, 245, 249),
            };
            draw_cleartype_text(hdc, &labels[i], btn_rects[i], 13.0 * s, FW_SEMIBOLD, TextAlign::Center, fg);
        }
    });
    present_layered_surface(batch.hwnd, batch.x, batch.y, &batch.surface, 255);
}

fn push_image_to_batch_and_sync_clipboard(img: BgraBuffer) -> Result<(usize, bool), String> {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut().ok_or_else(|| "App state unavailable".to_string())?;
        let lang = UiLang::from_code(&state.config.language);
        let batch = state.batch.as_mut().ok_or_else(|| "Batch mode inactive".to_string())?;

        let idx = batch.items.len() + 1;
        let file_path = batch.dir.join(format!("LEHA-Snap-Batch-{:03}.png", idx));
        save_bgra_as_png(&file_path, img.width, img.height, &img.data)?;
        batch.items.push(BatchItem { path: file_path, image: img });

        let files_mode = state.config.batch_paste_files;
        sync_batch_clipboard_inner(state.tray_hwnd, batch, files_mode)?;
        render_batch_pill(batch, &state.gp, state.ui_scale, files_mode, lang);
        Ok((batch.items.len(), files_mode))
    })
}

fn sync_batch_clipboard_inner(hwnd: HWND, batch: &BatchState, files_mode: bool) -> Result<(), String> {
    if batch.items.is_empty() {
        return Err("Batch queue is empty".to_string());
    }
    if batch.items.len() == 1 {
        copy_bgra_to_clipboard(hwnd, &batch.items[0].image)
    } else if files_mode {
        let paths: Vec<PathBuf> = batch.items.iter().map(|it| it.path.clone()).collect();
        copy_files_to_clipboard(hwnd, &paths)
    } else {
        let imgs: Vec<BgraBuffer> = batch.items.iter().map(|it| it.image.clone()).collect();
        let stitched = stitch_vertical_composite(&imgs, 16, Color::rgb(14, 18, 26))?;
        copy_bgra_to_clipboard(hwnd, &stitched)
    }
}

fn save_all_batch_images() {
    let parent_hwnd = STATE.with(|c| c.borrow().as_ref().map(|s| s.tray_hwnd).unwrap_or(null_mut()));
    let filter = "PNG Image (*.png)\0*.png\0All Files (*.*)\0*.*\0\0";
    let Some(base_path) = save_file_dialog(parent_hwnd, "Save Batch Captures", filter, "png", "LEHA-Snap-Batch.png") else {
        return;
    };

    let res = STATE.with(|cell| {
        let guard = cell.borrow();
        let state = guard.as_ref().ok_or_else(|| "State unavailable".to_string())?;
        let batch = state.batch.as_ref().ok_or_else(|| "Batch inactive".to_string())?;
        if batch.items.is_empty() {
            return Err("No captures in batch yet".to_string());
        }
        if !state.config.batch_paste_files || batch.items.len() == 1 {
            let imgs: Vec<BgraBuffer> = batch.items.iter().map(|it| it.image.clone()).collect();
            let comp = stitch_vertical_composite(&imgs, 16, Color::rgb(14, 18, 26))?;
            save_bgra_as_png(&base_path, comp.width, comp.height, &comp.data)?;
            Ok(1usize)
        } else {
            let stem = base_path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "LEHA-Snap-Batch".to_string());
            let dir = base_path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
            for (i, item) in batch.items.iter().enumerate() {
                let target = dir.join(format!("{}-{:02}.png", stem, i + 1));
                save_bgra_as_png(&target, item.image.width, item.image.height, &item.image.data)?;
            }
            Ok(batch.items.len())
        }
    });

    match res {
        Ok(n) => show_hud_toast("Batch Exported", &format!("Saved {} lossless PNG file(s)", n), 1800, false),
        Err(e) => show_hud_toast("Export Failed", &e, 2200, true),
    }
}

fn deliver_captured_image(img: BgraBuffer, source_label: &str) -> Result<String, String> {
    if is_batch_active() {
        let (count, files_mode) = push_image_to_batch_and_sync_clipboard(img)?;
        let mode_str = if files_mode && count >= 2 { "Files" } else if count >= 2 { "Strip" } else { "Ready" };
        Ok(format!("Batch #{} ({}) • Ctrl+V", count, mode_str))
    } else {
        let hwnd = STATE.with(|c| c.borrow().as_ref().map(|s| s.tray_hwnd).unwrap_or(null_mut()));
        let w = img.width;
        let h = img.height;
        copy_bgra_to_clipboard(hwnd, &img)?;
        Ok(format!("{} • {} × {}", source_label, w, h))
    }
}

// =========================================================================
// 5. INSTANT FULLSCREEN AUTO-COPY & COMPACT AUTO-DISMISS SCROLLING CAPTURE
// =========================================================================

fn capture_fullscreen_instant_copy() {
    let batch_hwnd = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.batch.as_ref().map(|b| b.hwnd)));
    if let Some(bh) = batch_hwnd {
        unsafe { ShowWindow(bh, SW_HIDE); }
    }

    let batch_on = is_batch_active();
    let res = DibSurface::capture_virtual_screen().and_then(|(_, _, surf)| {
        let r = Rect { x1: 0, y1: 0, x2: surf.width as i32, y2: surf.height as i32 };
        if !batch_on {
            // Ultra-fast zero-allocation direct clipboard copy!
            let tray_h = STATE.with(|c| c.borrow().as_ref().map(|s| s.tray_hwnd).unwrap_or(null_mut()));
            let (w, h) = surf.copy_rect_directly_to_clipboard(tray_h, r)?;
            Ok(format!("Fullscreen • {} × {}", w, h))
        } else {
            let img = surf.crop_to_bgra(r)?;
            deliver_captured_image(img, "Fullscreen")
        }
    });

    if let Some(bh) = batch_hwnd {
        unsafe { ShowWindow(bh, SW_SHOWNOACTIVATE); }
    }

    match res {
        Ok(msg) => show_hud_toast(tr(current_lang(), "copied_toast"), &msg, 1400, false),
        Err(e) => show_hud_toast("Capture Error", &e, 2000, true),
    }
}

fn start_scrolling_current_monitor() {
    let (mx, my, mw, mh) = get_current_monitor_work_area();
    start_scrolling_capture_rect(mx, my, mw, mh);
}

fn start_scrolling_capture_rect(cap_x: i32, cap_y: i32, cap_w: u32, cap_h: u32) {
    if cap_w < 40 || cap_h < 80 {
        return;
    }

    stop_scrolling_session_cleanup();
    let lang = current_lang();

    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        let s = state.ui_scale;
        let pad = (12.0 * s).round() as i32;
        // Sleek compact scrolling pill (smaller & unobtrusive)
        let w = (284.0 * s).round() as i32 + pad * 2;
        let h = (66.0 * s).round() as i32 + pad * 2;

        let hud_x = cap_x + (cap_w as i32) - w - (12.0 * s).round() as i32;
        let hud_y = cap_y + (cap_h as i32) - h - (12.0 * s).round() as i32;

        let cls = to_wide("LEHASnapScrollHud");
        let title = to_wide("LEHA Snap Scroll");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                hud_x,
                hud_y,
                w,
                h,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        let Ok(surface) = DibSurface::new(w as u32, h as u32) else {
            unsafe { DestroyWindow(hwnd); }
            return;
        };

        // Scroll at user's current pointer if safely inside the monitor, otherwise center of monitor
        let mut cur = POINT::default();
        unsafe { GetCursorPos(&mut cur); }
        let margin = 80i32;
        let wheel_x = if cur.x >= cap_x + margin && cur.x <= cap_x + (cap_w as i32) - margin {
            cur.x
        } else {
            cap_x + (cap_w as i32) / 2
        };
        let wheel_y = if cur.y >= cap_y + margin && cur.y <= cap_y + (cap_h as i32) - margin {
            cur.y
        } else {
            cap_y + (cap_h as i32) / 2
        };

        // Exclude HUD from DWM screen capture so BitBlt never captures the HUD & never flickers!
        let hud_excluded = exclude_window_from_capture(hwnd);
        // Settle cursor at scroll target BEFORE Frame 0 so hover states stay identical between frames
        unsafe { SetCursorPos(wheel_x, wheel_y); }

        let mut sess = ScrollSession {
            hud_hwnd: hwnd,
            hud_x,
            hud_y,
            hud_surface: surface,
            cap_x,
            cap_y,
            cap_w,
            cap_h,
            wheel_x,
            wheel_y,
            wheel_delta: -240,
            hud_excluded,
            retried_center: false,
            phase: ScrollPhase::WaitingFirstCapture,
            same_count: 0,
            done_start_ms: None,
            stitcher: None,
            result_img: None,
            btn_stop_or_save: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_pin_or_copy: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_close: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
        };
        render_scroll_hud(&mut sess, &state.gp, s, lang, 255);
        unsafe {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetTimer(hwnd, SCROLL_STEP_TIMER_ID, 160, null());
        }
        state.scroll = Some(sess);
    });
}

fn render_scroll_hud(sess: &mut ScrollSession, gp: &GdiPlus, s: f32, lang: UiLang, alpha: u8) {
    sess.hud_surface.clear_transparent();
    let pad = (12.0 * s).round();
    let fx = pad;
    let fy = pad;
    let fw = (sess.hud_surface.width as f32) - pad * 2.0;
    let fh = (sess.hud_surface.height as f32) - pad * 2.0;
    let radius = 14.0 * s;

    let done = sess.phase == ScrollPhase::DonePreview;
    let line = if done {
        if let Some(img) = &sess.result_img {
            format!("{} × {} • Copied", img.width, img.height)
        } else {
            "Full-Page Ready".to_string()
        }
    } else if let Some(st) = &sess.stitcher {
        format!("Scrolling #{} • {}×{} px", st.frame_count, st.width, st.current_total_height())
    } else {
        "Scrolling Screen...".to_string()
    };

    let bh = 24.0 * s;
    let by = fy + fh - bh - 8.0 * s;
    let close_w = 24.0 * s;
    sess.btn_close = Rect {
        x1: (fx + fw - 8.0 * s - close_w).round() as i32,
        y1: by.round() as i32,
        x2: (fx + fw - 8.0 * s).round() as i32,
        y2: (by + bh).round() as i32,
    };
    if done {
        let bw1 = 76.0 * s;
        let bw2 = 54.0 * s;
        sess.btn_stop_or_save = Rect {
            x1: (fx + 10.0 * s).round() as i32,
            y1: by.round() as i32,
            x2: (fx + 10.0 * s + bw1).round() as i32,
            y2: (by + bh).round() as i32,
        };
        sess.btn_pin_or_copy = Rect {
            x1: sess.btn_stop_or_save.x2 + (6.0 * s).round() as i32,
            y1: by.round() as i32,
            x2: sess.btn_stop_or_save.x2 + (6.0 * s + bw2).round() as i32,
            y2: (by + bh).round() as i32,
        };
    } else {
        let bw = 82.0 * s;
        sess.btn_stop_or_save = Rect {
            x1: (fx + 10.0 * s).round() as i32,
            y1: by.round() as i32,
            x2: (fx + 10.0 * s + bw).round() as i32,
            y2: (by + bh).round() as i32,
        };
        sess.btn_pin_or_copy = Rect { x1: 0, y1: 0, x2: 0, y2: 0 };
    }

    let r1 = sess.btn_stop_or_save;
    let r2 = sess.btn_pin_or_copy;
    let rc = sess.btn_close;
    gp.with_hdc_layered(sess.hud_surface.hdc, |g| {
        g.draw_soft_shadow(fx, fy, fw, fh, radius, 8.0 * s, 0.95);
        g.fill_rounded_rect(fx, fy, fw, fh, radius, Color::rgb(15, 19, 28));
        g.stroke_rounded_rect(fx + 0.5, fy + 0.5, fw - 1.0, fh - 1.0, radius, Color::rgba(224, 190, 130, 155), 1.0 * s);
        let bg1 = if done { Color::rgb(37, 99, 235) } else { Color::rgb(224, 190, 130) };
        g.fill_rounded_rect(r1.x1 as f32, r1.y1 as f32, r1.width() as f32, r1.height() as f32, 7.0 * s, bg1);
        if done {
            g.fill_rounded_rect(r2.x1 as f32, r2.y1 as f32, r2.width() as f32, r2.height() as f32, 7.0 * s, Color::rgb(34, 41, 56));
        }
        g.fill_rounded_rect(rc.x1 as f32, rc.y1 as f32, rc.width() as f32, rc.height() as f32, 7.0 * s, Color::rgb(64, 28, 34));
    });

    let line_rect = Rect {
        x1: (fx + 11.0 * s).round() as i32,
        y1: (fy + 7.0 * s).round() as i32,
        x2: (fx + fw - 11.0 * s).round() as i32,
        y2: (fy + 29.0 * s).round() as i32,
    };
    let fg1 = if done { Color::rgb(255, 255, 255) } else { Color::rgb(12, 15, 22) };
    with_layered_cleartype_text(&mut sess.hud_surface, |hdc| {
        draw_cleartype_text(hdc, &line, line_rect, 13.5 * s, FW_SEMIBOLD, TextAlign::Left, Color::rgb(248, 250, 252));
        draw_cleartype_text(hdc, if done { tr(lang, "scroll_save") } else { tr(lang, "scroll_stop") }, r1, 12.5 * s, FW_SEMIBOLD, TextAlign::Center, fg1);
        if done {
            draw_cleartype_text(hdc, tr(lang, "scroll_pin"), r2, 12.5 * s, FW_SEMIBOLD, TextAlign::Center, Color::rgb(241, 245, 249));
        }
        draw_cleartype_text(hdc, "×", rc, 14.5 * s, FW_BOLD, TextAlign::Center, Color::rgb(248, 113, 113));
    });
    present_layered_surface(sess.hud_hwnd, sess.hud_x, sess.hud_y, &sess.hud_surface, alpha);
}

fn finish_scrolling_capture() {
    let lang = current_lang();
    let show_notifs = notifications_enabled();
    let finalized = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        let sess = state.scroll.as_mut()?;
        unsafe { KillTimer(sess.hud_hwnd, SCROLL_STEP_TIMER_ID); }
        let img = sess.stitcher.take()?.finalize();
        sess.result_img = Some(img.clone());
        sess.phase = ScrollPhase::DonePreview;
        sess.done_start_ms = Some(now_ms());
        if show_notifs {
            render_scroll_hud(sess, &state.gp, state.ui_scale, lang, 255);
            unsafe {
                ShowWindow(sess.hud_hwnd, SW_SHOWNOACTIVATE);
                // Auto-dismiss smoothly after 3.2 seconds (zero manual closing needed!)
                SetTimer(sess.hud_hwnd, SCROLL_AUTOHIDE_TIMER_ID, 25, null());
            }
        }
        Some(img)
    });

    if let Some(img) = finalized {
        let _ = deliver_captured_image(img, "Full-Page");
    }
    if !show_notifs {
        stop_scrolling_session_cleanup();
    }
}

fn stop_scrolling_session_cleanup() {
    let old = STATE.with(|c| c.borrow_mut().as_mut().and_then(|s| s.scroll.take().map(|sc| sc.hud_hwnd)));
    if let Some(h) = old {
        unsafe {
            KillTimer(h, SCROLL_STEP_TIMER_ID);
            KillTimer(h, SCROLL_AUTOHIDE_TIMER_ID);
            DestroyWindow(h);
        }
    }
}

// =========================================================================
// 6. ALWAYS-ON-TOP PINNED FLOATING SCREENSHOTS
// =========================================================================

fn spawn_pin_window(img: BgraBuffer) {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        let Ok(surface) = DibSurface::from_bgra(&img) else { return };

        let (scr_w, scr_h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let max_init_w = (scr_w as f32 * 0.65).max(320.0);
        let max_init_h = (scr_h as f32 * 0.65).max(240.0);
        let init_zoom = (max_init_w / img.width as f32).min(max_init_h / img.height as f32).min(1.0).max(0.35);

        let win_w = ((img.width as f32) * init_zoom).round().max(48.0) as i32;
        let win_h = ((img.height as f32) * init_zoom).round().max(48.0) as i32;
        let offset = (state.pins.len() as i32 % 6) * 28;
        let x = ((scr_w - win_w) / 2 + offset).clamp(20, (scr_w - win_w - 20).max(20));
        let y = ((scr_h - win_h) / 2 + offset).clamp(20, (scr_h - win_h - 20).max(20));

        let cls = to_wide("LEHASnapPin");
        let title = to_wide("LEHA Snap Pinned Shot");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                x,
                y,
                win_w,
                win_h,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        unsafe {
            SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            InvalidateRect(hwnd, null(), 0);
        }

        state.pins.push(PinWindowState {
            hwnd,
            x,
            y,
            zoom: init_zoom,
            opacity: 255,
            image: img,
            surface,
            dragging: false,
            drag_offset: Point { x: 0, y: 0 },
        });
    });
    show_hud_toast("Screenshot Pinned", "Drag:Move • Wheel:Zoom • Right-click:Menu", 1800, false);
}

fn close_pin_window(hwnd: HWND) {
    STATE.with(|cell| {
        if let Some(s) = cell.borrow_mut().as_mut() {
            s.pins.retain(|p| p.hwnd != hwnd);
        }
    });
    unsafe { DestroyWindow(hwnd); }
}

// =========================================================================
// 7. ROUNDED LAYERED GLASS SETTINGS WINDOW (WINDOWS RIGHT-ALIGNED CLOSE + 9 HOTKEYS)
// =========================================================================

fn open_settings_window() {
    let existing = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.settings.as_ref().map(|w| w.hwnd)));
    if let Some(hwnd) = existing {
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        return;
    }

    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        let s = state.ui_scale;
        let pad = (22.0 * s).round() as i32;
        let card_w = (840.0 * s).round() as i32;
        let card_h = (618.0 * s).round() as i32;
        let total_w = card_w + pad * 2;
        let total_h = card_h + pad * 2;

        let (scr_w, scr_h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let x = (scr_w - total_w) / 2;
        let y = (scr_h - total_h) / 2;

        let cls = to_wide("LEHASnapSettings");
        let title = to_wide("LEHA Snap — Preferences & Hotkeys");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_LAYERED,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                x,
                y,
                total_w,
                total_h,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        let Ok(surface) = DibSurface::new(total_w as u32, total_h as u32) else {
            unsafe { DestroyWindow(hwnd); }
            return;
        };

        let mut win = SettingsWindowState {
            hwnd,
            x,
            y,
            total_w,
            total_h,
            pad,
            surface,
            draft: state.config.clone(),
            recording_slot: None,
            dragging: false,
            drag_offset: Point { x: 0, y: 0 },
            btn_close: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_lang: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            hk_rects: [Rect { x1: 0, y1: 0, x2: 0, y2: 0 }; 9],
            minus_rects: [Rect { x1: 0, y1: 0, x2: 0, y2: 0 }; 5],
            plus_rects: [Rect { x1: 0, y1: 0, x2: 0, y2: 0 }; 5],
            toggle_rects: [Rect { x1: 0, y1: 0, x2: 0, y2: 0 }; 6],
            btn_reset: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_backup: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_restore: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_ocr_lang: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
            btn_save: Rect { x1: 0, y1: 0, x2: 0, y2: 0 },
        };
        render_settings_window(&mut win, &state.gp, s);
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        state.settings = Some(win);
    });
}

fn close_settings_window() {
    let h = STATE.with(|c| c.borrow_mut().as_mut().and_then(|s| s.settings.take().map(|w| w.hwnd)));
    if let Some(hwnd) = h {
        unsafe { DestroyWindow(hwnd); }
    }
}

fn render_settings_window(win: &mut SettingsWindowState, gp: &GdiPlus, s: f32) {
    win.surface.clear_transparent();
    let sc = |v: f32| -> i32 { (v * s).round().max(1.0) as i32 };
    let lang = UiLang::from_code(&win.draft.language);

    let ox = win.pad;
    let oy = win.pad;
    let cw = win.total_w - win.pad * 2;
    let ch = win.total_h - win.pad * 2;
    let fx = ox as f32;
    let fy = oy as f32;
    let fw = cw as f32;
    let fh = ch as f32;
    let radius = 20.0 * s;

    // Windows-style top-right Close button + EN/VI switcher pill neatly to its left
    win.btn_close = Rect {
        x1: ox + cw - sc(46.0),
        y1: oy + sc(12.0),
        x2: ox + cw - sc(14.0),
        y2: oy + sc(42.0),
    };
    win.btn_lang = Rect {
        x1: win.btn_close.x1 - sc(74.0),
        y1: oy + sc(13.0),
        x2: win.btn_close.x1 - sc(10.0),
        y2: oy + sc(41.0),
    };

    let col1_x = ox + sc(26.0);
    let col1_w = sc(390.0);
    let col2_x = col1_x + col1_w + sc(30.0);
    let col2_w = (ox + cw) - col2_x - sc(26.0);

    // 9 Hotkey rows in exact requested order
    let hk_top = oy + sc(90.0);
    let row_h = sc(46.0);
    for i in 0..9 {
        let ry = hk_top + (i as i32) * row_h;
        let pill_w = sc(132.0);
        let pill_h = sc(31.0);
        win.hk_rects[i] = Rect {
            x1: col1_x + col1_w - pill_w,
            y1: ry + (row_h - pill_h) / 2,
            x2: col1_x + col1_w,
            y2: ry + (row_h + pill_h) / 2,
        };
    }

    // 5 Size steppers
    let sz_top = oy + sc(90.0);
    let sz_row_h = sc(38.0);
    let step_btn = sc(27.0);
    let val_w = sc(60.0);
    for i in 0..5 {
        let ry = sz_top + (i as i32) * sz_row_h;
        let cy = ry + sz_row_h / 2;
        let plus_x2 = col2_x + col2_w;
        win.plus_rects[i] = Rect { x1: plus_x2 - step_btn, y1: cy - step_btn / 2, x2: plus_x2, y2: cy + step_btn / 2 };
        win.minus_rects[i] = Rect { x1: win.plus_rects[i].x1 - val_w - step_btn, y1: cy - step_btn / 2, x2: win.plus_rects[i].x1 - val_w, y2: cy + step_btn / 2 };
    }

    // 6 System toggles
    let tog_top = sz_top + 5 * sz_row_h + sc(12.0);
    let tog_row_h = sc(36.0);
    let tog_w = sc(96.0);
    let tog_h = sc(26.0);
    for i in 0..6 {
        let ry = tog_top + (i as i32) * tog_row_h;
        win.toggle_rects[i] = Rect {
            x1: col2_x + col2_w - tog_w,
            y1: ry + (tog_row_h - tog_h) / 2,
            x2: col2_x + col2_w,
            y2: ry + (tog_row_h + tog_h) / 2,
        };
    }

    let foot_y = oy + ch - sc(54.0);
    let fb_h = sc(35.0);
    win.btn_reset = Rect { x1: ox + sc(26.0), y1: foot_y, x2: ox + sc(118.0), y2: foot_y + fb_h };
    win.btn_backup = Rect { x1: ox + sc(128.0), y1: foot_y, x2: ox + sc(224.0), y2: foot_y + fb_h };
    win.btn_restore = Rect { x1: ox + sc(234.0), y1: foot_y, x2: ox + sc(332.0), y2: foot_y + fb_h };
    win.btn_ocr_lang = Rect { x1: ox + sc(342.0), y1: foot_y, x2: ox + sc(488.0), y2: foot_y + fb_h };
    win.btn_save = Rect { x1: ox + cw - sc(176.0), y1: foot_y, x2: ox + cw - sc(26.0), y2: foot_y + fb_h };

    let hk_keys = ["hk_0", "hk_1", "hk_2", "hk_3", "hk_4", "hk_5", "hk_6", "hk_7", "hk_8"];
    let sz_keys = ["sz_0", "sz_1", "sz_2", "sz_3", "sz_4"];
    let sz_vals = [
        format!("{}%", win.draft.toolbar_scale_pct),
        format!("{} px", win.draft.text_size_px),
        format!("{} px", win.draft.badge_size_px),
        format!("{} px", win.draft.stroke_width_px),
        format!("{} px", win.draft.mosaic_block_size),
    ];

    let tog_keys = ["tog_0", "tog_1", "tog_2", "tog_3", "tog_4", "tog_5"];
    let tog_states = [
        (win.draft.dark_toolbar, if win.draft.dark_toolbar { tr(lang, "val_dark") } else { tr(lang, "val_light") }),
        (win.draft.show_magnifier, if win.draft.show_magnifier { tr(lang, "val_on") } else { tr(lang, "val_off") }),
        (win.draft.batch_paste_files, if win.draft.batch_paste_files { tr(lang, "val_files") } else { tr(lang, "val_strip") }),
        (win.draft.start_with_windows, if win.draft.start_with_windows { tr(lang, "val_on") } else { tr(lang, "val_off") }),
        (win.draft.hide_tray_icon, if win.draft.hide_tray_icon { tr(lang, "val_on") } else { tr(lang, "val_off") }),
        (win.draft.show_notifications, if win.draft.show_notifications { tr(lang, "val_on") } else { tr(lang, "val_off") }),
    ];

    let vi_ready = is_vietnamese_ocr_ready();
    let ocr_pack_lbl = if vi_ready { tr(lang, "btn_ocr_ready") } else { tr(lang, "btn_ocr_pack") };
    let ocr_btn_bg = if vi_ready { Color::rgb(22, 54, 40) } else { Color::rgb(52, 46, 36) };
    let ocr_btn_fg = if vi_ready { Color::rgb(74, 222, 128) } else { Color::rgb(224, 190, 130) };
    let footer_btns = [
        (win.btn_reset, tr(lang, "btn_reset"), Color::rgb(30, 36, 50), Color::rgb(226, 232, 240)),
        (win.btn_backup, tr(lang, "btn_backup"), Color::rgb(30, 36, 50), Color::rgb(226, 232, 240)),
        (win.btn_restore, tr(lang, "btn_restore"), Color::rgb(30, 36, 50), Color::rgb(226, 232, 240)),
        (win.btn_ocr_lang, ocr_pack_lbl, ocr_btn_bg, ocr_btn_fg),
        (win.btn_save, tr(lang, "btn_save_apply"), Color::rgb(37, 99, 235), Color::rgb(255, 255, 255)),
    ];

    gp.with_hdc_layered(win.surface.hdc, |g| {
        g.draw_soft_shadow(fx, fy, fw, fh, radius, 14.0 * s, 1.15);
        // Solid obsidian interior (alpha=255) for zero background bleed-through and peak ClearType sharpness
        g.fill_rounded_rect(fx, fy, fw, fh, radius, Color::rgb(15, 19, 28));
        g.stroke_rounded_rect(fx + 0.5, fy + 0.5, fw - 1.0, fh - 1.0, radius, Color::rgba(224, 190, 130, 145), 1.2);
        g.draw_line(fx + radius, fy + 1.2, fx + fw - radius, fy + 1.2, Color::rgba(255, 255, 255, 65), 1.0);

        let tb_bot = fy + 54.0 * s;
        g.draw_line(fx + 1.0, tb_bot, fx + fw - 1.0, tb_bot, Color::rgba(255, 255, 255, 26), 1.0);
        g.draw_luxury_emblem(fx + 32.0 * s, fy + 27.0 * s, 14.0 * s, 255);

        let rl = win.btn_lang;
        g.fill_rounded_rect(rl.x1 as f32, rl.y1 as f32, rl.width() as f32, rl.height() as f32, 8.0 * s, Color::rgb(46, 42, 34));
        g.stroke_rounded_rect(rl.x1 as f32, rl.y1 as f32, rl.width() as f32, rl.height() as f32, 8.0 * s, Color::rgba(224, 190, 130, 170), 1.0);

        let rc = win.btn_close;
        g.fill_rounded_rect(rc.x1 as f32, rc.y1 as f32, rc.width() as f32, rc.height() as f32, 8.0 * s, Color::rgb(62, 26, 32));
        g.stroke_rounded_rect(rc.x1 as f32, rc.y1 as f32, rc.width() as f32, rc.height() as f32, 8.0 * s, Color::rgba(248, 113, 113, 110), 1.0);

        let div_x = (col1_x + col1_w + sc(15.0)) as f32;
        g.draw_line(div_x, (oy + sc(68.0)) as f32, div_x, (foot_y - sc(16.0)) as f32, Color::rgba(255, 255, 255, 24), 1.0);

        for i in 0..9 {
            let hr = win.hk_rects[i];
            let rec = win.recording_slot == Some(i);
            let (bg, rim) = if rec {
                (Color::rgb(58, 50, 36), Color::rgb(224, 190, 130))
            } else {
                (Color::rgb(26, 32, 46), Color::rgba(255, 255, 255, 42))
            };
            g.fill_rounded_rect(hr.x1 as f32, hr.y1 as f32, hr.width() as f32, hr.height() as f32, 8.0 * s, bg);
            g.stroke_rounded_rect(hr.x1 as f32, hr.y1 as f32, hr.width() as f32, hr.height() as f32, 8.0 * s, rim, 1.0);
        }

        for i in 0..5 {
            let rm = win.minus_rects[i];
            let rp = win.plus_rects[i];
            g.fill_rounded_rect(rm.x1 as f32, rm.y1 as f32, rm.width() as f32, rm.height() as f32, 7.0 * s, Color::rgb(30, 37, 52));
            g.fill_rounded_rect(rp.x1 as f32, rp.y1 as f32, rp.width() as f32, rp.height() as f32, 7.0 * s, Color::rgb(30, 37, 52));
        }

        for i in 0..6 {
            let tr_r = win.toggle_rects[i];
            let (on, _) = tog_states[i];
            let bg = if on { Color::rgb(54, 48, 36) } else { Color::rgb(26, 32, 46) };
            let rim = if on { Color::rgb(224, 190, 130) } else { Color::rgba(255, 255, 255, 40) };
            g.fill_rounded_rect(tr_r.x1 as f32, tr_r.y1 as f32, tr_r.width() as f32, tr_r.height() as f32, 8.0 * s, bg);
            g.stroke_rounded_rect(tr_r.x1 as f32, tr_r.y1 as f32, tr_r.width() as f32, tr_r.height() as f32, 8.0 * s, rim, 1.0);
        }

        g.draw_line(fx + 1.0, (foot_y - sc(12.0)) as f32, fx + fw - 1.0, (foot_y - sc(12.0)) as f32, Color::rgba(255, 255, 255, 24), 1.0);
        for (r, _, bg, _) in footer_btns {
            g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, 9.0 * s, bg);
        }
    });

    let title_str = format!("LEHA Snap v{}  •  {}", APP_VERSION, tr(lang, "set_title"));
    let rec_slot = win.recording_slot;
    let hk_rects = win.hk_rects;
    let minus_rects = win.minus_rects;
    let plus_rects = win.plus_rects;
    let toggle_rects = win.toggle_rects;
    let btn_lang = win.btn_lang;
    let btn_close = win.btn_close;
    let hk_owned: [String; 9] = [
        win.draft.hk_region_quick.clone(),
        win.draft.hk_region_edit.clone(),
        win.draft.hk_window_quick.clone(),
        win.draft.hk_window_edit.clone(),
        win.draft.hk_full_quick.clone(),
        win.draft.hk_full_edit.clone(),
        win.draft.hk_scroll_capture.clone(),
        win.draft.hk_batch_toggle.clone(),
        win.draft.hk_ocr_region.clone(),
    ];

    with_layered_cleartype_text(&mut win.surface, |hdc| {
        draw_cleartype_text(hdc, &title_str, Rect { x1: ox + sc(56.0), y1: oy + sc(8.0), x2: btn_lang.x1 - sc(12.0), y2: oy + sc(46.0) }, 16.5 * s, FW_BOLD, TextAlign::Left, Color::rgb(248, 250, 252));
        draw_cleartype_text(hdc, lang.badge_label(), btn_lang, 13.0 * s, FW_BOLD, TextAlign::Center, Color::rgb(224, 190, 130));
        draw_cleartype_text(hdc, "×", btn_close, 18.0 * s, FW_BOLD, TextAlign::Center, Color::rgb(248, 113, 113));

        draw_cleartype_text(hdc, tr(lang, "set_col_hk"), Rect { x1: col1_x, y1: oy + sc(64.0), x2: col1_x + col1_w, y2: oy + sc(84.0) }, 11.5 * s, FW_BOLD, TextAlign::Left, Color::rgb(224, 190, 130));
        draw_cleartype_text(hdc, tr(lang, "set_col_sz"), Rect { x1: col2_x, y1: oy + sc(64.0), x2: col2_x + col2_w, y2: oy + sc(84.0) }, 11.5 * s, FW_BOLD, TextAlign::Left, Color::rgb(224, 190, 130));

        for i in 0..9 {
            let ry = hk_top + (i as i32) * row_h;
            draw_cleartype_text(hdc, tr(lang, hk_keys[i]), Rect { x1: col1_x, y1: ry, x2: col1_x + col1_w - sc(138.0), y2: ry + row_h }, 14.5 * s, FW_NORMAL, TextAlign::Left, Color::rgb(236, 241, 248));
            let display = if rec_slot == Some(i) {
                tr(lang, "hk_press")
            } else if hk_owned[i].is_empty() {
                tr(lang, "hk_disabled")
            } else {
                hk_owned[i].as_str()
            };
            draw_cleartype_text(hdc, display, hk_rects[i], 13.0 * s, FW_SEMIBOLD, TextAlign::Center, Color::rgb(248, 250, 252));
        }

        for i in 0..5 {
            let ry = sz_top + (i as i32) * sz_row_h;
            let rm = minus_rects[i];
            let rp = plus_rects[i];
            draw_cleartype_text(hdc, tr(lang, sz_keys[i]), Rect { x1: col2_x, y1: ry, x2: rm.x1 - sc(8.0), y2: ry + sz_row_h }, 14.5 * s, FW_NORMAL, TextAlign::Left, Color::rgb(236, 241, 248));
            draw_cleartype_text(hdc, "−", rm, 16.0 * s, FW_BOLD, TextAlign::Center, Color::rgb(248, 250, 252));
            draw_cleartype_text(hdc, &sz_vals[i], Rect { x1: rm.x2, y1: rm.y1, x2: rp.x1, y2: rm.y2 }, 13.8 * s, FW_SEMIBOLD, TextAlign::Center, Color::rgb(224, 190, 130));
            draw_cleartype_text(hdc, "+", rp, 16.0 * s, FW_BOLD, TextAlign::Center, Color::rgb(248, 250, 252));
        }

        for i in 0..6 {
            let ry = tog_top + (i as i32) * tog_row_h;
            let (on, label) = tog_states[i];
            let fg = if on { Color::rgb(248, 250, 252) } else { Color::rgb(148, 163, 184) };
            draw_cleartype_text(hdc, tr(lang, tog_keys[i]), Rect { x1: col2_x, y1: ry, x2: toggle_rects[i].x1 - sc(8.0), y2: ry + tog_row_h }, 14.5 * s, FW_NORMAL, TextAlign::Left, Color::rgb(236, 241, 248));
            draw_cleartype_text(hdc, label, toggle_rects[i], 13.0 * s, FW_SEMIBOLD, TextAlign::Center, fg);
        }

        for (r, txt_btn, _, fg) in footer_btns {
            draw_cleartype_text(hdc, txt_btn, r, 13.5 * s, FW_SEMIBOLD, TextAlign::Center, fg);
        }
    });
    present_layered_surface(win.hwnd, win.x, win.y, &win.surface, 255);
}

// =========================================================================
// 8. 120 FPS CAPTURE OVERLAY SESSION
// =========================================================================

fn start_capture_overlay(mode: CaptureMode) {
    close_custom_tray_menu();

    let existing = STATE.with(|cell| {
        cell.borrow().as_ref().and_then(|s| s.overlay.as_ref().map(|o| o.hwnd))
    });
    if existing.is_some() {
        return;
    }

    let hidden_wins = STATE.with(|c| {
        let g = c.borrow();
        let b = g.as_ref().and_then(|s| s.batch.as_ref().map(|x| x.hwnd));
        let st = g.as_ref().and_then(|s| s.settings.as_ref().map(|x| x.hwnd));
        (b, st)
    });
    if let Some(h) = hidden_wins.0 { unsafe { ShowWindow(h, SW_HIDE); } }
    if let Some(h) = hidden_wins.1 { unsafe { ShowWindow(h, SW_HIDE); } }

    let captured = DibSurface::capture_virtual_screen();

    if let Some(h) = hidden_wins.0 { unsafe { ShowWindow(h, SW_SHOWNOACTIVATE); } }

    let (vx, vy, surf_orig) = match captured {
        Ok(res) => res,
        Err(err) => {
            show_hud_toast("Capture Failed", &err, 2000, true);
            return;
        }
    };

    // Only enumerate DWM windows when mode uses window hover/snap (makes QuickRegionCopy & OcrRegion even faster!)
    let windows = if matches!(
        mode,
        CaptureMode::RegionEdit | CaptureMode::QuickWindowCopy | CaptureMode::WindowEdit
    ) {
        enumerate_visible_windows(vx, vy)
    } else {
        Vec::new()
    };

    let w = surf_orig.width;
    let h = surf_orig.height;
    let (Ok(mut surf_bright), Ok(mut surf_dimmed), Ok(surf_back)) =
        (DibSurface::new(w, h), DibSurface::new(w, h), DibSurface::new(w, h))
    else {
        show_hud_toast("Memory Error", "Could not allocate capture surfaces", 2000, true);
        return;
    };

    surf_bright.copy_from(&surf_orig);
    surf_dimmed.fill_dimmed_from(&surf_orig, 134);

    let primary_h = unsafe { GetSystemMetrics(SM_CYSCREEN).max(720) as u32 };
    let ui_scale = query_ui_scale(primary_h);
    let mut cur_pt = POINT::default();
    unsafe { GetCursorPos(&mut cur_pt); }
    let local_cur = Point { x: cur_pt.x - vx, y: cur_pt.y - vy };

    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        state.ui_scale = ui_scale;
        let lang = UiLang::from_code(&state.config.language);

        let cls = to_wide("LEHASnapOverlay");
        let title = to_wide("LEHA Snap Capture Overlay");
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                vx,
                vy,
                w as i32,
                h as i32,
                null_mut(),
                null_mut(),
                state.hinstance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            return;
        }

        let initial_sel = if mode == CaptureMode::FullscreenEdit {
            Some(Rect { x1: 0, y1: 0, x2: w as i32, y2: h as i32 })
        } else {
            None
        };
        let initial_hover_win = if initial_sel.is_none() && !windows.is_empty() {
            find_window_at(&windows, local_cur)
        } else {
            None
        };

        let t0 = now_ms();
        let mut session = OverlaySession {
            hwnd,
            mode,
            windows,
            hovered_window: initial_hover_win,
            surf_orig,
            surf_bright,
            surf_dimmed,
            surf_back,
            dirty_bright: false,
            needs_compose: true,
            settings_dirty: false,
            ui_scale,
            lang,
            selection: initial_sel,
            active_tool: ToolKind::Move,
            color_index: state.config.default_color_index,
            toolbar_scale_pct: state.config.toolbar_scale_pct,
            text_size_px: state.config.text_size_px,
            badge_size_px: state.config.badge_size_px,
            stroke_width_px: state.config.stroke_width_px,
            mosaic_block_size: state.config.mosaic_block_size,
            dark_toolbar: state.config.dark_toolbar,
            show_magnifier: state.config.show_magnifier,
            annotations: AnnotationStack::new(),
            preview: None,
            drag_mode: DragMode::None,
            typing_origin: None,
            typing_text: String::new(),
            cursor_pt: local_cur,
            hovered_btn: None,
            hovered_tooltip: tr(lang, "tip_default").to_string(),
            open_ms: t0,
            last_tick_ms: t0,
            // Instant scrim ready for Quick modes so there's zero fade wait!
            scrim_progress: if matches!(
                mode,
                CaptureMode::QuickRegionCopy | CaptureMode::QuickWindowCopy | CaptureMode::FullscreenEdit
            ) {
                1.0
            } else {
                0.0
            },
            tb_progress: 0.0,
            hover_pill_x: 0.0,
            hover_pill_alpha: 0.0,
        };
        let batch_on = state.batch.is_some();
        session.compose_frame(&state.gp, batch_on);
        session.needs_compose = false;
        state.overlay = Some(session);

        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            SetTimer(hwnd, OVERLAY_ANIM_TIMER_ID, 12, null());
            InvalidateRect(hwnd, null(), 0);
        }
    });
}

fn find_window_at(windows: &[WindowInfo], pt: Point) -> Option<usize> {
    for (i, w) in windows.iter().enumerate() {
        if w.rect.contains(pt.x, pt.y) {
            return Some(i);
        }
    }
    None
}

fn close_capture_session() {
    let hwnd_to_close = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        if let Some(ov) = state.overlay.take() {
            // Only flush settings.json to disk when something actually changed (zero disk lag on quick capture!)
            if ov.settings_dirty {
                state.config.toolbar_scale_pct = ov.toolbar_scale_pct;
                state.config.text_size_px = ov.text_size_px;
                state.config.badge_size_px = ov.badge_size_px;
                state.config.stroke_width_px = ov.stroke_width_px;
                state.config.mosaic_block_size = ov.mosaic_block_size;
                state.config.default_color_index = ov.color_index;
                state.config.show_magnifier = ov.show_magnifier;
                state.config.language = ov.lang.code().to_string();
                let _ = state.config.save_default();
            }
            return Some(ov.hwnd);
        }
        None
    });
    if let Some(hwnd) = hwnd_to_close {
        unsafe {
            KillTimer(hwnd, OVERLAY_ANIM_TIMER_ID);
            DestroyWindow(hwnd);
        }
    }
}

fn show_about_dialog(hwnd: HWND) {
    let body = format!(
        "{} v{}\nUltra-Lightweight Native Windows Screenshot, OCR & Annotation Studio\n\n{}\nLicense: {}\nRepository: https://github.com/leha-os/leha-snap\n\n• Instant Zero-Copy Quick Capture & 120 FPS Frosted-Glass Dock\n• 9 Customizable Global Hotkeys & ClearType Sharp UI (EN/VI)\n• Native Offline Vietnamese/English OCR -> Auto-Copy\n• Current-Monitor Full-Page Auto-Scrolling Stitcher\n• Batch Multi-Capture & Paste All (Files/Strip)\n• Silent Windows Background Service Mode (Optional Hide Tray Icon)",
        APP_NAME, APP_VERSION, APP_COPYRIGHT, APP_LICENSE
    );
    show_message_box(hwnd, &format!("About {}", APP_NAME), &body, MB_OK | MB_ICONINFORMATION);
}

fn run_update_check_dialog(hwnd: HWND) {
    match check_for_updates() {
        UpdateStatus::UpToDate { current } => {
            show_message_box(hwnd, "LEHA Snap Update Check", &format!("You are running the latest version (v{}).", current), MB_OK | MB_ICONINFORMATION);
        }
        UpdateStatus::UpdateAvailable(info) => {
            let msg = format!(
                "A new version of LEHA Snap is available!\n\nCurrent: v{}\nLatest: {} ({})\n\nRelease Notes:\n{}\n\nOpen the official GitHub Release page to download?",
                APP_VERSION, info.version, info.title, info.notes
            );
            if show_message_box(hwnd, "LEHA Snap Update Available", &msg, MB_YESNO | MB_ICONINFORMATION) == IDYES {
                open_url_in_browser(&info.html_url);
            }
        }
        UpdateStatus::Error(err) => {
            let msg = format!("Could not verify updates automatically:\n{}\n\nOpen {} manually?", err, RELEASES_PAGE_URL);
            if show_message_box(hwnd, "LEHA Snap Update Check", &msg, MB_YESNO | MB_ICONWARNING) == IDYES {
                open_url_in_browser(RELEASES_PAGE_URL);
            }
        }
    }
}

impl OverlaySession {
    fn scaled_stroke(&self) -> i32 {
        ((self.stroke_width_px as f32) * self.ui_scale).round().max(1.0) as i32
    }

    fn scaled_text_px(&self) -> i32 {
        ((self.text_size_px as f32) * self.ui_scale).round().max(12.0) as i32
    }

    fn scaled_badge_radius(&self) -> i32 {
        ((self.badge_size_px as f32) * self.ui_scale).round().max(10.0) as i32
    }

    fn scaled_mosaic_block(&self) -> u32 {
        ((self.mosaic_block_size as f32) * self.ui_scale).round().clamp(4.0, 64.0) as u32
    }

    fn active_size_label(&self) -> String {
        match self.active_tool {
            ToolKind::Move => format!("Bar {}%", self.toolbar_scale_pct),
            ToolKind::Text => format!("Txt {}px", self.text_size_px),
            ToolKind::AutoNumber => format!("Num {}px", self.badge_size_px),
            ToolKind::Mosaic => format!("Blr {}px", self.mosaic_block_size),
            _ => format!("Pen {}px", self.stroke_width_px),
        }
    }

    fn adjust_active_size(&mut self, delta: i32, force_toolbar: bool) {
        if force_toolbar || self.active_tool == ToolKind::Move {
            self.toolbar_scale_pct = (self.toolbar_scale_pct as i32 + delta * 5).clamp(70, 160) as u32;
        } else {
            match self.active_tool {
                ToolKind::Text => {
                    self.text_size_px = (self.text_size_px as i32 + delta * 2).clamp(12, 72) as u32;
                }
                ToolKind::AutoNumber => {
                    self.badge_size_px = (self.badge_size_px as i32 + delta * 2).clamp(10, 42) as u32;
                }
                ToolKind::Mosaic => {
                    self.mosaic_block_size = (self.mosaic_block_size as i32 + delta * 2).clamp(4, 48) as u32;
                }
                _ => {
                    self.stroke_width_px = (self.stroke_width_px as i32 + delta).clamp(1, 20) as u32;
                }
            }
        }
        self.settings_dirty = true;
        self.needs_compose = true;
    }

    fn should_show_toolbar(&self) -> bool {
        matches!(
            self.mode,
            CaptureMode::RegionEdit | CaptureMode::FullscreenEdit | CaptureMode::WindowEdit
        ) && self.selection.is_some()
            && !matches!(self.drag_mode, DragMode::Selecting)
    }

    fn current_toolbar_layout(&self) -> Option<ToolbarLayout> {
        if !self.should_show_toolbar() {
            return None;
        }
        let sel = self.selection?;
        let slide_y = ((1.0 - ease_out_cubic(self.tb_progress)) * 12.0 * self.ui_scale).round() as i32;
        ToolbarLayout::compute(
            sel,
            self.surf_orig.width as i32,
            self.surf_orig.height as i32,
            self.ui_scale,
            self.toolbar_scale_pct,
            slide_y,
        )
    }

    fn hit_test_resize_handle(&self, pt: Point) -> Option<ResizeHandle> {
        if matches!(
            self.mode,
            CaptureMode::QuickRegionCopy | CaptureMode::QuickWindowCopy | CaptureMode::OcrRegion
        ) {
            return None;
        }
        let sel = self.selection?.normalized();
        let tol = (10.0 * self.ui_scale).round().max(9.0) as i32;
        let mx = (sel.x1 + sel.x2) / 2;
        let my = (sel.y1 + sel.y2) / 2;
        for (kind, hx, hy) in [
            (ResizeHandle::TopLeft, sel.x1, sel.y1),
            (ResizeHandle::Top, mx, sel.y1),
            (ResizeHandle::TopRight, sel.x2, sel.y1),
            (ResizeHandle::Left, sel.x1, my),
            (ResizeHandle::Right, sel.x2, my),
            (ResizeHandle::BottomLeft, sel.x1, sel.y2),
            (ResizeHandle::Bottom, mx, sel.y2),
            (ResizeHandle::BottomRight, sel.x2, sel.y2),
        ] {
            if (pt.x - hx).abs() <= tol && (pt.y - hy).abs() <= tol {
                return Some(kind);
            }
        }
        None
    }

    fn apply_resize_handle(&mut self, handle: ResizeHandle, pt: Point) {
        if let Some(sel) = self.selection.as_mut() {
            let max_w = self.surf_orig.width as i32;
            let max_h = self.surf_orig.height as i32;
            let px = pt.x.clamp(0, max_w);
            let py = pt.y.clamp(0, max_h);
            match handle {
                ResizeHandle::TopLeft => { sel.x1 = px; sel.y1 = py; }
                ResizeHandle::Top => { sel.y1 = py; }
                ResizeHandle::TopRight => { sel.x2 = px; sel.y1 = py; }
                ResizeHandle::Left => { sel.x1 = px; }
                ResizeHandle::Right => { sel.x2 = px; }
                ResizeHandle::BottomLeft => { sel.x1 = px; sel.y2 = py; }
                ResizeHandle::Bottom => { sel.y2 = py; }
                ResizeHandle::BottomRight => { sel.x2 = px; sel.y2 = py; }
            }
        }
    }

    fn sync_bright_surface(&mut self, gp: &GdiPlus) {
        if !self.dirty_bright {
            return;
        }
        self.surf_bright.copy_from(&self.surf_orig);
        for ann in &self.annotations.items {
            gp.render_annotation(&mut self.surf_bright, ann);
        }
        self.dirty_bright = false;
    }

    fn export_selected_image(&mut self, gp: &GdiPlus) -> Result<BgraBuffer, String> {
        let sel = self.selection.ok_or_else(|| "Select a region first".to_string())?;
        self.commit_typing();
        self.sync_bright_surface(gp);
        self.surf_bright.crop_to_bgra(sel)
    }

    fn commit_typing(&mut self) {
        if let Some(origin) = self.typing_origin.take() {
            if !self.typing_text.trim().is_empty() {
                let text_px = self.scaled_text_px();
                let color = PALETTE[self.color_index];
                self.annotations.push(Annotation::Text {
                    origin,
                    content: self.typing_text.clone(),
                    color,
                    scale: text_px,
                });
                self.dirty_bright = true;
            }
            self.typing_text.clear();
        }
    }

    fn step_animations(&mut self, now: u64) -> bool {
        let dt = ((now.saturating_sub(self.last_tick_ms)) as f32 / 1000.0).clamp(0.001, 0.05);
        self.last_tick_ms = now;
        let mut dirty = false;

        let target_scrim = ((now.saturating_sub(self.open_ms)) as f32 / 120.0).clamp(0.0, 1.0);
        if self.scrim_progress < 0.999 && (self.scrim_progress - target_scrim).abs() > 0.002 {
            self.scrim_progress = target_scrim;
            dirty = true;
        }

        let target_tb = if self.should_show_toolbar() { 1.0 } else { 0.0 };
        if (self.tb_progress - target_tb).abs() > 0.004 {
            let k = 1.0 - (-20.0 * dt).exp();
            self.tb_progress += (target_tb - self.tb_progress) * k;
            if (self.tb_progress - target_tb).abs() <= 0.005 {
                self.tb_progress = target_tb;
            }
            dirty = true;
        }

        let target_hover_a = if self.hovered_btn.is_some() && self.should_show_toolbar() { 1.0 } else { 0.0 };
        if (self.hover_pill_alpha - target_hover_a).abs() > 0.005 {
            let k = 1.0 - (-24.0 * dt).exp();
            self.hover_pill_alpha += (target_hover_a - self.hover_pill_alpha) * k;
            if (self.hover_pill_alpha - target_hover_a).abs() <= 0.006 {
                self.hover_pill_alpha = target_hover_a;
            }
            dirty = true;
        }
        if let (Some(idx), Some(tb)) = (self.hovered_btn, self.current_toolbar_layout()) {
            let target_x = tb.btn_rects[idx].x1 as f32;
            if self.hover_pill_x == 0.0 || (self.hover_pill_x - target_x).abs() > 450.0 {
                self.hover_pill_x = target_x;
            } else if (self.hover_pill_x - target_x).abs() > 0.4 {
                let k = 1.0 - (-26.0 * dt).exp();
                self.hover_pill_x += (target_x - self.hover_pill_x) * k;
                dirty = true;
            }
        }
        dirty
    }

    fn compose_frame(&mut self, gp: &GdiPlus, batch_on: bool) {
        self.sync_bright_surface(gp);

        let sw = self.surf_orig.width as i32;
        let sh = self.surf_orig.height as i32;

        let hover_win_rect = if self.selection.is_none()
            && matches!(
                self.mode,
                CaptureMode::QuickWindowCopy | CaptureMode::WindowEdit | CaptureMode::RegionEdit
            )
        {
            self.hovered_window.and_then(|idx| self.windows.get(idx)).map(|w| w.rect)
        } else {
            None
        };
        let active_bright_rect = self.selection.or(hover_win_rect);

        // 1. Hardware BitBlt background composition
        if self.scrim_progress < 0.995 {
            self.surf_back.copy_from(&self.surf_bright);
            let alpha = (ease_out_cubic(self.scrim_progress) * 124.0) as u8;
            let scrim = Color::rgba(6, 9, 15, alpha);
            gp.with_hdc(self.surf_back.hdc, |g| {
                if let Some(sel_raw) = active_bright_rect {
                    let s = sel_raw.normalized();
                    g.fill_rect(0.0, 0.0, sw as f32, s.y1.max(0) as f32, scrim);
                    g.fill_rect(0.0, s.y2.max(0) as f32, sw as f32, (sh - s.y2).max(0) as f32, scrim);
                    g.fill_rect(0.0, s.y1.max(0) as f32, s.x1.max(0) as f32, s.height() as f32, scrim);
                    g.fill_rect(s.x2.max(0) as f32, s.y1.max(0) as f32, (sw - s.x2).max(0) as f32, s.height() as f32, scrim);
                } else {
                    g.fill_rect(0.0, 0.0, sw as f32, sh as f32, scrim);
                }
            });
        } else {
            self.surf_back.copy_from(&self.surf_dimmed);
            if let Some(sel_raw) = active_bright_rect {
                self.surf_back.blit_rect_from(&self.surf_bright, sel_raw);
            }
        }

        // 2. Live preview annotation
        if let Some(prev) = self.preview.clone() {
            gp.render_annotation(&mut self.surf_back, &prev);
        }
        if let Some(origin) = self.typing_origin {
            let preview_txt = format!("{}|", self.typing_text);
            let text_px = self.scaled_text_px();
            let text_col = PALETTE[self.color_index];
            gp.render_annotation(
                &mut self.surf_back,
                &Annotation::Text {
                    origin,
                    content: preview_txt,
                    color: text_col,
                    scale: text_px,
                },
            );
        }

        let s = self.ui_scale;
        let dark = self.dark_toolbar;
        let lang = self.lang;

        // Top mode banner while selecting
        if self.selection.is_none() {
            let banner_key = match self.mode {
                CaptureMode::QuickRegionCopy => "banner_quick_region",
                CaptureMode::QuickWindowCopy => "banner_window_quick",
                CaptureMode::WindowEdit => "banner_window_edit",
                CaptureMode::OcrRegion => "banner_ocr_region",
                CaptureMode::FullscreenEdit => "banner_full_edit",
                CaptureMode::RegionEdit => "banner_region_edit",
            };
            let banner_txt = tr(lang, banner_key);
            let (tw, _) = measure_cleartype_text(self.surf_back.hdc, banner_txt, 14.0 * s, FW_SEMIBOLD);
            let bw = (tw + (36.0 * s).round() as i32).min(sw - 32);
            let bh = (36.0 * s).round() as i32;
            let bx = ((sw - bw) / 2).max(16);
            let by = (16.0 * s).round() as i32;
            let b_rect = Rect { x1: bx, y1: by, x2: bx + bw, y2: by + bh };
            self.surf_back.apply_frosted_glass(b_rect, 11.0 * s, (9.0 * s).round() as i32, Color::rgba(14, 18, 26, 220));
            gp.with_hdc(self.surf_back.hdc, |g| {
                g.stroke_rounded_rect(b_rect.x1 as f32, b_rect.y1 as f32, b_rect.width() as f32, b_rect.height() as f32, 11.0 * s, Color::rgba(224, 190, 130, 150), 1.0);
            });
            draw_cleartype_text(self.surf_back.hdc, banner_txt, b_rect, 14.0 * s, FW_SEMIBOLD, TextAlign::Center, Color::rgb(248, 250, 252));
        }

        // 3a. Hover Window Highlight
        if self.selection.is_none() {
            if let Some(idx) = self.hovered_window {
                if let Some(win) = self.windows.get(idx).cloned() {
                    let wr = win.rect.normalized();
                    let short_title: String = win.title.chars().take(34).collect();
                    let lbl = format!("{} • {} × {}", short_title, wr.width(), wr.height());
                    let font_px = 14.0 * s;
                    let (tw, _) = measure_cleartype_text(self.surf_back.hdc, &lbl, font_px, FW_SEMIBOLD);
                    let pill_wi = (tw + (24.0 * s).round() as i32).min(sw - 24);
                    let pill_hi = (28.0 * s).round() as i32;
                    let px1 = wr.x1.clamp(12, (sw - pill_wi - 12).max(12));
                    let py1 = if wr.y1 >= pill_hi + (60.0 * s).round() as i32 {
                        wr.y1 - pill_hi - (8.0 * s).round() as i32
                    } else {
                        (wr.y1 + (10.0 * s).round() as i32).max((58.0 * s).round() as i32)
                    };
                    let pill_rect = Rect { x1: px1, y1: py1, x2: px1 + pill_wi, y2: py1 + pill_hi };
                    self.surf_back.apply_frosted_glass(pill_rect, 8.0 * s, (7.0 * s).round() as i32, Color::rgba(14, 18, 26, 218));

                    let is_win_mode = matches!(self.mode, CaptureMode::QuickWindowCopy | CaptureMode::WindowEdit);
                    let border_col = if is_win_mode { Color::rgba(224, 190, 130, 245) } else { Color::rgba(224, 190, 130, 165) };
                    let border_w = if is_win_mode { 2.5 * s } else { 1.6 * s };
                    gp.with_hdc(self.surf_back.hdc, |g| {
                        g.stroke_rect(wr.x1 as f32, wr.y1 as f32, wr.width() as f32, wr.height() as f32, border_col, border_w);
                        g.stroke_rounded_rect(pill_rect.x1 as f32, pill_rect.y1 as f32, pill_rect.width() as f32, pill_rect.height() as f32, 8.0 * s, Color::rgba(224, 190, 130, 130), 1.0);
                    });
                    draw_cleartype_text(self.surf_back.hdc, &lbl, pill_rect, font_px, FW_SEMIBOLD, TextAlign::Center, Color::rgb(248, 250, 252));
                }
            }
        }

        // 3b. Active Selection border, 8 handles, and frosted-glass dimension pill
        if let Some(sel_raw) = self.selection {
            let sel = sel_raw.normalized();
            let dim_label = format!("{} × {}", sel.width(), sel.height());
            let font_px = 13.8 * s;
            let (tw, _) = measure_cleartype_text(self.surf_back.hdc, &dim_label, font_px, FW_SEMIBOLD);
            let pill_wi = tw + (20.0 * s).round() as i32;
            let pill_hi = (27.0 * s).round() as i32;
            let pill_yi = if sel.y1 >= pill_hi + (10.0 * s).round() as i32 {
                sel.y1 - pill_hi - (8.0 * s).round() as i32
            } else {
                sel.y1 + (8.0 * s).round() as i32
            };
            let pill_rect = Rect { x1: sel.x1, y1: pill_yi, x2: sel.x1 + pill_wi, y2: pill_yi + pill_hi };

            self.surf_back.apply_frosted_glass(pill_rect, 8.0 * s, (7.0 * s).round() as i32, Color::rgba(14, 18, 26, 196));

            gp.with_hdc(self.surf_back.hdc, |g| {
                g.stroke_rect(sel.x1 as f32 - 1.0, sel.y1 as f32 - 1.0, sel.width() as f32 + 2.0, sel.height() as f32 + 2.0, Color::rgba(0, 0, 0, 110), 1.5 * s);
                g.stroke_rect(sel.x1 as f32, sel.y1 as f32, sel.width() as f32, sel.height() as f32, Color::rgba(232, 200, 142, 240), 1.6 * s);

                if matches!(self.mode, CaptureMode::RegionEdit | CaptureMode::FullscreenEdit | CaptureMode::WindowEdit) {
                    let mx = (sel.x1 + sel.x2) as f32 * 0.5;
                    let my = (sel.y1 + sel.y2) as f32 * 0.5;
                    let hr_out = 5.0 * s;
                    let hr_in = 3.0 * s;
                    for (hx, hy) in [
                        (sel.x1 as f32, sel.y1 as f32), (mx, sel.y1 as f32), (sel.x2 as f32, sel.y1 as f32),
                        (sel.x1 as f32, my), (sel.x2 as f32, my),
                        (sel.x1 as f32, sel.y2 as f32), (mx, sel.y2 as f32), (sel.x2 as f32, sel.y2 as f32),
                    ] {
                        g.fill_circle(hx, hy + 1.0 * s, hr_out + 0.8 * s, Color::rgba(0, 0, 0, 70));
                        g.fill_circle(hx, hy, hr_out, Color::rgb(255, 255, 255));
                        g.fill_circle(hx, hy, hr_in, Color::rgb(212, 175, 106));
                    }
                }

                g.stroke_rounded_rect(pill_rect.x1 as f32, pill_rect.y1 as f32, pill_rect.width() as f32, pill_rect.height() as f32, 8.0 * s, Color::rgba(255, 255, 255, 48), 1.0);
            });
            draw_cleartype_text(self.surf_back.hdc, &dim_label, pill_rect, font_px, FW_SEMIBOLD, TextAlign::Center, Color::rgb(248, 250, 252));
        }

        // 4. Live Pixel Magnifier Loupe + HEX Picker (skip in pure Window modes for ultra-clean hover)
        if self.show_magnifier
            && !matches!(self.mode, CaptureMode::QuickWindowCopy | CaptureMode::WindowEdit)
            && (self.selection.is_none() || matches!(self.drag_mode, DragMode::Selecting))
        {
            let lw = (146.0 * s).round() as i32;
            let zoom_h = (94.0 * s).round() as i32;
            let info_h = (42.0 * s).round() as i32;
            let lh = zoom_h + info_h;
            let off = (22.0 * s).round() as i32;

            let lx = if self.cursor_pt.x + off + lw < sw - 8 { self.cursor_pt.x + off } else { (self.cursor_pt.x - off - lw).max(8) };
            let ly = if self.cursor_pt.y + off + lh < sh - 8 { self.cursor_pt.y + off } else { (self.cursor_pt.y - off - lh).max(8) };

            let card_rect = Rect { x1: lx, y1: ly, x2: lx + lw, y2: ly + lh };
            let zoom_rect = Rect { x1: lx + 2, y1: ly + 2, x2: lx + lw - 2, y2: ly + zoom_h };
            let info_rect = Rect { x1: lx, y1: ly + zoom_h, x2: lx + lw, y2: ly + lh };

            let px_col = self.surf_orig.sample_rgb(self.cursor_pt.x, self.cursor_pt.y);
            let hex_str = format!("#{:02X}{:02X}{:02X}", px_col.r, px_col.g, px_col.b);
            let xy_str = format!("{}, {} • Alt+C", self.cursor_pt.x, self.cursor_pt.y);

            gp.with_hdc(self.surf_back.hdc, |g| {
                g.draw_soft_shadow(card_rect.x1 as f32, card_rect.y1 as f32, lw as f32, lh as f32, 10.0 * s, 8.0 * s, 0.9);
            });
            self.surf_back.blit_magnified_from(&self.surf_orig, self.cursor_pt.x, self.cursor_pt.y, zoom_rect, (4.0 * s).round().max(3.0) as i32);
            self.surf_back.apply_frosted_glass(info_rect, 8.0 * s, (6.0 * s).round() as i32, Color::rgba(14, 18, 26, 226));

            gp.with_hdc(self.surf_back.hdc, |g| {
                let zcx = (zoom_rect.x1 + zoom_rect.x2) as f32 * 0.5;
                let zcy = (zoom_rect.y1 + zoom_rect.y2) as f32 * 0.5;
                g.draw_line(zoom_rect.x1 as f32, zcy, zoom_rect.x2 as f32, zcy, Color::rgba(224, 190, 130, 150), 1.0);
                g.draw_line(zcx, zoom_rect.y1 as f32, zcx, zoom_rect.y2 as f32, Color::rgba(224, 190, 130, 150), 1.0);
                g.stroke_rect(zcx - 3.0 * s, zcy - 3.0 * s, 6.0 * s, 6.0 * s, Color::rgb(255, 255, 255), 1.2);
                g.stroke_rounded_rect(card_rect.x1 as f32, card_rect.y1 as f32, lw as f32, lh as f32, 10.0 * s, Color::rgba(224, 190, 130, 165), 1.2);

                let sw_x = lx as f32 + 16.0 * s;
                let sw_y = (ly + zoom_h) as f32 + 13.0 * s;
                g.fill_circle(sw_x, sw_y, 6.0 * s, px_col);
                g.stroke_ellipse(sw_x - 6.0 * s, sw_y - 6.0 * s, 12.0 * s, 12.0 * s, Color::rgba(255, 255, 255, 160), 1.0);
            });
            draw_cleartype_text(self.surf_back.hdc, &hex_str, Rect { x1: lx + (28.0 * s).round() as i32, y1: ly + zoom_h + (2.0 * s).round() as i32, x2: lx + lw - (6.0 * s).round() as i32, y2: ly + zoom_h + (22.0 * s).round() as i32 }, 13.0 * s, FW_BOLD, TextAlign::Left, Color::rgb(248, 250, 252));
            draw_cleartype_text(self.surf_back.hdc, &xy_str, Rect { x1: lx + (10.0 * s).round() as i32, y1: ly + zoom_h + (21.0 * s).round() as i32, x2: lx + lw - (6.0 * s).round() as i32, y2: ly + zoom_h + (39.0 * s).round() as i32 }, 11.5 * s, FW_NORMAL, TextAlign::Left, Color::rgb(176, 188, 208));
        }

        // 5. Original LEHA Snap 4-Zone Frosted-Glass Floating Dock
        if let Some(tb) = self.current_toolbar_layout() {
            let tb_alpha = ease_out_cubic(self.tb_progress).clamp(0.05, 1.0);
            let blur_r = (11.0 * tb.ui_scale).round() as i32;

            let glass_tint = if dark { Color::rgba(16, 20, 29, (190.0 * tb_alpha) as u8) } else { Color::rgba(250, 252, 255, (202.0 * tb_alpha) as u8) };
            let glass_sub_tint = if dark { Color::rgba(16, 20, 29, (182.0 * tb_alpha) as u8) } else { Color::rgba(250, 252, 255, (194.0 * tb_alpha) as u8) };
            let rim_col = if dark { Color::rgba(255, 255, 255, (44.0 * tb_alpha) as u8) } else { Color::rgba(15, 23, 42, (32.0 * tb_alpha) as u8) };
            let top_sheen = if dark { Color::rgba(255, 255, 255, (52.0 * tb_alpha) as u8) } else { Color::rgba(255, 255, 255, (215.0 * tb_alpha) as u8) };
            let sep_col = if dark { Color::rgba(255, 255, 255, (28.0 * tb_alpha) as u8) } else { Color::rgba(15, 23, 42, (26.0 * tb_alpha) as u8) };
            let fg_col = if dark { Color::rgba(241, 245, 249, (255.0 * tb_alpha) as u8) } else { Color::rgba(15, 23, 42, (255.0 * tb_alpha) as u8) };
            let muted_col = if dark { Color::rgba(176, 188, 208, (238.0 * tb_alpha) as u8) } else { Color::rgba(71, 85, 105, (238.0 * tb_alpha) as u8) };

            gp.with_hdc(self.surf_back.hdc, |g| {
                g.draw_soft_shadow(tb.main_capsule.x1 as f32, tb.main_capsule.y1 as f32, tb.main_capsule.width() as f32, tb.main_capsule.height() as f32, tb.radius_main, 10.0 * tb.ui_scale, tb_alpha);
                g.draw_soft_shadow(tb.sub_capsule.x1 as f32, tb.sub_capsule.y1 as f32, tb.sub_capsule.width() as f32, tb.sub_capsule.height() as f32, tb.radius_sub, 8.0 * tb.ui_scale, tb_alpha * 0.85);
            });

            self.surf_back.apply_frosted_glass(tb.main_capsule, tb.radius_main, blur_r, glass_tint);
            self.surf_back.apply_frosted_glass(tb.sub_capsule, tb.radius_sub, blur_r, glass_sub_tint);

            let active_tool = self.active_tool;
            let color_idx = self.color_index;
            let hover_x = self.hover_pill_x;
            let hover_a = self.hover_pill_alpha * tb_alpha;
            let tip_text = self.hovered_tooltip.clone();
            let size_txt = self.active_size_label();
            let lang_lbl = self.lang.badge_label();

            gp.with_hdc(self.surf_back.hdc, |g| {
                g.stroke_rounded_rect(tb.main_capsule.x1 as f32, tb.main_capsule.y1 as f32, tb.main_capsule.width() as f32, tb.main_capsule.height() as f32, tb.radius_main, rim_col, 1.0);
                g.draw_line(tb.main_capsule.x1 as f32 + tb.radius_main, tb.main_capsule.y1 as f32 + 1.0, tb.main_capsule.x2 as f32 - tb.radius_main, tb.main_capsule.y1 as f32 + 1.0, top_sheen, 1.0);

                g.stroke_rounded_rect(tb.sub_capsule.x1 as f32, tb.sub_capsule.y1 as f32, tb.sub_capsule.width() as f32, tb.sub_capsule.height() as f32, tb.radius_sub, rim_col, 1.0);
                g.draw_line(tb.sub_capsule.x1 as f32 + tb.radius_sub, tb.sub_capsule.y1 as f32 + 1.0, tb.sub_capsule.x2 as f32 - tb.radius_sub, tb.sub_capsule.y1 as f32 + 1.0, top_sheen, 1.0);

                for sx in tb.sep_xs {
                    g.draw_line(sx as f32, tb.main_capsule.y1 as f32 + 11.0 * tb.ui_scale, sx as f32, tb.main_capsule.y2 as f32 - 11.0 * tb.ui_scale, sep_col, 1.0);
                }

                if hover_a > 0.02 {
                    let h_rect = tb.btn_rects[0];
                    let hover_fill = if dark { Color::rgba(255, 255, 255, (28.0 * hover_a) as u8) } else { Color::rgba(15, 23, 42, (20.0 * hover_a) as u8) };
                    g.fill_rounded_rect(hover_x, h_rect.y1 as f32, h_rect.width() as f32, h_rect.height() as f32, 9.0 * tb.ui_scale, hover_fill);
                }

                let btn_r = 9.0 * tb.ui_scale;
                for i in 0..BTN_COUNT {
                    let r = tb.btn_rects[i];
                    let is_active = matches!(
                        (i, active_tool),
                        (0, ToolKind::Move) | (1, ToolKind::Pen) | (2, ToolKind::Line) | (3, ToolKind::Arrow)
                            | (4, ToolKind::Rect) | (5, ToolKind::Ellipse) | (6, ToolKind::Highlighter)
                            | (7, ToolKind::Text) | (8, ToolKind::AutoNumber) | (9, ToolKind::Mosaic)
                    ) || (i == 16 && batch_on);

                    let (icon_fg, icon_bg) = if i == 12 {
                        let cta_fill = Color::rgba(37, 99, 235, (240.0 * tb_alpha) as u8);
                        g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, btn_r, cta_fill);
                        g.stroke_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, btn_r, Color::rgba(147, 197, 253, (110.0 * tb_alpha) as u8), 1.0);
                        (Color::rgba(255, 255, 255, (255.0 * tb_alpha) as u8), cta_fill)
                    } else if i == 18 {
                        let ocr_bg = Color::rgba(224, 190, 130, (44.0 * tb_alpha) as u8);
                        g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, btn_r, ocr_bg);
                        (Color::rgba(224, 190, 130, (255.0 * tb_alpha) as u8), ocr_bg)
                    } else if is_active {
                        let act_fill = if i == 16 { Color::rgba(239, 68, 68, (224.0 * tb_alpha) as u8) } else { Color::rgba(224, 190, 130, (236.0 * tb_alpha) as u8) };
                        let fg = if i == 16 { Color::rgb(255, 255, 255) } else { Color::rgb(12, 15, 22) };
                        g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, btn_r, act_fill);
                        (fg, act_fill)
                    } else if i == 14 {
                        (Color::rgba(248, 113, 113, (245.0 * tb_alpha) as u8), glass_tint)
                    } else {
                        (fg_col, glass_tint)
                    };
                    g.draw_tool_icon(i, r, icon_fg, icon_bg, tb.ui_scale);
                }

                let step_bg = if dark { Color::rgba(255, 255, 255, (24.0 * tb_alpha) as u8) } else { Color::rgba(15, 23, 42, (16.0 * tb_alpha) as u8) };
                for r in [tb.size_minus, tb.size_plus] {
                    g.fill_rounded_rect(r.x1 as f32, r.y1 as f32, r.width() as f32, r.height() as f32, 6.0 * tb.ui_scale, step_bg);
                }
                let sub_div_x = (tb.size_plus.x2 as f32) + 10.0 * tb.ui_scale;
                g.draw_line(sub_div_x, tb.sub_capsule.y1 as f32 + 9.0 * tb.ui_scale, sub_div_x, tb.sub_capsule.y2 as f32 - 9.0 * tb.ui_scale, sep_col, 1.0);

                for (i, &col) in PALETTE.iter().enumerate() {
                    let cx = (tb.swatch_start_x + (i as i32) * tb.swatch_step) as f32;
                    let cy = tb.sub_cy as f32;
                    let rr = tb.swatch_r as f32;
                    if i == color_idx {
                        g.fill_circle(cx, cy, rr + 3.0 * tb.ui_scale, Color::rgba(224, 190, 130, (255.0 * tb_alpha) as u8));
                        g.fill_circle(cx, cy, rr + 1.2 * tb.ui_scale, Color::rgba(16, 20, 29, (255.0 * tb_alpha) as u8));
                    } else {
                        g.fill_circle(cx, cy, rr + 1.0 * tb.ui_scale, rim_col);
                    }
                    g.fill_circle(cx, cy, rr, Color::rgba(col.r, col.g, col.b, (255.0 * tb_alpha) as u8));
                }

                let lp = tb.lang_pill;
                g.fill_rounded_rect(lp.x1 as f32, lp.y1 as f32, lp.width() as f32, lp.height() as f32, 7.0 * tb.ui_scale, Color::rgba(224, 190, 130, (44.0 * tb_alpha) as u8));
            });

            let gold_txt = if dark { Color::rgb(224, 190, 130) } else { Color::rgb(154, 110, 46) };
            draw_cleartype_text(self.surf_back.hdc, "−", tb.size_minus, 15.0 * tb.ui_scale, FW_BOLD, TextAlign::Center, fg_col);
            draw_cleartype_text(self.surf_back.hdc, "+", tb.size_plus, 15.0 * tb.ui_scale, FW_BOLD, TextAlign::Center, fg_col);
            draw_cleartype_text(self.surf_back.hdc, &size_txt, tb.size_label, 13.0 * tb.ui_scale, FW_SEMIBOLD, TextAlign::Center, gold_txt);
            if tb.tip_rect.width() > (60.0 * tb.ui_scale) as i32 {
                draw_cleartype_text(self.surf_back.hdc, &tip_text, tb.tip_rect, 12.8 * tb.ui_scale, FW_NORMAL, TextAlign::Center, muted_col);
            }
            draw_cleartype_text(self.surf_back.hdc, lang_lbl, tb.lang_pill, 12.0 * tb.ui_scale, FW_BOLD, TextAlign::Center, gold_txt);
        }
    }

    fn handle_toolbar_click(&mut self, pt: Point) -> Option<ToolbarAction> {
        let tb = self.current_toolbar_layout()?;
        if !tb.contains(pt.x, pt.y) {
            return None;
        }

        for i in 0..BTN_COUNT {
            if tb.btn_rects[i].contains(pt.x, pt.y) {
                self.commit_typing();
                return Some(match i {
                    0 => { self.active_tool = ToolKind::Move; ToolbarAction::Redraw }
                    1 => { self.active_tool = ToolKind::Pen; ToolbarAction::Redraw }
                    2 => { self.active_tool = ToolKind::Line; ToolbarAction::Redraw }
                    3 => { self.active_tool = ToolKind::Arrow; ToolbarAction::Redraw }
                    4 => { self.active_tool = ToolKind::Rect; ToolbarAction::Redraw }
                    5 => { self.active_tool = ToolKind::Ellipse; ToolbarAction::Redraw }
                    6 => { self.active_tool = ToolKind::Highlighter; ToolbarAction::Redraw }
                    7 => { self.active_tool = ToolKind::Text; ToolbarAction::Redraw }
                    8 => { self.active_tool = ToolKind::AutoNumber; ToolbarAction::Redraw }
                    9 => { self.active_tool = ToolKind::Mosaic; ToolbarAction::Redraw }
                    10 => {
                        if self.annotations.undo() {
                            self.dirty_bright = true;
                        }
                        ToolbarAction::Redraw
                    }
                    11 => {
                        if self.annotations.redo() {
                            self.dirty_bright = true;
                        }
                        ToolbarAction::Redraw
                    }
                    12 => ToolbarAction::Copy,
                    13 => ToolbarAction::Save,
                    14 => ToolbarAction::Close,
                    15 => ToolbarAction::Pin,
                    16 => ToolbarAction::ToggleBatch,
                    17 => ToolbarAction::OpenSettings,
                    18 => ToolbarAction::OcrExtract,
                    _ => ToolbarAction::Redraw,
                });
            }
        }

        if tb.size_minus.contains(pt.x, pt.y) {
            self.adjust_active_size(-1, false);
            return Some(ToolbarAction::Redraw);
        }
        if tb.size_plus.contains(pt.x, pt.y) {
            self.adjust_active_size(1, false);
            return Some(ToolbarAction::Redraw);
        }
        if tb.lang_pill.contains(pt.x, pt.y) {
            self.lang = self.lang.toggle();
            self.settings_dirty = true;
            self.hovered_tooltip = tr(self.lang, "tip_default").to_string();
            return Some(ToolbarAction::Redraw);
        }

        let row2_tol = tb.swatch_r + (6.0 * tb.ui_scale).round() as i32;
        if (pt.y - tb.sub_cy).abs() <= row2_tol {
            for i in 0..PALETTE.len() {
                let cx = tb.swatch_start_x + (i as i32) * tb.swatch_step;
                if (pt.x - cx).abs() <= row2_tol {
                    self.color_index = i;
                    self.settings_dirty = true;
                    return Some(ToolbarAction::Redraw);
                }
            }
        }

        Some(ToolbarAction::Redraw)
    }

    fn update_hover(&mut self, pt: Point) -> bool {
        let old_btn = self.hovered_btn;
        let mut new_btn = None;
        let mut new_tip = tr(self.lang, "tip_default");

        if let Some(tb) = self.current_toolbar_layout() {
            if tb.main_capsule.contains(pt.x, pt.y) {
                for (i, r) in tb.btn_rects.iter().enumerate() {
                    if r.contains(pt.x, pt.y) {
                        new_btn = Some(i);
                        new_tip = tr(self.lang, TOOL_TIP_KEYS[i]);
                        break;
                    }
                }
            } else if tb.size_minus.contains(pt.x, pt.y) || tb.size_plus.contains(pt.x, pt.y) {
                new_tip = tr(self.lang, "tip_size_step");
            } else if tb.lang_pill.contains(pt.x, pt.y) {
                new_tip = tr(self.lang, "tip_lang");
            }
        }

        self.hovered_btn = new_btn;
        let tip_changed = self.hovered_tooltip != new_tip;
        if tip_changed {
            self.hovered_tooltip = new_tip.to_string();
        }
        old_btn != new_btn || tip_changed
    }
}

enum ToolbarAction {
    Redraw,
    Copy,
    Save,
    Pin,
    OcrExtract,
    ToggleBatch,
    OpenSettings,
    Close,
}

/// Instant zero-lag copy: hides overlay FIRST (0ms perceived latency), copies directly from DIB to clipboard
/// without intermediate allocation, destroys overlay, and optionally shows a tiny non-blocking HUD toast!
fn perform_instant_copy_and_close() {
    let batch_on = is_batch_active();
    let lang = current_lang();

    let copy_outcome: Option<Result<String, String>> = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        let ov = state.overlay.as_mut()?;
        let sel = match ov.selection {
            Some(s) => s,
            None => return Some(Err("Select a region first".to_string())),
        };
        // Hide overlay immediately so the desktop returns instantaneously!
        unsafe { ShowWindow(ov.hwnd, SW_HIDE); }
        ov.commit_typing();
        ov.sync_bright_surface(&state.gp);

        if !batch_on {
            // Fast path: direct zero-copy DIB -> CF_DIB clipboard transfer (< 2ms!)
            match ov.surf_bright.copy_rect_directly_to_clipboard(state.tray_hwnd, sel) {
                Ok((w, h)) => Some(Ok(format!("{} × {}", w, h))),
                Err(e) => Some(Err(e)),
            }
        } else {
            // Batch path: extract image to queue
            match ov.surf_bright.crop_to_bgra(sel) {
                Ok(img) => {
                    // Handled right after dropping STATE borrow
                    let _ = img;
                    None
                }
                Err(e) => Some(Err(e)),
            }
        }
    });

    if batch_on {
        let extracted = STATE.with(|cell| {
            let mut guard = cell.borrow_mut();
            let state = guard.as_mut()?;
            let ov = state.overlay.as_mut()?;
            Some(ov.export_selected_image(&state.gp))
        });
        close_capture_session();
        if let Some(Ok(img)) = extracted {
            match deliver_captured_image(img, "LEHA Snap") {
                Ok(msg) => show_hud_toast(tr(lang, "copied_toast"), &msg, 1400, false),
                Err(e) => show_hud_toast("Clipboard Error", &e, 2000, true),
            }
        }
        return;
    }

    close_capture_session();
    if let Some(res) = copy_outcome {
        match res {
            Ok(dim_str) => show_hud_toast(tr(lang, "copied_toast"), &dim_str, 1300, false),
            Err(err) => show_hud_toast("Clipboard Error", &err, 2000, true),
        }
    }
}

fn perform_ocr_and_close() {
    let extracted = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        let ov = state.overlay.as_mut()?;
        unsafe { ShowWindow(ov.hwnd, SW_HIDE); }
        Some(ov.export_selected_image(&state.gp))
    });
    close_capture_session();
    match extracted {
        Some(Ok(img)) => trigger_ocr_on_image(img),
        Some(Err(e)) => show_hud_toast("OCR Error", &e, 2000, true),
        None => {}
    }
}

fn perform_pin_and_close() {
    let extracted = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        let ov = state.overlay.as_mut()?;
        unsafe { ShowWindow(ov.hwnd, SW_HIDE); }
        Some(ov.export_selected_image(&state.gp))
    });
    close_capture_session();
    if let Some(Ok(img)) = extracted {
        spawn_pin_window(img);
    }
}

fn perform_save_png_and_close() {
    let export = STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = guard.as_mut()?;
        let ov = state.overlay.as_mut()?;
        Some((ov.hwnd, ov.export_selected_image(&state.gp)))
    });

    if let Some((hwnd, Ok(img))) = export {
        let filter = "PNG Image (*.png)\0*.png\0All Files (*.*)\0*.*\0\0";
        if let Some(path) = save_file_dialog(hwnd, "Save Screenshot - LEHA Snap", filter, "png", "LEHA-Snap-capture.png") {
            match save_bgra_as_png(&path, img.width, img.height, &img.data) {
                Ok(()) => {
                    close_capture_session();
                    show_hud_toast("Saved PNG", &path.to_string_lossy(), 1800, false);
                }
                Err(err) => {
                    show_message_box(hwnd, APP_NAME, &err, MB_OK | MB_ICONWARNING);
                }
            }
        }
    }
}

fn point_from_lparam(lparam: LPARAM) -> Point {
    Point {
        x: (lparam & 0xFFFF) as i16 as i32,
        y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
    }
}

fn wheel_delta_from_wparam(wparam: WPARAM) -> i16 {
    ((wparam >> 16) & 0xFFFF) as i16
}

// =========================================================================
// 9. WINDOW PROCEDURES
// =========================================================================

unsafe extern "system" fn splash_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_TIMER && wparam == SPLASH_ANIM_TIMER_ID {
        let done = STATE.with(|cell| {
            let mut guard = cell.borrow_mut();
            let Some(state) = guard.as_mut() else { return true };
            let Some(sp) = state.splash.as_ref() else { return true };
            let elapsed = now_ms().saturating_sub(sp.start_ms);
            if elapsed < 180 {
                let a = (ease_out_cubic(elapsed as f32 / 180.0) * 255.0) as u8;
                present_layered_surface(sp.hwnd, sp.x, sp.y, &sp.surface, a);
                false
            } else if elapsed < 780 {
                present_layered_surface(sp.hwnd, sp.x, sp.y, &sp.surface, 255);
                false
            } else if elapsed < 980 {
                let t = (elapsed - 780) as f32 / 200.0;
                let a = ((1.0 - ease_out_cubic(t)) * 255.0) as u8;
                present_layered_surface(sp.hwnd, sp.x, sp.y, &sp.surface, a);
                false
            } else {
                true
            }
        });
        if done {
            KillTimer(hwnd, SPLASH_ANIM_TIMER_ID);
            ShowWindow(hwnd, SW_HIDE);
            DestroyWindow(hwnd);
            STATE.with(|cell| {
                if let Some(s) = cell.borrow_mut().as_mut() {
                    s.splash = None;
                }
            });
        }
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn hud_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_TIMER && wparam == HUD_ANIM_TIMER_ID {
        let done = STATE.with(|cell| {
            let guard = cell.borrow();
            let Some(h) = guard.as_ref().and_then(|s| s.hud.as_ref()) else { return true };
            let elapsed = now_ms().saturating_sub(h.start_ms);
            if elapsed < 140 {
                let a = (ease_out_cubic(elapsed as f32 / 140.0) * 255.0) as u8;
                present_layered_surface(h.hwnd, h.x, h.y, &h.surface, a);
                false
            } else if elapsed < 140 + h.hold_ms {
                present_layered_surface(h.hwnd, h.x, h.y, &h.surface, 255);
                false
            } else if elapsed < 340 + h.hold_ms {
                let t = (elapsed - 140 - h.hold_ms) as f32 / 200.0;
                let a = ((1.0 - ease_out_cubic(t)) * 255.0) as u8;
                present_layered_surface(h.hwnd, h.x, h.y, &h.surface, a);
                false
            } else {
                true
            }
        });
        if done {
            KillTimer(hwnd, HUD_ANIM_TIMER_ID);
            ShowWindow(hwnd, SW_HIDE);
            DestroyWindow(hwnd);
            STATE.with(|cell| {
                if let Some(s) = cell.borrow_mut().as_mut() {
                    s.hud = None;
                }
            });
        }
        return 0;
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn tray_menu_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) == WA_INACTIVE {
                close_custom_tray_menu();
            }
            0
        }
        WM_KILLFOCUS => {
            close_custom_tray_menu();
            0
        }
        WM_KEYDOWN => {
            if wparam == VK_ESCAPE {
                close_custom_tray_menu();
            }
            0
        }
        WM_MOUSEMOVE => {
            let pt = point_from_lparam(lparam);
            STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let Some(state) = guard.as_mut() else { return };
                let lang = UiLang::from_code(&state.config.language);
                let Some(tm) = state.tray_menu.as_mut() else { return };
                let mut new_h = None;
                for (i, it) in tm.items.iter().enumerate() {
                    if it.cmd_id != 0 && it.rect.contains(pt.x, pt.y) {
                        new_h = Some(i);
                        break;
                    }
                }
                if new_h != tm.hovered_idx {
                    tm.hovered_idx = new_h;
                    render_tray_menu(tm, &state.gp, state.ui_scale, lang);
                }
            });
            0
        }
        WM_LBUTTONUP => {
            let pt = point_from_lparam(lparam);
            let chosen = STATE.with(|cell| {
                let guard = cell.borrow();
                let tm = guard.as_ref()?.tray_menu.as_ref()?;
                for it in &tm.items {
                    if it.cmd_id != 0 && it.rect.contains(pt.x, pt.y) {
                        return Some(it.cmd_id);
                    }
                }
                None
            });
            close_custom_tray_menu();
            if let Some(cmd) = chosen {
                execute_tray_menu_command(cmd);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn batch_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let pt = point_from_lparam(lparam);
            let clicked_btn = STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let Some(state) = guard.as_mut() else { return None };
                let Some(b) = state.batch.as_mut() else { return None };
                for (i, r) in b.btn_rects.iter().enumerate() {
                    if r.contains(pt.x, pt.y) {
                        return Some(i);
                    }
                }
                b.dragging = true;
                b.drag_offset = pt;
                None
            });

            match clicked_btn {
                Some(0) => start_capture_overlay(CaptureMode::RegionEdit),
                Some(1) => capture_fullscreen_instant_copy(),
                Some(2) => {
                    let msg_opt = STATE.with(|cell| {
                        let mut guard = cell.borrow_mut();
                        let state = guard.as_mut()?;
                        let lang = UiLang::from_code(&state.config.language);
                        state.config.batch_paste_files = !state.config.batch_paste_files;
                        let _ = state.config.save_default();
                        let files_mode = state.config.batch_paste_files;
                        if let Some(b) = state.batch.as_mut() {
                            if !b.items.is_empty() {
                                let _ = sync_batch_clipboard_inner(state.tray_hwnd, b, files_mode);
                            }
                            render_batch_pill(b, &state.gp, state.ui_scale, files_mode, lang);
                        }
                        Some(if files_mode { "Files (CF_HDROP) • Zalo/Telegram/Explorer" } else { "Strip (CF_DIB) • Word/Paint/Single Image" })
                    });
                    if let Some(m) = msg_opt {
                        show_hud_toast("Batch Paste Format", m, 1700, false);
                    }
                }
                Some(3) => {
                    let res = STATE.with(|cell| {
                        let guard = cell.borrow();
                        let state = guard.as_ref().ok_or_else(|| "Unavailable".to_string())?;
                        let b = state.batch.as_ref().ok_or_else(|| "Batch inactive".to_string())?;
                        sync_batch_clipboard_inner(state.tray_hwnd, b, state.config.batch_paste_files)?;
                        Ok::<usize, String>(b.items.len())
                    });
                    match res {
                        Ok(n) => show_hud_toast("Ready to Paste All", &format!("{} shots on clipboard • Ctrl+V", n), 1700, false),
                        Err(e) => show_hud_toast("Batch Queue", &e, 1600, true),
                    }
                }
                Some(4) => save_all_batch_images(),
                Some(5) => stop_batch_mode(),
                None => { SetCapture(hwnd); }
                _ => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            let mut cur = POINT::default();
            GetCursorPos(&mut cur);
            STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                if let Some(b) = guard.as_mut().and_then(|s| s.batch.as_mut()) {
                    if b.dragging {
                        b.x = cur.x - b.drag_offset.x;
                        b.y = cur.y - b.drag_offset.y;
                        present_layered_surface(b.hwnd, b.x, b.y, &b.surface, 255);
                    }
                }
            });
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            STATE.with(|cell| {
                if let Some(b) = cell.borrow_mut().as_mut().and_then(|s| s.batch.as_mut()) {
                    b.dragging = false;
                }
            });
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn pin_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            STATE.with(|cell| {
                if let Some(state) = cell.borrow().as_ref() {
                    if let Some(pin) = state.pins.iter().find(|p| p.hwnd == hwnd) {
                        let dw = ((pin.image.width as f32) * pin.zoom).round().max(32.0) as i32;
                        let dh = ((pin.image.height as f32) * pin.zoom).round().max(32.0) as i32;
                        pin.surface.blit_scaled_to_hdc(hdc, dw, dh);
                        state.gp.with_hdc(hdc, |g| {
                            g.stroke_rect(0.5, 0.5, dw as f32 - 1.0, dh as f32 - 1.0, Color::rgba(224, 190, 130, 210), 2.0);
                        });
                    }
                }
            });
            EndPaint(hwnd, &ps);
            0
        }
        WM_LBUTTONDOWN => {
            let pt = point_from_lparam(lparam);
            SetCapture(hwnd);
            STATE.with(|cell| {
                if let Some(pin) = cell.borrow_mut().as_mut().and_then(|s| s.pins.iter_mut().find(|p| p.hwnd == hwnd)) {
                    pin.dragging = true;
                    pin.drag_offset = pt;
                }
            });
            0
        }
        WM_MOUSEMOVE => {
            let mut cur = POINT::default();
            GetCursorPos(&mut cur);
            STATE.with(|cell| {
                if let Some(pin) = cell.borrow_mut().as_mut().and_then(|s| s.pins.iter_mut().find(|p| p.hwnd == hwnd)) {
                    if pin.dragging {
                        pin.x = cur.x - pin.drag_offset.x;
                        pin.y = cur.y - pin.drag_offset.y;
                        SetWindowPos(hwnd, null_mut(), pin.x, pin.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                    }
                }
            });
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            STATE.with(|cell| {
                if let Some(pin) = cell.borrow_mut().as_mut().and_then(|s| s.pins.iter_mut().find(|p| p.hwnd == hwnd)) {
                    pin.dragging = false;
                }
            });
            0
        }
        WM_MOUSEWHEEL => {
            let delta = wheel_delta_from_wparam(wparam);
            let step = if delta > 0 { 1.10_f32 } else { 0.90_f32 };
            STATE.with(|cell| {
                if let Some(pin) = cell.borrow_mut().as_mut().and_then(|s| s.pins.iter_mut().find(|p| p.hwnd == hwnd)) {
                    pin.zoom = (pin.zoom * step).clamp(0.35, 2.5);
                    let nw = ((pin.image.width as f32) * pin.zoom).round().max(40.0) as i32;
                    let nh = ((pin.image.height as f32) * pin.zoom).round().max(40.0) as i32;
                    SetWindowPos(hwnd, null_mut(), pin.x, pin.y, nw, nh, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                    InvalidateRect(hwnd, null(), 0);
                }
            });
            0
        }
        WM_LBUTTONDBLCLK => {
            close_pin_window(hwnd);
            0
        }
        WM_KEYDOWN => {
            if wparam == VK_ESCAPE {
                close_pin_window(hwnd);
            }
            0
        }
        WM_RBUTTONUP => {
            let cur_op = STATE.with(|c| {
                c.borrow().as_ref().and_then(|s| s.pins.iter().find(|p| p.hwnd == hwnd).map(|p| p.opacity)).unwrap_or(255)
            });
            let menu = CreatePopupMenu();
            for (flags, id, label) in [
                (MF_STRING, PIN_CMD_COPY, "Copy Image to Clipboard"),
                (MF_STRING, PIN_CMD_OCR, "OCR Text -> Auto-Copy"),
                (MF_STRING, PIN_CMD_SAVE, "Save as PNG..."),
                (MF_STRING, PIN_CMD_BATCH, "Add to Batch Queue"),
                (MF_SEPARATOR, 0, ""),
                (MF_STRING | if cur_op >= 240 { MF_CHECKED } else { 0 }, PIN_CMD_OP_100, "Opacity 100%"),
                (MF_STRING | if (170..240).contains(&cur_op) { MF_CHECKED } else { 0 }, PIN_CMD_OP_80, "Opacity 80%"),
                (MF_STRING | if cur_op < 170 { MF_CHECKED } else { 0 }, PIN_CMD_OP_55, "Opacity 55%"),
                (MF_SEPARATOR, 0, ""),
                (MF_STRING, PIN_CMD_CLOSE, "Close Pinned Shot"),
            ] {
                let w = to_wide(label);
                AppendMenuW(menu, flags, id, if label.is_empty() { null() } else { w.as_ptr() });
            }
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, null()) as usize;
            DestroyMenu(menu);

            match cmd {
                PIN_CMD_COPY => {
                    let img = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.pins.iter().find(|p| p.hwnd == hwnd).map(|p| p.image.clone())));
                    if let Some(im) = img {
                        let _ = copy_bgra_to_clipboard(hwnd, &im);
                        show_hud_toast("Pinned Shot Copied", "Ready to paste", 1300, false);
                    }
                }
                PIN_CMD_OCR => {
                    let img = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.pins.iter().find(|p| p.hwnd == hwnd).map(|p| p.image.clone())));
                    if let Some(im) = img {
                        trigger_ocr_on_image(im);
                    }
                }
                PIN_CMD_SAVE => {
                    let img = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.pins.iter().find(|p| p.hwnd == hwnd).map(|p| p.image.clone())));
                    if let Some(im) = img {
                        let filter = "PNG Image (*.png)\0*.png\0All Files (*.*)\0*.*\0\0";
                        if let Some(path) = save_file_dialog(hwnd, "Save Pinned Screenshot", filter, "png", "LEHA-Snap-pinned.png") {
                            let _ = save_bgra_as_png(&path, im.width, im.height, &im.data);
                            show_hud_toast("Saved PNG", &path.to_string_lossy(), 1600, false);
                        }
                    }
                }
                PIN_CMD_BATCH => {
                    if !is_batch_active() {
                        start_batch_mode();
                    }
                    let img = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.pins.iter().find(|p| p.hwnd == hwnd).map(|p| p.image.clone())));
                    if let Some(im) = img {
                        if let Ok((n, _)) = push_image_to_batch_and_sync_clipboard(im) {
                            show_hud_toast("Added to Batch", &format!("Queue: {} shot(s)", n), 1500, false);
                        }
                    }
                }
                PIN_CMD_OP_100 | PIN_CMD_OP_80 | PIN_CMD_OP_55 => {
                    let alpha = match cmd { PIN_CMD_OP_80 => 204, PIN_CMD_OP_55 => 140, _ => 255 };
                    SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
                    STATE.with(|c| {
                        if let Some(p) = c.borrow_mut().as_mut().and_then(|s| s.pins.iter_mut().find(|x| x.hwnd == hwnd)) {
                            p.opacity = alpha;
                        }
                    });
                }
                PIN_CMD_CLOSE => close_pin_window(hwnd),
                _ => {}
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn scroll_hud_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            if wparam == SCROLL_AUTOHIDE_TIMER_ID {
                let done = STATE.with(|cell| {
                    let mut guard = cell.borrow_mut();
                    let Some(state) = guard.as_mut() else { return true };
                    let lang = UiLang::from_code(&state.config.language);
                    let Some(sess) = state.scroll.as_mut() else { return true };
                    let Some(t0) = sess.done_start_ms else { return true };
                    let elapsed = now_ms().saturating_sub(t0);
                    if elapsed < 3000 {
                        false
                    } else if elapsed < 3260 {
                        let t = (elapsed - 3000) as f32 / 260.0;
                        let a = ((1.0 - ease_out_cubic(t)) * 255.0) as u8;
                        render_scroll_hud(sess, &state.gp, state.ui_scale, lang, a);
                        false
                    } else {
                        true
                    }
                });
                if done {
                    stop_scrolling_session_cleanup();
                }
                return 0;
            }

            if wparam == SCROLL_STEP_TIMER_ID {
                if (GetKeyState(VK_ESCAPE as i32) as u16 & 0x8000) != 0 {
                    finish_scrolling_capture();
                    return 0;
                }

                let action = STATE.with(|cell| {
                    let mut guard = cell.borrow_mut();
                    let Some(state) = guard.as_mut() else { return 0 };
                    let lang = UiLang::from_code(&state.config.language);
                    let Some(sess) = state.scroll.as_mut() else { return 0 };

                    match sess.phase {
                        ScrollPhase::WaitingFirstCapture => {
                            if !sess.hud_excluded { ShowWindow(sess.hud_hwnd, SW_HIDE); }
                            let cap = DibSurface::capture_screen_rect(sess.cap_x, sess.cap_y, sess.cap_w, sess.cap_h);
                            if !sess.hud_excluded { ShowWindow(sess.hud_hwnd, SW_SHOWNOACTIVATE); }
                            if let Ok(f0) = cap {
                                sess.stitcher = Some(ScrollingStitcher::new(f0, 28_000));
                                sess.phase = ScrollPhase::NeedScroll;
                                render_scroll_hud(sess, &state.gp, state.ui_scale, lang, 255);
                                SetTimer(hwnd, SCROLL_STEP_TIMER_ID, 90, null());
                                0
                            } else {
                                2
                            }
                        }
                        ScrollPhase::NeedScroll => {
                            // Adaptive smooth wheel scroll + 420ms settle so browser inertia reaches exact 0 px/s
                            send_mouse_wheel_at(sess.wheel_x, sess.wheel_y, sess.wheel_delta);
                            sess.phase = ScrollPhase::WaitingSettle;
                            SetTimer(hwnd, SCROLL_STEP_TIMER_ID, 420, null());
                            0
                        }
                        ScrollPhase::WaitingSettle => {
                            if !sess.hud_excluded { ShowWindow(sess.hud_hwnd, SW_HIDE); }
                            let cap = DibSurface::capture_screen_rect(sess.cap_x, sess.cap_y, sess.cap_w, sess.cap_h);
                            if !sess.hud_excluded { ShowWindow(sess.hud_hwnd, SW_SHOWNOACTIVATE); }
                            let Ok(frame) = cap else { return 1; };
                            let (outcome, frame_cnt, vp_h) = if let Some(st) = sess.stitcher.as_mut() {
                                if st.frame_count >= 45 {
                                    (ScrollStepOutcome::LimitReached, st.frame_count, st.viewport_height())
                                } else {
                                    let out = st.push_frame(&frame);
                                    (out, st.frame_count, st.viewport_height())
                                }
                            } else {
                                (ScrollStepOutcome::EndOfPage, 1, sess.cap_h)
                            };
                            match outcome {
                                ScrollStepOutcome::Appended { delta_y, .. } => {
                                    sess.same_count = 0;
                                    // Keep every scroll step inside the sweet spot (20%-45% of viewport height) for >55% overlap
                                    if vp_h > 100 {
                                        let ratio = (delta_y as f32) / (vp_h as f32);
                                        if ratio < 0.14 && sess.wheel_delta > -360 {
                                            sess.wheel_delta -= 60;
                                        } else if ratio > 0.48 && sess.wheel_delta < -120 {
                                            sess.wheel_delta += 60;
                                        }
                                    }
                                    sess.phase = ScrollPhase::NeedScroll;
                                    render_scroll_hud(sess, &state.gp, state.ui_scale, lang, 255);
                                    SetTimer(hwnd, SCROLL_STEP_TIMER_ID, 55, null());
                                    0
                                }
                                ScrollStepOutcome::EndOfPage => {
                                    // If first scroll produced no movement (e.g. cursor was on a fixed sidebar),
                                    // automatically retry once at the monitor's center!
                                    if frame_cnt == 1 && !sess.retried_center {
                                        sess.retried_center = true;
                                        sess.wheel_x = sess.cap_x + (sess.cap_w as i32) / 2;
                                        sess.wheel_y = sess.cap_y + (sess.cap_h as i32) / 2;
                                        sess.phase = ScrollPhase::NeedScroll;
                                        SetTimer(hwnd, SCROLL_STEP_TIMER_ID, 120, null());
                                        0
                                    } else {
                                        sess.same_count += 1;
                                        if sess.same_count >= 2 {
                                            1
                                        } else {
                                            sess.phase = ScrollPhase::NeedScroll;
                                            SetTimer(hwnd, SCROLL_STEP_TIMER_ID, 160, null());
                                            0
                                        }
                                    }
                                }
                                ScrollStepOutcome::LimitReached => 1,
                            }
                        }
                        ScrollPhase::DonePreview => 0,
                    }
                });

                if action == 1 {
                    finish_scrolling_capture();
                } else if action == 2 {
                    stop_scrolling_session_cleanup();
                    show_hud_toast("Scrolling Failed", "Could not capture display", 1800, true);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let pt = point_from_lparam(lparam);
            let hit = STATE.with(|cell| {
                let guard = cell.borrow();
                let sess = guard.as_ref()?.scroll.as_ref()?;
                if sess.btn_close.contains(pt.x, pt.y) {
                    return Some(3);
                }
                if sess.btn_stop_or_save.contains(pt.x, pt.y) {
                    return Some(if sess.phase == ScrollPhase::DonePreview { 1 } else { 0 });
                }
                if sess.phase == ScrollPhase::DonePreview && sess.btn_pin_or_copy.contains(pt.x, pt.y) {
                    return Some(2);
                }
                None
            });

            match hit {
                Some(0) => finish_scrolling_capture(),
                Some(1) => {
                    let img = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.scroll.as_ref().and_then(|x| x.result_img.clone())));
                    stop_scrolling_session_cleanup();
                    if let Some(im) = img {
                        let tray_h = STATE.with(|c| c.borrow().as_ref().map(|s| s.tray_hwnd).unwrap_or(null_mut()));
                        let filter = "PNG Image (*.png)\0*.png\0All Files (*.*)\0*.*\0\0";
                        if let Some(path) = save_file_dialog(tray_h, "Save Full-Page Screenshot", filter, "png", "LEHA-Snap-fullpage.png") {
                            if save_bgra_as_png(&path, im.width, im.height, &im.data).is_ok() {
                                show_hud_toast("Full-Page Saved", &path.to_string_lossy(), 1800, false);
                            }
                        }
                    }
                }
                Some(2) => {
                    let img = STATE.with(|c| c.borrow().as_ref().and_then(|s| s.scroll.as_ref().and_then(|x| x.result_img.clone())));
                    stop_scrolling_session_cleanup();
                    if let Some(im) = img {
                        spawn_pin_window(im);
                    }
                }
                Some(3) => stop_scrolling_session_cleanup(),
                _ => {}
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn settings_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let pt = point_from_lparam(lparam);
            let act = STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let state = guard.as_mut()?;
                let win = state.settings.as_mut()?;
                let s = state.ui_scale;

                if win.btn_close.contains(pt.x, pt.y) {
                    return Some(1);
                }
                if win.btn_save.contains(pt.x, pt.y) {
                    return Some(2);
                }
                if win.btn_lang.contains(pt.x, pt.y) {
                    let next = UiLang::from_code(&win.draft.language).toggle();
                    win.draft.language = next.code().to_string();
                    render_settings_window(win, &state.gp, s);
                    return Some(0);
                }
                if win.btn_reset.contains(pt.x, pt.y) {
                    let cur_lang = win.draft.language.clone();
                    win.draft = AppConfig::default();
                    win.draft.language = cur_lang;
                    win.recording_slot = None;
                    render_settings_window(win, &state.gp, s);
                    return Some(0);
                }
                if win.btn_backup.contains(pt.x, pt.y) {
                    return Some(3);
                }
                if win.btn_restore.contains(pt.x, pt.y) {
                    return Some(4);
                }
                if win.btn_ocr_lang.contains(pt.x, pt.y) {
                    return Some(5);
                }

                for i in 0..9 {
                    if win.hk_rects[i].contains(pt.x, pt.y) {
                        win.recording_slot = if win.recording_slot == Some(i) { None } else { Some(i) };
                        render_settings_window(win, &state.gp, s);
                        return Some(0);
                    }
                }

                win.recording_slot = None;
                for i in 0..5 {
                    let delta = if win.minus_rects[i].contains(pt.x, pt.y) {
                        -1
                    } else if win.plus_rects[i].contains(pt.x, pt.y) {
                        1
                    } else {
                        0
                    };
                    if delta != 0 {
                        match i {
                            0 => win.draft.toolbar_scale_pct = (win.draft.toolbar_scale_pct as i32 + delta * 5).clamp(70, 160) as u32,
                            1 => win.draft.text_size_px = (win.draft.text_size_px as i32 + delta * 2).clamp(12, 72) as u32,
                            2 => win.draft.badge_size_px = (win.draft.badge_size_px as i32 + delta * 2).clamp(10, 42) as u32,
                            3 => win.draft.stroke_width_px = (win.draft.stroke_width_px as i32 + delta).clamp(1, 20) as u32,
                            4 => win.draft.mosaic_block_size = (win.draft.mosaic_block_size as i32 + delta * 2).clamp(4, 48) as u32,
                            _ => {}
                        }
                        render_settings_window(win, &state.gp, s);
                        return Some(0);
                    }
                }

                for i in 0..6 {
                    if win.toggle_rects[i].contains(pt.x, pt.y) {
                        match i {
                            0 => win.draft.dark_toolbar = !win.draft.dark_toolbar,
                            1 => win.draft.show_magnifier = !win.draft.show_magnifier,
                            2 => win.draft.batch_paste_files = !win.draft.batch_paste_files,
                            3 => win.draft.start_with_windows = !win.draft.start_with_windows,
                            4 => win.draft.hide_tray_icon = !win.draft.hide_tray_icon,
                            5 => win.draft.show_notifications = !win.draft.show_notifications,
                            _ => {}
                        }
                        render_settings_window(win, &state.gp, s);
                        return Some(0);
                    }
                }

                if pt.y <= win.pad + (54.0 * s).round() as i32 {
                    win.dragging = true;
                    win.drag_offset = pt;
                    SetCapture(hwnd);
                }
                render_settings_window(win, &state.gp, s);
                Some(0)
            });

            match act {
                Some(1) => close_settings_window(),
                Some(2) => {
                    STATE.with(|cell| {
                        let mut guard = cell.borrow_mut();
                        if let Some(state) = guard.as_mut() {
                            if let Some(win) = state.settings.as_ref() {
                                state.config = win.draft.clone();
                                state.config.validate();
                                let _ = state.config.save_default();
                                let _ = sync_windows_startup(state.config.start_with_windows);
                                sync_tray_icon_visibility(state);
                                register_all_hotkeys(state.tray_hwnd, &state.config);
                                let lang = UiLang::from_code(&state.config.language);
                                if let Some(b) = state.batch.as_mut() {
                                    render_batch_pill(b, &state.gp, state.ui_scale, state.config.batch_paste_files, lang);
                                }
                            }
                        }
                    });
                    close_settings_window();
                    show_hud_toast("Preferences Saved", "All hotkeys & settings applied", 1700, false);
                }
                Some(3) => {
                    let filter = "JSON Settings (*.json)\0*.json\0All Files (*.*)\0*.*\0\0";
                    if let Some(path) = save_file_dialog(hwnd, "Export LEHA Snap Settings", filter, "json", "leha-snap-settings.json") {
                        let ok = STATE.with(|c| {
                            c.borrow().as_ref().and_then(|s| s.settings.as_ref().map(|w| w.draft.export_backup(&path))).unwrap_or(Err("Unavailable".to_string()))
                        });
                        match ok {
                            Ok(()) => show_hud_toast("Settings Exported", &path.to_string_lossy(), 1800, false),
                            Err(e) => { show_message_box(hwnd, APP_NAME, &e, MB_OK | MB_ICONWARNING); }
                        }
                    }
                }
                Some(4) => {
                    let filter = "JSON Settings (*.json)\0*.json\0All Files (*.*)\0*.*\0\0";
                    if let Some(path) = open_file_dialog(hwnd, "Import LEHA Snap Settings", filter) {
                        match AppConfig::import_backup(&path) {
                            Ok(cfg) => {
                                STATE.with(|c| {
                                    if let Some(state) = c.borrow_mut().as_mut() {
                                        if let Some(win) = state.settings.as_mut() {
                                            win.draft = cfg;
                                            render_settings_window(win, &state.gp, state.ui_scale);
                                        }
                                    }
                                });
                                show_hud_toast("Settings Imported", "Click Save & Apply to activate", 1800, false);
                            }
                            Err(e) => { show_message_box(hwnd, APP_NAME, &e, MB_OK | MB_ICONWARNING); }
                        }
                    }
                }
                Some(5) => {
                    launch_vi_ocr_installer();
                    show_hud_toast("Vietnamese OCR Setup", "Installing Tesseract 5 + tessdata_best (vie+eng)...", 2800, true);
                }
                _ => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            let mut cur = POINT::default();
            GetCursorPos(&mut cur);
            STATE.with(|cell| {
                if let Some(win) = cell.borrow_mut().as_mut().and_then(|s| s.settings.as_mut()) {
                    if win.dragging {
                        win.x = cur.x - win.drag_offset.x;
                        win.y = cur.y - win.drag_offset.y;
                        present_layered_surface(win.hwnd, win.x, win.y, &win.surface, 255);
                    }
                }
            });
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            STATE.with(|cell| {
                if let Some(win) = cell.borrow_mut().as_mut().and_then(|s| s.settings.as_mut()) {
                    win.dragging = false;
                }
            });
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = wparam as u32;
            let handled = STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let Some(state) = guard.as_mut() else { return 0 };
                let Some(win) = state.settings.as_mut() else { return 0 };
                let Some(slot) = win.recording_slot else {
                    if wparam == VK_ESCAPE {
                        return 2;
                    }
                    return 0;
                };

                if wparam == VK_ESCAPE {
                    win.recording_slot = None;
                    render_settings_window(win, &state.gp, state.ui_scale);
                    return 1;
                }
                if wparam == VK_BACK {
                    set_hotkey_slot(&mut win.draft, slot, String::new());
                    win.recording_slot = None;
                    render_settings_window(win, &state.gp, state.ui_scale);
                    return 1;
                }
                if matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5) {
                    return 0;
                }
                if vk_to_name(vk).is_none() {
                    return 0;
                }

                let mut mods = 0u32;
                if (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0 { mods |= HK_MOD_CONTROL; }
                if (GetKeyState(VK_MENU) as u16 & 0x8000) != 0 { mods |= HK_MOD_ALT; }
                if (GetKeyState(VK_SHIFT) as u16 & 0x8000) != 0 { mods |= HK_MOD_SHIFT; }
                if ((GetKeyState(VK_LWIN) as u16 | GetKeyState(VK_RWIN) as u16) & 0x8000) != 0 { mods |= HK_MOD_WIN; }

                let is_fn_or_special = (0x70..=0x7B).contains(&vk) || vk == 0x2C;
                if mods == 0 && !is_fn_or_special {
                    return 0;
                }

                let formatted = HotkeySpec { modifiers: mods, vk }.format_display();
                set_hotkey_slot(&mut win.draft, slot, formatted);
                win.recording_slot = None;
                render_settings_window(win, &state.gp, state.ui_scale);
                1
            });

            if handled == 2 {
                close_settings_window();
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn set_hotkey_slot(cfg: &mut AppConfig, slot: usize, val: String) {
    match slot {
        0 => cfg.hk_region_quick = val,
        1 => cfg.hk_region_edit = val,
        2 => cfg.hk_window_quick = val,
        3 => cfg.hk_window_edit = val,
        4 => cfg.hk_full_quick = val,
        5 => cfg.hk_full_edit = val,
        6 => cfg.hk_scroll_capture = val,
        7 => cfg.hk_batch_toggle = val,
        8 => cfg.hk_ocr_region = val,
        _ => {}
    }
}

unsafe extern "system" fn tray_wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => {
            match wparam as i32 {
                HK_ID_REGION_QUICK => start_capture_overlay(CaptureMode::QuickRegionCopy),
                HK_ID_REGION_EDIT => start_capture_overlay(CaptureMode::RegionEdit),
                HK_ID_WINDOW_QUICK => start_capture_overlay(CaptureMode::QuickWindowCopy),
                HK_ID_WINDOW_EDIT => start_capture_overlay(CaptureMode::WindowEdit),
                HK_ID_FULL_QUICK => capture_fullscreen_instant_copy(),
                HK_ID_FULL_EDIT => start_capture_overlay(CaptureMode::FullscreenEdit),
                HK_ID_SCROLL_CAPTURE => start_scrolling_current_monitor(),
                HK_ID_BATCH_TOGGLE => toggle_batch_mode(),
                HK_ID_OCR_REGION => start_capture_overlay(CaptureMode::OcrRegion),
                _ => {}
            }
            0
        }
        WM_OPEN_SETTINGS => {
            open_settings_window();
            0
        }
        WM_OCR_COMPLETE => {
            handle_ocr_complete(hwnd);
            0
        }
        WM_TRAYICON => {
            let event = (lparam & 0xFFFF) as UINT;
            if event == WM_LBUTTONUP {
                start_capture_overlay(CaptureMode::RegionEdit);
            } else if event == WM_RBUTTONUP {
                open_custom_tray_menu();
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            if wparam == OVERLAY_ANIM_TIMER_ID {
                let needs_repaint = STATE.with(|cell| {
                    let mut guard = cell.borrow_mut();
                    let Some(state) = guard.as_mut() else { return false };
                    let Some(ov) = state.overlay.as_mut() else { return false };
                    let dirty = ov.step_animations(now_ms());
                    if dirty {
                        ov.needs_compose = true;
                    }
                    dirty
                });
                if needs_repaint {
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                if let Some(state) = guard.as_mut() {
                    let batch_on = state.batch.is_some();
                    if let Some(ov) = state.overlay.as_mut() {
                        if ov.needs_compose {
                            ov.compose_frame(&state.gp, batch_on);
                            ov.needs_compose = false;
                        }
                        ov.surf_back.blit_to_hdc(hdc);
                    }
                }
            });
            EndPaint(hwnd, &ps);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = wheel_delta_from_wparam(wparam);
            let step = if delta > 0 { 1 } else { -1 };
            let ctrl = (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0;
            STATE.with(|cell| {
                if let Some(ov) = cell.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                    ov.adjust_active_size(step, ctrl);
                }
            });
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_LBUTTONDBLCLK => {
            let pt = point_from_lparam(lparam);
            let inside_sel = STATE.with(|cell| {
                let guard = cell.borrow();
                let Some(ov) = guard.as_ref().and_then(|s| s.overlay.as_ref()) else { return false };
                if let Some(tb) = ov.current_toolbar_layout() {
                    if tb.contains(pt.x, pt.y) {
                        return false;
                    }
                }
                ov.selection.map(|s| s.normalized().contains(pt.x, pt.y)).unwrap_or(false)
            });
            if inside_sel {
                perform_instant_copy_and_close();
            }
            0
        }
        WM_LBUTTONDOWN => {
            let pt = point_from_lparam(lparam);
            SetCapture(hwnd);

            let action = STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let state = guard.as_mut()?;
                let ov = state.overlay.as_mut()?;
                ov.cursor_pt = pt;

                if let Some(act) = ov.handle_toolbar_click(pt) {
                    ov.needs_compose = true;
                    return Some(act);
                }

                if let Some(handle) = ov.hit_test_resize_handle(pt) {
                    ov.commit_typing();
                    ov.drag_mode = DragMode::ResizingSelection { handle };
                    ov.needs_compose = true;
                    return Some(ToolbarAction::Redraw);
                }

                // QuickWindowCopy (Alt+F7): 1 click copies hovered window INSTANTLY!
                if ov.selection.is_none() && ov.mode == CaptureMode::QuickWindowCopy {
                    if let Some(idx) = find_window_at(&ov.windows, pt) {
                        ov.selection = Some(ov.windows[idx].rect.normalized());
                        ov.drag_mode = DragMode::None;
                        return Some(ToolbarAction::Copy);
                    }
                }

                // WindowEdit (Ctrl+Alt+F7): 1 click snaps window & opens floating dock!
                if ov.selection.is_none() && ov.mode == CaptureMode::WindowEdit {
                    if let Some(idx) = find_window_at(&ov.windows, pt) {
                        ov.selection = Some(ov.windows[idx].rect.normalized());
                        ov.tb_progress = 0.0;
                        ov.drag_mode = DragMode::None;
                        ov.needs_compose = true;
                        return Some(ToolbarAction::Redraw);
                    }
                }

                if ov.selection.is_none() {
                    ov.selection = Some(Rect { x1: pt.x, y1: pt.y, x2: pt.x, y2: pt.y });
                    ov.tb_progress = 0.0;
                    ov.drag_mode = DragMode::Selecting;
                    ov.needs_compose = true;
                    return Some(ToolbarAction::Redraw);
                }

                let sel = ov.selection.unwrap().normalized();
                if !sel.contains(pt.x, pt.y) {
                    ov.commit_typing();
                    ov.annotations.clear();
                    ov.dirty_bright = true;
                    ov.selection = Some(Rect { x1: pt.x, y1: pt.y, x2: pt.x, y2: pt.y });
                    ov.tb_progress = 0.0;
                    ov.drag_mode = DragMode::Selecting;
                    ov.needs_compose = true;
                    return Some(ToolbarAction::Redraw);
                }

                match ov.active_tool {
                    ToolKind::Move => {
                        if let Some(idx) = ov.annotations.hit_test_top(pt.x, pt.y) {
                            ov.drag_mode = DragMode::MovingAnnotation { index: idx, last: pt };
                        } else {
                            ov.drag_mode = DragMode::MovingSelection { last: pt };
                        }
                    }
                    ToolKind::AutoNumber => {
                        let num = ov.annotations.next_number();
                        let radius = ov.scaled_badge_radius();
                        ov.annotations.push(Annotation::NumberBadge {
                            center: pt,
                            number: num,
                            color: PALETTE[ov.color_index],
                            radius,
                        });
                        ov.dirty_bright = true;
                    }
                    ToolKind::Text => {
                        ov.commit_typing();
                        ov.typing_origin = Some(pt);
                        ov.typing_text.clear();
                    }
                    ToolKind::Pen | ToolKind::Highlighter => {
                        let thickness = ov.scaled_stroke();
                        ov.drag_mode = DragMode::Drawing { start: pt };
                        ov.preview = Some(Annotation::Freehand {
                            points: vec![pt],
                            color: PALETTE[ov.color_index],
                            thickness,
                            highlighter: ov.active_tool == ToolKind::Highlighter,
                        });
                    }
                    ToolKind::Line | ToolKind::Arrow | ToolKind::Rect | ToolKind::Ellipse | ToolKind::Mosaic => {
                        let thickness = ov.scaled_stroke();
                        let block = ov.scaled_mosaic_block();
                        ov.drag_mode = DragMode::Drawing { start: pt };
                        ov.preview = Some(make_shape_preview(
                            ov.active_tool,
                            pt,
                            pt,
                            PALETTE[ov.color_index],
                            thickness,
                            block,
                        ));
                    }
                }
                ov.needs_compose = true;
                Some(ToolbarAction::Redraw)
            });

            match action {
                Some(ToolbarAction::Redraw) => { InvalidateRect(hwnd, null(), 0); }
                Some(ToolbarAction::Copy) => {
                    ReleaseCapture();
                    perform_instant_copy_and_close();
                }
                Some(ToolbarAction::Save) => perform_save_png_and_close(),
                Some(ToolbarAction::Pin) => perform_pin_and_close(),
                Some(ToolbarAction::OcrExtract) => perform_ocr_and_close(),
                Some(ToolbarAction::ToggleBatch) => {
                    toggle_batch_mode();
                    STATE.with(|c| {
                        if let Some(ov) = c.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                            ov.needs_compose = true;
                        }
                    });
                    InvalidateRect(hwnd, null(), 0);
                }
                Some(ToolbarAction::OpenSettings) => {
                    close_capture_session();
                    open_settings_window();
                }
                Some(ToolbarAction::Close) => close_capture_session(),
                None => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            let pt = point_from_lparam(lparam);
            let needs_repaint = STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let Some(state) = guard.as_mut() else { return false };
                let Some(ov) = state.overlay.as_mut() else { return false };
                ov.cursor_pt = pt;

                match ov.drag_mode {
                    DragMode::None => {
                        let cursor_id = if let Some(tb) = ov.current_toolbar_layout() {
                            if tb.contains(pt.x, pt.y) {
                                IDC_HAND
                            } else if let Some(h) = ov.hit_test_resize_handle(pt) {
                                handle_cursor(h)
                            } else if ov.active_tool == ToolKind::Move
                                && ov.selection.map(|s| s.normalized().contains(pt.x, pt.y)).unwrap_or(false)
                            {
                                IDC_SIZEALL
                            } else {
                                IDC_CROSS
                            }
                        } else if matches!(ov.mode, CaptureMode::QuickWindowCopy | CaptureMode::WindowEdit) {
                            IDC_HAND
                        } else {
                            IDC_CROSS
                        };
                        SetCursor(LoadCursorW(null_mut(), cursor_id as *const u16));

                        let mut dirty = ov.update_hover(pt);
                        if ov.selection.is_none() && !ov.windows.is_empty() {
                            let new_win = find_window_at(&ov.windows, pt);
                            if new_win != ov.hovered_window {
                                ov.hovered_window = new_win;
                                dirty = true;
                            }
                        }
                        if dirty
                            || (ov.show_magnifier
                                && ov.selection.is_none()
                                && !matches!(ov.mode, CaptureMode::QuickWindowCopy | CaptureMode::WindowEdit))
                        {
                            ov.needs_compose = true;
                            return true;
                        }
                        false
                    }
                    DragMode::Selecting => {
                        if let Some(sel) = ov.selection.as_mut() {
                            sel.x2 = pt.x;
                            sel.y2 = pt.y;
                        }
                        ov.needs_compose = true;
                        true
                    }
                    DragMode::ResizingSelection { handle } => {
                        ov.apply_resize_handle(handle, pt);
                        ov.needs_compose = true;
                        true
                    }
                    DragMode::MovingSelection { last } => {
                        let dx = pt.x - last.x;
                        let dy = pt.y - last.y;
                        if let Some(sel) = ov.selection.as_mut() {
                            *sel = sel.translate(dx, dy);
                        }
                        ov.drag_mode = DragMode::MovingSelection { last: pt };
                        ov.needs_compose = true;
                        true
                    }
                    DragMode::MovingAnnotation { index, last } => {
                        let dx = pt.x - last.x;
                        let dy = pt.y - last.y;
                        if let Some(item) = ov.annotations.items.get_mut(index) {
                            item.translate(dx, dy);
                            ov.dirty_bright = true;
                        }
                        ov.drag_mode = DragMode::MovingAnnotation { index, last: pt };
                        ov.needs_compose = true;
                        true
                    }
                    DragMode::Drawing { start } => {
                        let thickness = ov.scaled_stroke();
                        let block = ov.scaled_mosaic_block();
                        match &mut ov.preview {
                            Some(Annotation::Freehand { points, .. }) => {
                                points.push(pt);
                            }
                            _ => {
                                ov.preview = Some(make_shape_preview(
                                    ov.active_tool,
                                    start,
                                    pt,
                                    PALETTE[ov.color_index],
                                    thickness,
                                    block,
                                ));
                            }
                        }
                        ov.needs_compose = true;
                        true
                    }
                }
            });
            if needs_repaint {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            let post_action = STATE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let Some(state) = guard.as_mut() else { return 0 };
                let Some(ov) = state.overlay.as_mut() else { return 0 };

                let was_selecting = matches!(ov.drag_mode, DragMode::Selecting);
                match ov.drag_mode {
                    DragMode::Selecting | DragMode::ResizingSelection { .. } => {
                        if let Some(sel) = ov.selection {
                            let n = sel.normalized();
                            if n.width() < 8 || n.height() < 8 {
                                if was_selecting && ov.mode == CaptureMode::RegionEdit {
                                    if let Some(idx) = ov.hovered_window {
                                        if let Some(w) = ov.windows.get(idx) {
                                            ov.selection = Some(w.rect.normalized());
                                            ov.tb_progress = 0.0;
                                        } else {
                                            ov.selection = None;
                                        }
                                    } else {
                                        ov.selection = None;
                                    }
                                } else {
                                    ov.selection = None;
                                }
                            } else {
                                ov.selection = Some(n);
                                if was_selecting {
                                    ov.tb_progress = 0.0;
                                }
                            }
                        }
                    }
                    DragMode::Drawing { .. } => {
                        if let Some(item) = ov.preview.take() {
                            ov.annotations.push(item);
                            ov.dirty_bright = true;
                        }
                    }
                    _ => {}
                }
                ov.drag_mode = DragMode::None;
                ov.needs_compose = true;

                if was_selecting && ov.selection.is_some() {
                    if ov.mode == CaptureMode::QuickRegionCopy {
                        return 1; // Instant zero-lag auto-copy!
                    }
                    if ov.mode == CaptureMode::OcrRegion {
                        return 2; // Instant OCR & auto-copy text!
                    }
                }
                0
            });

            if post_action == 1 {
                perform_instant_copy_and_close();
            } else if post_action == 2 {
                perform_ocr_and_close();
            } else {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_RBUTTONUP => {
            close_capture_session();
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let ctrl = (GetKeyState(VK_CONTROL) as u16 & 0x8000) != 0;
            let alt = (GetKeyState(VK_MENU) as u16 & 0x8000) != 0;

            if wparam == VK_ESCAPE {
                close_capture_session();
                return 0;
            }
            if alt && wparam == b'C' as usize {
                let hex = STATE.with(|c| {
                    let g = c.borrow();
                    let ov = g.as_ref()?.overlay.as_ref()?;
                    let col = ov.surf_orig.sample_rgb(ov.cursor_pt.x, ov.cursor_pt.y);
                    Some(format!("#{:02X}{:02X}{:02X}", col.r, col.g, col.b))
                });
                if let Some(h) = hex {
                    let _ = copy_text_to_clipboard(hwnd, &h);
                    show_hud_toast("HEX Color Copied", &h, 1400, false);
                }
                return 0;
            }
            if wparam == VK_RETURN {
                let was_typing = STATE.with(|cell| {
                    let mut guard = cell.borrow_mut();
                    let Some(ov) = guard.as_mut().and_then(|s| s.overlay.as_mut()) else { return false };
                    if ov.typing_origin.is_some() {
                        ov.commit_typing();
                        ov.needs_compose = true;
                        return true;
                    }
                    false
                });
                if was_typing {
                    InvalidateRect(hwnd, null(), 0);
                } else {
                    perform_instant_copy_and_close();
                }
                return 0;
            }
            if ctrl && wparam == b'C' as usize {
                perform_instant_copy_and_close();
                return 0;
            }
            if ctrl && wparam == b'S' as usize {
                perform_save_png_and_close();
                return 0;
            }
            if ctrl && wparam == b'P' as usize {
                perform_pin_and_close();
                return 0;
            }
            if ctrl && wparam == b'Z' as usize {
                STATE.with(|cell| {
                    if let Some(ov) = cell.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                        if ov.annotations.undo() {
                            ov.dirty_bright = true;
                            ov.needs_compose = true;
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            if ctrl && wparam == b'Y' as usize {
                STATE.with(|cell| {
                    if let Some(ov) = cell.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                        if ov.annotations.redo() {
                            ov.dirty_bright = true;
                            ov.needs_compose = true;
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            if (ctrl && wparam == VK_OEM_PLUS) || (!ctrl && wparam == VK_OEM_6) {
                STATE.with(|c| {
                    if let Some(ov) = c.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                        if ov.typing_origin.is_none() || ctrl {
                            ov.adjust_active_size(1, ctrl);
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            if (ctrl && wparam == VK_OEM_MINUS) || (!ctrl && wparam == VK_OEM_4) {
                STATE.with(|c| {
                    if let Some(ov) = c.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                        if ov.typing_origin.is_none() || ctrl {
                            ov.adjust_active_size(-1, ctrl);
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            if !ctrl && !alt && wparam == b'M' as usize {
                let toggled = STATE.with(|c| {
                    let mut g = c.borrow_mut();
                    let ov = g.as_mut()?.overlay.as_mut()?;
                    if ov.typing_origin.is_none() {
                        ov.show_magnifier = !ov.show_magnifier;
                        ov.settings_dirty = true;
                        ov.needs_compose = true;
                        return Some(true);
                    }
                    None
                });
                if toggled.is_some() {
                    InvalidateRect(hwnd, null(), 0);
                    return 0;
                }
            }
            if wparam == VK_BACK {
                STATE.with(|cell| {
                    if let Some(ov) = cell.borrow_mut().as_mut().and_then(|s| s.overlay.as_mut()) {
                        if ov.typing_origin.is_some() {
                            ov.typing_text.pop();
                            ov.needs_compose = true;
                        }
                    }
                });
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            0
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam as u32) {
                if !ch.is_control() {
                    let updated = STATE.with(|cell| {
                        let mut guard = cell.borrow_mut();
                        let Some(ov) = guard.as_mut().and_then(|s| s.overlay.as_mut()) else { return false };
                        if ov.typing_origin.is_some() {
                            ov.typing_text.push(ch);
                            ov.needs_compose = true;
                            return true;
                        }
                        false
                    });
                    if updated {
                        InvalidateRect(hwnd, null(), 0);
                    }
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn handle_cursor(handle: ResizeHandle) -> usize {
    match handle {
        ResizeHandle::TopLeft | ResizeHandle::BottomRight => IDC_SIZENWSE,
        ResizeHandle::TopRight | ResizeHandle::BottomLeft => IDC_SIZENESW,
        ResizeHandle::Top | ResizeHandle::Bottom => IDC_SIZENS,
        ResizeHandle::Left | ResizeHandle::Right => IDC_SIZEWE,
    }
}

fn make_shape_preview(
    tool: ToolKind,
    start: Point,
    end: Point,
    color: Color,
    thickness: i32,
    mosaic_block_size: u32,
) -> Annotation {
    let bounds = Rect { x1: start.x, y1: start.y, x2: end.x, y2: end.y };
    match tool {
        ToolKind::Line => Annotation::Line { start, end, color, thickness },
        ToolKind::Arrow => Annotation::Arrow { start, end, color, thickness },
        ToolKind::Rect => Annotation::Rect { bounds, color, thickness },
        ToolKind::Ellipse => Annotation::Ellipse { bounds, color, thickness },
        ToolKind::Mosaic => Annotation::Mosaic { bounds, block_size: mosaic_block_size },
        _ => Annotation::Line { start, end, color, thickness },
    }
}
