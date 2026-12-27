//! Pure-Rust BGRA software renderer for screenshot annotations, DPI-scaled vector UI icons, mosaic blur, and export cropping.

use crate::annotations::{Annotation, Color, Point, Rect};
use crate::font::{glyph_rows, GLYPH_H, GLYPH_W};

/// Top-down 32-bit BGRA image buffer.
#[derive(Debug, Clone)]
pub struct BgraBuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl BgraBuffer {
    pub fn new(width: u32, height: u32, fill: Color) -> Self {
        let len = (width as usize) * (height as usize) * 4;
        let mut data = vec![0u8; len];
        for chunk in data.chunks_exact_mut(4) {
            chunk[0] = fill.b;
            chunk[1] = fill.g;
            chunk[2] = fill.r;
            chunk[3] = fill.a;
        }
        Self { width, height, data }
    }

    #[inline]
    pub fn blend_pixel(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        if c.a == 255 {
            self.data[idx] = c.b;
            self.data[idx + 1] = c.g;
            self.data[idx + 2] = c.r;
            self.data[idx + 3] = 255;
        } else if c.a > 0 {
            let alpha = c.a as u32;
            let inv = 255 - alpha;
            self.data[idx] = ((c.b as u32 * alpha + self.data[idx] as u32 * inv) / 255) as u8;
            self.data[idx + 1] =
                ((c.g as u32 * alpha + self.data[idx + 1] as u32 * inv) / 255) as u8;
            self.data[idx + 2] =
                ((c.r as u32 * alpha + self.data[idx + 2] as u32 * inv) / 255) as u8;
            self.data[idx + 3] = 255;
        }
    }

    pub fn fill_rect(&mut self, rect: Rect, c: Color) {
        let n = rect.normalized();
        let x1 = n.x1.max(0);
        let y1 = n.y1.max(0);
        let x2 = n.x2.min(self.width as i32 - 1);
        let y2 = n.y2.min(self.height as i32 - 1);
        if x1 > x2 || y1 > y2 {
            return;
        }
        for y in y1..=y2 {
            for x in x1..=x2 {
                self.blend_pixel(x, y, c);
            }
        }
    }

    pub fn fill_rounded_rect(&mut self, rect: Rect, radius: i32, c: Color) {
        let n = rect.normalized();
        let r = radius.max(0).min(n.width() / 2).min(n.height() / 2);
        if r <= 1 {
            self.fill_rect(n, c);
            return;
        }
        let x1 = n.x1.max(0);
        let y1 = n.y1.max(0);
        let x2 = n.x2.min(self.width as i32 - 1);
        let y2 = n.y2.min(self.height as i32 - 1);
        if x1 > x2 || y1 > y2 {
            return;
        }
        let r2 = (r * r) as f32;
        for y in y1..=y2 {
            for x in x1..=x2 {
                let cx = if x < n.x1 + r {
                    Some(n.x1 + r)
                } else if x > n.x2 - r {
                    Some(n.x2 - r)
                } else {
                    None
                };
                let cy = if y < n.y1 + r {
                    Some(n.y1 + r)
                } else if y > n.y2 - r {
                    Some(n.y2 - r)
                } else {
                    None
                };
                if let (Some(kx), Some(ky)) = (cx, cy) {
                    let dx = (x - kx) as f32;
                    let dy = (y - ky) as f32;
                    if dx * dx + dy * dy <= r2 {
                        self.blend_pixel(x, y, c);
                    }
                } else {
                    self.blend_pixel(x, y, c);
                }
            }
        }
    }

    pub fn stroke_rounded_rect(&mut self, rect: Rect, radius: i32, c: Color, thickness: i32) {
        let n = rect.normalized();
        let t = thickness.max(1);
        let r = radius.max(0).min(n.width() / 2).min(n.height() / 2);
        if r <= 1 {
            self.stroke_rect(n, c, t);
            return;
        }
        let x1 = n.x1.max(0);
        let y1 = n.y1.max(0);
        let x2 = n.x2.min(self.width as i32 - 1);
        let y2 = n.y2.min(self.height as i32 - 1);
        if x1 > x2 || y1 > y2 {
            return;
        }
        let r_out = r as f32;
        let r_in = (r - t).max(0) as f32;
        let r_out2 = r_out * r_out;
        let r_in2 = r_in * r_in;

        for y in y1..=y2 {
            for x in x1..=x2 {
                let cx = if x < n.x1 + r {
                    Some(n.x1 + r)
                } else if x > n.x2 - r {
                    Some(n.x2 - r)
                } else {
                    None
                };
                let cy = if y < n.y1 + r {
                    Some(n.y1 + r)
                } else if y > n.y2 - r {
                    Some(n.y2 - r)
                } else {
                    None
                };
                let on_border = if let (Some(kx), Some(ky)) = (cx, cy) {
                    let dx = (x - kx) as f32;
                    let dy = (y - ky) as f32;
                    let d2 = dx * dx + dy * dy;
                    d2 <= r_out2 && d2 >= r_in2
                } else {
                    x < n.x1 + t || x > n.x2 - t || y < n.y1 + t || y > n.y2 - t
                };
                if on_border {
                    self.blend_pixel(x, y, c);
                }
            }
        }
    }

