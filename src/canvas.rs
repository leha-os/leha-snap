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

#[derive(Debug, Clone, Copy)]
struct ScrollViewport {
    sx1: usize,
    sy1: usize,
    sx2: usize,
    sy2: usize,
    cut_y: usize,
}

/// Pure-Rust pixel-accurate 1:1 vertical scrolling full-page stitcher (v1.3.3).
/// - Detects the dominant contiguous scrolling pane `(sx1, sy1, sx2, sy2)`, ignoring fixed sidebars,
///   browser chrome, sticky headers, and stray mouse-hover highlights.
/// - Stitches along an interior safe cut line `cut_y` well above bottom floating buttons/scrollbars
///   so fixed bottom widgets never repeat down the stitched page.
/// - Performs an exhaustive 1-pixel 1D row-fingerprint sweep (zero coarse skipping) followed by
///   dense 2D RGB + edge verification and seam-continuity scoring directly against `dy == 0`.
pub struct ScrollingStitcher {
    pub width: u32,
    pub frame_height: u32,
    pub stitched_data: Vec<u8>,
    pub stitched_height: u32,
    first_frame: Vec<u8>,
    last_frame: Vec<u8>,
    viewport: Option<ScrollViewport>,
    sidebar_fill_row: Vec<u8>,
    last_dy: Option<usize>,
    pub frame_count: u32,
    pub max_height: u32,
}

impl ScrollingStitcher {
    pub fn new(first_frame: BgraBuffer, max_height: u32) -> Self {
        let w = first_frame.width;
        let h = first_frame.height;
        Self {
            width: w,
            frame_height: h,
            stitched_data: Vec::new(),
            stitched_height: h,
            first_frame: first_frame.data.clone(),
            last_frame: first_frame.data,
            viewport: None,
            sidebar_fill_row: Vec::new(),
            last_dy: None,
            frame_count: 1,
            max_height: max_height.max(h),
        }
    }

    pub fn viewport_height(&self) -> u32 {
        self.viewport
            .map(|v| (v.sy2.saturating_sub(v.sy1)) as u32)
            .unwrap_or(self.frame_height)
    }

    pub fn push_frame(&mut self, next: &BgraBuffer) -> ScrollStepOutcome {
        if next.width != self.width || next.height != self.frame_height {
            return ScrollStepOutcome::EndOfPage;
        }
        let w = self.width as usize;
        let h = self.frame_height as usize;
        if w < 64 || h < 80 {
            return ScrollStepOutcome::EndOfPage;
        }

        // 1. Detect exact scrolling viewport on the first actual movement
        let vp = match self.viewport {
            Some(existing) => existing,
            None => {
                let Some(detected) = detect_dominant_scroll_viewport(&self.last_frame, &next.data, w, h) else {
                    return ScrollStepOutcome::EndOfPage;
                };
                self.init_from_viewport(detected);
                detected
            }
        };

        let tail_rows = h.saturating_sub(vp.cut_y);
        if (self.stitched_height as usize) + tail_rows >= self.max_height as usize {
            return ScrollStepOutcome::LimitReached;
        }

        // 2. Exhaustive 1-pixel row-fingerprint sweep + dense 2D & seam-continuity verification
        let Some(best_dy) = find_exact_scroll_delta_v2(&self.last_frame, &next.data, w, vp, self.last_dy) else {
            return ScrollStepOutcome::EndOfPage;
        };
        if best_dy == 0 {
            return ScrollStepOutcome::EndOfPage;
        }

        let allowed = (self.max_height as usize)
            .saturating_sub(tail_rows)
            .saturating_sub(self.stitched_height as usize);
        let max_clean_dy = vp.cut_y.saturating_sub(vp.sy1);
        let take_rows = best_dy.min(allowed).min(max_clean_dy);
        if take_rows == 0 {
            return ScrollStepOutcome::LimitReached;
        }

        let (eff_sx1, eff_sx2) = refine_active_x_span(&self.last_frame, &next.data, w, vp);
        let content_x1 = eff_sx1.min(w);
        let content_x2 = eff_sx2.min(w).max(content_x1);
        // Trim narrow scrollbar column at right edge of scrolling pane
        let copy_x2 = if content_x2.saturating_sub(content_x1) > 120 {
            content_x2.saturating_sub(14)
        } else {
            content_x2
        };

        // 3. Append ONLY the pristine interior slice `[cut_y - best_dy .. cut_y]` from `next`!
        //    Because `cut_y` sits well above bottom floating buttons and `cut_y - best_dy >= sy1`
        //    sits below sticky headers, every stitched row is 100% seamless page content.
        let row_bytes = w * 4;
        let src_start_row = vp.cut_y.saturating_sub(take_rows);
        let c_start = content_x1 * 4;
        let c_end = copy_x2 * 4;

        let mut row_buf = vec![0u8; row_bytes];
        for r in 0..take_rows {
            let src_off = (src_start_row + r) * row_bytes;
            row_buf.copy_from_slice(&self.sidebar_fill_row);
            if c_end > c_start {
                row_buf[c_start..c_end].copy_from_slice(&next.data[src_off + c_start..src_off + c_end]);
            }
            self.stitched_data.extend_from_slice(&row_buf);
        }

        self.stitched_height += take_rows as u32;
        self.last_dy = Some(best_dy);
        self.last_frame.copy_from_slice(&next.data);
        self.frame_count += 1;

        ScrollStepOutcome::Appended {
            delta_y: take_rows as u32,
            total_height: self.current_total_height(),
        }
    }

