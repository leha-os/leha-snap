//! Zero-crate dynamic GDI+ (gdiplus.dll) anti-aliased vector graphics, SF-Symbols-style toolbar icons,
//! smooth annotations, and native Segoe UI Unicode text rendering.

#![allow(dead_code, non_camel_case_types, non_snake_case)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use crate::annotations::{Annotation, Color, Rect};
use super::win32_ffi::{draw_cleartype_text, to_wide, DibSurface, FreeLibrary, GetProcAddress, LoadLibraryW, TextAlign, BOOL, FW_BOLD, HDC, HMODULE};

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *const c_void,
    suppress_background_thread: BOOL,
    suppress_external_codecs: BOOL,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GpPointF {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GpRectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

type FnStartup = unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32;
type FnShutdown = unsafe extern "system" fn(usize);
type FnCreateFromHDC = unsafe extern "system" fn(HDC, *mut *mut c_void) -> i32;
type FnDeleteGraphics = unsafe extern "system" fn(*mut c_void) -> i32;
type FnSetSmoothingMode = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnSetPixelOffsetMode = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnSetTextRenderingHint = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnCreateSolidFill = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
type FnDeleteBrush = unsafe extern "system" fn(*mut c_void) -> i32;
type FnCreatePen1 = unsafe extern "system" fn(u32, f32, i32, *mut *mut c_void) -> i32;
type FnSetPenStartCap = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnSetPenEndCap = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnSetPenLineJoin = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnDeletePen = unsafe extern "system" fn(*mut c_void) -> i32;
type FnCreatePath = unsafe extern "system" fn(i32, *mut *mut c_void) -> i32;
type FnDeletePath = unsafe extern "system" fn(*mut c_void) -> i32;
type FnAddPathArc = unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32, f32, f32) -> i32;
type FnClosePathFigure = unsafe extern "system" fn(*mut c_void) -> i32;
type FnFillPath = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
type FnDrawPath = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
type FnDrawLine = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type FnDrawLines = unsafe extern "system" fn(*mut c_void, *mut c_void, *const GpPointF, i32) -> i32;
type FnDrawRectangle = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type FnFillRectangle = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type FnDrawEllipse = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type FnFillEllipse = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type FnFillPolygon = unsafe extern "system" fn(*mut c_void, *mut c_void, *const GpPointF, i32, i32) -> i32;
type FnCreateFontFamily = unsafe extern "system" fn(*const u16, *mut c_void, *mut *mut c_void) -> i32;
type FnDeleteFontFamily = unsafe extern "system" fn(*mut c_void) -> i32;
type FnCreateFont = unsafe extern "system" fn(*mut c_void, f32, i32, i32, *mut *mut c_void) -> i32;
type FnDeleteFont = unsafe extern "system" fn(*mut c_void) -> i32;
type FnCreateStringFormat = unsafe extern "system" fn(i32, u16, *mut *mut c_void) -> i32;
type FnSetStringFormatAlign = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnSetStringFormatLineAlign = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnDeleteStringFormat = unsafe extern "system" fn(*mut c_void) -> i32;
type FnDrawString = unsafe extern "system" fn(*mut c_void, *const u16, i32, *mut c_void, *const GpRectF, *mut c_void, *mut c_void) -> i32;
type FnMeasureString = unsafe extern "system" fn(*mut c_void, *const u16, i32, *mut c_void, *const GpRectF, *mut c_void, *mut GpRectF, *mut i32, *mut i32) -> i32;

pub struct GdiPlus {
    hmod: HMODULE,
    token: usize,
    shutdown: FnShutdown,
    create_from_hdc: FnCreateFromHDC,
    delete_graphics: FnDeleteGraphics,
    set_smoothing: FnSetSmoothingMode,
    set_pixel_offset: FnSetPixelOffsetMode,
    set_text_hint: FnSetTextRenderingHint,
    create_solid_fill: FnCreateSolidFill,
    delete_brush: FnDeleteBrush,
    create_pen1: FnCreatePen1,
    set_pen_start_cap: FnSetPenStartCap,
    set_pen_end_cap: FnSetPenEndCap,
    set_pen_line_join: FnSetPenLineJoin,
    delete_pen: FnDeletePen,
    create_path: FnCreatePath,
    delete_path: FnDeletePath,
    add_path_arc: FnAddPathArc,
    close_path_figure: FnClosePathFigure,
    fill_path: FnFillPath,
    draw_path: FnDrawPath,
    draw_line: FnDrawLine,
    draw_lines: FnDrawLines,
    draw_rect: FnDrawRectangle,
    fill_rect: FnFillRectangle,
    draw_ellipse: FnDrawEllipse,
    fill_ellipse: FnFillEllipse,
    fill_polygon: FnFillPolygon,
    create_font_family: FnCreateFontFamily,
    delete_font_family: FnDeleteFontFamily,
    create_font: FnCreateFont,
    delete_font: FnDeleteFont,
    create_str_fmt: FnCreateStringFormat,
    set_str_align: FnSetStringFormatAlign,
    set_str_line_align: FnSetStringFormatLineAlign,
    delete_str_fmt: FnDeleteStringFormat,
    draw_string: FnDrawString,
    measure_string: FnMeasureString,
    font_family: *mut c_void,
    fmt_center: *mut c_void,
    fmt_left: *mut c_void,
    fmt_right: *mut c_void,
}

