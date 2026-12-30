//! Zero-dependency Win32 FFI bindings and high-speed RAII DibSurface for 1:1 DPI capture,
//! frosted-glass pixel compositing, layered windows, multi-file CF_HDROP batch clipboard,
//! mouse-wheel SendInput for scrolling capture, magnifier pixel sampling, tray, and WinHTTP.

#![allow(dead_code, non_camel_case_types, non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use crate::annotations::{Color, Rect};
use crate::canvas::BgraBuffer;

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HMENU = *mut c_void;
pub type HGLOBAL = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HANDLE = *mut c_void;
pub type HINTERNET = *mut c_void;

pub type HMONITOR = *mut c_void;
pub type HKEY = *mut c_void;
pub type WNDENUMPROC = unsafe extern "system" fn(HWND, LPARAM) -> BOOL;

pub const MONITOR_DEFAULTTONEAREST: DWORD = 2;
pub const GWL_EXSTYLE: i32 = -20;
pub const DWMWA_EXTENDED_FRAME_BOUNDS: DWORD = 9;
pub const DWMWA_CLOAKED: DWORD = 14;
pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_SET_VALUE: DWORD = 0x0002;
pub const KEY_WRITE: DWORD = 0x20006;
pub const REG_SZ: DWORD = 1;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub rect: Rect, // Overlay-local coordinates (subtracted vx, vy)
    pub title: String,
}

pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type DWORD = u32;
pub type WORD = u16;
pub type UINT = u32;
pub type BOOL = i32;
pub type LONG = i32;
pub type ATOM = u16;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

pub const WS_POPUP: DWORD = 0x8000_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_EX_TOPMOST: DWORD = 0x0000_0008;
pub const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
pub const WS_EX_LAYERED: DWORD = 0x0008_0000;
pub const WS_EX_NOACTIVATE: DWORD = 0x0800_0000;

pub const CS_VREDRAW: UINT = 0x0001;
pub const CS_HREDRAW: UINT = 0x0002;
pub const CS_DBLCLKS: UINT = 0x0008;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_SHOW: i32 = 5;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_ACTIVATE: UINT = 0x0006;
pub const WM_KILLFOCUS: UINT = 0x0008;
pub const WA_INACTIVE: usize = 0;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETCURSOR: UINT = 0x0020;
pub const WM_KEYDOWN: UINT = 0x0100;
pub const WM_CHAR: UINT = 0x0102;
pub const WM_SYSKEYDOWN: UINT = 0x0104;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_MOUSEMOVE: UINT = 0x0200;
pub const WM_LBUTTONDOWN: UINT = 0x0201;
pub const WM_LBUTTONUP: UINT = 0x0202;
pub const WM_LBUTTONDBLCLK: UINT = 0x0203;
pub const WM_RBUTTONUP: UINT = 0x0205;
pub const WM_MOUSEWHEEL: UINT = 0x020A;
pub const WM_HOTKEY: UINT = 0x0312;
pub const WM_USER: UINT = 0x0400;

pub const VK_BACK: usize = 0x08;
pub const VK_RETURN: usize = 0x0D;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_MENU: i32 = 0x12; // Alt
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_LWIN: i32 = 0x5B;
pub const VK_RWIN: i32 = 0x5C;
pub const VK_OEM_PLUS: usize = 0xBB;
pub const VK_OEM_MINUS: usize = 0xBD;
pub const VK_OEM_4: usize = 0xDB; // '['
pub const VK_OEM_6: usize = 0xDD; // ']'

pub const MOD_ALT: UINT = 0x0001;
pub const MOD_CONTROL: UINT = 0x0002;
pub const MOD_SHIFT: UINT = 0x0004;
pub const MOD_WIN: UINT = 0x0008;
pub const MOD_NOREPEAT: UINT = 0x4000;

pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;

pub const LOGPIXELSX: i32 = 88;

pub const SRCCOPY: DWORD = 0x00CC_0020;
pub const DIB_RGB_COLORS: UINT = 0;
pub const BI_RGB: DWORD = 0;
pub const HALFTONE: i32 = 4;

pub const TRANSPARENT_BK: i32 = 1;
pub const DEFAULT_CHARSET: DWORD = 1;
pub const CLEARTYPE_QUALITY: DWORD = 5;
pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD: i32 = 700;

pub const DT_LEFT: UINT = 0x0000_0000;
pub const DT_CENTER: UINT = 0x0000_0001;
pub const DT_RIGHT: UINT = 0x0000_0002;
pub const DT_VCENTER: UINT = 0x0000_0004;
pub const DT_SINGLELINE: UINT = 0x0000_0020;
pub const DT_CALCRECT: UINT = 0x0000_0400;
pub const DT_NOPREFIX: UINT = 0x0000_0800;
pub const DT_END_ELLIPSIS: UINT = 0x0000_8000;


pub const ULW_ALPHA: DWORD = 0x0000_0002;
pub const LWA_ALPHA: DWORD = 0x0000_0002;
pub const AC_SRC_OVER: u8 = 0x00;
pub const AC_SRC_ALPHA: u8 = 0x01;

pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_NOACTIVATE: UINT = 0x0010;

pub const CF_DIB: UINT = 8;
pub const CF_UNICODETEXT: UINT = 13;
pub const CF_HDROP: UINT = 15;
pub const GMEM_MOVEABLE: UINT = 0x0002;
pub const GMEM_ZEROINIT: UINT = 0x0040;

pub const INPUT_MOUSE: DWORD = 0;
pub const MOUSEEVENTF_WHEEL: DWORD = 0x0800;

pub const IDC_ARROW: usize = 32512;
pub const IDC_CROSS: usize = 32515;
pub const IDC_HAND: usize = 32649;
pub const IDC_SIZENWSE: usize = 32642;
pub const IDC_SIZENESW: usize = 32643;
pub const IDC_SIZEWE: usize = 32644;
pub const IDC_SIZENS: usize = 32645;
pub const IDC_SIZEALL: usize = 32646;
pub const IDI_APPLICATION: usize = 32512;

pub const NIF_MESSAGE: UINT = 0x0000_0001;
pub const NIF_ICON: UINT = 0x0000_0002;
pub const NIF_TIP: UINT = 0x0000_0004;
pub const NIM_ADD: DWORD = 0x0000_0000;
pub const NIM_DELETE: DWORD = 0x0000_0002;

pub const MF_STRING: UINT = 0x0000_0000;
pub const MF_SEPARATOR: UINT = 0x0000_0800;
pub const MF_CHECKED: UINT = 0x0000_0008;
pub const TPM_RIGHTBUTTON: UINT = 0x0002;
pub const TPM_RETURNCMD: UINT = 0x0100;

pub const MB_OK: UINT = 0x0000_0000;
pub const MB_YESNO: UINT = 0x0000_0004;
pub const MB_ICONINFORMATION: UINT = 0x0000_0040;
pub const MB_ICONWARNING: UINT = 0x0000_0030;
pub const IDYES: i32 = 6;

pub const OFN_OVERWRITEPROMPT: DWORD = 0x0000_0002;
pub const OFN_PATHMUSTEXIST: DWORD = 0x0000_0800;
pub const OFN_FILEMUSTEXIST: DWORD = 0x0000_1000;
pub const OFN_NOCHANGEDIR: DWORD = 0x0000_0008;

pub const ERROR_ALREADY_EXISTS: DWORD = 183;

pub const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: DWORD = 0;
pub const WINHTTP_FLAG_SECURE: DWORD = 0x0080_0000;
pub const INTERNET_DEFAULT_HTTPS_PORT: WORD = 443;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: LONG,
    pub cy: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BLENDFUNCTION {
    pub BlendOp: u8,
    pub BlendFlags: u8,
    pub SourceConstantAlpha: u8,
    pub AlphaFormat: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DROPFILES {
    pub pFiles: DWORD,
    pub pt: POINT,
    pub fNC: BOOL,
    pub fWide: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MOUSEINPUT {
    pub dx: LONG,
    pub dy: LONG,
    pub mouseData: DWORD,
    pub dwFlags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union INPUT_UNION {
    pub mi: MOUSEINPUT,
    pub pad: [usize; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct INPUT {
    pub r#type: DWORD,
    pub u: INPUT_UNION,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
#[derive(Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: LONG,
    pub biHeight: LONG,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: LONG,
    pub biYPelsPerMeter: LONG,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RGBQUAD {
    pub rgbBlue: u8,
    pub rgbGreen: u8,
    pub rgbRed: u8,
    pub rgbReserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
}

#[repr(C)]
pub struct OPENFILENAMEW {
    pub lStructSize: DWORD,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub lpstrFilter: *const u16,
    pub lpstrCustomFilter: *mut u16,
    pub nMaxCustFilter: DWORD,
    pub nFilterIndex: DWORD,
    pub lpstrFile: *mut u16,
    pub nMaxFile: DWORD,
    pub lpstrFileTitle: *mut u16,
    pub nMaxFileTitle: DWORD,
    pub lpstrInitialDir: *const u16,
    pub lpstrTitle: *const u16,
    pub Flags: DWORD,
    pub nFileOffset: WORD,
    pub nFileExtension: WORD,
    pub lpstrDefExt: *const u16,
    pub lCustData: LPARAM,
    pub lpfnHook: *const c_void,
    pub lpTemplateName: *const u16,
    pub pvReserved: *mut c_void,
    pub dwReserved: DWORD,
    pub FlagsEx: DWORD,
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: UINT) -> i32;
    pub fn PostMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn EnumWindows(lpEnumFunc: WNDENUMPROC, lParam: LPARAM) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn IsIconic(hWnd: HWND) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetWindowLongW(hWnd: HWND, nIndex: i32) -> LONG;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut DWORD) -> DWORD;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: DWORD) -> HMONITOR;
    pub fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn DefWindowProcW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: UINT, vk: UINT) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn SetCursorPos(x: i32, y: i32) -> BOOL;
    pub fn SendInput(cInputs: UINT, pInputs: *const INPUT, cbSize: i32) -> UINT;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn SetLayeredWindowAttributes(hwnd: HWND, crKey: DWORD, bAlpha: u8, dwFlags: DWORD) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: UINT,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> i32;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> BOOL;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: DWORD,
        pblend: *const BLENDFUNCTION,
        dwFlags: DWORD,
    ) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: UINT,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: DWORD,
    ) -> HBITMAP;
    pub fn GdiFlush() -> BOOL;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    pub fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: DWORD,
        bUnderline: DWORD,
        bStrikeOut: DWORD,
        iCharSet: DWORD,
        iOutPrecision: DWORD,
        iClipPrecision: DWORD,
        iQuality: DWORD,
        iPitchAndFamily: DWORD,
        pszFaceName: *const u16,
    ) -> HGDIOBJ;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: DWORD) -> DWORD;
    pub fn BitBlt(
        hdc: HDC,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdcSrc: HDC,
        x1: i32,
        y1: i32,
        rop: DWORD,
    ) -> BOOL;
    pub fn StretchBlt(
        hdcDest: HDC,
        xDest: i32,
        yDest: i32,
        wDest: i32,
        hDest: i32,
        hdcSrc: HDC,
        xSrc: i32,
        ySrc: i32,
        wSrc: i32,
        hSrc: i32,
        rop: DWORD,
    ) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    pub fn CreateMutexW(lpMutexAttributes: *mut c_void, bInitialOwner: BOOL, lpName: *const u16) -> HANDLE;
    pub fn GetLastError() -> DWORD;
    pub fn GlobalAlloc(uFlags: UINT, dwBytes: usize) -> HGLOBAL;
    pub fn GlobalLock(hMem: HGLOBAL) -> *mut c_void;
    pub fn GlobalUnlock(hMem: HGLOBAL) -> BOOL;
    pub fn GlobalFree(hMem: HGLOBAL) -> HGLOBAL;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *const c_void;
    pub fn FreeLibrary(hLibModule: HMODULE) -> BOOL;
    pub fn GetTickCount64() -> u64;
    pub fn GetCurrentProcessId() -> DWORD;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: DWORD, lpData: *mut NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
    pub fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn now_ms() -> u64 {
    unsafe { GetTickCount64() }
}