    pub fn stroke_rect(&mut self, rect: Rect, c: Color, thickness: i32) {
        let n = rect.normalized();
        let t = thickness.max(1);
        self.fill_rect(Rect { x1: n.x1, y1: n.y1, x2: n.x2, y2: n.y1 + t - 1 }, c);
        self.fill_rect(Rect { x1: n.x1, y1: n.y2 - t + 1, x2: n.x2, y2: n.y2 }, c);
        self.fill_rect(Rect { x1: n.x1, y1: n.y1, x2: n.x1 + t - 1, y2: n.y2 }, c);
        self.fill_rect(Rect { x1: n.x2 - t + 1, y1: n.y1, x2: n.x2, y2: n.y2 }, c);
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, radius: i32, c: Color) {
        let r = radius.max(1);
        let r2 = r * r;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r2 {
                    self.blend_pixel(cx + dx, cy + dy, c);
                }
            }
        }
    }

    pub fn stroke_ellipse(&mut self, rect: Rect, c: Color, thickness: i32) {
        let n = rect.normalized();
        let rx = ((n.x2 - n.x1) as f64) * 0.5;
        let ry = ((n.y2 - n.y1) as f64) * 0.5;
        if rx < 1.0 || ry < 1.0 {
            return;
        }
        let cx = n.x1 as f64 + rx;
        let cy = n.y1 as f64 + ry;
        let steps = ((rx + ry) * 4.0).max(48.0) as i32;
        let brush_r = (thickness.max(1) / 2).max(1);
        for i in 0..=steps {
            let theta = (i as f64 / steps as f64) * std::f64::consts::TAU;
            let px = (cx + rx * theta.cos()).round() as i32;
            let py = (cy + ry * theta.sin()).round() as i32;
            self.fill_circle(px, py, brush_r, c);
        }
    }

    pub fn draw_line(&mut self, a: Point, b: Point, c: Color, thickness: i32) {
        let dx = (b.x - a.x) as f64;
        let dy = (b.y - a.y) as f64;
        let steps = dx.abs().max(dy.abs()).max(1.0) as i32;
        let radius = (thickness.max(1) / 2).max(1);
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let x = (a.x as f64 + dx * t).round() as i32;
            let y = (a.y as f64 + dy * t).round() as i32;
            self.fill_circle(x, y, radius, c);
        }
    }

    pub fn draw_arrow(&mut self, start: Point, end: Point, c: Color, thickness: i32) {
        let dx = (end.x - start.x) as f64;
        let dy = (end.y - start.y) as f64;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 4.0 {
            self.draw_line(start, end, c, thickness);
            return;
        }
        let angle = dy.atan2(dx);
        let head_len = (14.0 + thickness as f64 * 2.5).min(len * 0.65);
        let spread = 0.46_f64;

        let shaft_end = Point {
            x: (end.x as f64 - head_len * 0.65 * angle.cos()).round() as i32,
            y: (end.y as f64 - head_len * 0.65 * angle.sin()).round() as i32,
        };
        self.draw_line(start, shaft_end, c, thickness);

        let left = Point {
            x: (end.x as f64 - head_len * (angle - spread).cos()).round() as i32,
            y: (end.y as f64 - head_len * (angle - spread).sin()).round() as i32,
        };
        let right = Point {
            x: (end.x as f64 - head_len * (angle + spread).cos()).round() as i32,
            y: (end.y as f64 - head_len * (angle + spread).sin()).round() as i32,
        };
        self.fill_triangle(end, left, right, c);
    }

    pub fn fill_triangle(&mut self, p0: Point, p1: Point, p2: Point, c: Color) {
        let min_x = p0.x.min(p1.x).min(p2.x);
        let max_x = p0.x.max(p1.x).max(p2.x);
        let min_y = p0.y.min(p1.y).min(p2.y);
        let max_y = p0.y.max(p1.y).max(p2.y);
        let area = edge_fn(p0, p1, p2);
        if area == 0 {
            return;
        }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = Point { x, y };
                let w0 = edge_fn(p1, p2, p);
                let w1 = edge_fn(p2, p0, p);
                let w2 = edge_fn(p0, p1, p);
                if (area > 0 && w0 >= 0 && w1 >= 0 && w2 >= 0)
                    || (area < 0 && w0 <= 0 && w1 <= 0 && w2 <= 0)
                {
                    self.blend_pixel(x, y, c);
                }
            }
        }
    }

    pub fn draw_text(&mut self, origin: Point, text: &str, c: Color, scale: i32) {
        let s = scale.max(1);
        let mut cursor_x = origin.x;
        let mut cursor_y = origin.y;
        for ch in text.chars() {
            if ch == '\n' {
                cursor_x = origin.x;
                cursor_y += (GLYPH_H + 3) * s;
                continue;
            }
            let rows = glyph_rows(ch);
            for (row_idx, mask) in rows.iter().enumerate() {
                for col_idx in 0..GLYPH_W {
                    if (mask & (1 << (GLYPH_W - 1 - col_idx))) != 0 {
                        let px = cursor_x + col_idx * s;
                        let py = cursor_y + (row_idx as i32) * s;
                        self.fill_rect(
                            Rect {
                                x1: px,
                                y1: py,
                                x2: px + s - 1,
                                y2: py + s - 1,
                            },
                            c,
                        );
                    }
                }
            }
            cursor_x += (GLYPH_W + 1) * s;
        }
    }

    /// Draws crisp DPI-scaled geometric vector icons for all 15 toolbar buttons.
    pub fn draw_tool_icon(&mut self, index: usize, rect: Rect, fg: Color, bg: Color, ui_scale: f32) {
        let n = rect.normalized();
        let cx = (n.x1 + n.x2) / 2;
        let cy = (n.y1 + n.y2) / 2;
        let r = ((n.width().min(n.height()) as f32) * 0.28).round().max(5.0) as i32;
        let t = (1.8 * ui_scale).round().max(1.0) as i32;
        let ah = (3.5 * ui_scale).round().max(3.0) as i32;

        match index {
            // 0: Move (4-way precision arrows)
            0 => {
                self.draw_line(Point { x: cx - r, y: cy }, Point { x: cx + r, y: cy }, fg, t);
                self.draw_line(Point { x: cx, y: cy - r }, Point { x: cx, y: cy + r }, fg, t);
                self.fill_triangle(Point { x: cx, y: cy - r - 2 }, Point { x: cx - ah, y: cy - r + ah }, Point { x: cx + ah, y: cy - r + ah }, fg);
                self.fill_triangle(Point { x: cx, y: cy + r + 2 }, Point { x: cx - ah, y: cy + r - ah }, Point { x: cx + ah, y: cy + r - ah }, fg);
                self.fill_triangle(Point { x: cx - r - 2, y: cy }, Point { x: cx - r + ah, y: cy - ah }, Point { x: cx - r + ah, y: cy + ah }, fg);
                self.fill_triangle(Point { x: cx + r + 2, y: cy }, Point { x: cx + r - ah, y: cy - ah }, Point { x: cx + r - ah, y: cy + ah }, fg);
            }
            // 1: Freehand Pen (angled stylus + nib)
            1 => {
                self.draw_line(
                    Point { x: cx - r + 2, y: cy + r - 2 },
                    Point { x: cx + r - 2, y: cy - r + 2 },
                    fg,
                    (t * 2).max(3),
                );
                self.fill_triangle(
                    Point { x: cx - r - 1, y: cy + r + 1 },
                    Point { x: cx - r + ah + 2, y: cy + r - 1 },
                    Point { x: cx - r + 1, y: cy + r - ah - 2 },
                    fg,
                );
            }
            // 2: Straight Line
            2 => {
                self.draw_line(
                    Point { x: cx - r, y: cy + r },
                    Point { x: cx + r, y: cy - r },
                    fg,
                    (t + 1).max(2),
                );
            }
            // 3: Arrow Callout
            3 => {
                self.draw_arrow(
                    Point { x: cx - r, y: cy + r },
                    Point { x: cx + r, y: cy - r },
                    fg,
                    t.max(2),
                );
            }
            // 4: Rectangle
            4 => {
                self.stroke_rect(
                    Rect {
                        x1: cx - r,
                        y1: cy - (r * 3 / 4),
                        x2: cx + r,
                        y2: cy + (r * 3 / 4),
                    },
                    fg,
                    t.max(2),
                );
            }
            // 5: Oval / Circle
            5 => {
                self.stroke_ellipse(
                    Rect {
                        x1: cx - r,
                        y1: cy - r,
                        x2: cx + r,
                        y2: cy + r,
                    },
                    fg,
                    t.max(2),
                );
            }
            // 6: Highlighter (chisel marker + gold underline bar)
            6 => {
                self.draw_line(
                    Point { x: cx - r / 2, y: cy + r / 3 },
                    Point { x: cx + r - 1, y: cy - r + 1 },
                    fg,
                    (t * 2 + 1).max(4),
                );
                self.fill_rect(
                    Rect {
                        x1: cx - r,
                        y1: cy + r - t.max(2) - 1,
                        x2: cx + r,
                        y2: cy + r,
                    },
                    Color::rgb(234, 179, 8),
                );
            }
            // 7: Text ('T' serif glyph)
            7 => {
                let sw = (t + 1).max(2);
                self.fill_rect(Rect { x1: cx - r, y1: cy - r, x2: cx + r, y2: cy - r + sw }, fg);
                self.fill_rect(Rect { x1: cx - sw / 2, y1: cy - r, x2: cx + (sw + 1) / 2, y2: cy + r }, fg);
                self.fill_rect(Rect { x1: cx - r / 2, y1: cy + r - sw + 1, x2: cx + r / 2, y2: cy + r }, fg);
            }
            // 8: Auto-Numbering Badge (solid circle + crisp '1')
            8 => {
                self.fill_circle(cx, cy, r, fg);
                let num_scale = (ui_scale * 1.15).round().max(1.0) as i32;
                let tw = GLYPH_W * num_scale;
                let th = GLYPH_H * num_scale;
                self.draw_text(Point { x: cx - tw / 2, y: cy - th / 2 }, "1", bg, num_scale);
            }
            // 9: Mosaic Blur (3x3 checkerboard)
            9 => {
                let cell = ((r * 2) / 3).max(3);
                let start_x = cx - (cell * 3) / 2;
                let start_y = cy - (cell * 3) / 2;
                for row in 0..3 {
                    for col in 0..3 {
                        if (row + col) % 2 == 0 {
                            self.fill_rect(
                                Rect {
                                    x1: start_x + col * cell,
                                    y1: start_y + row * cell,
                                    x2: start_x + (col + 1) * cell - 1,
                                    y2: start_y + (row + 1) * cell - 1,
                                },
                                fg,
                            );
                        }
                    }
                }
            }
            // 10: Undo (curved back arrow)
            10 => {
                let top_y = cy - r / 3;
                let bot_y = cy + r * 2 / 3;
                self.draw_line(Point { x: cx - r + 2, y: top_y }, Point { x: cx + r / 2, y: top_y }, fg, t);
                self.draw_line(Point { x: cx + r / 2, y: top_y }, Point { x: cx + r, y: (top_y + bot_y) / 2 }, fg, t);
                self.draw_line(Point { x: cx + r, y: (top_y + bot_y) / 2 }, Point { x: cx + r / 2, y: bot_y }, fg, t);
                self.draw_line(Point { x: cx + r / 2, y: bot_y }, Point { x: cx - r / 3, y: bot_y }, fg, t);
                self.fill_triangle(
                    Point { x: cx - r - 1, y: top_y },
                    Point { x: cx - r + ah + 2, y: top_y - ah },
                    Point { x: cx - r + ah + 2, y: top_y + ah },
                    fg,
                );
            }
            // 11: Redo (curved forward arrow)
            11 => {
                let top_y = cy - r / 3;
                let bot_y = cy + r * 2 / 3;
                self.draw_line(Point { x: cx + r - 2, y: top_y }, Point { x: cx - r / 2, y: top_y }, fg, t);
                self.draw_line(Point { x: cx - r / 2, y: top_y }, Point { x: cx - r, y: (top_y + bot_y) / 2 }, fg, t);
                self.draw_line(Point { x: cx - r, y: (top_y + bot_y) / 2 }, Point { x: cx - r / 2, y: bot_y }, fg, t);
                self.draw_line(Point { x: cx - r / 2, y: bot_y }, Point { x: cx + r / 3, y: bot_y }, fg, t);
                self.fill_triangle(
                    Point { x: cx + r + 1, y: top_y },
                    Point { x: cx + r - ah - 2, y: top_y - ah },
                    Point { x: cx + r - ah - 2, y: top_y + ah },
                    fg,
                );
            }
            // 12: Copy to Clipboard (two overlapping crisp sheets)
            12 => {
                let off = (r / 3).max(2);
                self.stroke_rect(
                    Rect { x1: cx - r, y1: cy - r, x2: cx + r - off, y2: cy + r - off },
                    fg,
                    t,
                );
                self.fill_rect(
                    Rect { x1: cx - r + off, y1: cy - r + off, x2: cx + r, y2: cy + r },
                    bg,
                );
                self.stroke_rect(
                    Rect { x1: cx - r + off, y1: cy - r + off, x2: cx + r, y2: cy + r },
                    fg,
                    t,
                );
            }
            // 13: Save PNG (floppy disk icon)
            13 => {
                self.stroke_rect(Rect { x1: cx - r, y1: cy - r, x2: cx + r, y2: cy + r }, fg, t);
                self.fill_rect(Rect { x1: cx - r / 2, y1: cy - r, x2: cx + r / 2, y2: cy - r / 4 }, fg);
                self.stroke_rect(Rect { x1: cx - r / 2, y1: cy + 1, x2: cx + r / 2, y2: cy + r }, fg, t);
            }
            // 14: Close / Cancel ('X')
            _ => {
                let cr = (r * 3) / 4;
                self.draw_line(Point { x: cx - cr, y: cy - cr }, Point { x: cx + cr, y: cy + cr }, fg, t.max(2));
                self.draw_line(Point { x: cx + cr, y: cy - cr }, Point { x: cx - cr, y: cy + cr }, fg, t.max(2));
            }
        }
    }

    pub fn apply_mosaic(&mut self, rect: Rect, block_size: u32) {
        let n = rect.normalized();
        let bs = (block_size.max(4)) as i32;
        let x1 = n.x1.max(0);
        let y1 = n.y1.max(0);
        let x2 = n.x2.min(self.width as i32);
        let y2 = n.y2.min(self.height as i32);
        if x1 >= x2 || y1 >= y2 {
            return;
        }

        let mut by = y1;
        while by < y2 {
            let mut bx = x1;
            let row_end = (by + bs).min(y2);
            while bx < x2 {
                let col_end = (bx + bs).min(x2);
                let mut sum_b: u64 = 0;
                let mut sum_g: u64 = 0;
                let mut sum_r: u64 = 0;
                let mut count: u64 = 0;
                for y in by..row_end {
                    for x in bx..col_end {
                        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
                        sum_b += self.data[idx] as u64;
                        sum_g += self.data[idx + 1] as u64;
                        sum_r += self.data[idx + 2] as u64;
                        count += 1;
                    }
                }
                if count > 0 {
                    let avg = Color::rgb(
                        (sum_r / count) as u8,
                        (sum_g / count) as u8,
                        (sum_b / count) as u8,
                    );
                    for y in by..row_end {
                        for x in bx..col_end {
                            self.blend_pixel(x, y, avg);
                        }
                    }
                }
                bx += bs;
            }
            by += bs;
        }
    }

    pub fn render_annotation(&mut self, ann: &Annotation) {
        self.render_annotation_with_text(ann, |buf, origin, text, color, px_height, centered_box| {
            let scale = (px_height / 9).max(1);
            if let Some(b) = centered_box {
                let text_w = (text.len() as i32) * (GLYPH_W + 1) * scale - scale;
                let text_h = GLYPH_H * scale;
                let cx = (b.x1 + b.x2) / 2;
                let cy = (b.y1 + b.y2) / 2;
                buf.draw_text(
                    Point {
                        x: cx - text_w / 2,
                        y: cy - text_h / 2,
                    },
                    text,
                    color,
                    scale,
                );
            } else {
                buf.draw_text(origin, text, color, scale);
            }
        });
    }

    pub fn render_annotation_with_text<F>(&mut self, ann: &Annotation, mut draw_text_fn: F)
    where
        F: FnMut(&mut BgraBuffer, Point, &str, Color, i32, Option<Rect>),
    {
        match ann {
            Annotation::Freehand {
                points,
                color,
                thickness,
                highlighter,
            } => {
                let col = if *highlighter {
                    Color::rgba(color.r, color.g, color.b, 92)
                } else {
                    *color
                };
                let thick = if *highlighter {
                    (*thickness * 4).max(16)
                } else {
                    *thickness
                };
                if points.len() == 1 {
                    self.fill_circle(points[0].x, points[0].y, (thick / 2).max(1), col);
                } else {
                    for pair in points.windows(2) {
                        self.draw_line(pair[0], pair[1], col, thick);
                    }
                }
            }
            Annotation::Line {
                start,
                end,
                color,
                thickness,
            } => self.draw_line(*start, *end, *color, *thickness),
            Annotation::Arrow {
                start,
                end,
                color,
                thickness,
            } => self.draw_arrow(*start, *end, *color, *thickness),
            Annotation::Rect {
                bounds,
                color,
                thickness,
            } => self.stroke_rect(*bounds, *color, *thickness),
            Annotation::Ellipse {
                bounds,
                color,
                thickness,
            } => self.stroke_ellipse(*bounds, *color, *thickness),
            Annotation::Text {
                origin,
                content,
                color,
                scale,
            } => {
                if !content.is_empty() {
                    let px_height = (*scale).max(12);
                    let shadow = if (color.r as u32 + color.g as u32 + color.b as u32) > 400 {
                        Color::rgb(15, 23, 42)
                    } else {
                        Color::rgb(255, 255, 255)
                    };
                    let off = (px_height / 14).max(1);
                    draw_text_fn(
                        self,
                        Point {
                            x: origin.x + off,
                            y: origin.y + off,
                        },
                        content,
                        shadow,
                        px_height,
                        None,
                    );
                    draw_text_fn(self, *origin, content, *color, px_height, None);
                }
            }
            Annotation::NumberBadge {
                center,
                number,
                color,
                radius,
            } => {
                let halo = (*radius / 6).max(2);
                self.fill_circle(center.x, center.y, *radius + halo, Color::rgb(255, 255, 255));
                self.fill_circle(center.x, center.y, *radius, *color);
                let label = number.to_string();
                let text_col = if (color.r as u32 + color.g as u32 + color.b as u32) > 560 {
                    Color::rgb(15, 23, 42)
                } else {
                    Color::rgb(255, 255, 255)
                };
                let font_px = if label.len() >= 2 {
                    ((*radius as f32) * 1.15).round() as i32
                } else {
                    ((*radius as f32) * 1.35).round() as i32
                };
                let box_rect = Rect {
                    x1: center.x - *radius,
                    y1: center.y - *radius,
                    x2: center.x + *radius,
                    y2: center.y + *radius,
                };
                draw_text_fn(self, *center, &label, text_col, font_px.max(12), Some(box_rect));
            }
            Annotation::Mosaic { bounds, block_size } => self.apply_mosaic(*bounds, *block_size),
        }
    }

    /// Crops a rectangular region from the buffer into a new BGRA buffer.
    pub fn crop(&self, rect: Rect) -> Result<BgraBuffer, String> {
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
        let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
        for row in 0..(h as usize) {
            let src_off = (((y1 as usize) + row) * (self.width as usize) + (x1 as usize)) * 4;
            let dst_off = row * (w as usize) * 4;
            let bytes = (w as usize) * 4;
            out[dst_off..dst_off + bytes].copy_from_slice(&self.data[src_off..src_off + bytes]);
        }
        Ok(BgraBuffer {
            width: w,
            height: h,
            data: out,
        })
    }

    /// Dims pixels outside `selection` for the live capture overlay.
    pub fn dim_outside(&mut self, selection: Option<Rect>) {
        let sel = selection.map(|r| r.normalized());
        for y in 0..(self.height as i32) {
            for x in 0..(self.width as i32) {
                let inside = match sel {
                    Some(r) => x >= r.x1 && x < r.x2 && y >= r.y1 && y < r.y2,
                    None => false,
                };
                if !inside {
                    let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
                    self.data[idx] = (self.data[idx] as u16 * 120 / 255) as u8;
                    self.data[idx + 1] = (self.data[idx + 1] as u16 * 120 / 255) as u8;
                    self.data[idx + 2] = (self.data[idx + 2] as u16 * 120 / 255) as u8;
                }
            }
        }
    }
}