    fn init_from_viewport(&mut self, vp: ScrollViewport) {
        let w = self.width as usize;
        let row_bytes = w * 4;

        // Keep top chrome + first viewport ONCE up to the safe interior `cut_y` (above bottom floating buttons)
        self.stitched_data.clear();
        self.stitched_data
            .extend_from_slice(&self.first_frame[..vp.cut_y * row_bytes]);
        self.stitched_height = vp.cut_y as u32;

        // Precompute clean per-column median fill row for static sidebars
        self.sidebar_fill_row = compute_column_median_row(&self.first_frame, w, vp.sy1, vp.sy2);
        self.viewport = Some(vp);
    }

    pub fn current_total_height(&self) -> u32 {
        match self.viewport {
            None => self.frame_height,
            Some(vp) => self.stitched_height + (self.frame_height as usize).saturating_sub(vp.cut_y) as u32,
        }
    }

    pub fn finalize(mut self) -> BgraBuffer {
        let Some(vp) = self.viewport else {
            return BgraBuffer {
                width: self.width,
                height: self.frame_height,
                data: self.first_frame,
            };
        };

        let w = self.width as usize;
        let h = self.frame_height as usize;
        let row_bytes = w * 4;
        let content_x1 = vp.sx1.min(w);
        let content_x2 = vp.sx2.min(w).max(content_x1);
        let copy_x2 = if content_x2.saturating_sub(content_x1) > 120 {
            content_x2.saturating_sub(14)
        } else {
            content_x2
        };
        let c_start = content_x1 * 4;
        let c_end = copy_x2 * 4;

        // Append the final bottom viewport portion `[cut_y .. sy2]` ONCE (preserving any bottom widget ONCE)
        // while keeping sidebars cleanly extended, followed by the fixed bottom chrome `[sy2 .. h]`.
        let mut row_buf = vec![0u8; row_bytes];
        for y in vp.cut_y..vp.sy2.min(h) {
            let src_off = y * row_bytes;
            row_buf.copy_from_slice(&self.sidebar_fill_row);
            if c_end > c_start {
                row_buf[c_start..c_end].copy_from_slice(&self.last_frame[src_off + c_start..src_off + c_end]);
            }
            self.stitched_data.extend_from_slice(&row_buf);
        }
        if vp.sy2 < h {
            self.stitched_data
                .extend_from_slice(&self.last_frame[vp.sy2 * row_bytes..h * row_bytes]);
        }

        let total_h = self.stitched_height + h.saturating_sub(vp.cut_y) as u32;
        BgraBuffer {
            width: self.width,
            height: total_h,
            data: self.stitched_data,
        }
    }
}