/// Sends a smooth vertical mouse wheel scroll at the given virtual screen coordinates.
pub fn send_mouse_wheel_at(screen_x: i32, screen_y: i32, wheel_delta: i32) {
    unsafe {
        SetCursorPos(screen_x, screen_y);
        let inp = INPUT {
            r#type: INPUT_MOUSE,
            u: INPUT_UNION {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: wheel_delta as DWORD,
                    dwFlags: MOUSEEVENTF_WHEEL,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        SendInput(1, &inp, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Persistent top-down 32-bit BGRA GDI DIBSection surface with zero-copy pixel access
/// and instant hardware-accelerated BitBlt transfers.
pub struct DibSurface {
    pub hdc: HDC,
    pub hbm: HBITMAP,
    old_bm: HGDIOBJ,
    pub width: u32,
    pub height: u32,
    pub bits: *mut u8,
}

impl DibSurface {
    pub fn new(width: u32, height: u32) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err("Invalid zero-size DIB surface".to_string());
        }
        unsafe {
            let hdc_screen = GetDC(null_mut());
            if hdc_screen.is_null() {
                return Err("Failed to acquire screen DC".to_string());
            }
            let hdc = CreateCompatibleDC(hdc_screen);
            ReleaseDC(null_mut(), hdc_screen);
            if hdc.is_null() {
                return Err("Failed to create memory DC".to_string());
            }

            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
            bmi.bmiHeader.biWidth = width as LONG;
            bmi.bmiHeader.biHeight = -(height as LONG);
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB;

            let mut bits_ptr: *mut c_void = null_mut();
            let hbm = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, null_mut(), 0);
            if hbm.is_null() || bits_ptr.is_null() {
                DeleteDC(hdc);
                return Err("CreateDIBSection failed".to_string());
            }

            let old_bm = SelectObject(hdc, hbm);
            let total = (width as usize) * (height as usize) * 4;
            std::ptr::write_bytes(bits_ptr as *mut u8, 0, total);

            Ok(Self {
                hdc,
                hbm,
                old_bm,
                width,
                height,
                bits: bits_ptr as *mut u8,
            })
        }
    }

    pub fn from_bgra(buf: &BgraBuffer) -> Result<Self, String> {
        let mut surf = Self::new(buf.width, buf.height)?;
        let expected = (buf.width as usize) * (buf.height as usize) * 4;
        if buf.data.len() >= expected {
            surf.pixel_slice_mut().copy_from_slice(&buf.data[..expected]);
        }
        Ok(surf)
    }

    pub fn pixel_slice(&self) -> &[u8] {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts(self.bits, len) }
    }

    pub fn pixel_slice_mut(&mut self) -> &mut [u8] {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }

    pub fn clear_transparent(&mut self) {
        let len = (self.width as usize) * (self.height as usize) * 4;
        unsafe {
            std::ptr::write_bytes(self.bits, 0, len);
        }
    }

    pub fn sample_rgb(&self, x: i32, y: i32) -> Color {
        let cx = x.clamp(0, (self.width as i32) - 1) as usize;
        let cy = y.clamp(0, (self.height as i32) - 1) as usize;
        let idx = (cy * (self.width as usize) + cx) * 4;
        let p = self.pixel_slice();
        Color::rgb(p[idx + 2], p[idx + 1], p[idx])
    }

    /// Captures the exact native physical-pixel virtual desktop via 1:1 BitBlt.
    pub fn capture_virtual_screen() -> Result<(i32, i32, Self), String> {
        unsafe {
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if vw <= 0 || vh <= 0 {
                return Err("Unable to query virtual screen dimensions".to_string());
            }

            let mut surf = Self::new(vw as u32, vh as u32)?;
            let hdc_screen = GetDC(null_mut());
            if hdc_screen.is_null() {
                return Err("Failed to acquire screen device context".to_string());
            }
            let ok = BitBlt(surf.hdc, 0, 0, vw, vh, hdc_screen, vx, vy, SRCCOPY);
            ReleaseDC(null_mut(), hdc_screen);
            GdiFlush();

            if ok == 0 {
                return Err("BitBlt desktop capture failed".to_string());
            }

            let slice = surf.pixel_slice_mut();
            for chunk in slice.chunks_exact_mut(4) {
                chunk[3] = 255;
            }
            Ok((vx, vy, surf))
        }
    }

    /// Captures a specific physical-pixel desktop rectangle directly into a crisp BgraBuffer.
    pub fn capture_screen_rect(screen_x: i32, screen_y: i32, w: u32, h: u32) -> Result<BgraBuffer, String> {
        if w == 0 || h == 0 {
            return Err("Capture rectangle is empty".to_string());
        }
        unsafe {
            let mut surf = Self::new(w, h)?;
            let hdc_screen = GetDC(null_mut());
            if hdc_screen.is_null() {
                return Err("Failed to acquire screen device context".to_string());
            }
            let ok = BitBlt(surf.hdc, 0, 0, w as i32, h as i32, hdc_screen, screen_x, screen_y, SRCCOPY);
            ReleaseDC(null_mut(), hdc_screen);
            GdiFlush();
            if ok == 0 {
                return Err("BitBlt screen rect capture failed".to_string());
            }
            let mut data = surf.pixel_slice().to_vec();
            for chunk in data.chunks_exact_mut(4) {
                chunk[3] = 255;
            }
            Ok(BgraBuffer { width: w, height: h, data })
        }
    }

    pub fn copy_from(&mut self, src: &DibSurface) {
        unsafe {
            BitBlt(
                self.hdc,
                0,
                0,
                self.width.min(src.width) as i32,
                self.height.min(src.height) as i32,
                src.hdc,
                0,
                0,
                SRCCOPY,
            );
        }
    }

    pub fn blit_rect_from(&mut self, src: &DibSurface, rect: Rect) {
        let n = rect.normalized();
        let x1 = n.x1.clamp(0, self.width as i32);
        let y1 = n.y1.clamp(0, self.height as i32);
        let x2 = n.x2.clamp(0, self.width as i32);
        let y2 = n.y2.clamp(0, self.height as i32);
        let w = x2 - x1;
        let h = y2 - y1;
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            BitBlt(self.hdc, x1, y1, w, h, src.hdc, x1, y1, SRCCOPY);
        }
    }

    /// Blits a zoomed nearest-neighbor pixel region from `src` onto `self` (for crisp pixel magnifier loupe).
    pub fn blit_magnified_from(&mut self, src: &DibSurface, center_x: i32, center_y: i32, dst: Rect, zoom: i32) {
        unsafe { GdiFlush(); }
        let n = dst.normalized();
        let z = zoom.max(2);
        let dst_w = n.width();
        let dst_h = n.height();
        if dst_w <= 0 || dst_h <= 0 {
            return;
        }
        let sw = src.width as i32;
        let sh = src.height as i32;
        let dw = self.width as i32;
        let dh = self.height as i32;
        let src_bits = src.pixel_slice();
        let dst_bits = self.pixel_slice_mut();

        let half_w = dst_w / 2;
        let half_h = dst_h / 2;
        for dy in 0..dst_h {
            let ty = n.y1 + dy;
            if ty < 0 || ty >= dh {
                continue;
            }
            let sy = (center_y + (dy - half_h).div_euclid(z)).clamp(0, sh - 1) as usize;
            let s_row = sy * (src.width as usize);
            let d_row = (ty as usize) * (dw as usize);
            for dx in 0..dst_w {
                let tx = n.x1 + dx;
                if tx < 0 || tx >= dw {
                    continue;
                }
                let sx = (center_x + (dx - half_w).div_euclid(z)).clamp(0, sw - 1) as usize;
                let si = (s_row + sx) * 4;
                let di = (d_row + (tx as usize)) * 4;
                dst_bits[di] = src_bits[si];
                dst_bits[di + 1] = src_bits[si + 1];
                dst_bits[di + 2] = src_bits[si + 2];
                dst_bits[di + 3] = 255;
            }
        }
    }

    pub fn fill_dimmed_from(&mut self, src: &DibSurface, brightness_256: u32) {
        unsafe { GdiFlush(); }
        let s = src.pixel_slice();
        let d = self.pixel_slice_mut();
        let len = s.len().min(d.len());
        let mut i = 0usize;
        while i + 4 <= len {
            d[i] = ((s[i] as u32 * brightness_256) >> 8) as u8;
            d[i + 1] = ((s[i + 1] as u32 * brightness_256) >> 8) as u8;
            d[i + 2] = ((s[i + 2] as u32 * brightness_256) >> 8) as u8;
            d[i + 3] = 255;
            i += 4;
        }
    }

    pub fn blit_to_hdc(&self, dst_hdc: HDC) {
        unsafe {
            BitBlt(
                dst_hdc,
                0,
                0,
                self.width as i32,
                self.height as i32,
                self.hdc,
                0,
                0,
                SRCCOPY,
            );
        }
    }

    pub fn blit_scaled_to_hdc(&self, dst_hdc: HDC, dst_w: i32, dst_h: i32) {
        unsafe {
            if dst_w == self.width as i32 && dst_h == self.height as i32 {
                self.blit_to_hdc(dst_hdc);
            } else {
                SetStretchBltMode(dst_hdc, HALFTONE);
                StretchBlt(
                    dst_hdc,
                    0,
                    0,
                    dst_w,
                    dst_h,
                    self.hdc,
                    0,
                    0,
                    self.width as i32,
                    self.height as i32,
                    SRCCOPY,
                );
            }
        }
    }

    pub fn crop_to_bgra(&self, rect: Rect) -> Result<BgraBuffer, String> {
        unsafe { GdiFlush(); }
        let n = rect.normalized();
        let x1 = n.x1.clamp(0, self.width as i32);
        let y1 = n.y1.clamp(0, self.height as i32);
        let x2 = n.x2.clamp(0, self.width as i32);
        let y2 = n.y2.clamp(0, self.height as i32);
        let w = (x2 - x1).max(0) as u32;
        let h = (y2 - y1).max(0) as u32;
        if w == 0 || h == 0 {
            return Err("Selection area is empty".to_string());
        }
        let src = self.pixel_slice();
        let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
        let row_bytes = (w as usize) * 4;
        for row in 0..(h as usize) {
            let src_off = (((y1 as usize) + row) * (self.width as usize) + (x1 as usize)) * 4;
            let dst_off = row * row_bytes;
            out[dst_off..dst_off + row_bytes].copy_from_slice(&src[src_off..src_off + row_bytes]);
        }
        Ok(BgraBuffer {
            width: w,
            height: h,
            data: out,
        })
    }


    /// Zero-allocation ultra-fast direct clipboard copy of `rect` straight from DIB memory into `CF_DIB`.
    /// Eliminates intermediate heap allocation for instantaneous Quick Region/Window/Fullscreen capture.
    pub fn copy_rect_directly_to_clipboard(&self, hwnd: HWND, rect: Rect) -> Result<(u32, u32), String> {
        unsafe { GdiFlush(); }
        let n = rect.normalized();
        let x1 = n.x1.clamp(0, self.width as i32);
        let y1 = n.y1.clamp(0, self.height as i32);
        let x2 = n.x2.clamp(0, self.width as i32);
        let y2 = n.y2.clamp(0, self.height as i32);
        let w = (x2 - x1).max(0) as usize;
        let h = (y2 - y1).max(0) as usize;
        if w == 0 || h == 0 {
            return Err("Selection area is empty".to_string());
        }

        let header_size = std::mem::size_of::<BITMAPINFOHEADER>();
        let pixel_bytes = w * h * 4;
        let total_size = header_size + pixel_bytes;

        unsafe {
            if OpenClipboard(hwnd) == 0 {
                return Err("Failed to open Windows clipboard".to_string());
            }
            EmptyClipboard();

            let hmem = GlobalAlloc(GMEM_MOVEABLE, total_size);
            if hmem.is_null() {
                CloseClipboard();
                return Err("Failed to allocate global clipboard memory".to_string());
            }

            let ptr = GlobalLock(hmem) as *mut u8;
            if ptr.is_null() {
                GlobalFree(hmem);
                CloseClipboard();
                return Err("Failed to lock global clipboard memory".to_string());
            }

            let header = BITMAPINFOHEADER {
                biSize: header_size as DWORD,
                biWidth: w as LONG,
                biHeight: h as LONG,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: pixel_bytes as DWORD,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };
            std::ptr::copy_nonoverlapping(
                &header as *const BITMAPINFOHEADER as *const u8,
                ptr,
                header_size,
            );

            let dst_pixels = ptr.add(header_size);
            let row_stride = w * 4;
            let full_w = self.width as usize;
            let src_ptr = self.bits;
            for row in 0..h {
                let src_y = (y1 as usize) + (h - 1 - row);
                let src_off = (src_y * full_w + (x1 as usize)) * 4;
                let dst_off = row * row_stride;
                std::ptr::copy_nonoverlapping(src_ptr.add(src_off), dst_pixels.add(dst_off), row_stride);
            }

            GlobalUnlock(hmem);
            if SetClipboardData(CF_DIB, hmem).is_null() {
                GlobalFree(hmem);
                CloseClipboard();
                return Err("SetClipboardData(CF_DIB) failed".to_string());
            }
            CloseClipboard();
            Ok((w as u32, h as u32))
        }
    }

    pub fn apply_mosaic(&mut self, rect: Rect, block_size: u32) {
        unsafe { GdiFlush(); }
        let n = rect.normalized();
        let bs = (block_size.max(4)) as i32;
        let x1 = n.x1.max(0);
        let y1 = n.y1.max(0);
        let x2 = n.x2.min(self.width as i32);
        let y2 = n.y2.min(self.height as i32);
        if x1 >= x2 || y1 >= y2 {
            return;
        }
        let w = self.width as usize;
        let data = self.pixel_slice_mut();

        let mut by = y1;
        while by < y2 {
            let row_end = (by + bs).min(y2);
            let mut bx = x1;
            while bx < x2 {
                let col_end = (bx + bs).min(x2);
                let mut sb: u64 = 0;
                let mut sg: u64 = 0;
                let mut sr: u64 = 0;
                let mut cnt: u64 = 0;
                for y in by..row_end {
                    let row_off = (y as usize) * w;
                    for x in bx..col_end {
                        let idx = (row_off + (x as usize)) * 4;
                        sb += data[idx] as u64;
                        sg += data[idx + 1] as u64;
                        sr += data[idx + 2] as u64;
                        cnt += 1;
                    }
                }
                if cnt > 0 {
                    let ab = (sb / cnt) as u8;
                    let ag = (sg / cnt) as u8;
                    let ar = (sr / cnt) as u8;
                    for y in by..row_end {
                        let row_off = (y as usize) * w;
                        for x in bx..col_end {
                            let idx = (row_off + (x as usize)) * 4;
                            data[idx] = ab;
                            data[idx + 1] = ag;
                            data[idx + 2] = ar;
                            data[idx + 3] = 255;
                        }
                    }
                }
                bx += bs;
            }
            by += bs;
        }
    }

    /// Real-time 2x-downsampled macOS Frosted-Glass Vibrancy effect (< 0.2ms).
    pub fn apply_frosted_glass(&mut self, rect: Rect, radius: f32, blur_radius: i32, tint: Color) {
        unsafe { GdiFlush(); }
        let n = rect.normalized();
        let sw = self.width as i32;
        let sh = self.height as i32;
        let x1 = n.x1.max(0);
        let y1 = n.y1.max(0);
        let x2 = n.x2.min(sw);
        let y2 = n.y2.min(sh);
        if x1 >= x2 || y1 >= y2 {
            return;
        }
        let w = (x2 - x1) as usize;
        let h = (y2 - y1) as usize;
        if w < 4 || h < 4 {
            return;
        }

        let dw = (w / 2).max(2);
        let dh = (h / 2).max(2);
        let br = ((blur_radius / 2).clamp(2, 16)) as usize;
        let full_w = self.width as usize;
        let bits = self.pixel_slice_mut();

        let mut buf_a = vec![0u8; dw * dh * 3];
        let mut buf_b = vec![0u8; dw * dh * 3];
        for dr in 0..dh {
            let sr0 = ((y1 as usize) + (dr * 2).min(h - 1)) * full_w + (x1 as usize);
            let sr1 = ((y1 as usize) + (dr * 2 + 1).min(h - 1)) * full_w + (x1 as usize);
            for dc in 0..dw {
                let c0 = (dc * 2).min(w - 1);
                let c1 = (dc * 2 + 1).min(w - 1);
                let i00 = (sr0 + c0) * 4;
                let i01 = (sr0 + c1) * 4;
                let i10 = (sr1 + c0) * 4;
                let i11 = (sr1 + c1) * 4;
                let di = (dr * dw + dc) * 3;
                buf_a[di] = ((bits[i00] as u32 + bits[i01] as u32 + bits[i10] as u32 + bits[i11] as u32) >> 2) as u8;
                buf_a[di + 1] = ((bits[i00 + 1] as u32 + bits[i01 + 1] as u32 + bits[i10 + 1] as u32 + bits[i11 + 1] as u32) >> 2) as u8;
                buf_a[di + 2] = ((bits[i00 + 2] as u32 + bits[i01 + 2] as u32 + bits[i10 + 2] as u32 + bits[i11 + 2] as u32) >> 2) as u8;
            }
        }

        let win = (br * 2 + 1) as u32;
        for _ in 0..2 {
            for row in 0..dh {
                let row_base = row * dw;
                let mut sb: u32 = 0;
                let mut sg: u32 = 0;
                let mut sr: u32 = 0;
                for k in -(br as isize)..=(br as isize) {
                    let cx = k.clamp(0, (dw as isize) - 1) as usize;
                    let i = (row_base + cx) * 3;
                    sb += buf_a[i] as u32;
                    sg += buf_a[i + 1] as u32;
                    sr += buf_a[i + 2] as u32;
                }
                for col in 0..dw {
                    let o = (row_base + col) * 3;
                    buf_b[o] = (sb / win) as u8;
                    buf_b[o + 1] = (sg / win) as u8;
                    buf_b[o + 2] = (sr / win) as u8;

                    let rem_x = (col as isize - br as isize).clamp(0, (dw as isize) - 1) as usize;
                    let add_x = (col as isize + br as isize + 1).clamp(0, (dw as isize) - 1) as usize;
                    let ri = (row_base + rem_x) * 3;
                    let ai = (row_base + add_x) * 3;
                    sb = sb + buf_a[ai] as u32 - buf_a[ri] as u32;
                    sg = sg + buf_a[ai + 1] as u32 - buf_a[ri + 1] as u32;
                    sr = sr + buf_a[ai + 2] as u32 - buf_a[ri + 2] as u32;
                }
            }
            for col in 0..dw {
                let mut sb: u32 = 0;
                let mut sg: u32 = 0;
                let mut sr: u32 = 0;
                for k in -(br as isize)..=(br as isize) {
                    let cy = k.clamp(0, (dh as isize) - 1) as usize;
                    let i = (cy * dw + col) * 3;
                    sb += buf_b[i] as u32;
                    sg += buf_b[i + 1] as u32;
                    sr += buf_b[i + 2] as u32;
                }
                for row in 0..dh {
                    let o = (row * dw + col) * 3;
                    buf_a[o] = (sb / win) as u8;
                    buf_a[o + 1] = (sg / win) as u8;
                    buf_a[o + 2] = (sr / win) as u8;

                    let rem_y = (row as isize - br as isize).clamp(0, (dh as isize) - 1) as usize;
                    let add_y = (row as isize + br as isize + 1).clamp(0, (dh as isize) - 1) as usize;
                    let ri = (rem_y * dw + col) * 3;
                    let ai = (add_y * dw + col) * 3;
                    sb = sb + buf_b[ai] as u32 - buf_b[ri] as u32;
                    sg = sg + buf_b[ai + 1] as u32 - buf_b[ri + 1] as u32;
                    sr = sr + buf_b[ai + 2] as u32 - buf_b[ri + 2] as u32;
                }
            }
        }

        let r_clamped = radius.max(0.0).min((w.min(h) as f32) * 0.5);
        let half_w = (w as f32) * 0.5;
        let half_h = (h as f32) * 0.5;
        let inner_x = half_w - r_clamped;
        let inner_y = half_h - r_clamped;
        let ta = tint.a as f32 / 255.0;
        let inv_ta = 1.0 - ta;

        for row in 0..h {
            let py = (row as f32 + 0.5 - half_h).abs();
            let dst_row = ((y1 as usize) + row) * full_w + (x1 as usize);
            let fy = ((row as f32) * 0.5).clamp(0.0, (dh - 1) as f32);
            let sy0 = fy.floor() as usize;
            let sy1 = (sy0 + 1).min(dh - 1);
            let wy = fy - (sy0 as f32);
            let iwy = 1.0 - wy;

            for col in 0..w {
                let px = (col as f32 + 0.5 - half_w).abs();
                let qx = (px - inner_x).max(0.0);
                let qy = (py - inner_y).max(0.0);
                let dist = (qx * qx + qy * qy).sqrt() - r_clamped;
                if dist >= 0.75 {
                    continue;
                }
                let cov = (0.75 - dist).clamp(0.0, 1.0);
                let fx = ((col as f32) * 0.5).clamp(0.0, (dw - 1) as f32);
                let sx0 = fx.floor() as usize;
                let sx1 = (sx0 + 1).min(dw - 1);
                let wx = fx - (sx0 as f32);
                let iwx = 1.0 - wx;

                let p00 = (sy0 * dw + sx0) * 3;
                let p01 = (sy0 * dw + sx1) * 3;
                let p10 = (sy1 * dw + sx0) * 3;
                let p11 = (sy1 * dw + sx1) * 3;

                let bb = (buf_a[p00] as f32 * iwx + buf_a[p01] as f32 * wx) * iwy
                    + (buf_a[p10] as f32 * iwx + buf_a[p11] as f32 * wx) * wy;
                let bg = (buf_a[p00 + 1] as f32 * iwx + buf_a[p01 + 1] as f32 * wx) * iwy
                    + (buf_a[p10 + 1] as f32 * iwx + buf_a[p11 + 1] as f32 * wx) * wy;
                let br_c = (buf_a[p00 + 2] as f32 * iwx + buf_a[p01 + 2] as f32 * wx) * iwy
                    + (buf_a[p10 + 2] as f32 * iwx + buf_a[p11 + 2] as f32 * wx) * wy;

                let gb = bb * inv_ta + tint.b as f32 * ta;
                let gg = bg * inv_ta + tint.g as f32 * ta;
                let gr = br_c * inv_ta + tint.r as f32 * ta;

                let di = (dst_row + col) * 4;
                if cov >= 0.99 {
                    bits[di] = gb.clamp(0.0, 255.0) as u8;
                    bits[di + 1] = gg.clamp(0.0, 255.0) as u8;
                    bits[di + 2] = gr.clamp(0.0, 255.0) as u8;
                    bits[di + 3] = 255;
                } else {
                    let inv_c = 1.0 - cov;
                    bits[di] = (gb * cov + bits[di] as f32 * inv_c).clamp(0.0, 255.0) as u8;
                    bits[di + 1] = (gg * cov + bits[di + 1] as f32 * inv_c).clamp(0.0, 255.0) as u8;
                    bits[di + 2] = (gr * cov + bits[di + 2] as f32 * inv_c).clamp(0.0, 255.0) as u8;
                    bits[di + 3] = 255;
                }
            }
        }
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        unsafe {
            if !self.hdc.is_null() {
                if !self.old_bm.is_null() {
                    SelectObject(self.hdc, self.old_bm);
                }
                if !self.hbm.is_null() {
                    DeleteObject(self.hbm);
                }
                DeleteDC(self.hdc);
            }
        }
    }
}


