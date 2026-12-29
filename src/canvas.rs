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
}

/// Pure-Rust pixel-accurate 1:1 vertical scrolling full-page stitcher.
/// Automatically detects the exact scrolling viewport (excluding fixed browser chrome, sticky headers/footers,
/// and fixed left/right sidebars), matches vertical scroll deltas with edge-weighted full-overlap alignment,
/// and extends static sidebar columns seamlessly with their per-column median background color.
pub struct ScrollingStitcher {
    pub width: u32,
    pub frame_height: u32,
    pub stitched_data: Vec<u8>,
    pub stitched_height: u32,
    first_frame: Vec<u8>,
    last_frame: Vec<u8>,
    footer_strip: Vec<u8>,
    footer_rows: usize,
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
            footer_strip: Vec::new(),
            footer_rows: 0,
            viewport: None,
            sidebar_fill_row: Vec::new(),
            last_dy: None,
            frame_count: 1,
            max_height: max_height.max(h),
        }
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
        if self.stitched_height as usize + self.footer_rows >= self.max_height as usize {
            return ScrollStepOutcome::LimitReached;
        }

        // Initialize viewport on the first actual scroll step by diffing frame_0 vs frame_1
        let vp = match self.viewport {
            Some(existing) => existing,
            None => {
                let Some(detected) = detect_scroll_viewport(&self.last_frame, &next.data, w, h) else {
                    return ScrollStepOutcome::EndOfPage;
                };
                self.init_from_viewport(detected);
                detected
            }
        };

        // Match exact vertical scroll delta strictly inside the active scrolling viewport
        let Some(best_dy) = find_exact_scroll_delta(&self.last_frame, &next.data, w, vp, self.last_dy) else {
            return ScrollStepOutcome::EndOfPage;
        };
        if best_dy == 0 {
            return ScrollStepOutcome::EndOfPage;
        }

        // Update active horizontal bounds if a wider content element enters on a later frame
        let (eff_sx1, eff_sx2) = refine_horizontal_bounds(&self.last_frame, &next.data, w, vp);

        let allowed = (self.max_height as usize)
            .saturating_sub(self.footer_rows)
            .saturating_sub(self.stitched_height as usize);
        let take_rows = best_dy.min(allowed);
        if take_rows == 0 {
            return ScrollStepOutcome::LimitReached;
        }

        let row_bytes = w * 4;
        let src_start_row = vp.sy2.saturating_sub(best_dy);

        // Append ONLY the newly revealed rows:
        // - Inside active scroll span [eff_sx1..eff_sx2]: exact 1:1 pixels from `next`
        // - Outside (fixed left/right sidebars & scrollbar track): seamless per-column median background fill
        let content_x1 = eff_sx1.min(w);
        let content_x2 = eff_sx2.min(w).max(content_x1);

        // Trim narrow scrollbar thumb column (rightmost 14px of scrolling pane) if a static sidebar/border sits right next to it
        let copy_x2 = if content_x2.saturating_sub(content_x1) > 120 {
            content_x2.saturating_sub(12)
        } else {
            content_x2
        };

        let mut row_buf = vec![0u8; row_bytes];
        for r in 0..take_rows {
            let src_y = src_start_row + r;
            let src_off = src_y * row_bytes;
            // Start with seamless static sidebar/background extension across full row
            row_buf.copy_from_slice(&self.sidebar_fill_row);
            // Copy crisp 1:1 scrolled content pixels into the active viewport span
            let c_start = content_x1 * 4;
            let c_end = copy_x2 * 4;
            if c_end > c_start {
                row_buf[c_start..c_end].copy_from_slice(&next.data[src_off + c_start..src_off + c_end]);
            }
            self.stitched_data.extend_from_slice(&row_buf);
        }

        self.stitched_height += take_rows as u32;
        self.last_dy = Some(best_dy);

        // Keep bottom fixed bar from the latest frame
        if self.footer_rows > 0 {
            self.footer_strip.clear();
            self.footer_strip
                .extend_from_slice(&next.data[vp.sy2 * row_bytes..]);
        }

        self.last_frame.copy_from_slice(&next.data);
        self.frame_count += 1;

        ScrollStepOutcome::Appended {
            delta_y: take_rows as u32,
            total_height: self.current_total_height(),
        }
    }

    fn init_from_viewport(&mut self, vp: ScrollViewport) {
        let w = self.width as usize;
        let h = self.frame_height as usize;
        let row_bytes = w * 4;

        // Keep frame_0 top chrome + first viewport (including left/right sidebars ONCE) intact up to `vp.sy2`
        self.stitched_data.clear();
        self.stitched_data
            .extend_from_slice(&self.first_frame[..vp.sy2 * row_bytes]);
        self.stitched_height = vp.sy2 as u32;

        self.footer_rows = h.saturating_sub(vp.sy2);
        self.footer_strip.clear();
        if self.footer_rows > 0 {
            self.footer_strip
                .extend_from_slice(&self.first_frame[vp.sy2 * row_bytes..]);
        }

        // Precompute per-column median BGRA row across `vp.sy1..vp.sy2` so fixed sidebars extend cleanly
        // with their exact background color and 1px divider border without ever repeating menu items or icons.
        self.sidebar_fill_row = compute_column_median_row(&self.first_frame, w, vp.sy1, vp.sy2);
        self.viewport = Some(vp);
    }

    pub fn current_total_height(&self) -> u32 {
        if self.viewport.is_none() {
            self.frame_height
        } else {
            self.stitched_height + self.footer_rows as u32
        }
    }

    pub fn finalize(mut self) -> BgraBuffer {
        if self.viewport.is_none() {
            return BgraBuffer {
                width: self.width,
                height: self.frame_height,
                data: self.first_frame,
            };
        }
        self.stitched_data.extend_from_slice(&self.footer_strip);
        let total_h = self.stitched_height + self.footer_rows as u32;
        BgraBuffer {
            width: self.width,
            height: total_h,
            data: self.stitched_data,
        }
    }
}