#[inline]
pub fn argb(c: Color) -> u32 {
    ((c.a as u32) << 24) | ((c.r as u32) << 16) | ((c.g as u32) << 8) | (c.b as u32)
}

unsafe fn load_sym(hmod: HMODULE, name: &[u8]) -> Result<*const c_void, String> {
    let p = GetProcAddress(hmod, name.as_ptr());
    if p.is_null() {
        Err(format!(
            "Missing GDI+ export: {}",
            String::from_utf8_lossy(&name[..name.len().saturating_sub(1)])
        ))
    } else {
        Ok(p)
    }
}

impl GdiPlus {
    pub fn init() -> Result<Self, String> {
        unsafe {
            let dll = to_wide("gdiplus.dll");
            let hmod = LoadLibraryW(dll.as_ptr());
            if hmod.is_null() {
                return Err("gdiplus.dll could not be loaded".to_string());
            }

            let startup: FnStartup = std::mem::transmute(load_sym(hmod, b"GdiplusStartup\0")?);
            let shutdown: FnShutdown = std::mem::transmute(load_sym(hmod, b"GdiplusShutdown\0")?);

            let input = GdiplusStartupInput {
                gdiplus_version: 1,
                debug_event_callback: null(),
                suppress_background_thread: 0,
                suppress_external_codecs: 0,
            };
            let mut token: usize = 0;
            if startup(&mut token, &input, null_mut()) != 0 {
                FreeLibrary(hmod);
                return Err("GdiplusStartup failed".to_string());
            }

            let create_font_family: FnCreateFontFamily =
                std::mem::transmute(load_sym(hmod, b"GdipCreateFontFamilyFromName\0")?);
            let create_str_fmt: FnCreateStringFormat =
                std::mem::transmute(load_sym(hmod, b"GdipCreateStringFormat\0")?);
            let set_str_align: FnSetStringFormatAlign =
                std::mem::transmute(load_sym(hmod, b"GdipSetStringFormatAlign\0")?);
            let set_str_line_align: FnSetStringFormatLineAlign =
                std::mem::transmute(load_sym(hmod, b"GdipSetStringFormatLineAlign\0")?);

            let mut font_family: *mut c_void = null_mut();
            let segoe = to_wide("Segoe UI");
            if create_font_family(segoe.as_ptr(), null_mut(), &mut font_family) != 0 || font_family.is_null() {
                let arial = to_wide("Arial");
                create_font_family(arial.as_ptr(), null_mut(), &mut font_family);
            }

            let mut fmt_center: *mut c_void = null_mut();
            create_str_fmt(0, 0, &mut fmt_center);
            if !fmt_center.is_null() {
                set_str_align(fmt_center, 1);      // Center horizontally
                set_str_line_align(fmt_center, 1); // Center vertically
            }

            let mut fmt_left: *mut c_void = null_mut();
            create_str_fmt(0, 0, &mut fmt_left);
            if !fmt_left.is_null() {
                set_str_align(fmt_left, 0);      // Left
                set_str_line_align(fmt_left, 1); // Vertically centered for crisp UI rows
            }

            let mut fmt_right: *mut c_void = null_mut();
            create_str_fmt(0, 0, &mut fmt_right);
            if !fmt_right.is_null() {
                set_str_align(fmt_right, 2);      // Right
                set_str_line_align(fmt_right, 1); // Vertically centered
            }

            Ok(Self {
                hmod,
                token,
                shutdown,
                create_from_hdc: std::mem::transmute(load_sym(hmod, b"GdipCreateFromHDC\0")?),
                delete_graphics: std::mem::transmute(load_sym(hmod, b"GdipDeleteGraphics\0")?),
                set_smoothing: std::mem::transmute(load_sym(hmod, b"GdipSetSmoothingMode\0")?),
                set_pixel_offset: std::mem::transmute(load_sym(hmod, b"GdipSetPixelOffsetMode\0")?),
                set_text_hint: std::mem::transmute(load_sym(hmod, b"GdipSetTextRenderingHint\0")?),
                create_solid_fill: std::mem::transmute(load_sym(hmod, b"GdipCreateSolidFill\0")?),
                delete_brush: std::mem::transmute(load_sym(hmod, b"GdipDeleteBrush\0")?),
                create_pen1: std::mem::transmute(load_sym(hmod, b"GdipCreatePen1\0")?),
                set_pen_start_cap: std::mem::transmute(load_sym(hmod, b"GdipSetPenStartCap\0")?),
                set_pen_end_cap: std::mem::transmute(load_sym(hmod, b"GdipSetPenEndCap\0")?),
                set_pen_line_join: std::mem::transmute(load_sym(hmod, b"GdipSetPenLineJoin\0")?),
                delete_pen: std::mem::transmute(load_sym(hmod, b"GdipDeletePen\0")?),
                create_path: std::mem::transmute(load_sym(hmod, b"GdipCreatePath\0")?),
                delete_path: std::mem::transmute(load_sym(hmod, b"GdipDeletePath\0")?),
                add_path_arc: std::mem::transmute(load_sym(hmod, b"GdipAddPathArc\0")?),
                close_path_figure: std::mem::transmute(load_sym(hmod, b"GdipClosePathFigure\0")?),
                fill_path: std::mem::transmute(load_sym(hmod, b"GdipFillPath\0")?),
                draw_path: std::mem::transmute(load_sym(hmod, b"GdipDrawPath\0")?),
                draw_line: std::mem::transmute(load_sym(hmod, b"GdipDrawLine\0")?),
                draw_lines: std::mem::transmute(load_sym(hmod, b"GdipDrawLines\0")?),
                draw_rect: std::mem::transmute(load_sym(hmod, b"GdipDrawRectangle\0")?),
                fill_rect: std::mem::transmute(load_sym(hmod, b"GdipFillRectangle\0")?),
                draw_ellipse: std::mem::transmute(load_sym(hmod, b"GdipDrawEllipse\0")?),
                fill_ellipse: std::mem::transmute(load_sym(hmod, b"GdipFillEllipse\0")?),
                fill_polygon: std::mem::transmute(load_sym(hmod, b"GdipFillPolygon\0")?),
                create_font_family,
                delete_font_family: std::mem::transmute(load_sym(hmod, b"GdipDeleteFontFamily\0")?),
                create_font: std::mem::transmute(load_sym(hmod, b"GdipCreateFont\0")?),
                delete_font: std::mem::transmute(load_sym(hmod, b"GdipDeleteFont\0")?),
                create_str_fmt,
                set_str_align,
                set_str_line_align,
                delete_str_fmt: std::mem::transmute(load_sym(hmod, b"GdipDeleteStringFormat\0")?),
                draw_string: std::mem::transmute(load_sym(hmod, b"GdipDrawString\0")?),
                measure_string: std::mem::transmute(load_sym(hmod, b"GdipMeasureString\0")?),
                font_family,
                fmt_center,
                fmt_left,
                fmt_right,
            })
        }
    }