/// Excludes an overlay/HUD window from BitBlt/DWM desktop capture (`WDA_EXCLUDEFROMCAPTURE = 0x11`)
/// on Windows 10 2004+ / Windows 11 so the scroll HUD never flickers or leaks into stitched frames.
pub fn exclude_window_from_capture(hwnd: HWND) -> bool {
    unsafe {
        let user32_name = to_wide("user32.dll");
        let hmod = LoadLibraryW(user32_name.as_ptr());
        let mut ok = false;
        if !hmod.is_null() {
            let proc = GetProcAddress(hmod, b"SetWindowDisplayAffinity\0".as_ptr());
            if !proc.is_null() {
                type FnSetDisplayAffinity = unsafe extern "system" fn(HWND, DWORD) -> BOOL;
                let func: FnSetDisplayAffinity = std::mem::transmute(proc);
                if func(hwnd, 0x0000_0011) != 0 {
                    ok = true;
                }
            }
            FreeLibrary(hmod);
        }
        ok
    }
}

pub fn enable_dpi_awareness() {
    unsafe {
        let user32_name = to_wide("user32.dll");
        let hmod = LoadLibraryW(user32_name.as_ptr());
        let mut done = false;
        if !hmod.is_null() {
            let proc = GetProcAddress(hmod, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if !proc.is_null() {
                type FnSetDpiCtx = unsafe extern "system" fn(*mut c_void) -> BOOL;
                let func: FnSetDpiCtx = std::mem::transmute(proc);
                if func((-4isize) as *mut c_void) != 0 {
                    done = true;
                }
            }
            FreeLibrary(hmod);
        }
        if !done {
            let shcore_name = to_wide("shcore.dll");
            let sh = LoadLibraryW(shcore_name.as_ptr());
            if !sh.is_null() {
                let proc = GetProcAddress(sh, b"SetProcessDpiAwareness\0".as_ptr());
                if !proc.is_null() {
                    type FnSetDpi = unsafe extern "system" fn(i32) -> i32;
                    let func: FnSetDpi = std::mem::transmute(proc);
                    if func(2) == 0 {
                        done = true;
                    }
                }
                FreeLibrary(sh);
            }
        }
        if !done {
            SetProcessDPIAware();
        }
    }
}

pub fn query_ui_scale(screen_h: u32) -> f32 {
    let mut dpi: u32 = 96;
    unsafe {
        let user32_name = to_wide("user32.dll");
        let hmod = LoadLibraryW(user32_name.as_ptr());
        if !hmod.is_null() {
            let proc = GetProcAddress(hmod, b"GetDpiForSystem\0".as_ptr());
            if !proc.is_null() {
                type FnGetDpiForSystem = unsafe extern "system" fn() -> UINT;
                let func: FnGetDpiForSystem = std::mem::transmute(proc);
                let sys_dpi = func();
                if sys_dpi >= 96 {
                    dpi = sys_dpi;
                }
            }
            FreeLibrary(hmod);
        }
        if dpi <= 96 {
            let hdc = GetDC(null_mut());
            if !hdc.is_null() {
                let cap = GetDeviceCaps(hdc, LOGPIXELSX);
                if cap >= 96 {
                    dpi = cap as u32;
                }
                ReleaseDC(null_mut(), hdc);
            }
        }
    }
    let dpi_scale = (dpi as f32) / 96.0;
    let res_scale = ((screen_h as f32) / 1080.0) * 0.92;
    dpi_scale.max(res_scale).clamp(1.0, 3.0)
}


#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// Renders hardware-sharp native Windows ClearType `"Segoe UI"` Unicode text onto any `HDC`
/// with single-line vertical centering and automatic `...` ellipsis truncation (zero wrapping/clipping).
pub fn draw_cleartype_text(
    hdc: HDC,
    text: &str,
    rect: Rect,
    size_px: f32,
    weight: i32,
    align: TextAlign,
    color: Color,
) {
    if text.is_empty() || hdc.is_null() {
        return;
    }
    let face = to_wide("Segoe UI");
    let wide: Vec<u16> = text.encode_utf16().collect();
    let height = -(size_px.round().max(10.0) as i32);
    let colorref: DWORD = (color.r as DWORD) | ((color.g as DWORD) << 8) | ((color.b as DWORD) << 16);
    let align_flag = match align {
        TextAlign::Left => DT_LEFT,
        TextAlign::Center => DT_CENTER,
        TextAlign::Right => DT_RIGHT,
    };
    let flags = align_flag | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS;

    unsafe {
        let hfont = CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            face.as_ptr(),
        );
        if hfont.is_null() {
            return;
        }
        let old_font = SelectObject(hdc, hfont);
        SetBkMode(hdc, TRANSPARENT_BK);
        SetTextColor(hdc, colorref);
        let mut rc = RECT {
            left: rect.x1,
            top: rect.y1,
            right: rect.x2,
            bottom: rect.y2,
        };
        DrawTextW(hdc, wide.as_ptr(), wide.len() as i32, &mut rc, flags);
        SelectObject(hdc, old_font);
        DeleteObject(hfont);
    }
}