fn detect_scroll_viewport(f0: &[u8], f1: &[u8], w: usize, h: usize) -> Option<ScrollViewport> {
    let y_step = (h / 180).max(1);
    let x_step = (w / 320).max(1);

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

    let min_col_hits = ((y_samples as f32) * 0.03).ceil().max(3.0) as u32;
    let mut sx1 = 0usize;
    while sx1 + 48 < w && col_changed[sx1] < min_col_hits {
        sx1 += 1;
    }
    let mut sx2 = w;
    while sx2 > sx1 + 48 && col_changed[sx2 - 1] < min_col_hits {
        sx2 -= 1;
    }
    if sx2.saturating_sub(sx1) < 64 {
        return None;
    }

    // Measure row activity strictly inside `[sx1 .. sx2 - 16]` so a moving scrollbar doesn't skew top/bottom bounds
    let inner_x2 = (sx2.saturating_sub(16)).max(sx1 + 24).min(w);
    let mut row_changed = vec![0u32; h];
    let mut x_samples = 0u32;
    let mut x = sx1;
    while x < inner_x2 {
        x_samples += 1;
        x += x_step;
    }
    let min_row_hits = ((x_samples as f32) * 0.02).ceil().max(2.0) as u32;

    for r in 0..h {
        let row_off = r * w;
        let mut hits = 0u32;
        let mut cx = sx1;
        while cx < inner_x2 {
            let i = (row_off + cx) * 4;
            let diff = (f0[i] as i32 - f1[i] as i32).abs()
                + (f0[i + 1] as i32 - f1[i + 1] as i32).abs()
                + (f0[i + 2] as i32 - f1[i + 2] as i32).abs();
            if diff > 24 {
                hits += 1;
            }
            cx += x_step;
        }
        row_changed[r] = hits;
    }

    let mut sy1 = 0usize;
    while sy1 + 60 < h && row_changed[sy1] < min_row_hits {
        sy1 += 1;
    }
    let mut sy2 = h;
    while sy2 > sy1 + 60 && row_changed[sy2 - 1] < min_row_hits {
        sy2 -= 1;
    }
    if sy2.saturating_sub(sy1) < 80 {
        return None;
    }

    // Expand `sx1`/`sx2` slightly outward if adjacent pixels share uniform page background?
    // Keep detected bounds exact so static left/right sidebars stay untouched.
    Some(ScrollViewport { sx1, sy1, sx2, sy2 })
}