#[inline]
fn edge_fn(a: Point, b: Point, c: Point) -> i64 {
    (c.x - a.x) as i64 * (b.y - a.y) as i64 - (c.y - a.y) as i64 * (b.x - a.x) as i64
}


/// Outcome of comparing a newly scrolled capture frame against the previous frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollStepOutcome {
    Appended { delta_y: u32, total_height: u32 },
    EndOfPage,
    LimitReached,
}

/// Pure-Rust pixel-accurate 1:1 vertical scrolling capture stitcher.
/// Preserves native physical resolution with zero resampling blur and ignores sticky headers/footers.
pub struct ScrollingStitcher {
    pub width: u32,
    pub frame_height: u32,
    pub stitched_data: Vec<u8>,
    pub stitched_height: u32,
    last_frame: Vec<u8>,
    footer_strip: Vec<u8>,
    footer_rows: u32,
    pub frame_count: u32,
    pub max_height: u32,
}

impl ScrollingStitcher {
    pub fn new(first_frame: BgraBuffer, max_height: u32) -> Self {
        let w = first_frame.width;
        let h = first_frame.height;
        let footer_rows = ((h as f32) * 0.10).round().clamp(0.0, 96.0) as u32;
        let body_rows = h.saturating_sub(footer_rows).max(1);
        let row_bytes = (w as usize) * 4;

        let body_bytes = (body_rows as usize) * row_bytes;
        let stitched_data = first_frame.data[..body_bytes].to_vec();
        let footer_strip = first_frame.data[body_bytes..].to_vec();

        Self {
            width: w,
            frame_height: h,
            stitched_data,
            stitched_height: body_rows,
            last_frame: first_frame.data,
            footer_strip,
            footer_rows,
            frame_count: 1,
            max_height: max_height.max(h),
        }
    }