/// Measures exact pixel width and height of native ClearType `"Segoe UI"` text.
pub fn measure_cleartype_text(hdc: HDC, text: &str, size_px: f32, weight: i32) -> (i32, i32) {
    if text.is_empty() || hdc.is_null() {
        return (0, size_px.round() as i32);
    }
    let face = to_wide("Segoe UI");
    let wide: Vec<u16> = text.encode_utf16().collect();
    let height = -(size_px.round().max(10.0) as i32);
    unsafe {
        let hfont = CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            face.as_ptr(),
        );
        if hfont.is_null() {
            return (((text.chars().count() as f32) * size_px * 0.55) as i32, size_px as i32);
        }
        let old_font = SelectObject(hdc, hfont);
        let mut rc = RECT { left: 0, top: 0, right: 4000, bottom: 400 };
        DrawTextW(
            hdc,
            wide.as_ptr(),
            wide.len() as i32,
            &mut rc,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old_font);
        DeleteObject(hfont);
        ((rc.right - rc.left).max(4), (rc.bottom - rc.top).max(size_px as i32))
    }
}

/// Saves the alpha channel of a `DibSurface` before calling ClearType `DrawTextW`, then restores
/// exact alpha + premultiplied clamping so layered rounded windows get 100% crisp LCD ClearType text.
pub fn with_layered_cleartype_text<F>(surf: &mut DibSurface, draw_fn: F)
where
    F: FnOnce(HDC),
{
    clamp_premultiplied_alpha(surf);
    let saved_alpha: Vec<u8> = surf.pixel_slice().chunks_exact(4).map(|p| p[3]).collect();
    draw_fn(surf.hdc);
    unsafe { GdiFlush(); }
    for (px, &a) in surf.pixel_slice_mut().chunks_exact_mut(4).zip(saved_alpha.iter()) {
        px[3] = a;
        if px[0] > a { px[0] = a; }
        if px[1] > a { px[1] = a; }
        if px[2] > a { px[2] = a; }
    }
}