fn refine_horizontal_bounds(prev: &[u8], next: &[u8], w: usize, vp: ScrollViewport) -> (usize, usize) {
    let mut sx1 = vp.sx1;
    let mut sx2 = vp.sx2;
    let y_step = ((vp.sy2 - vp.sy1) / 90).max(1);
    let mut samples = 0u32;
    let mut y = vp.sy1;
    while y < vp.sy2 {
        samples += 1;
        y += y_step;
    }
    let thresh = ((samples as f32) * 0.03).ceil().max(3.0) as u32;

    // If a wider content block scrolls into view just left of vp.sx1 (but still right of any fixed sidebar), include it
    let scan_left_limit = vp.sx1.saturating_sub(48);
    for x in (scan_left_limit..vp.sx1).rev() {
        let mut hits = 0u32;
        let mut ry = vp.sy1;
        while ry < vp.sy2 {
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
        }
    }

    let scan_right_limit = (vp.sx2 + 32).min(w);
    for x in vp.sx2..scan_right_limit {
        let mut hits = 0u32;
        let mut ry = vp.sy1;
        while ry < vp.sy2 {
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

/// Edge-weighted full-overlap matcher strictly inside the detected scrolling viewport.
/// Competes every `dy > 0` directly against `dy == 0` so unmoved frames or periodic table rows
/// never cause false jumps or duplicated sections.
fn find_exact_scroll_delta(
    prev: &[u8],
    next: &[u8],
    w: usize,
    vp: ScrollViewport,
    prev_dy: Option<usize>,
) -> Option<usize> {
    let mx1 = (vp.sx1 + 10).min(w.saturating_sub(2));
    let mx2 = vp.sx2.saturating_sub(22).max(mx1 + 24).min(w.saturating_sub(2));
    let my1 = vp.sy1 + 6;
    let my2 = vp.sy2.saturating_sub(6);
    if mx2 <= mx1 + 16 || my2 <= my1 + 64 {
        return None;
    }
    let vh = my2 - my1;

    // 1. Evaluate dy == 0 directly with the exact same metric
    let (score_0, match_0) = eval_overlap_score(prev, next, w, mx1, mx2, my1, vh, 0, 5, (vh / 64).max(1));
    if score_0 < 2.8 || match_0 >= 0.965 {
        return Some(0);
    }

    let min_overlap = ((vh as f32) * 0.28).round().max(72.0) as usize;
    let max_dy = vh.saturating_sub(min_overlap);
    if max_dy < 4 {
        return None;
    }

    // 2. Coarse sweep at step 4 across full valid [4..=max_dy]
    let mut coarse: Vec<(f32, f32, usize)> = Vec::with_capacity(max_dy / 4 + 2);
    let mut dy = 4usize;
    while dy <= max_dy {
        let ov_h = vh - dy;
        let y_step = (ov_h / 44).max(2);
        let (sc, mp) = eval_overlap_score(prev, next, w, mx1, mx2, my1, vh, dy, 8, y_step);
        coarse.push((sc, mp, dy));
        dy += 4;
    }
    coarse.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    // 3. Fine 1-pixel refinement around top 6 coarse candidates
    let mut refined: Vec<(f32, f32, usize)> = Vec::new();
    let mut seen = Vec::with_capacity(60);
    for &(_, _, c_dy) in coarse.iter().take(6) {
        let lo = c_dy.saturating_sub(4).max(4);
        let hi = (c_dy + 4).min(max_dy);
        for test_dy in lo..=hi {
            if seen.contains(&test_dy) {
                continue;
            }
            seen.push(test_dy);
            let ov_h = vh - test_dy;
            let y_step = (ov_h / 92).max(1);
            let (sc, mp) = eval_overlap_score(prev, next, w, mx1, mx2, my1, vh, test_dy, 3, y_step);
            refined.push((sc, mp, test_dy));
        }
    }
    if refined.is_empty() {
        return None;
    }
    refined.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    // Pick best candidate; if near-tied (within 12% score, e.g. repeating table rows), prefer dy closest to expected step
    let best_sc = refined[0].0;
    let target_dy = prev_dy.unwrap_or((vh * 35) / 100);
    let mut chosen = refined[0];
    let tie_limit = (best_sc * 1.12).max(best_sc + 0.6);
    for &cand in &refined {
        if cand.0 <= tie_limit && cand.1 >= 0.80 {
            let d_chosen = (chosen.2 as isize - target_dy as isize).abs();
            let d_cand = (cand.2 as isize - target_dy as isize).abs();
            if d_cand < d_chosen {
                chosen = cand;
            }
        }
    }

    // Strict acceptance guards against false matches & unmoved frames
    if chosen.0 <= 11.5
        && chosen.1 >= 0.78
        && chosen.0 < score_0 * 0.60
        && chosen.1 > match_0 + 0.03
    {
        Some(chosen.2)
    } else {
        None
    }
}

/// Evaluates `(weighted_sad, exact_match_ratio)` between `prev[my1 + dy .. my1 + vh]` and `next[my1 .. my1 + vh - dy]`.
/// Weights edge/text pixels 70% so flat white backgrounds never create false matches.
fn eval_overlap_score(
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

            // Horizontal gradient check (text strokes, borders, icons, numbers have high gradient!)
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
    fn stitches_scrolling_frames_with_fixed_sidebar_and_sticky_header() {
        // Synthesize a 320x240 web-app window with:
        // - Fixed top header (0..28)
        // - Fixed dark-green left sidebar (0..64) with menu bars
        // - Fixed right bar (308..320)
        // - White scrollable dashboard content (64..308, 28..224) of total height 420
        let w = 320u32;
        let h = 240u32;
        let left_w = 64u32;
        let right_x = 308u32;
        let top_h = 28u32;
        let bot_y = 224u32;
        let vp_w = right_x - left_w;
        let vp_h = bot_y - top_h;
        let content_h = 420u32;

        let mut content = BgraBuffer::new(vp_w, content_h, Color::rgb(248, 250, 252));
        for y in 0..content_h {
            // Distinct high-contrast bars/text patterns on a white dashboard
            if y % 18 < 6 {
                let bar_w = 40 + ((y * 17) % (vp_w - 60));
                let col = Color::rgb(((y * 7) % 140) as u8, ((y * 11 + 30) % 160) as u8, ((y * 13 + 60) % 180) as u8);
                for x in 12..(12 + bar_w).min(vp_w - 8) {
                    content.blend_pixel(x as i32, y as i32, col);
                }
            }
        }

        let make_frame = |scroll_y: u32| -> BgraBuffer {
            let mut fr = BgraBuffer::new(w, h, Color::rgb(248, 250, 252));
            // Top header
            fr.fill_rect(Rect { x1: 0, y1: 0, x2: w as i32, y2: top_h as i32 }, Color::rgb(30, 34, 42));
            // Left fixed green sidebar with static menu items
            fr.fill_rect(Rect { x1: 0, y1: top_h as i32, x2: left_w as i32, y2: bot_y as i32 }, Color::rgb(30, 54, 46));
            for m in 0..5 {
                let my = (top_h + 12 + m * 34) as i32;
                fr.fill_rect(Rect { x1: 8, y1: my, x2: 52, y2: my + 10 }, Color::rgb(220, 190, 130));
            }
            // Right fixed sidebar
            fr.fill_rect(Rect { x1: right_x as i32, y1: top_h as i32, x2: w as i32, y2: bot_y as i32 }, Color::rgb(24, 28, 36));
            // Bottom bar
            fr.fill_rect(Rect { x1: 0, y1: bot_y as i32, x2: w as i32, y2: h as i32 }, Color::rgb(22, 25, 32));

            // Paste scrolled viewport slice
            for ry in 0..vp_h {
                let sy = (scroll_y + ry).min(content_h - 1);
                for rx in 0..vp_w {
                    let si = ((sy * vp_w + rx) * 4) as usize;
                    let di = (((top_h + ry) * w + (left_w + rx)) * 4) as usize;
                    fr.data[di..di + 4].copy_from_slice(&content.data[si..si + 4]);
                }
            }
            fr
        };

        let f0 = make_frame(0);
        let f1 = make_frame(64);
        let f2 = make_frame(132);
        let f3 = make_frame(196);

        let mut stitcher = ScrollingStitcher::new(f0, 2000);
        match stitcher.push_frame(&f1) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 64),
            other => panic!("Expected Appended(64), got {:?}", other),
        }
        match stitcher.push_frame(&f2) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 68),
            other => panic!("Expected Appended(68), got {:?}", other),
        }
        match stitcher.push_frame(&f3) {
            ScrollStepOutcome::Appended { delta_y, .. } => assert_eq!(delta_y, 64),
            other => panic!("Expected Appended(64), got {:?}", other),
        }
        // Identical frame at bottom MUST return EndOfPage (zero duplicate append!)
        assert_eq!(stitcher.push_frame(&f3), ScrollStepOutcome::EndOfPage);

        let final_img = stitcher.finalize();
        assert_eq!(final_img.width, w);
        assert_eq!(final_img.height, h + 196);

        // Verify left fixed sidebar was NOT duplicated below the first frame (should be solid green bg rgb(30,54,46))
        let check_y = (h + 40) as usize;
        let check_i = (check_y * (w as usize) + 24) * 4;
        assert_eq!(final_img.data[check_i], 46);     // B
        assert_eq!(final_img.data[check_i + 1], 54); // G
        assert_eq!(final_img.data[check_i + 2], 30); // R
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