/// Finds the dominant contiguous scrolling pane `(sx1, sy1, sx2, sy2)` and safe interior cut line `cut_y`.
/// Immune to single-item sidebar hover highlights, top clocks, or notification badges.
fn detect_dominant_scroll_viewport(f0: &[u8], f1: &[u8], w: usize, h: usize) -> Option<ScrollViewport> {
    let y_step = (h / 180).max(1);
    let mut col_changed = vec![0u32; w];
    let mut y_samples = 0u32;
    let mut y = 0usize;
    while y < h {
        let row_off = y * w;
        for x in 0..w {
            let i = (row_off + x) * 4;
            let diff = (f0[i] as i32 - f1[i] as i32).abs()
                + (f0[i + 1] as i32 - f1[i + 1] as i32).abs()
                + (f0[i + 2] as i32 - f1[i + 2] as i32).abs();
            if diff > 24 {
                col_changed[x] += 1;
            }
        }
        y_samples += 1;
        y += y_step;
    }
    if y_samples == 0 {
        return None;
    }

    let peak_c = col_changed.iter().copied().max().unwrap_or(0);
    if (peak_c as f32) / (y_samples as f32) < 0.08 {
        return None;
    }
    let thresh_c = ((y_samples as f32) * 0.10)
        .max((peak_c as f32) * 0.22)
        .ceil() as u32;

    // Find longest contiguous active horizontal band (bridging static card margins up to 48px)
    let mut best_x = (0usize, 0usize);
    let mut cur_start: Option<usize> = None;
    let mut gap = 0usize;
    for x in 0..w {
        if col_changed[x] >= thresh_c {
            if cur_start.is_none() {
                cur_start = Some(x);
            }
            gap = 0;
        } else if let Some(s) = cur_start {
            gap += 1;
            if gap > 48 {
                let end = x - gap + 1;
                if end.saturating_sub(s) > best_x.1.saturating_sub(best_x.0) {
                    best_x = (s, end);
                }
                cur_start = None;
                gap = 0;
            }
        }
    }
    if let Some(s) = cur_start {
        let end = w.saturating_sub(gap);
        if end.saturating_sub(s) > best_x.1.saturating_sub(best_x.0) {
            best_x = (s, end);
        }
    }

    let (mut sx1, mut sx2) = best_x;
    if sx2.saturating_sub(sx1) < 80 {
        return None;
    }

    // Expand sx1 slightly left across uniform page margin until hitting a contrasting sidebar divider
    if sx1 > 0 {
        let margin_ref = sample_col_median_rgb(f0, w, h, sx1.saturating_sub(1));
        for x in (sx1.saturating_sub(36)..sx1).rev() {
            let col_rgb = sample_col_median_rgb(f0, w, h, x);
            let d = (col_rgb.0 as i32 - margin_ref.0 as i32).abs()
                + (col_rgb.1 as i32 - margin_ref.1 as i32).abs()
                + (col_rgb.2 as i32 - margin_ref.2 as i32).abs();
            if d < 24 && col_is_vertically_uniform(f0, w, h, x) {
                sx1 = x;
            } else {
                break;
            }
        }
    }
    if sx2 < w {
        let margin_ref = sample_col_median_rgb(f0, w, h, sx2);
        for x in sx2..(sx2 + 20).min(w) {
            let col_rgb = sample_col_median_rgb(f0, w, h, x);
            let d = (col_rgb.0 as i32 - margin_ref.0 as i32).abs()
                + (col_rgb.1 as i32 - margin_ref.1 as i32).abs()
                + (col_rgb.2 as i32 - margin_ref.2 as i32).abs();
            if d < 24 && col_is_vertically_uniform(f0, w, h, x) {
                sx2 = x + 1;
            } else {
                break;
            }
        }
    }

    // Detect dominant contiguous vertical row band inside [sx1 .. sx2 - 18]
    let inner_x2 = sx2.saturating_sub(18).max(sx1 + 32).min(w);
    let x_step = ((inner_x2 - sx1) / 220).max(1);
    let mut x_samples = 0u32;
    let mut cx = sx1;
    while cx < inner_x2 {
        x_samples += 1;
        cx += x_step;
    }
    if x_samples == 0 {
        return None;
    }

    let mut row_changed = vec![0u32; h];
    for r in 0..h {
        let row_off = r * w;
        let mut hits = 0u32;
        let mut x = sx1;
        while x < inner_x2 {
            let i = (row_off + x) * 4;
            let diff = (f0[i] as i32 - f1[i] as i32).abs()
                + (f0[i + 1] as i32 - f1[i + 1] as i32).abs()
                + (f0[i + 2] as i32 - f1[i + 2] as i32).abs();
            if diff > 24 {
                hits += 1;
            }
            x += x_step;
        }
        row_changed[r] = hits;
    }

    let peak_r = row_changed.iter().copied().max().unwrap_or(0);
    if (peak_r as f32) / (x_samples as f32) < 0.05 {
        return None;
    }
    let thresh_r = ((x_samples as f32) * 0.03)
        .max((peak_r as f32) * 0.14)
        .ceil() as u32;

    let mut best_y = (0usize, 0usize);
    let mut r_start: Option<usize> = None;
    let mut r_gap = 0usize;
    for r in 0..h {
        if row_changed[r] >= thresh_r {
            if r_start.is_none() {
                r_start = Some(r);
            }
            r_gap = 0;
        } else if let Some(s) = r_start {
            r_gap += 1;
            if r_gap > 72 {
                let end = r - r_gap + 1;
                if end.saturating_sub(s) > best_y.1.saturating_sub(best_y.0) {
                    best_y = (s, end);
                }
                r_start = None;
                r_gap = 0;
            }
        }
    }
    if let Some(s) = r_start {
        let end = h.saturating_sub(r_gap);
        if end.saturating_sub(s) > best_y.1.saturating_sub(best_y.0) {
            best_y = (s, end);
        }
    }

    let (sy1, sy2) = best_y;
    let vh = sy2.saturating_sub(sy1);
    if vh < 100 {
        return None;
    }

    // Interior safe cut line well above bottom floating buttons/scrollbars
    let safe_bot = ((vh as f32) * 0.16).round().clamp(40.0, 180.0) as usize;
    let cut_y = sy2.saturating_sub(safe_bot).max(sy1 + (vh * 3) / 4);

    Some(ScrollViewport {
        sx1,
        sy1,
        sx2,
        sy2,
        cut_y,
    })
}