pub fn clamp_premultiplied_alpha(surf: &mut DibSurface) {
    unsafe { GdiFlush(); }
    let slice = surf.pixel_slice_mut();
    for px in slice.chunks_exact_mut(4) {
        let a = px[3];
        if px[0] > a { px[0] = a; }
        if px[1] > a { px[1] = a; }
        if px[2] > a { px[2] = a; }
    }
}

pub fn present_layered_surface(hwnd: HWND, x: i32, y: i32, surf: &DibSurface, global_alpha: u8) {
    unsafe {
        GdiFlush();
        let hdc_screen = GetDC(null_mut());
        let dst_pt = POINT { x, y };
        let src_pt = POINT { x: 0, y: 0 };
        let sz = SIZE {
            cx: surf.width as i32,
            cy: surf.height as i32,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: global_alpha,
            AlphaFormat: AC_SRC_ALPHA,
        };
        UpdateLayeredWindow(
            hwnd,
            hdc_screen,
            &dst_pt,
            &sz,
            surf.hdc,
            &src_pt,
            0,
            &blend,
            ULW_ALPHA,
        );
        ReleaseDC(null_mut(), hdc_screen);
    }
}

pub fn show_message_box(hwnd: HWND, title: &str, body: &str, flags: UINT) -> i32 {
    let w_title = to_wide(title);
    let w_body = to_wide(body);
    unsafe { MessageBoxW(hwnd, w_body.as_ptr(), w_title.as_ptr(), flags) }
}

pub fn open_url_in_browser(url: &str) {
    let op = to_wide("open");
    let target = to_wide(url);
    unsafe {
        ShellExecuteW(null_mut(), op.as_ptr(), target.as_ptr(), null(), null(), SW_SHOW);
    }
}

pub fn copy_bgra_to_clipboard(hwnd: HWND, buf: &BgraBuffer) -> Result<(), String> {
    let w = buf.width as usize;
    let h = buf.height as usize;
    let header_size = std::mem::size_of::<BITMAPINFOHEADER>();
    let pixel_bytes = w * h * 4;
    let total_size = header_size + pixel_bytes;

    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return Err("Failed to open Windows clipboard".to_string());
        }
        EmptyClipboard();

        let hmem = GlobalAlloc(GMEM_MOVEABLE, total_size);
        if hmem.is_null() {
            CloseClipboard();
            return Err("Failed to allocate global clipboard memory".to_string());
        }

        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("Failed to lock global clipboard memory".to_string());
        }

        let header = BITMAPINFOHEADER {
            biSize: header_size as DWORD,
            biWidth: buf.width as LONG,
            biHeight: buf.height as LONG,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: pixel_bytes as DWORD,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        std::ptr::copy_nonoverlapping(&header as *const BITMAPINFOHEADER as *const u8, ptr, header_size);

        let dst_pixels = ptr.add(header_size);
        let row_stride = w * 4;
        for row in 0..h {
            let src_row = (h - 1 - row) * row_stride;
            let dst_row = row * row_stride;
            std::ptr::copy_nonoverlapping(
                buf.data.as_ptr().add(src_row),
                dst_pixels.add(dst_row),
                row_stride,
            );
        }

        GlobalUnlock(hmem);
        if SetClipboardData(CF_DIB, hmem).is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("SetClipboardData(CF_DIB) failed".to_string());
        }
        CloseClipboard();
        Ok(())
    }
}

/// Copies a list of image file paths to the Windows clipboard as `CF_HDROP`
/// so pressing Ctrl+V in Zalo, Telegram, Discord, Messenger, Gmail, or Explorer pastes ALL files at once!
pub fn copy_files_to_clipboard(hwnd: HWND, paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Err("No files to copy".to_string());
    }
    let mut wide_list: Vec<u16> = Vec::new();
    for p in paths {
        let s = p.to_string_lossy();
        wide_list.extend(s.encode_utf16());
        wide_list.push(0);
    }
    wide_list.push(0); // Double-null termination required by CF_HDROP

    let header_size = std::mem::size_of::<DROPFILES>();
    let list_bytes = wide_list.len() * 2;
    let total_size = header_size + list_bytes;

    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return Err("Failed to open Windows clipboard".to_string());
        }
        EmptyClipboard();

        let hmem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, total_size);
        if hmem.is_null() {
            CloseClipboard();
            return Err("Failed to allocate CF_HDROP clipboard memory".to_string());
        }

        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("Failed to lock CF_HDROP clipboard memory".to_string());
        }

        let df = DROPFILES {
            pFiles: header_size as DWORD,
            pt: POINT { x: 0, y: 0 },
            fNC: 0,
            fWide: 1,
        };
        std::ptr::copy_nonoverlapping(&df as *const DROPFILES as *const u8, ptr, header_size);
        std::ptr::copy_nonoverlapping(
            wide_list.as_ptr() as *const u8,
            ptr.add(header_size),
            list_bytes,
        );

        GlobalUnlock(hmem);
        if SetClipboardData(CF_HDROP, hmem).is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("SetClipboardData(CF_HDROP) failed".to_string());
        }
        CloseClipboard();
        Ok(())
    }
}

pub fn copy_text_to_clipboard(hwnd: HWND, text: &str) -> Result<(), String> {
    let wide = to_wide(text);
    let bytes = wide.len() * 2;
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return Err("Failed to open Windows clipboard".to_string());
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            CloseClipboard();
            return Err("Failed to allocate clipboard text memory".to_string());
        }
        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("Failed to lock clipboard text memory".to_string());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr, bytes);
        GlobalUnlock(hmem);
        if SetClipboardData(CF_UNICODETEXT, hmem).is_null() {
            GlobalFree(hmem);
            CloseClipboard();
            return Err("SetClipboardData(CF_UNICODETEXT) failed".to_string());
        }
        CloseClipboard();
        Ok(())
    }
}

pub fn save_file_dialog(
    hwnd: HWND,
    title: &str,
    filter: &str,
    default_ext: &str,
    default_name: &str,
) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];
    let init = to_wide(default_name);
    let copy_len = init.len().min(file_buf.len() - 1);
    file_buf[..copy_len].copy_from_slice(&init[..copy_len]);

    let w_filter: Vec<u16> = filter.encode_utf16().collect();
    let w_title = to_wide(title);
    let w_ext = to_wide(default_ext);

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as DWORD,
        hwndOwner: hwnd,
        hInstance: null_mut(),
        lpstrFilter: w_filter.as_ptr(),
        lpstrCustomFilter: null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: file_buf.as_mut_ptr(),
        nMaxFile: file_buf.len() as DWORD,
        lpstrFileTitle: null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: null(),
        lpstrTitle: w_title.as_ptr(),
        Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: w_ext.as_ptr(),
        lCustData: 0,
        lpfnHook: null(),
        lpTemplateName: null(),
        pvReserved: null_mut(),
        dwReserved: 0,
        FlagsEx: 0,
    };

    unsafe {
        if GetSaveFileNameW(&mut ofn) != 0 {
            let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
        } else {
            None
        }
    }
}

pub fn open_file_dialog(hwnd: HWND, title: &str, filter: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];
    let w_filter: Vec<u16> = filter.encode_utf16().collect();
    let w_title = to_wide(title);

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as DWORD,
        hwndOwner: hwnd,
        hInstance: null_mut(),
        lpstrFilter: w_filter.as_ptr(),
        lpstrCustomFilter: null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: file_buf.as_mut_ptr(),
        nMaxFile: file_buf.len() as DWORD,
        lpstrFileTitle: null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: null(),
        lpstrTitle: w_title.as_ptr(),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: null(),
        lCustData: 0,
        lpfnHook: null(),
        lpTemplateName: null(),
        pvReserved: null_mut(),
        dwReserved: 0,
        FlagsEx: 0,
    };

    unsafe {
        if GetOpenFileNameW(&mut ofn) != 0 {
            let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
        } else {
            None
        }
    }
}


/// Returns the physical-pixel work area (excluding Windows taskbar) of the monitor currently containing the mouse cursor.
pub fn get_current_monitor_work_area() -> (i32, i32, u32, u32) {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        if !hmon.is_null() {
            let mut mi = MONITORINFO::default();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as DWORD;
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                let w = (mi.rcWork.right - mi.rcWork.left).max(1) as u32;
                let h = (mi.rcWork.bottom - mi.rcWork.top).max(1) as u32;
                return (mi.rcWork.left, mi.rcWork.top, w, h);
            }
        }
        let sw = GetSystemMetrics(SM_CXSCREEN).max(1) as u32;
        let sh = GetSystemMetrics(SM_CYSCREEN).max(1) as u32;
        (0, 0, sw, sh)
    }
}