    /// Creates a crisp GDI+ drawing context using ClearTypeGridFit (5) for opaque surfaces.
    pub fn with_hdc<F>(&self, hdc: HDC, f: F)
    where
        F: FnOnce(&GpCanvas<'_>),
    {
        self.with_hdc_mode(hdc, true, f);
    }

    /// Creates a GDI+ drawing context for per-pixel alpha layered surfaces using AntiAliasGridFit (3)
    /// so text stays razor-sharp with intact transparency.
    pub fn with_hdc_layered<F>(&self, hdc: HDC, f: F)
    where
        F: FnOnce(&GpCanvas<'_>),
    {
        self.with_hdc_mode(hdc, false, f);
    }

    fn with_hdc_mode<F>(&self, hdc: HDC, clear_type: bool, f: F)
    where
        F: FnOnce(&GpCanvas<'_>),
    {
        unsafe {
            let mut g: *mut c_void = null_mut();
            if (self.create_from_hdc)(hdc, &mut g) == 0 && !g.is_null() {
                (self.set_smoothing)(g, 4);    // SmoothingModeAntiAlias
                (self.set_pixel_offset)(g, 4); // PixelOffsetModeHighQuality
                // 5 = TextRenderingHintClearTypeGridFit (sharpest LCD text on opaque backgrounds)
                // 3 = TextRenderingHintAntiAliasGridFit (sharpest grid-fitted text on alpha surfaces)
                (self.set_text_hint)(g, if clear_type { 5 } else { 3 });
                let canvas = GpCanvas { gp: self, g };
                f(&canvas);
                (self.delete_graphics)(g);
            }
        }
    }

    pub fn render_annotation(&self, surf: &mut DibSurface, ann: &Annotation) {
        match ann {
            Annotation::Mosaic { bounds, block_size } => {
                surf.apply_mosaic(*bounds, *block_size);
            }
            Annotation::Text { origin, content, color, scale } => {
                if !content.is_empty() {
                    let px = (*scale as f32).max(14.0);
                    let shadow = if (color.r as u32 + color.g as u32 + color.b as u32) > 400 {
                        Color::rgb(10, 12, 16)
                    } else {
                        Color::rgb(255, 255, 255)
                    };
                    let off = (px * 0.07).round().max(1.0) as i32;
                    let box_h = (px * 1.45).round().max(24.0) as i32;
                    let r_sh = Rect { x1: origin.x + off, y1: origin.y + off, x2: origin.x + 2800, y2: origin.y + off + box_h };
                    let r_fg = Rect { x1: origin.x, y1: origin.y, x2: origin.x + 2800, y2: origin.y + box_h };
                    draw_cleartype_text(surf.hdc, content, r_sh, px, FW_BOLD, TextAlign::Left, shadow);
                    draw_cleartype_text(surf.hdc, content, r_fg, px, FW_BOLD, TextAlign::Left, *color);
                }
            }
            _ => self.with_hdc(surf.hdc, |g| g.draw_annotation(ann)),
        }
    }
}

impl Drop for GdiPlus {
    fn drop(&mut self) {
        unsafe {
            if !self.fmt_center.is_null() {
                (self.delete_str_fmt)(self.fmt_center);
            }
            if !self.fmt_left.is_null() {
                (self.delete_str_fmt)(self.fmt_left);
            }
            if !self.fmt_right.is_null() {
                (self.delete_str_fmt)(self.fmt_right);
            }
            if !self.font_family.is_null() {
                (self.delete_font_family)(self.font_family);
            }
            (self.shutdown)(self.token);
            if !self.hmod.is_null() {
                FreeLibrary(self.hmod);
            }
        }
    }
}

pub struct GpCanvas<'a> {
    gp: &'a GdiPlus,
    g: *mut c_void,
}

impl<'a> GpCanvas<'a> {
    unsafe fn make_rounded_path(&self, x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
        let mut path: *mut c_void = null_mut();
        if (self.gp.create_path)(0, &mut path) != 0 || path.is_null() {
            return null_mut();
        }
        let rr = r.max(0.5).min(w * 0.5).min(h * 0.5);
        let d = rr * 2.0;
        (self.gp.add_path_arc)(path, x, y, d, d, 180.0, 90.0);
        (self.gp.add_path_arc)(path, x + w - d, y, d, d, 270.0, 90.0);
        (self.gp.add_path_arc)(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        (self.gp.add_path_arc)(path, x, y + h - d, d, d, 90.0, 90.0);
        (self.gp.close_path_figure)(path);
        path
    }

    unsafe fn make_round_pen(&self, color: Color, width: f32) -> *mut c_void {
        let mut pen: *mut c_void = null_mut();
        if (self.gp.create_pen1)(argb(color), width.max(0.75), 2, &mut pen) == 0 && !pen.is_null() {
            (self.gp.set_pen_start_cap)(pen, 2); // LineCapRound
            (self.gp.set_pen_end_cap)(pen, 2);   // LineCapRound
            (self.gp.set_pen_line_join)(pen, 2); // LineJoinRound
        }
        pen
    }

    pub fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        unsafe {
            let mut brush: *mut c_void = null_mut();
            if (self.gp.create_solid_fill)(argb(color), &mut brush) == 0 && !brush.is_null() {
                (self.gp.fill_rect)(self.g, brush, x, y, w, h);
                (self.gp.delete_brush)(brush);
            }
        }
    }

    pub fn stroke_rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color, width: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        unsafe {
            let pen = self.make_round_pen(color, width);
            if !pen.is_null() {
                (self.gp.draw_rect)(self.g, pen, x, y, w, h);
                (self.gp.delete_pen)(pen);
            }
        }
    }

    pub fn fill_rounded_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
        if w <= 0.5 || h <= 0.5 {
            return;
        }
        unsafe {
            let path = self.make_rounded_path(x, y, w, h, r);
            if !path.is_null() {
                let mut brush: *mut c_void = null_mut();
                if (self.gp.create_solid_fill)(argb(color), &mut brush) == 0 && !brush.is_null() {
                    (self.gp.fill_path)(self.g, brush, path);
                    (self.gp.delete_brush)(brush);
                }
                (self.gp.delete_path)(path);
            }
        }
    }