fn sample_col_median_rgb(frame: &[u8], w: usize, h: usize, x: usize) -> (u8, u8, u8) {
    let y0 = h / 4;
    let y1 = (h * 3) / 4;
    let step = ((y1 - y0) / 17).max(1);
    let mut bs = Vec::with_capacity(20);
    let mut gs = Vec::with_capacity(20);
    let mut rs = Vec::with_capacity(20);
    let mut y = y0;
    while y < y1 {
        let i = (y * w + x) * 4;
        bs.push(frame[i]);
        gs.push(frame[i + 1]);
        rs.push(frame[i + 2]);
        y += step;
    }
    bs.sort_unstable();
    gs.sort_unstable();
    rs.sort_unstable();
    let m = bs.len() / 2;
    (rs[m], gs[m], bs[m])
}

fn col_is_vertically_uniform(frame: &[u8], w: usize, h: usize, x: usize) -> bool {
    let y0 = h / 4;
    let y1 = (h * 3) / 4;
    let step = ((y1 - y0) / 24).max(1);
    let ref_i = (y0 * w + x) * 4;
    let rb = frame[ref_i] as i32;
    let rg = frame[ref_i + 1] as i32;
    let rr = frame[ref_i + 2] as i32;
    let mut outliers = 0u32;
    let mut total = 0u32;
    let mut y = y0;
    while y < y1 {
        let i = (y * w + x) * 4;
        let d = (frame[i] as i32 - rb).abs()
            + (frame[i + 1] as i32 - rg).abs()
            + (frame[i + 2] as i32 - rr).abs();
        if d > 28 {
            outliers += 1;
        }
        total += 1;
        y += step;
    }
    outliers * 5 <= total
}