type FnDwmGetWindowAttribute = unsafe extern "system" fn(HWND, DWORD, *mut c_void, DWORD) -> i32;

struct EnumCtx {
    vx: i32,
    vy: i32,
    own_pid: DWORD,
    dwm_get_attr: Option<FnDwmGetWindowAttribute>,
    out: Vec<WindowInfo>,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut EnumCtx);
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }

    let mut pid: DWORD = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == ctx.own_pid {
        return 1;
    }

    // Skip cloaked UWP background windows (e.g. invisible Start/Search hosts)
    if let Some(dwm) = ctx.dwm_get_attr {
        let mut cloaked: DWORD = 0;
        let hr = dwm(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut DWORD as *mut c_void,
            std::mem::size_of::<DWORD>() as DWORD,
        );
        if hr == 0 && cloaked != 0 {
            return 1;
        }
    }

    // Skip pure floating tool windows with empty titles
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as DWORD;
    let mut title_buf = [0u16; 256];
    let tlen = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
    let title = if tlen > 0 {
        String::from_utf16_lossy(&title_buf[..tlen as usize])
    } else {
        String::new()
    };
    if title.trim().is_empty() || ((ex & WS_EX_TOOLWINDOW) != 0 && title.len() < 2) {
        return 1;
    }
    if title == "Program Manager" || title == "Windows Input Experience" {
        return 1;
    }

    let mut rc = RECT::default();
    let mut got_rect = false;
    if let Some(dwm) = ctx.dwm_get_attr {
        if dwm(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rc as *mut RECT as *mut c_void,
            std::mem::size_of::<RECT>() as DWORD,
        ) == 0
        {
            got_rect = true;
        }
    }
    if !got_rect && GetWindowRect(hwnd, &mut rc) == 0 {
        return 1;
    }

    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if w < 48 || h < 48 {
        return 1;
    }

    ctx.out.push(WindowInfo {
        rect: Rect {
            x1: rc.left - ctx.vx,
            y1: rc.top - ctx.vy,
            x2: rc.right - ctx.vx,
            y2: rc.bottom - ctx.vy,
        },
        title,
    });
    1
}

/// Enumerates visible top-level desktop windows in exact front-to-back Z-order using DWM extended bounds.
pub fn enumerate_visible_windows(vx: i32, vy: i32) -> Vec<WindowInfo> {
    unsafe {
        let dwm_name = to_wide("dwmapi.dll");
        let h_dwm = LoadLibraryW(dwm_name.as_ptr());
        let dwm_fn: Option<FnDwmGetWindowAttribute> = if !h_dwm.is_null() {
            let p = GetProcAddress(h_dwm, b"DwmGetWindowAttribute\0".as_ptr());
            if !p.is_null() {
                Some(std::mem::transmute(p))
            } else {
                None
            }
        } else {
            None
        };

        let mut ctx = EnumCtx {
            vx,
            vy,
            own_pid: GetCurrentProcessId(),
            dwm_get_attr: dwm_fn,
            out: Vec::with_capacity(32),
        };
        EnumWindows(enum_windows_cb, (&mut ctx as *mut EnumCtx) as LPARAM);
        if !h_dwm.is_null() {
            FreeLibrary(h_dwm);
        }
        ctx.out
    }
}

/// Registers or removes LEHA Snap from HKCU\Software\Microsoft\Windows\CurrentVersion\Run dynamically via advapi32.dll.
pub fn sync_windows_startup(enable: bool) -> Result<(), String> {
    type FnRegCreateKeyExW = unsafe extern "system" fn(
        HKEY,
        *const u16,
        DWORD,
        *const u16,
        DWORD,
        DWORD,
        *const c_void,
        *mut HKEY,
        *mut DWORD,
    ) -> LONG;
    type FnRegSetValueExW =
        unsafe extern "system" fn(HKEY, *const u16, DWORD, DWORD, *const u8, DWORD) -> LONG;
    type FnRegDeleteValueW = unsafe extern "system" fn(HKEY, *const u16) -> LONG;
    type FnRegCloseKey = unsafe extern "system" fn(HKEY) -> LONG;

    let exe_path = std::env::current_exe()
        .map_err(|e| format!("Failed to locate executable path: {}", e))?;
    let cmd_value = format!("\"{}\"", exe_path.to_string_lossy());

    unsafe {
        let dll = to_wide("advapi32.dll");
        let hmod = LoadLibraryW(dll.as_ptr());
        if hmod.is_null() {
            return Err("advapi32.dll could not be loaded".to_string());
        }
        let p_create = GetProcAddress(hmod, b"RegCreateKeyExW\0".as_ptr());
        let p_set = GetProcAddress(hmod, b"RegSetValueExW\0".as_ptr());
        let p_del = GetProcAddress(hmod, b"RegDeleteValueW\0".as_ptr());
        let p_close = GetProcAddress(hmod, b"RegCloseKey\0".as_ptr());
        if p_create.is_null() || p_set.is_null() || p_del.is_null() || p_close.is_null() {
            FreeLibrary(hmod);
            return Err("Registry API entry points unavailable".to_string());
        }

        let reg_create: FnRegCreateKeyExW = std::mem::transmute(p_create);
        let reg_set: FnRegSetValueExW = std::mem::transmute(p_set);
        let reg_del: FnRegDeleteValueW = std::mem::transmute(p_del);
        let reg_close: FnRegCloseKey = std::mem::transmute(p_close);

        let subkey = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let val_name = to_wide("LEHASnap");
        let mut hkey: HKEY = null_mut();
        let rc = reg_create(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE | KEY_SET_VALUE,
            null(),
            &mut hkey,
            null_mut(),
        );
        if rc != 0 || hkey.is_null() {
            FreeLibrary(hmod);
            return Err("Unable to open Windows Startup registry key".to_string());
        }

        let result = if enable {
            let w_val = to_wide(&cmd_value);
            let byte_len = (w_val.len() * 2) as DWORD;
            let s = reg_set(
                hkey,
                val_name.as_ptr(),
                0,
                REG_SZ,
                w_val.as_ptr() as *const u8,
                byte_len,
            );
            if s == 0 {
                Ok(())
            } else {
                Err(format!("RegSetValueExW failed with code {}", s))
            }
        } else {
            let _ = reg_del(hkey, val_name.as_ptr());
            Ok(())
        };

        reg_close(hkey);
        FreeLibrary(hmod);
        result
    }
}

/// Result of offline OCR including recognized UTF-8 text, active engine tag, and Vietnamese readiness.
#[derive(Debug, Clone)]
pub struct OcrOutput {
    pub text: String,
    pub lang_tag: String,
    pub used_vietnamese: bool,
}

/// Returns `%LOCALAPPDATA%\LEHA-Snap\ocr` (the dedicated local folder for high-accuracy tessdata_best models).
pub fn leha_ocr_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join("LEHA-Snap").join("ocr")
    } else {
        std::env::temp_dir().join("LEHA-Snap-OCR")
    }
}