    pub fn push_frame(&mut self, next: &BgraBuffer) -> ScrollStepOutcome {
        if next.width != self.width || next.height != self.frame_height {
            return ScrollStepOutcome::EndOfPage;
        }
        if self.stitched_height + self.footer_rows >= self.max_height {
            return ScrollStepOutcome::LimitReached;
        }

        let w = self.width as usize;
        let h = self.frame_height as usize;
        let top_skip = ((h as f32) * 0.15).round() as usize;
        let bot_skip = (self.footer_rows as usize).max(((h as f32) * 0.10).round() as usize);
        let left_skip = (w / 20).min(48);
        let right_skip = (w / 10).min(36);

        if top_skip + bot_skip + 28 >= h || left_skip + right_skip + 16 >= w {
            return ScrollStepOutcome::EndOfPage;
        }

        let x_start = left_skip;
        let x_end = w - right_skip;

        // 1. Check if page has stopped moving (dy == 0)
        let same_sad = measure_region_sad(
            &self.last_frame,
            &next.data,
            w,
            top_skip,
            top_skip,
            h - top_skip - bot_skip,
            x_start,
            x_end,
            8,
            8,
        );
        if same_sad < 1.8 {
            return ScrollStepOutcome::EndOfPage;
        }

        // 2. Coarse search over vertical scroll delta dy
        let max_dy = (h - top_skip - bot_skip).saturating_sub(24);
        let min_dy = 12usize.min(max_dy);
        if max_dy <= min_dy {
            return ScrollStepOutcome::EndOfPage;
        }

        let mut best_coarse: Vec<(f32, usize)> = Vec::new();
        let mut dy = min_dy;
        while dy <= max_dy {
            let ov_h = (h - top_skip - bot_skip - dy).min(180);
            let sad = measure_region_sad(
                &self.last_frame,
                &next.data,
                w,
                top_skip + dy,
                top_skip,
                ov_h,
                x_start,
                x_end,
                6,
                (ov_h / 8).max(1),
            );
            best_coarse.push((sad, dy));
            dy += 4;
        }
        best_coarse.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        // 3. Fine 1-pixel refinement around top 4 coarse candidates
        let mut best_dy = 0usize;
        let mut best_sad = f32::MAX;
        for &(_, cand) in best_coarse.iter().take(4) {
            let lo = cand.saturating_sub(4).max(min_dy);
            let hi = (cand + 4).min(max_dy);
            for test_dy in lo..=hi {
                let ov_h = (h - top_skip - bot_skip - test_dy).min(200);
                let sad = measure_region_sad(
                    &self.last_frame,
                    &next.data,
                    w,
                    top_skip + test_dy,
                    top_skip,
                    ov_h,
                    x_start,
                    x_end,
                    3,
                    (ov_h / 16).max(1),
                );
                if sad < best_sad {
                    best_sad = sad;
                    best_dy = test_dy;
                }
            }
        }

        if best_dy == 0 || best_sad > 18.0 {
            return ScrollStepOutcome::EndOfPage;
        }

        // 4. Append ONLY the newly revealed `best_dy` crisp physical rows above the sticky footer
        let body_end = h.saturating_sub(self.footer_rows as usize);
        let src_start_row = body_end.saturating_sub(best_dy);
        let allowed = (self.max_height.saturating_sub(self.footer_rows))
            .saturating_sub(self.stitched_height) as usize;
        let take_rows = best_dy.min(allowed);
        if take_rows == 0 {
            return ScrollStepOutcome::LimitReached;
        }

        let row_bytes = w * 4;
        let byte_start = src_start_row * row_bytes;
        let byte_end = (src_start_row + take_rows) * row_bytes;
        self.stitched_data
            .extend_from_slice(&next.data[byte_start..byte_end]);
        self.stitched_height += take_rows as u32;

        // Keep latest footer strip from the newest frame
        self.footer_strip.clear();
        self.footer_strip
            .extend_from_slice(&next.data[body_end * row_bytes..]);

        self.last_frame.copy_from_slice(&next.data);
        self.frame_count += 1;

        ScrollStepOutcome::Appended {
            delta_y: take_rows as u32,
            total_height: self.stitched_height + self.footer_rows,
        }
    }