fn refine_active_x_span(prev: &[u8], next: &[u8], w: usize, vp: ScrollViewport) -> (usize, usize) {
    let mut sx1 = vp.sx1;
    let mut sx2 = vp.sx2;
    let y_step = ((vp.cut_y.saturating_sub(vp.sy1)) / 80).max(1);
    let mut samples = 0u32;
    let mut y = vp.sy1;
    while y < vp.cut_y {
        samples += 1;
        y += y_step;
    }
    let thresh = ((samples as f32) * 0.14).ceil().max(5.0) as u32;

    let left_lim = vp.sx1.saturating_sub(36);
    for x in (left_lim..vp.sx1).rev() {
        let mut hits = 0u32;
        let mut ry = vp.sy1;
        while ry < vp.cut_y {
            let i = (ry * w + x) * 4;
            let diff = (prev[i] as i32 - next[i] as i32).abs()
                + (prev[i + 1] as i32 - next[i + 1] as i32).abs()
                + (prev[i + 2] as i32 - next[i + 2] as i32).abs();
            if diff > 24 {
                hits += 1;
            }
            ry += y_step;
        }
        if hits >= thresh {
            sx1 = x;
        } else {
            break;
        }
    }

    let right_lim = (vp.sx2 + 24).min(w);
    for x in vp.sx2..right_lim {
        let mut hits = 0u32;
        let mut ry = vp.sy1;
        while ry < vp.cut_y {
            let i = (ry * w + x) * 4;
            let diff = (prev[i] as i32 - next[i] as i32).abs()
                + (prev[i + 1] as i32 - next[i + 1] as i32).abs()
                + (prev[i + 2] as i32 - next[i + 2] as i32).abs();
            if diff > 24 {
                hits += 1;
            }
            ry += y_step;
        }
        if hits >= thresh {
            sx2 = x + 1;
        } else {
            break;
        }
    }

    (sx1, sx2)
}

fn compute_column_median_row(frame: &[u8], w: usize, sy1: usize, sy2: usize) -> Vec<u8> {
    let mut row = vec![0u8; w * 4];
    let vh = sy2.saturating_sub(sy1).max(1);
    let step = (vh / 33).max(1);
    let mut b_vals = Vec::with_capacity(40);
    let mut g_vals = Vec::with_capacity(40);
    let mut r_vals = Vec::with_capacity(40);

    for x in 0..w {
        b_vals.clear();
        g_vals.clear();
        r_vals.clear();
        let mut y = sy1;
        while y < sy2 {
            let i = (y * w + x) * 4;
            b_vals.push(frame[i]);
            g_vals.push(frame[i + 1]);
            r_vals.push(frame[i + 2]);
            y += step;
        }
        if !b_vals.is_empty() {
            b_vals.sort_unstable();
            g_vals.sort_unstable();
            r_vals.sort_unstable();
            let mid = b_vals.len() / 2;
            let o = x * 4;
            row[o] = b_vals[mid];
            row[o + 1] = g_vals[mid];
            row[o + 2] = r_vals[mid];
            row[o + 3] = 255;
        }
    }
    row
}

const FP_BINS: usize = 16;

fn build_row_fingerprints(frame: &[u8], w: usize, mx1: usize, mx2: usize, my1: usize, my2: usize) -> Vec<[f32; FP_BINS * 2]> {
    let vh = my2.saturating_sub(my1);
    let roi_w = mx2.saturating_sub(mx1).max(1);
    let bin_w = (roi_w / FP_BINS).max(1);
    let mut fps = vec![[0.0f32; FP_BINS * 2]; vh];

    for r in 0..vh {
        let row_off = (my1 + r) * w;
        let out = &mut fps[r];
        for b in 0..FP_BINS {
            let c0 = mx1 + b * bin_w;
            let c1 = if b + 1 == FP_BINS { mx2 } else { (c0 + bin_w).min(mx2) };
            if c1 <= c0 {
                continue;
            }
            let x_step = ((c1 - c0) / 14).max(1);
            let mut lum_sum: u32 = 0;
            let mut edge_sum: u32 = 0;
            let mut prev_lum: i32 = -1;
            let mut cnt: u32 = 0;

            let mut x = c0;
            while x < c1 {
                let i = (row_off + x) * 4;
                let lum = ((frame[i] as u32) * 11 + (frame[i + 1] as u32) * 59 + (frame[i + 2] as u32) * 30) / 100;
                lum_sum += lum;
                if prev_lum >= 0 {
                    edge_sum += (lum as i32 - prev_lum).unsigned_abs();
                }
                prev_lum = lum as i32;
                cnt += 1;
                x += x_step;
            }
            if cnt > 0 {
                out[b] = (lum_sum as f32) / (cnt as f32);
                out[FP_BINS + b] = ((edge_sum as f32) / (cnt as f32)) * 4.0;
            }
        }
    }
    fps
}