    pub fn stroke_rounded_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color, width: f32) {
        if w <= 0.5 || h <= 0.5 {
            return;
        }
        unsafe {
            let path = self.make_rounded_path(x, y, w, h, r);
            if !path.is_null() {
                let pen = self.make_round_pen(color, width);
                if !pen.is_null() {
                    (self.gp.draw_path)(self.g, pen, path);
                    (self.gp.delete_pen)(pen);
                }
                (self.gp.delete_path)(path);
            }
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, r: f32, color: Color) {
        if r <= 0.2 {
            return;
        }
        unsafe {
            let mut brush: *mut c_void = null_mut();
            if (self.gp.create_solid_fill)(argb(color), &mut brush) == 0 && !brush.is_null() {
                (self.gp.fill_ellipse)(self.g, brush, cx - r, cy - r, r * 2.0, r * 2.0);
                (self.gp.delete_brush)(brush);
            }
        }
    }

    pub fn stroke_ellipse(&self, x: f32, y: f32, w: f32, h: f32, color: Color, width: f32) {
        if w <= 0.5 || h <= 0.5 {
            return;
        }
        unsafe {
            let pen = self.make_round_pen(color, width);
            if !pen.is_null() {
                (self.gp.draw_ellipse)(self.g, pen, x, y, w, h);
                (self.gp.delete_pen)(pen);
            }
        }
    }

    pub fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
        unsafe {
            let pen = self.make_round_pen(color, width);
            if !pen.is_null() {
                (self.gp.draw_line)(self.g, pen, x1, y1, x2, y2);
                (self.gp.delete_pen)(pen);
            }
        }
    }

    pub fn draw_polyline(&self, pts: &[GpPointF], color: Color, width: f32) {
        if pts.is_empty() {
            return;
        }
        if pts.len() == 1 {
            self.fill_circle(pts[0].x, pts[0].y, (width * 0.5).max(1.0), color);
            return;
        }
        unsafe {
            let pen = self.make_round_pen(color, width);
            if !pen.is_null() {
                (self.gp.draw_lines)(self.g, pen, pts.as_ptr(), pts.len() as i32);
                (self.gp.delete_pen)(pen);
            }
        }
    }

    pub fn fill_polygon(&self, pts: &[GpPointF], color: Color) {
        if pts.len() < 3 {
            return;
        }
        unsafe {
            let mut brush: *mut c_void = null_mut();
            if (self.gp.create_solid_fill)(argb(color), &mut brush) == 0 && !brush.is_null() {
                (self.gp.fill_polygon)(self.g, brush, pts.as_ptr(), pts.len() as i32, 0);
                (self.gp.delete_brush)(brush);
            }
        }
    }

    pub fn draw_arrow(&self, x1: f32, y1: f32, x2: f32, y2: f32, color: Color, width: f32) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 3.0 {
            self.draw_line(x1, y1, x2, y2, color, width);
            return;
        }
        let angle = dy.atan2(dx);
        let head_len = (13.0 + width * 2.4).min(len * 0.65);
        let spread = 0.44_f32;

        let shaft_x = x2 - head_len * 0.68 * angle.cos();
        let shaft_y = y2 - head_len * 0.68 * angle.sin();
        self.draw_line(x1, y1, shaft_x, shaft_y, color, width);

        let left = GpPointF {
            x: x2 - head_len * (angle - spread).cos(),
            y: y2 - head_len * (angle - spread).sin(),
        };
        let right = GpPointF {
            x: x2 - head_len * (angle + spread).cos(),
            y: y2 - head_len * (angle + spread).sin(),
        };
        self.fill_polygon(&[GpPointF { x: x2, y: y2 }, left, right], color);
    }

    pub fn draw_soft_shadow(&self, x: f32, y: f32, w: f32, h: f32, r: f32, spread: f32, alpha_scale: f32) {
        let layers = [
            (spread * 1.4, spread * 0.75, (14.0 * alpha_scale) as u8),
            (spread * 0.8, spread * 0.45, (24.0 * alpha_scale) as u8),
            (spread * 0.35, spread * 0.2, (34.0 * alpha_scale) as u8),
        ];
        for (grow, oy, a) in layers {
            if a > 0 {
                self.fill_rounded_rect(
                    x - grow,
                    y - grow * 0.35 + oy,
                    w + grow * 2.0,
                    h + grow * 1.6,
                    r + grow * 0.75,
                    Color::rgba(0, 0, 0, a),
                );
            }
        }
    }

    pub fn draw_text(&self, text: &str, rect: GpRectF, size_px: f32, bold: bool, centered: bool, color: Color) {
        let fmt = if centered { self.gp.fmt_center } else { self.gp.fmt_left };
        self.draw_text_fmt(text, rect, size_px, bold, fmt, color);
    }

    pub fn draw_text_right(&self, text: &str, rect: GpRectF, size_px: f32, bold: bool, color: Color) {
        self.draw_text_fmt(text, rect, size_px, bold, self.gp.fmt_right, color);
    }

    fn draw_text_fmt(&self, text: &str, rect: GpRectF, size_px: f32, bold: bool, fmt: *mut c_void, color: Color) {
        if text.is_empty() || self.gp.font_family.is_null() {
            return;
        }
        let snapped = GpRectF {
            x: rect.x.round(),
            y: rect.y.round(),
            w: rect.w.round(),
            h: rect.h.round(),
        };
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let mut font: *mut c_void = null_mut();
            let style = if bold { 1 } else { 0 };
            if (self.gp.create_font)(self.gp.font_family, size_px.round().max(9.0), style, 2, &mut font) == 0 && !font.is_null() {
                let mut brush: *mut c_void = null_mut();
                if (self.gp.create_solid_fill)(argb(color), &mut brush) == 0 && !brush.is_null() {
                    (self.gp.draw_string)(
                        self.g,
                        wide.as_ptr(),
                        wide.len() as i32,
                        font,
                        &snapped,
                        fmt,
                        brush,
                    );
                    (self.gp.delete_brush)(brush);
                }
                (self.gp.delete_font)(font);
            }
        }
    }

    pub fn measure_text(&self, text: &str, size_px: f32, bold: bool) -> (f32, f32) {
        if text.is_empty() || self.gp.font_family.is_null() {
            return (0.0, size_px);
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let mut font: *mut c_void = null_mut();
            let style = if bold { 1 } else { 0 };
            if (self.gp.create_font)(self.gp.font_family, size_px.max(8.0), style, 2, &mut font) == 0 && !font.is_null() {
                let layout = GpRectF { x: 0.0, y: 0.0, w: 4000.0, h: 400.0 };
                let mut bound = GpRectF { x: 0.0, y: 0.0, w: 0.0, h: 0.0 };
                let mut cp = 0i32;
                let mut lines = 0i32;
                (self.gp.measure_string)(
                    self.g,
                    wide.as_ptr(),
                    wide.len() as i32,
                    font,
                    &layout,
                    self.gp.fmt_left,
                    &mut bound,
                    &mut cp,
                    &mut lines,
                );
                (self.gp.delete_font)(font);
                return (bound.w.max(4.0), bound.h.max(size_px));
            }
        }
        ((text.chars().count() as f32) * size_px * 0.55, size_px * 1.25)
    }

    pub fn draw_annotation(&self, ann: &Annotation) {
        match ann {
            Annotation::Freehand { points, color, thickness, highlighter } => {
                let col = if *highlighter {
                    Color::rgba(color.r, color.g, color.b, 96)
                } else {
                    *color
                };
                let w = if *highlighter {
                    ((*thickness) as f32 * 4.2).max(16.0)
                } else {
                    (*thickness as f32).max(1.5)
                };
                let pts: Vec<GpPointF> = points.iter().map(|p| GpPointF { x: p.x as f32, y: p.y as f32 }).collect();
                self.draw_polyline(&pts, col, w);
            }
            Annotation::Line { start, end, color, thickness } => {
                self.draw_line(start.x as f32, start.y as f32, end.x as f32, end.y as f32, *color, *thickness as f32);
            }
            Annotation::Arrow { start, end, color, thickness } => {
                self.draw_arrow(start.x as f32, start.y as f32, end.x as f32, end.y as f32, *color, *thickness as f32);
            }
            Annotation::Rect { bounds, color, thickness } => {
                let n = bounds.normalized();
                self.stroke_rect(n.x1 as f32, n.y1 as f32, n.width() as f32, n.height() as f32, *color, *thickness as f32);
            }
            Annotation::Ellipse { bounds, color, thickness } => {
                let n = bounds.normalized();
                self.stroke_ellipse(n.x1 as f32, n.y1 as f32, n.width() as f32, n.height() as f32, *color, *thickness as f32);
            }
            Annotation::Text { origin, content, color, scale } => {
                if !content.is_empty() {
                    let px = (*scale as f32).max(14.0);
                    let shadow = if (color.r as u32 + color.g as u32 + color.b as u32) > 400 {
                        Color::rgba(10, 12, 16, 210)
                    } else {
                        Color::rgba(255, 255, 255, 230)
                    };
                    let off = (px * 0.08).max(1.5);
                    let box_h = (px * 1.45).max(24.0);
                    let r_sh = GpRectF { x: origin.x as f32 + off, y: origin.y as f32 + off, w: 3000.0, h: box_h };
                    let r_fg = GpRectF { x: origin.x as f32, y: origin.y as f32, w: 3000.0, h: box_h };
                    self.draw_text(content, r_sh, px, true, false, shadow);
                    self.draw_text(content, r_fg, px, true, false, *color);
                }
            }
            Annotation::NumberBadge { center, number, color, radius } => {
                let cx = center.x as f32;
                let cy = center.y as f32;
                let r = (*radius as f32).max(11.0);
                let halo = (r * 0.16).max(2.0);
                // Soft ambient drop shadow
                self.fill_circle(cx, cy + 2.0, r + halo + 1.2, Color::rgba(0, 0, 0, 55));
                // Crisp white outer ring
                self.fill_circle(cx, cy, r + halo, Color::rgb(255, 255, 255));
                // Main badge circle
                self.fill_circle(cx, cy, r, *color);
                let label = number.to_string();
                let text_col = if (color.r as u32 + color.g as u32 + color.b as u32) > 560 {
                    Color::rgb(15, 23, 42)
                } else {
                    Color::rgb(255, 255, 255)
                };
                let font_px = if label.len() >= 2 { r * 1.05 } else { r * 1.22 };
                self.draw_text(
                    &label,
                    GpRectF { x: cx - r, y: cy - r, w: r * 2.0, h: r * 2.0 },
                    font_px,
                    true,
                    true,
                    text_col,
                );
            }
            Annotation::Mosaic { .. } => {}
        }
    }

    /// Draws the signature 6-blade platinum & champagne-gold optical aperture emblem via anti-aliased GDI+.
    pub fn draw_luxury_emblem(&self, cx: f32, cy: f32, radius: f32, alpha: u8) {
        let a_gold = ((alpha as f32) * 0.68) as u8;
        let c_out = radius * 0.96;
        let c_len = radius * 0.25;
        let c_col = Color::rgba(224, 190, 130, a_gold);
        let cw = (radius * 0.055).max(1.2);
        // 4 razor-sharp architectural corner ticks
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let x0 = cx + sx * c_out;
            let y0 = cy + sy * c_out;
            self.draw_line(x0, y0, x0 - sx * c_len, y0, c_col, cw);
            self.draw_line(x0, y0, x0, y0 - sy * c_len, c_col, cw);
        }

        // 6 swept optical iris blades in brushed platinum
        let r_out = radius * 0.72;
        let r_in = radius * 0.31;
        let sweep = 30.0_f32.to_radians();
        let dt = 4.5_f32.to_radians();
        for k in 0..6 {
            let t0 = (k as f32) * (std::f32::consts::FRAC_PI_3) - std::f32::consts::FRAC_PI_6;
            let t1 = ((k + 1) as f32) * (std::f32::consts::FRAC_PI_3) - std::f32::consts::FRAC_PI_6;
            let shade = if k % 2 == 0 { 244u8 } else { 206u8 };
            let blade_col = Color::rgba(shade, shade.saturating_add(4), shade.saturating_add(10), alpha);
            let pts = [
                GpPointF { x: cx + r_in * (t0 + dt).cos(), y: cy + r_in * (t0 + dt).sin() },
                GpPointF { x: cx + r_out * (t0 + sweep + dt * 0.5).cos(), y: cy + r_out * (t0 + sweep + dt * 0.5).sin() },
                GpPointF { x: cx + r_out * (t1 + sweep - dt * 0.5).cos(), y: cy + r_out * (t1 + sweep - dt * 0.5).sin() },
                GpPointF { x: cx + r_in * (t1 - dt).cos(), y: cy + r_in * (t1 - dt).sin() },
            ];
            self.fill_polygon(&pts, blade_col);
        }

        // Champagne-gold faceted diamond focal core
        let d = radius * 0.21;
        let diamond = [
            GpPointF { x: cx, y: cy - d },
            GpPointF { x: cx + d, y: cy },
            GpPointF { x: cx, y: cy + d },
            GpPointF { x: cx - d, y: cy },
        ];
        self.fill_polygon(&diamond, Color::rgba(224, 188, 122, alpha));
    }

    /// Draws sleek anti-aliased SF-Symbols / macOS style vector icons for all 15 toolbar buttons.
    pub fn draw_tool_icon(&self, index: usize, rect: Rect, fg: Color, bg: Color, ui_scale: f32) {
        let n = rect.normalized();
        let cx = (n.x1 + n.x2) as f32 * 0.5;
        let cy = (n.y1 + n.y2) as f32 * 0.5;
        let r = (n.width().min(n.height()) as f32) * 0.26;
        let w = (1.75 * ui_scale).clamp(1.4, 3.4);
        let ah = r * 0.34;

        match index {
            // 0: Move (precision 4-way pointer)
            0 => {
                self.draw_line(cx - r, cy, cx + r, cy, fg, w);
                self.draw_line(cx, cy - r, cx, cy + r, fg, w);
                self.draw_polyline(&[GpPointF { x: cx - ah, y: cy - r + ah }, GpPointF { x: cx, y: cy - r }, GpPointF { x: cx + ah, y: cy - r + ah }], fg, w);
                self.draw_polyline(&[GpPointF { x: cx - ah, y: cy + r - ah }, GpPointF { x: cx, y: cy + r }, GpPointF { x: cx + ah, y: cy + r - ah }], fg, w);
                self.draw_polyline(&[GpPointF { x: cx - r + ah, y: cy - ah }, GpPointF { x: cx - r, y: cy }, GpPointF { x: cx - r + ah, y: cy + ah }], fg, w);
                self.draw_polyline(&[GpPointF { x: cx + r - ah, y: cy - ah }, GpPointF { x: cx + r, y: cy }, GpPointF { x: cx + r - ah, y: cy + ah }], fg, w);
            }
            // 1: Pen (sleek diagonal pencil)
            1 => {
                self.draw_line(cx - r * 0.65, cy + r * 0.65, cx + r * 0.78, cy - r * 0.78, fg, w * 1.45);
                self.fill_polygon(&[
                    GpPointF { x: cx - r * 0.95, y: cy + r * 0.95 },
                    GpPointF { x: cx - r * 0.32, y: cy + r * 0.80 },
                    GpPointF { x: cx - r * 0.80, y: cy + r * 0.32 },
                ], fg);
            }
            // 2: Straight Line
            2 => {
                self.draw_line(cx - r * 0.85, cy + r * 0.85, cx + r * 0.85, cy - r * 0.85, fg, w * 1.2);
            }
            // 3: Arrow Callout
            3 => {
                self.draw_line(cx - r * 0.85, cy + r * 0.85, cx + r * 0.75, cy - r * 0.75, fg, w * 1.15);
                self.draw_polyline(&[
                    GpPointF { x: cx + r * 0.12, y: cy - r * 0.85 },
                    GpPointF { x: cx + r * 0.85, y: cy - r * 0.85 },
                    GpPointF { x: cx + r * 0.85, y: cy - r * 0.12 },
                ], fg, w * 1.15);
            }
            // 4: Rounded Rectangle
            4 => {
                self.stroke_rounded_rect(cx - r, cy - r * 0.76, r * 2.0, r * 1.52, r * 0.25, fg, w);
            }
            // 5: Oval / Circle
            5 => {
                self.stroke_ellipse(cx - r * 0.92, cy - r * 0.92, r * 1.84, r * 1.84, fg, w);
            }
            // 6: Highlighter (angled chisel + champagne-gold highlight strip)
            6 => {
                self.draw_line(cx - r * 0.4, cy + r * 0.35, cx + r * 0.82, cy - r * 0.82, fg, w * 1.8);
                self.draw_line(cx - r * 0.92, cy + r * 0.85, cx + r * 0.92, cy + r * 0.85, Color::rgba(234, 179, 8, fg.a), w * 1.5);
            }
            // 7: Text ('T')
            7 => {
                self.draw_text("T", GpRectF { x: cx - r * 1.3, y: cy - r * 1.3, w: r * 2.6, h: r * 2.6 }, r * 2.05, true, true, fg);
            }
            // 8: Auto-Numbering Badge (filled circle + '1')
            8 => {
                self.fill_circle(cx, cy, r * 0.96, fg);
                self.draw_text("1", GpRectF { x: cx - r, y: cy - r, w: r * 2.0, h: r * 2.0 }, r * 1.35, true, true, bg);
            }
            // 9: Mosaic Blur (refined 3x3 rounded dot grid)
            9 => {
                let step = r * 0.74;
                let dot = r * 0.23;
                for row in -1..=1 {
                    for col in -1..=1 {
                        let a = if (row + col) % 2 == 0 { fg.a } else { (fg.a as f32 * 0.42) as u8 };
                        self.fill_circle(
                            cx + (col as f32) * step,
                            cy + (row as f32) * step,
                            dot,
                            Color::rgba(fg.r, fg.g, fg.b, a),
                        );
                    }
                }
            }
            // 10: Undo
            10 => {
                self.draw_polyline(&[
                    GpPointF { x: cx - r * 0.82, y: cy - r * 0.28 },
                    GpPointF { x: cx + r * 0.42, y: cy - r * 0.28 },
                    GpPointF { x: cx + r * 0.88, y: cy + r * 0.18 },
                    GpPointF { x: cx + r * 0.42, y: cy + r * 0.68 },
                    GpPointF { x: cx - r * 0.35, y: cy + r * 0.68 },
                ], fg, w);
                self.draw_polyline(&[
                    GpPointF { x: cx - r * 0.38, y: cy - r * 0.72 },
                    GpPointF { x: cx - r * 0.85, y: cy - r * 0.28 },
                    GpPointF { x: cx - r * 0.38, y: cy + r * 0.16 },
                ], fg, w);
            }
            // 11: Redo
            11 => {
                self.draw_polyline(&[
                    GpPointF { x: cx + r * 0.82, y: cy - r * 0.28 },
                    GpPointF { x: cx - r * 0.42, y: cy - r * 0.28 },
                    GpPointF { x: cx - r * 0.88, y: cy + r * 0.18 },
                    GpPointF { x: cx - r * 0.42, y: cy + r * 0.68 },
                    GpPointF { x: cx + r * 0.35, y: cy + r * 0.68 },
                ], fg, w);
                self.draw_polyline(&[
                    GpPointF { x: cx + r * 0.38, y: cy - r * 0.72 },
                    GpPointF { x: cx + r * 0.85, y: cy - r * 0.28 },
                    GpPointF { x: cx + r * 0.38, y: cy + r * 0.16 },
                ], fg, w);
            }
            // 12: Copy (layered rounded cards)
            12 => {
                let sz = r * 1.28;
                self.stroke_rounded_rect(cx - r * 0.88, cy - r * 0.88, sz, sz, r * 0.24, Color::rgba(fg.r, fg.g, fg.b, (fg.a as f32 * 0.7) as u8), w);
                self.fill_rounded_rect(cx - r * 0.32, cy - r * 0.32, sz, sz, r * 0.24, bg);
                self.stroke_rounded_rect(cx - r * 0.32, cy - r * 0.32, sz, sz, r * 0.24, fg, w);
            }
            // 13: Save PNG (minimalist download tray + down arrow)
            13 => {
                self.draw_line(cx, cy - r * 0.85, cx, cy + r * 0.32, fg, w);
                self.draw_polyline(&[
                    GpPointF { x: cx - r * 0.42, y: cy - r * 0.08 },
                    GpPointF { x: cx, y: cy + r * 0.35 },
                    GpPointF { x: cx + r * 0.42, y: cy - r * 0.08 },
                ], fg, w);
                self.draw_polyline(&[
                    GpPointF { x: cx - r * 0.85, y: cy + r * 0.42 },
                    GpPointF { x: cx - r * 0.85, y: cy + r * 0.85 },
                    GpPointF { x: cx + r * 0.85, y: cy + r * 0.85 },
                    GpPointF { x: cx + r * 0.85, y: cy + r * 0.42 },
                ], fg, w);
            }
            // 14: Close ('X')
            14 => {
                let cr = r * 0.68;
                self.draw_line(cx - cr, cy - cr, cx + cr, cy + cr, fg, w * 1.15);
                self.draw_line(cx + cr, cy - cr, cx - cr, cy + cr, fg, w * 1.15);
            }
            // 15: Pin to Screen (angled thumbtack)
            15 => {
                self.draw_line(cx - r * 0.85, cy + r * 0.85, cx - r * 0.12, cy + r * 0.12, fg, w);
                self.draw_line(cx - r * 0.48, cy - r * 0.25, cx + r * 0.25, cy + r * 0.48, fg, w * 1.15);
                self.draw_line(cx - r * 0.20, cy - r * 0.55, cx + r * 0.55, cy + r * 0.20, fg, w);
                self.draw_line(cx + r * 0.12, cy - r * 0.82, cx + r * 0.82, cy - r * 0.12, fg, w * 1.25);
                self.draw_line(cx - r * 0.15, cy - r * 0.48, cx + r * 0.22, cy - r * 0.72, fg, w);
                self.draw_line(cx + r * 0.48, cy + r * 0.15, cx + r * 0.72, cy - r * 0.22, fg, w);
            }
            // 16: Batch Multi-Capture (3 stacked sleek frames)
            16 => {
                let s1 = r * 1.12;
                let a_back = (fg.a as f32 * 0.48) as u8;
                self.stroke_rounded_rect(cx - r * 0.92, cy - r * 0.92, s1, s1, r * 0.22, Color::rgba(fg.r, fg.g, fg.b, a_back), w);
                self.stroke_rounded_rect(cx - r * 0.56, cy - r * 0.56, s1, s1, r * 0.22, Color::rgba(fg.r, fg.g, fg.b, (fg.a as f32 * 0.72) as u8), w);
                self.fill_rounded_rect(cx - r * 0.20, cy - r * 0.20, s1, s1, r * 0.22, bg);
                self.stroke_rounded_rect(cx - r * 0.20, cy - r * 0.20, s1, s1, r * 0.22, fg, w);
            }
            // 17: Settings/Hotkeys (precision 8-tooth gear)
            17 => {
                self.stroke_ellipse(cx - r * 0.46, cy - r * 0.46, r * 0.92, r * 0.92, fg, w);
                for k in 0..8 {
                    let ang = (k as f32) * std::f32::consts::FRAC_PI_4;
                    let x0 = cx + r * 0.52 * ang.cos();
                    let y0 = cy + r * 0.52 * ang.sin();
                    let x1 = cx + r * 0.92 * ang.cos();
                    let y1 = cy + r * 0.92 * ang.sin();
                    self.draw_line(x0, y0, x1, y1, fg, w * 1.15);
                }
            }
            // 18: OCR Text Scanner (4 scan corners + 'A')
            _ => {
                let c = r * 0.94;
                let arm = r * 0.36;
                for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let x0 = cx + sx * c;
                    let y0 = cy + sy * c;
                    self.draw_line(x0, y0, x0 - sx * arm, y0, fg, w);
                    self.draw_line(x0, y0, x0, y0 - sy * arm, fg, w);
                }
                self.draw_text(
                    "A",
                    GpRectF { x: cx - r, y: cy - r, w: r * 2.0, h: r * 2.0 },
                    r * 1.35,
                    true,
                    true,
                    fg,
                );
            }
        }
    }
}
