//! Annotation data structures, color palette, hit-testing, and undo/redo history.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

pub const PALETTE: [Color; 7] = [
    Color::rgb(239, 68, 68),  // Red
    Color::rgb(249, 115, 22), // Orange
    Color::rgb(234, 179, 8),  // Yellow
    Color::rgb(34, 197, 94),  // Green
    Color::rgb(37, 99, 235),  // Blue
    Color::rgb(15, 23, 42),   // Dark Slate
    Color::rgb(248, 250, 252),// White
];

pub const STROKE_SIZES: [i32; 3] = [2, 4, 7];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Move,
    Pen,
    Line,
    Arrow,
    Rect,
    Ellipse,
    Highlighter,
    Text,
    AutoNumber,
    Mosaic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

impl Rect {
    pub fn normalized(self) -> Self {
        Self {
            x1: self.x1.min(self.x2),
            y1: self.y1.min(self.y2),
            x2: self.x1.max(self.x2),
            y2: self.y1.max(self.y2),
        }
    }

    pub fn width(self) -> i32 {
        (self.x2 - self.x1).abs()
    }

    pub fn height(self) -> i32 {
        (self.y2 - self.y1).abs()
    }

    pub fn contains(self, x: i32, y: i32) -> bool {
        let n = self.normalized();
        x >= n.x1 && x <= n.x2 && y >= n.y1 && y <= n.y2
    }