/// Exhaustive 1-pixel 1D row-fingerprint matcher + dense 2D RGB/edge & seam continuity verification.
fn find_exact_scroll_delta_v2(
    prev: &[u8],
    next: &[u8],
    w: usize,
    vp: ScrollViewport,
    prev_dy: Option<usize>,
) -> Option<usize> {
    let mx1 = (vp.sx1 + 10).min(w.saturating_sub(2));
    let mx2 = vp.sx2.saturating_sub(24).max(mx1 + 24).min(w.saturating_sub(2));
    let my1 = vp.sy1 + 4;
    let my2 = vp.cut_y;
    if mx2 <= mx1 + 16 || my2 <= my1 + 64 {
        return None;
    }
    let vh = my2 - my1;

    // 1. Direct dy == 0 check
    let (score_0, match_0) = eval_overlap_2d(prev, next, w, mx1, mx2, my1, vh, 0, 4, (vh / 72).max(1));
    if score_0 < 2.6 || match_0 >= 0.965 {
        return Some(0);
    }

    let min_overlap = ((vh as f32) * 0.24).round().max(64.0) as usize;
    let max_dy = vh.saturating_sub(min_overlap);
    if max_dy < 4 {
        return None;
    }

    // 2. Exhaustive 1-pixel sweep across EVERY integer `dy` in [4..=max_dy] using 1D row fingerprints (ZERO skipping!)
    let fp_p = build_row_fingerprints(prev, w, mx1, mx2, my1, my2);
    let fp_n = build_row_fingerprints(next, w, mx1, mx2, my1, my2);

    let mut cands_1d: Vec<(f32, usize)> = Vec::with_capacity(max_dy);
    for dy in 4..=max_dy {
        let ov_h = vh - dy;
        let y_step = (ov_h / 110).max(1);
        let mut diff_sum = 0.0f32;
        let mut rows_checked = 0u32;
        let mut r = 0usize;
        while r < ov_h {
            let a = &fp_p[dy + r];
            let b = &fp_n[r];
            for k in 0..(FP_BINS * 2) {
                diff_sum += (a[k] - b[k]).abs();
            }
            rows_checked += 1;
            r += y_step;
        }
        let avg = diff_sum / ((rows_checked as f32) * ((FP_BINS * 2) as f32)).max(1.0);
        cands_1d.push((avg, dy));
    }
    cands_1d.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    // 3. Dense 2D RGB + edge verification AND exact seam continuity at `cut_y` on top 12 candidates
    let mut verified: Vec<(f32, f32, usize)> = Vec::with_capacity(12);
    for &(_, dy) in cands_1d.iter().take(12) {
        let ov_h = vh - dy;
        let y_step = (ov_h / 100).max(1);
        let (sc_2d, mp_2d) = eval_overlap_2d(prev, next, w, mx1, mx2, my1, vh, dy, 3, y_step);
        // Check exact 4-row seam continuity right at the cut line `my2` (`cut_y`)
        let seam_rows = 4usize.min(ov_h);
        let mut seam_sum: u64 = 0;
        let mut seam_cnt: u64 = 0;
        for sr in 0..seam_rows {
            let pr = (my2 - seam_rows + sr) * w;
            let nr = (my2 - dy - seam_rows + sr) * w;
            let mut x = mx1;
            while x < mx2 {
                let pi = (pr + x) * 4;
                let ni = (nr + x) * 4;
                seam_sum += (prev[pi] as i32 - next[ni] as i32).unsigned_abs() as u64;
                seam_sum += (prev[pi + 1] as i32 - next[ni + 1] as i32).unsigned_abs() as u64;
                seam_sum += (prev[pi + 2] as i32 - next[ni + 2] as i32).unsigned_abs() as u64;
                seam_cnt += 3;
                x += 2;
            }
        }
        let seam_sad = if seam_cnt > 0 { (seam_sum as f32) / (seam_cnt as f32) } else { sc_2d };
        let combined = sc_2d * 0.70 + seam_sad * 0.30;
        verified.push((combined, mp_2d, dy));
    }

    if verified.is_empty() {
        return None;
    }
    verified.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    // Break near-ties (e.g. identical repeating rows) toward the expected step size
    let best_sc = verified[0].0;
    let target_dy = prev_dy.unwrap_or((vh * 32) / 100);
    let tie_lim = (best_sc * 1.12).max(best_sc + 0.5);
    let mut chosen = verified[0];
    for &cand in &verified {
        if cand.0 <= tie_lim && cand.1 >= 0.80 {
            let d_cur = (chosen.2 as isize - target_dy as isize).abs();
            let d_new = (cand.2 as isize - target_dy as isize).abs();
            if d_new < d_cur {
                chosen = cand;
            }
        }
    }

    if chosen.0 <= 11.0
        && chosen.1 >= 0.78
        && chosen.0 < score_0 * 0.58
        && chosen.1 > match_0 + 0.03
    {
        Some(chosen.2)
    } else {
        None
    }
}