/// Finds a working `tesseract.exe` binary across portable LEHA dir, Program Files, and PATH.
pub fn find_tesseract_exe() -> Option<PathBuf> {
    let mut candidates = vec![
        leha_ocr_dir().join("tesseract.exe"),
        PathBuf::from(r"C:\Program Files\Tesseract-OCR\tesseract.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Tesseract-OCR\tesseract.exe"),
    ];
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join("Programs").join("Tesseract-OCR").join("tesseract.exe"));
        candidates.push(PathBuf::from(&local).join("Tesseract-OCR").join("tesseract.exe"));
    }
    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in path_var.split(';') {
            let trimmed = dir.trim();
            if trimmed.is_empty() {
                continue;
            }
            let cand = PathBuf::from(trimmed).join("tesseract.exe");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

/// Finds a `tessdata` directory containing `vie.traineddata` (preferring our dedicated `tessdata_best` folder).
pub fn find_vietnamese_tessdata_dir(tess_exe: &std::path::Path) -> Option<PathBuf> {
    let mut dirs = vec![leha_ocr_dir().join("tessdata")];
    if let Some(parent) = tess_exe.parent() {
        dirs.push(parent.join("tessdata"));
    }
    if let Ok(prefix) = std::env::var("TESSDATA_PREFIX") {
        let p = PathBuf::from(prefix.trim());
        dirs.push(p.clone());
        dirs.push(p.join("tessdata"));
    }
    for d in dirs {
        let vie = d.join("vie.traineddata");
        if let Ok(meta) = std::fs::metadata(&vie) {
            if meta.len() > 200_000 {
                return Some(d);
            }
        }
    }
    None
}

/// Returns true when Tesseract 5 + Vietnamese LSTM model (`vie.traineddata`) are both installed and ready.
pub fn is_vietnamese_ocr_ready() -> bool {
    find_tesseract_exe()
        .and_then(|exe| find_vietnamese_tessdata_dir(&exe))
        .is_some()
}

/// Enhances a cropped screenshot for high-accuracy Vietnamese & English OCR:
/// - Automatically detects dark-mode UI (white-on-dark) and inverts to dark ink on white paper.
/// - Upscales small UI fonts 2x-3x bilinearly so character height sits in Tesseract's optimal 32-48px range.
/// - Applies gentle contrast + soft unsharp sharpening that preserves delicate Vietnamese diacritics.
/// - Adds a clean 32px white border so edge characters are never clipped.
pub fn preprocess_image_for_ocr(src: &BgraBuffer) -> BgraBuffer {
    let sw = src.width as usize;
    let sh = src.height as usize;
    if sw == 0 || sh == 0 {
        return src.clone();
    }

    let mut lum_sum: u64 = 0;
    let mut lum_cnt: u64 = 0;
    let step_y = (sh / 32).max(1);
    let step_x = (sw / 32).max(1);
    let mut y = 0usize;
    while y < sh {
        let mut x = 0usize;
        while x < sw {
            let i = (y * sw + x) * 4;
            let b = src.data[i] as u64;
            let g = src.data[i + 1] as u64;
            let r = src.data[i + 2] as u64;
            lum_sum += (r * 30 + g * 59 + b * 11) / 100;
            lum_cnt += 1;
            x += step_x;
        }
        y += step_y;
    }
    let avg_lum = if lum_cnt > 0 { lum_sum / lum_cnt } else { 255 };
    let invert_dark = avg_lum < 118;

    let scale: usize = if sw < 460 || sh < 180 {
        3
    } else if sw < 1600 && sh < 960 {
        2
    } else {
        1
    };
    let mut dw = sw * scale;
    let mut dh = sh * scale;
    if dw > 3600 || dh > 3600 {
        dw = sw;
        dh = sh;
    }

    let pad = 32usize;
    let out_w = dw + pad * 2;
    let out_h = dh + pad * 2;
    let mut out = vec![255u8; out_w * out_h * 4];

    let mut gray = vec![255u8; dw * dh];
    for dy in 0..dh {
        let fy = if dh > 1 {
            (dy as f32) * ((sh - 1) as f32) / ((dh - 1) as f32)
        } else {
            0.0
        };
        let sy0 = fy.floor() as usize;
        let sy1 = (sy0 + 1).min(sh - 1);
        let wy = fy - sy0 as f32;
        let iwy = 1.0 - wy;

        for dx in 0..dw {
            let fx = if dw > 1 {
                (dx as f32) * ((sw - 1) as f32) / ((dw - 1) as f32)
            } else {
                0.0
            };
            let sx0 = fx.floor() as usize;
            let sx1 = (sx0 + 1).min(sw - 1);
            let wx = fx - sx0 as f32;
            let iwx = 1.0 - wx;

            let p00 = (sy0 * sw + sx0) * 4;
            let p01 = (sy0 * sw + sx1) * 4;
            let p10 = (sy1 * sw + sx0) * 4;
            let p11 = (sy1 * sw + sx1) * 4;

            let b = (src.data[p00] as f32 * iwx + src.data[p01] as f32 * wx) * iwy
                + (src.data[p10] as f32 * iwx + src.data[p11] as f32 * wx) * wy;
            let g = (src.data[p00 + 1] as f32 * iwx + src.data[p01 + 1] as f32 * wx) * iwy
                + (src.data[p10 + 1] as f32 * iwx + src.data[p11 + 1] as f32 * wx) * wy;
            let r = (src.data[p00 + 2] as f32 * iwx + src.data[p01 + 2] as f32 * wx) * iwy
                + (src.data[p10 + 2] as f32 * iwx + src.data[p11 + 2] as f32 * wx) * wy;

            let mut l = 0.299 * r + 0.587 * g + 0.114 * b;
            if invert_dark {
                l = 255.0 - l;
            }
            // Gentle contrast curve so delicate Vietnamese tone marks never clip or fuse
            let stretched = ((l - 128.0) * 1.16 + 128.0).clamp(0.0, 255.0);
            gray[dy * dw + dx] = stretched as u8;
        }
    }

    // Soft 3x3 unsharp mask (strength 1/3) preserving clean anti-aliased Vietnamese diacritics
    for dy in 0..dh {
        let y_up = dy.saturating_sub(1);
        let y_dn = (dy + 1).min(dh - 1);
        for dx in 0..dw {
            let x_lt = dx.saturating_sub(1);
            let x_rt = (dx + 1).min(dw - 1);
            let c = gray[dy * dw + dx] as i32;
            let blur = (gray[y_up * dw + dx] as i32
                + gray[y_dn * dw + dx] as i32
                + gray[dy * dw + x_lt] as i32
                + gray[dy * dw + x_rt] as i32)
                / 4;
            let sharp = (c + (c - blur) / 3).clamp(0, 255) as u8;
            let di = ((dy + pad) * out_w + (dx + pad)) * 4;
            out[di] = sharp;
            out[di + 1] = sharp;
            out[di + 2] = sharp;
            out[di + 3] = 255;
        }
    }

    BgraBuffer {
        width: out_w as u32,
        height: out_h as u32,
        data: out,
    }
}

fn normalize_ocr_text(raw: &str) -> String {
    let mut cleaned_lines: Vec<String> = Vec::new();
    for raw_line in raw.lines() {
        let mut s = String::with_capacity(raw_line.len());
        let mut prev_space = false;
        for ch in raw_line.trim().chars() {
            if ch.is_whitespace() {
                if !prev_space {
                    s.push(' ');
                    prev_space = true;
                }
            } else {
                // Remove stray space before closing punctuation
                if prev_space && matches!(ch, ',' | '.' | ':' | ';' | '!' | '?' | ')' | ']' | '%') {
                    s.pop();
                }
                s.push(ch);
                prev_space = false;
            }
        }
        // Clean spaces after opening brackets and around '/'
        let s = s
            .replace("( ", "(")
            .replace("[ ", "[")
            .replace(" / ", "/")
            .replace(" /", "/")
            .replace("/ ", "/");
        if !s.is_empty() {
            cleaned_lines.push(s);
        }
    }
    cleaned_lines.join("\r\n")
}

/// Primary high-accuracy offline OCR runner:
/// 1. Direct Rust-native Tesseract 5 LSTM (`vie+eng` with `tessdata_best`) reading UTF-8 file directly (zero mojibake, ~180ms).
/// 2. Fallback to Windows WinRT OCR writing UTF-8 file directly (only if Tesseract VI is not installed yet).
pub fn run_windows_native_ocr(png_path: &std::path::Path) -> Result<OcrOutput, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // 1. PRIORITY: Direct Rust invocation of Tesseract 5 LSTM with Vietnamese (`vie+eng` / `vie`)
    if let Some(tess_exe) = find_tesseract_exe() {
        if let Some(tessdata_dir) = find_vietnamese_tessdata_dir(&tess_exe) {
            let has_eng = tessdata_dir.join("eng.traineddata").is_file();
            let lang_arg = if has_eng { "vie+eng" } else { "vie" };
            let out_base = std::env::temp_dir().join(format!("LEHA-Snap-TessOut-{}", now_ms()));
            let out_txt = out_base.with_extension("txt");

            let status = Command::new(&tess_exe)
                .arg(png_path)
                .arg(&out_base)
                .arg("--tessdata-dir")
                .arg(&tessdata_dir)
                .arg("-l")
                .arg(lang_arg)
                .arg("--oem")
                .arg("1")
                .arg("--psm")
                .arg("6")
                .arg("--dpi")
                .arg("300")
                .creation_flags(CREATE_NO_WINDOW)
                .status();

            if let Ok(st) = status {
                if st.success() {
                    if let Ok(raw_utf8) = std::fs::read_to_string(&out_txt) {
                        let _ = std::fs::remove_file(&out_txt);
                        let cleaned = normalize_ocr_text(&raw_utf8);
                        return Ok(OcrOutput {
                            text: cleaned,
                            lang_tag: format!("Tesseract {}", lang_arg.to_uppercase()),
                            used_vietnamese: true,
                        });
                    }
                }
            }
            let _ = std::fs::remove_file(&out_txt);
        }
    }

    // 2. FALLBACK: Windows built-in WinRT OCR writing directly to a UTF-8 file (never stdout codepage)
    let out_file = std::env::temp_dir().join(format!("LEHA-Snap-WinRT-OCR-{}.txt", now_ms()));
    let ps_script = r#"
$ErrorActionPreference = 'Stop'
$imgPath = $env:LEHA_OCR_IMG
$outPath = $env:LEHA_OCR_OUT
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
function Await-WinRT($op, $resType) {
    $t = $asTaskGeneric.MakeGenericMethod($resType).Invoke($null, @($op))
    $t.Wait(-1) | Out-Null
    return $t.Result
}
[void][Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
[void][Windows.Storage.FileAccessMode,Windows.Storage,ContentType=WindowsRuntime]
[void][Windows.Storage.Streams.IRandomAccessStream,Windows.Storage.Streams,ContentType=WindowsRuntime]
[void][Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
[void][Windows.Graphics.Imaging.SoftwareBitmap,Windows.Graphics.Imaging,ContentType=WindowsRuntime]
[void][Windows.Media.Ocr.OcrEngine,Windows.Media.Ocr,ContentType=WindowsRuntime]
[void][Windows.Media.Ocr.OcrResult,Windows.Media.Ocr,ContentType=WindowsRuntime]

$langs = [Windows.Media.Ocr.OcrEngine]::AvailableRecognizerLanguages
$engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
$langTag = "en-US"
if ($null -ne $engine -and $null -ne $engine.RecognizerLanguage) {
    $langTag = $engine.RecognizerLanguage.LanguageTag
}
if ($null -eq $engine -and $langs.Count -gt 0) {
    $engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromLanguage($langs[0])
    $langTag = $langs[0].LanguageTag
}
if ($null -eq $engine) {
    throw "No OCR engine available. Click 'Install VI OCR' in LEHA Snap Settings."
}

$file = Await-WinRT ([Windows.Storage.StorageFile]::GetFileFromPathAsync($imgPath)) ([Windows.Storage.StorageFile])
$stream = Await-WinRT ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$decoder = Await-WinRT ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bitmap = Await-WinRT ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
$res = Await-WinRT ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])

$lines = @()
foreach ($ln in $res.Lines) {
    $words = @()
    foreach ($w in $ln.Words) { $words += $w.Text }
    $lines += ($words -join ' ')
}
$payload = "LANG=" + $langTag + "`n" + ($lines -join "`r`n")
[System.IO.File]::WriteAllText($outPath, $payload, [System.Text.UTF8Encoding]::new($false))
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", ps_script])
        .env("LEHA_OCR_IMG", png_path)
        .env("LEHA_OCR_OUT", &out_file)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to invoke OCR engine: {}", e))?;

    let raw = std::fs::read_to_string(&out_file).unwrap_or_default();
    let _ = std::fs::remove_file(&out_file);

    if !output.status.success() && raw.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "OCR engine returned an error".to_string()
        } else {
            stderr
        });
    }

    let (lang_tag, body) = if let Some(rest) = raw.strip_prefix("LANG=") {
        if let Some(nl) = rest.find('\n') {
            (rest[..nl].trim().to_string(), rest[nl + 1..].to_string())
        } else {
            (rest.trim().to_string(), String::new())
        }
    } else {
        ("WinRT".to_string(), raw)
    };
    let cleaned = normalize_ocr_text(&body);
    let used_vietnamese = lang_tag.to_ascii_lowercase().starts_with("vi");

    Ok(OcrOutput {
        text: cleaned,
        lang_tag,
        used_vietnamese,
    })
}