    pub fn current_total_height(&self) -> u32 {
        self.stitched_height + self.footer_rows
    }

    pub fn finalize(mut self) -> BgraBuffer {
        self.stitched_data.extend_from_slice(&self.footer_strip);
        let total_h = self.stitched_height + self.footer_rows;
        BgraBuffer {
            width: self.width,
            height: total_h,
            data: self.stitched_data,
        }
    }
}

fn measure_region_sad(
    prev: &[u8],
    next: &[u8],
    width: usize,
    prev_y0: usize,
    next_y0: usize,
    rows: usize,
    x_start: usize,
    x_end: usize,
    x_step: usize,
    y_step: usize,
) -> f32 {
    let mut sum: u64 = 0;
    let mut samples: u64 = 0;
    let ys = y_step.max(1);
    let xs = x_step.max(1);
    let mut r = 0usize;
    while r < rows {
        let py = (prev_y0 + r) * width;
        let ny = (next_y0 + r) * width;
        let mut x = x_start;
        while x < x_end {
            let pi = (py + x) * 4;
            let ni = (ny + x) * 4;
            sum += (prev[pi] as i32 - next[ni] as i32).unsigned_abs() as u64;
            sum += (prev[pi + 1] as i32 - next[ni + 1] as i32).unsigned_abs() as u64;
            sum += (prev[pi + 2] as i32 - next[ni + 2] as i32).unsigned_abs() as u64;
            samples += 3;
            x += xs;
        }
        r += ys;
    }
    if samples == 0 {
        f32::MAX
    } else {
        (sum as f32) / (samples as f32)
    }
}