fn eval_overlap_2d(
    prev: &[u8],
    next: &[u8],
    w: usize,
    mx1: usize,
    mx2: usize,
    my1: usize,
    vh: usize,
    dy: usize,
    x_step: usize,
    y_step: usize,
) -> (f32, f32) {
    let ov_h = vh.saturating_sub(dy);
    if ov_h == 0 {
        return (f32::MAX, 0.0);
    }

    let xs = x_step.max(1);
    let ys = y_step.max(1);

    let mut all_sum: u64 = 0;
    let mut all_cnt: u64 = 0;
    let mut exact_cnt: u64 = 0;
    let mut edge_sum: u64 = 0;
    let mut edge_cnt: u64 = 0;

    let mut r = 0usize;
    while r < ov_h {
        let p_row = (my1 + dy + r) * w;
        let n_row = (my1 + r) * w;
        let mut x = mx1.max(1);
        let x_lim = mx2.min(w.saturating_sub(2));
        while x < x_lim {
            let pi = (p_row + x) * 4;
            let ni = (n_row + x) * 4;

            let db = (prev[pi] as i32 - next[ni] as i32).unsigned_abs() as u64;
            let dg = (prev[pi + 1] as i32 - next[ni + 1] as i32).unsigned_abs() as u64;
            let dr = (prev[pi + 2] as i32 - next[ni + 2] as i32).unsigned_abs() as u64;
            let px_diff = db + dg + dr;

            all_sum += px_diff;
            all_cnt += 1;
            if px_diff <= 24 {
                exact_cnt += 1;
            }

            let p_grad = (prev[pi + 4] as i32 - prev[pi - 4] as i32).abs()
                + (prev[pi + 5] as i32 - prev[pi - 3] as i32).abs()
                + (prev[pi + 6] as i32 - prev[pi - 2] as i32).abs();
            let n_grad = (next[ni + 4] as i32 - next[ni - 4] as i32).abs()
                + (next[ni + 5] as i32 - next[ni - 3] as i32).abs()
                + (next[ni + 6] as i32 - next[ni - 2] as i32).abs();
            if p_grad > 28 || n_grad > 28 {
                edge_sum += px_diff;
                edge_cnt += 1;
            }
            x += xs;
        }
        r += ys;
    }

    if all_cnt == 0 {
        return (f32::MAX, 0.0);
    }
    let mean_sad = (all_sum as f32) / ((all_cnt * 3) as f32);
    let match_pct = (exact_cnt as f32) / (all_cnt as f32);
    let edge_sad = if edge_cnt >= 16 {
        (edge_sum as f32) / ((edge_cnt * 3) as f32)
    } else {
        mean_sad
    };
    (mean_sad * 0.30 + edge_sad * 0.70, match_pct)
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
    fn stitches_scrolling_frames_seamlessly_with_floating_button_and_sidebar_hover() {
        // Synthesize a 360x260 SPA window with:
        // - Fixed top header (0..30)
        // - Fixed dark-green left sidebar (0..70) WITH a hover highlight on Frame 0!
        // - Fixed bottom-right floating action circle inside viewport (295..325, 200..230)
        // - Fixed right bar (344..360) and bottom bar (244..260)
        let w = 360u32;
        let h = 260u32;
        let left_w = 70u32;
        let right_x = 344u32;
        let top_h = 30u32;
        let bot_y = 244u32;
        let vp_w = right_x - left_w;
        let vp_h = bot_y - top_h;
        let content_h = 480u32;

        let mut content = BgraBuffer::new(vp_w, content_h, Color::rgb(248, 250, 252));
        for y in 0..content_h {
            if y % 18 < 6 {
                let bar_w = 48 + ((y * 19) % (vp_w - 72));
                let col = Color::rgb(((y * 7) % 140) as u8, ((y * 11 + 30) % 160) as u8, ((y * 13 + 60) % 180) as u8);
                for x in 14..(14 + bar_w).min(vp_w - 10) {
                    content.blend_pixel(x as i32, y as i32, col);
                }
            }
        }

        let make_frame = |scroll_y: u32, hover_sidebar: bool| -> BgraBuffer {
            let mut fr = BgraBuffer::new(w, h, Color::rgb(248, 250, 252));
            fr.fill_rect(Rect { x1: 0, y1: 0, x2: w as i32, y2: top_h as i32 }, Color::rgb(30, 34, 42));
            fr.fill_rect(Rect { x1: 0, y1: top_h as i32, x2: left_w as i32, y2: bot_y as i32 }, Color::rgb(30, 54, 46));
            for m in 0..5 {
                let my = (top_h + 14 + m * 38) as i32;
                let mc = if hover_sidebar && m == 2 { Color::rgb(120, 175, 145) } else { Color::rgb(220, 190, 130) };
                fr.fill_rect(Rect { x1: 10, y1: my, x2: 56, y2: my + 12 }, mc);
            }
            fr.fill_rect(Rect { x1: right_x as i32, y1: top_h as i32, x2: w as i32, y2: bot_y as i32 }, Color::rgb(24, 28, 36));
            fr.fill_rect(Rect { x1: 0, y1: bot_y as i32, x2: w as i32, y2: h as i32 }, Color::rgb(22, 25, 32));

            for ry in 0..vp_h {
                let sy = (scroll_y + ry).min(content_h - 1);
                for rx in 0..vp_w {
                    let si = ((sy * vp_w + rx) * 4) as usize;
                    let di = (((top_h + ry) * w + (left_w + rx)) * 4) as usize;
                    fr.data[di..di + 4].copy_from_slice(&content.data[si..si + 4]);
                }
            }
            // Floating bottom-right dark-green button inside viewport (below cut_y!)
            fr.fill_rect(Rect { x1: 300, y1: 210, x2: 326, y2: 236 }, Color::rgb(20, 90, 60));
            fr
        };

        let f0 = make_frame(0, true);
        let f1 = make_frame(62, false);
        let f2 = make_frame(128, false);
        let f3 = make_frame(194, false);

        let mut stitcher = ScrollingStitcher::new(f0, 2000);
        match stitcher.push_frame(&f1) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 62),
            other => panic!("Expected Appended(62), got {:?}", other),
        }
        match stitcher.push_frame(&f2) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 66),
            other => panic!("Expected Appended(66), got {:?}", other),
        }
        match stitcher.push_frame(&f3) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 66),
            other => panic!("Expected Appended(66), got {:?}", other),
        }
        assert_eq!(stitcher.push_frame(&f3), ScrollStepOutcome::EndOfPage);

        let final_img = stitcher.finalize();
        assert_eq!(final_img.width, w);
        assert_eq!(final_img.height, h + 194);

        // Verify sidebar was NOT duplicated below first frame (solid green rgb(30,54,46))
        let sb_i = (((h + 40) * w + 24) * 4) as usize;
        assert_eq!(final_img.data[sb_i], 46);
        assert_eq!(final_img.data[sb_i + 1], 54);
        assert_eq!(final_img.data[sb_i + 2], 30);

        // Verify floating bottom-right button did NOT repeat in the middle of the page (at y = 220)!
        let mid_btn_i = ((220 * w + 312) * 4) as usize;
        assert_ne!(final_img.data[mid_btn_i + 1], 90);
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