/// Launches a 1-click automated installer window that installs Tesseract 5 (via winget if missing)
/// and downloads the official high-accuracy `tessdata_best` Vietnamese (`vie.traineddata`) + English (`eng.traineddata`)
/// LSTM models into `%LOCALAPPDATA%\LEHA-Snap\ocr\tessdata`.
pub fn launch_vi_ocr_installer() {
    use std::process::Command;

    let ps_install = r#"
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Write-Host "=========================================================" -ForegroundColor Cyan
Write-Host "  LEHA Snap - High-Accuracy Vietnamese OCR Setup (LSTM)" -ForegroundColor Cyan
Write-Host "=========================================================" -ForegroundColor Cyan
Write-Host ""

$ocrDir = Join-Path $env:LOCALAPPDATA "LEHA-Snap\ocr\tessdata"
New-Item -ItemType Directory -Force -Path $ocrDir | Out-Null

# 1. Locate or install Tesseract 5 via winget
$tessPaths = @(
    "C:\Program Files\Tesseract-OCR\tesseract.exe",
    "C:\Program Files (x86)\Tesseract-OCR\tesseract.exe",
    (Join-Path $env:LOCALAPPDATA "Programs\Tesseract-OCR\tesseract.exe"),
    (Join-Path $env:LOCALAPPDATA "Tesseract-OCR\tesseract.exe")
)
$tessExe = $tessPaths | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $tessExe) {
    $cmd = Get-Command tesseract -ErrorAction SilentlyContinue
    if ($cmd) { $tessExe = $cmd.Source }
}

if (-not $tessExe) {
    Write-Host "[1/3] Installing Tesseract OCR 5 (UB-Mannheim)..." -ForegroundColor Yellow
    $wingetCmd = Get-Command winget -ErrorAction SilentlyContinue
    if ($wingetCmd) {
        try {
            & winget install -e --id UB-Mannheim.TesseractOCR --accept-package-agreements --accept-source-agreements --silent
        } catch {}
    }
    $tessExe = $tessPaths | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $tessExe) {
        Write-Host "       Downloading official UB-Mannheim Tesseract 5 installer directly..." -ForegroundColor Yellow
        $instUrl = "https://github.com/UB-Mannheim/tesseract/releases/download/v5.4.0.20240606/tesseract-ocr-w64-setup-5.4.0.20240606.exe"
        $instExe = Join-Path $env:TEMP "tesseract-ocr-w64-setup.exe"
        curl.exe -L --fail --progress-bar -o $instExe $instUrl
        if (Test-Path $instExe) {
            Start-Process -FilePath $instExe -ArgumentList "/S" -Wait
        }
        $tessExe = $tessPaths | Where-Object { Test-Path $_ } | Select-Object -First 1
    }
    if (-not $tessExe) {
        Write-Host "WARNING: Tesseract executable not detected automatically. If UAC prompt appeared, finish it and re-run." -ForegroundColor Red
    }
} else {
    Write-Host "[1/3] Found Tesseract OCR: $tessExe" -ForegroundColor Green
}

# 2. Download highest-accuracy tessdata_best Vietnamese & English models
$models = @(
    @{ Name = "vie.traineddata"; Url = "https://github.com/tesseract-ocr/tessdata_best/raw/main/vie.traineddata" },
    @{ Name = "eng.traineddata"; Url = "https://github.com/tesseract-ocr/tessdata_best/raw/main/eng.traineddata" }
)
$step = 2
foreach ($m in $models) {
    $dst = Join-Path $ocrDir $m.Name
    if ((Test-Path $dst) -and ((Get-Item $dst).Length -gt 500000)) {
        Write-Host "[$step/3] Model already ready: $dst" -ForegroundColor Green
    } else {
        Write-Host "[$step/3] Downloading $($m.Name) (tessdata_best LSTM)..." -ForegroundColor Yellow
        curl.exe -L --fail --progress-bar -o $dst $m.Url
        if (-not (Test-Path $dst) -or (Get-Item $dst).Length -lt 500000) {
            Invoke-WebRequest -Uri $m.Url -OutFile $dst -UseBasicParsing
        }
        Write-Host "       Saved: $dst ($([math]::Round((Get-Item $dst).Length/1MB, 2)) MB)" -ForegroundColor Green
    }
    $step++
}

Write-Host ""
Write-Host "=========================================================" -ForegroundColor Green
Write-Host "  SUCCESS! Vietnamese OCR (tessdata_best) is READY!" -ForegroundColor Green
Write-Host "  Press Alt+O in LEHA Snap to scan accurate Vietnamese." -ForegroundColor White
Write-Host "=========================================================" -ForegroundColor Green
Read-Host "Press Enter to close"
"#;

    let script_path = std::env::temp_dir().join("leha-snap-install-vi-ocr.ps1");
    if std::fs::write(&script_path, ps_install.trim_start()).is_ok() {
        let _ = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script_path.to_string_lossy(),
            ])
            .spawn();
    }
}

pub fn https_get_json(host: &str, path: &str, user_agent: &str) -> Result<String, String> {
    type FnWinHttpOpen = unsafe extern "system" fn(*const u16, DWORD, *const u16, *const u16, DWORD) -> HINTERNET;
    type FnWinHttpConnect = unsafe extern "system" fn(HINTERNET, *const u16, WORD, DWORD) -> HINTERNET;
    type FnWinHttpOpenRequest = unsafe extern "system" fn(HINTERNET, *const u16, *const u16, *const u16, *const u16, *const *const u16, DWORD) -> HINTERNET;
    type FnWinHttpSendRequest = unsafe extern "system" fn(HINTERNET, *const u16, DWORD, *mut c_void, DWORD, DWORD, usize) -> BOOL;
    type FnWinHttpReceiveResponse = unsafe extern "system" fn(HINTERNET, *mut c_void) -> BOOL;
    type FnWinHttpQueryDataAvailable = unsafe extern "system" fn(HINTERNET, *mut DWORD) -> BOOL;
    type FnWinHttpReadData = unsafe extern "system" fn(HINTERNET, *mut c_void, DWORD, *mut DWORD) -> BOOL;
    type FnWinHttpCloseHandle = unsafe extern "system" fn(HINTERNET) -> BOOL;

    let dll_name = to_wide("winhttp.dll");
    let w_agent = to_wide(user_agent);
    let w_host = to_wide(host);
    let w_verb = to_wide("GET");
    let w_path = to_wide(path);
    let w_headers = to_wide("Accept: application/vnd.github+json\r\n");

    unsafe {
        let hmod = LoadLibraryW(dll_name.as_ptr());
        if hmod.is_null() {
            return Err("winhttp.dll is unavailable on this system".to_string());
        }

        let p_open = GetProcAddress(hmod, b"WinHttpOpen\0".as_ptr());
        let p_conn = GetProcAddress(hmod, b"WinHttpConnect\0".as_ptr());
        let p_req = GetProcAddress(hmod, b"WinHttpOpenRequest\0".as_ptr());
        let p_send = GetProcAddress(hmod, b"WinHttpSendRequest\0".as_ptr());
        let p_recv = GetProcAddress(hmod, b"WinHttpReceiveResponse\0".as_ptr());
        let p_avail = GetProcAddress(hmod, b"WinHttpQueryDataAvailable\0".as_ptr());
        let p_read = GetProcAddress(hmod, b"WinHttpReadData\0".as_ptr());
        let p_close = GetProcAddress(hmod, b"WinHttpCloseHandle\0".as_ptr());

        if p_open.is_null()
            || p_conn.is_null()
            || p_req.is_null()
            || p_send.is_null()
            || p_recv.is_null()
            || p_avail.is_null()
            || p_read.is_null()
            || p_close.is_null()
        {
            FreeLibrary(hmod);
            return Err("Required WinHTTP entry points were not found".to_string());
        }

        let win_http_open: FnWinHttpOpen = std::mem::transmute(p_open);
        let win_http_connect: FnWinHttpConnect = std::mem::transmute(p_conn);
        let win_http_open_request: FnWinHttpOpenRequest = std::mem::transmute(p_req);
        let win_http_send_request: FnWinHttpSendRequest = std::mem::transmute(p_send);
        let win_http_receive_response: FnWinHttpReceiveResponse = std::mem::transmute(p_recv);
        let win_http_query_data_available: FnWinHttpQueryDataAvailable = std::mem::transmute(p_avail);
        let win_http_read_data: FnWinHttpReadData = std::mem::transmute(p_read);
        let win_http_close_handle: FnWinHttpCloseHandle = std::mem::transmute(p_close);

        let session = win_http_open(
            w_agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        );
        if session.is_null() {
            FreeLibrary(hmod);
            return Err("Failed to initialize WinHTTP session".to_string());
        }

        let connect = win_http_connect(session, w_host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if connect.is_null() {
            win_http_close_handle(session);
            FreeLibrary(hmod);
            return Err("Failed to connect to GitHub API".to_string());
        }

        let request = win_http_open_request(
            connect,
            w_verb.as_ptr(),
            w_path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            win_http_close_handle(connect);
            win_http_close_handle(session);
            FreeLibrary(hmod);
            return Err("Failed to create HTTPS request".to_string());
        }

        let sent = win_http_send_request(
            request,
            w_headers.as_ptr(),
            (w_headers.len() - 1) as DWORD,
            null_mut(),
            0,
            0,
            0,
        );
        if sent == 0 || win_http_receive_response(request, null_mut()) == 0 {
            win_http_close_handle(request);
            win_http_close_handle(connect);
            win_http_close_handle(session);
            FreeLibrary(hmod);
            return Err("Network request failed. Check internet connection.".to_string());
        }

        let mut bytes = Vec::new();
        loop {
            let mut avail: DWORD = 0;
            if win_http_query_data_available(request, &mut avail) == 0 || avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read: DWORD = 0;
            if win_http_read_data(
                request,
                chunk.as_mut_ptr() as *mut c_void,
                avail,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            bytes.extend_from_slice(&chunk[..read as usize]);
        }

        win_http_close_handle(request);
        win_http_close_handle(connect);
        win_http_close_handle(session);
        FreeLibrary(hmod);

        String::from_utf8(bytes).map_err(|_| "Invalid UTF-8 response from GitHub API".to_string())
    }
}