    pub fn translate(self, dx: i32, dy: i32) -> Self {
        Self {
            x1: self.x1 + dx,
            y1: self.y1 + dy,
            x2: self.x2 + dx,
            y2: self.y2 + dy,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Annotation {
    Freehand {
        points: Vec<Point>,
        color: Color,
        thickness: i32,
        highlighter: bool,
    },
    Line {
        start: Point,
        end: Point,
        color: Color,
        thickness: i32,
    },
    Arrow {
        start: Point,
        end: Point,
        color: Color,
        thickness: i32,
    },
    Rect {
        bounds: Rect,
        color: Color,
        thickness: i32,
    },
    Ellipse {
        bounds: Rect,
        color: Color,
        thickness: i32,
    },
    Text {
        origin: Point,
        content: String,
        color: Color,
        scale: i32,
    },
    NumberBadge {
        center: Point,
        number: u32,
        color: Color,
        radius: i32,
    },
    Mosaic {
        bounds: Rect,
        block_size: u32,
    },
}

impl Annotation {
    pub fn translate(&mut self, dx: i32, dy: i32) {
        match self {
            Annotation::Freehand { points, .. } => {
                for p in points.iter_mut() {
                    p.x += dx;
                    p.y += dy;
                }
            }
            Annotation::Line { start, end, .. } | Annotation::Arrow { start, end, .. } => {
                start.x += dx;
                start.y += dy;
                end.x += dx;
                end.y += dy;
            }
            Annotation::Rect { bounds, .. }
            | Annotation::Ellipse { bounds, .. }
            | Annotation::Mosaic { bounds, .. } => {
                *bounds = bounds.translate(dx, dy);
            }
            Annotation::Text { origin, .. } => {
                origin.x += dx;
                origin.y += dy;
            }
            Annotation::NumberBadge { center, .. } => {
                center.x += dx;
                center.y += dy;
            }
        }
    }

    pub fn hit_test(&self, px: i32, py: i32) -> bool {
        match self {
            Annotation::Freehand { points, thickness, .. } => {
                let tol = (*thickness + 8) as f64;
                points.iter().any(|p| {
                    let dx = (p.x - px) as f64;
                    let dy = (p.y - py) as f64;
                    (dx * dx + dy * dy).sqrt() <= tol
                })
            }
            Annotation::Line { start, end, thickness, .. }
            | Annotation::Arrow { start, end, thickness, .. } => {
                point_to_segment_dist(px, py, *start, *end) <= (*thickness + 8) as f64
            }
            Annotation::Rect { bounds, .. }
            | Annotation::Ellipse { bounds, .. }
            | Annotation::Mosaic { bounds, .. } => {
                let n = bounds.normalized();
                Rect {
                    x1: n.x1 - 6,
                    y1: n.y1 - 6,
                    x2: n.x2 + 6,
                    y2: n.y2 + 6,
                }
                .contains(px, py)
            }
            Annotation::Text { origin, content, scale, .. } => {
                let px = (*scale).max(12);
                let w = ((content.chars().count().max(1) as i32) * (px * 6 / 10).max(8)).max(36);
                let h = (px * 14 / 10).max(20);
                Rect {
                    x1: origin.x - 4,
                    y1: origin.y - 4,
                    x2: origin.x + w + 4,
                    y2: origin.y + h + 4,
                }
                .contains(px, py)
            }
            Annotation::NumberBadge { center, radius, .. } => {
                let dx = (center.x - px) as f64;
                let dy = (center.y - py) as f64;
                (dx * dx + dy * dy).sqrt() <= (*radius + 6) as f64
            }
        }
    }
}

fn point_to_segment_dist(px: i32, py: i32, a: Point, b: Point) -> f64 {
    let abx = (b.x - a.x) as f64;
    let aby = (b.y - a.y) as f64;
    let apx = (px - a.x) as f64;
    let apy = (py - a.y) as f64;
    let len_sq = abx * abx + aby * aby;
    if len_sq <= 1e-6 {
        return (apx * apx + apy * apy).sqrt();
    }
    let t = ((apx * abx + apy * aby) / len_sq).clamp(0.0, 1.0);
    let cx = a.x as f64 + t * abx;
    let cy = a.y as f64 + t * aby;
    let dx = px as f64 - cx;
    let dy = py as f64 - cy;
    (dx * dx + dy * dy).sqrt()
}

#[derive(Debug, Default)]
pub struct AnnotationStack {
    pub items: Vec<Annotation>,
    redo_items: Vec<Annotation>,
    next_badge_number: u32,
}

impl AnnotationStack {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            redo_items: Vec::new(),
            next_badge_number: 1,
        }
    }

    pub fn push(&mut self, item: Annotation) {
        if let Annotation::NumberBadge { number, .. } = item {
            if number >= self.next_badge_number {
                self.next_badge_number = number + 1;
            }
        }
        self.items.push(item);
        self.redo_items.clear();
    }

    pub fn next_number(&mut self) -> u32 {
        let n = self.next_badge_number;
        self.next_badge_number += 1;
        n
    }

    pub fn undo(&mut self) -> bool {
        if let Some(last) = self.items.pop() {
            if let Annotation::NumberBadge { number, .. } = last {
                if number + 1 == self.next_badge_number && self.next_badge_number > 1 {
                    self.next_badge_number -= 1;
                }
            }
            self.redo_items.push(last);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(item) = self.redo_items.pop() {
            if let Annotation::NumberBadge { number, .. } = item {
                if number >= self.next_badge_number {
                    self.next_badge_number = number + 1;
                }
            }
            self.items.push(item);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.redo_items.clear();
        self.next_badge_number = 1;
    }

    pub fn hit_test_top(&self, x: i32, y: i32) -> Option<usize> {
        for idx in (0..self.items.len()).rev() {
            if self.items[idx].hit_test(x, y) {
                return Some(idx);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_undo_redo_and_auto_numbering() {
        let mut stack = AnnotationStack::new();
        let n1 = stack.next_number();
        stack.push(Annotation::NumberBadge {
            center: Point { x: 40, y: 40 },
            number: n1,
            color: PALETTE[0],
            radius: 14,
        });
        assert_eq!(n1, 1);
        assert_eq!(stack.hit_test_top(42, 42), Some(0));
        assert!(stack.undo());
        assert_eq!(stack.items.len(), 0);
        assert_eq!(stack.next_number(), 1);
        assert!(stack.redo());
        assert_eq!(stack.items.len(), 1);
    }
}