/// Stacks multiple 1:1 full-resolution captures into a single clean vertical composite image
/// with subtle spacing for single-image paste targets.
pub fn stitch_vertical_composite(images: &[BgraBuffer], gap: u32, bg: Color) -> Result<BgraBuffer, String> {
    if images.is_empty() {
        return Err("No captures in batch queue".to_string());
    }
    if images.len() == 1 {
        return Ok(images[0].clone());
    }
    let max_w = images.iter().map(|im| im.width).max().unwrap_or(1);
    let total_h: u32 = images
        .iter()
        .map(|im| im.height)
        .sum::<u32>()
        .saturating_add(gap.saturating_mul((images.len() as u32).saturating_sub(1)));

    let mut out = BgraBuffer::new(max_w, total_h, bg);
    let mut cur_y = 0usize;
    for im in images {
        let offset_x = ((max_w - im.width) / 2) as usize;
        let src_stride = (im.width as usize) * 4;
        for row in 0..(im.height as usize) {
            let dst_off = ((cur_y + row) * (max_w as usize) + offset_x) * 4;
            let src_off = row * src_stride;
            out.data[dst_off..dst_off + src_stride]
                .copy_from_slice(&im.data[src_off..src_off + src_stride]);
        }
        cur_y += (im.height + gap) as usize;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::annotations::PALETTE;

    #[test]
    fn renders_annotations_and_crops_cleanly() {
        let mut buf = BgraBuffer::new(160, 100, Color::rgb(255, 255, 255));
        buf.fill_rounded_rect(Rect { x1: 4, y1: 4, x2: 150, y2: 90 }, 8, Color::rgb(240, 240, 240));
        buf.render_annotation(&Annotation::Arrow {
            start: Point { x: 10, y: 10 },
            end: Point { x: 60, y: 40 },
            color: PALETTE[0],
            thickness: 3,
        });
        buf.render_annotation(&Annotation::NumberBadge {
            center: Point { x: 80, y: 40 },
            number: 1,
            color: PALETTE[0],
            radius: 14,
        });
        let cropped = buf
            .crop(Rect { x1: 10, y1: 10, x2: 100, y2: 70 })
            .expect("crop ok");
        assert_eq!(cropped.width, 90);
        assert_eq!(cropped.height, 60);
    }

    #[test]
    fn stitches_scrolling_frames_with_exact_pixel_offset() {
        // Synthesize a 120x300 tall page with unique horizontal color gradients
        let w = 120u32;
        let full_h = 300u32;
        let mut page = BgraBuffer::new(w, full_h, Color::rgb(20, 20, 30));
        for y in 0..full_h {
            let r = ((y * 7) % 255) as u8;
            let g = ((y * 13 + 40) % 255) as u8;
            let b = ((y * 19 + 90) % 255) as u8;
            for x in 0..w {
                page.blend_pixel(x as i32, y as i32, Color::rgb(r.wrapping_add((x % 37) as u8), g, b));
            }
        }
        let vp_h = 160u32;
        let f0 = page.crop(Rect { x1: 0, y1: 0, x2: w as i32, y2: vp_h as i32 }).unwrap();
        let f1 = page.crop(Rect { x1: 0, y1: 60, x2: w as i32, y2: (60 + vp_h) as i32 }).unwrap();
        let f2 = page.crop(Rect { x1: 0, y1: 120, x2: w as i32, y2: (120 + vp_h) as i32 }).unwrap();

        let mut stitcher = ScrollingStitcher::new(f0, 2000);
        match stitcher.push_frame(&f1) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 60),
            other => panic!("Expected Appended(60), got {:?}", other),
        }
        match stitcher.push_frame(&f2) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 60),
            other => panic!("Expected Appended(60), got {:?}", other),
        }
        // Pushing identical frame triggers EndOfPage
        assert_eq!(stitcher.push_frame(&f2), ScrollStepOutcome::EndOfPage);
        let final_img = stitcher.finalize();
        assert_eq!(final_img.width, w);
        assert_eq!(final_img.height, vp_h + 120);
    }

    #[test]
    fn stacks_batch_composite_vertically() {
        let a = BgraBuffer::new(100, 40, Color::rgb(255, 0, 0));
        let b = BgraBuffer::new(140, 60, Color::rgb(0, 255, 0));
        let comp = stitch_vertical_composite(&[a, b], 10, Color::rgb(16, 20, 29)).unwrap();
        assert_eq!(comp.width, 140);
        assert_eq!(comp.height, 110);
    }
}
