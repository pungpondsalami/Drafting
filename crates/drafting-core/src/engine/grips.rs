//! Grips: จุดจับบนวัตถุที่เลือก ลากเพื่อแก้ไขวัตถุโดยตรง
//! ทุกจุดจับตั้งค่า "ตำแหน่งสัมบูรณ์" จึงเรียกซ้ำระหว่างลากได้โดยไม่สะสมความคลาดเคลื่อน
use super::*;
use std::f64::consts::TAU;

/// จุดจับหนึ่งจุดของวัตถุหนึ่งชิ้น
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    pub id: u64,
    pub index: usize,
    pub pos: Point,
}

/// เลือกวัตถุเกินนี้แล้วไม่แสดงจุดจับ (เหมือน AutoCAD: กันหน่วงและกันรก)
pub const MAX_GRIP_OBJECTS: usize = 100;
/// จุดจับรวมเกินนี้ก็ไม่แสดง (โพลีไลน์ยาวมาก ๆ)
pub const MAX_GRIPS: usize = 2000;

fn pt(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn mid(a: Point, b: Point) -> Point {
    pt((a.x + b.x) / 2.0, (a.y + b.y) / 2.0)
}

fn polar(c: Point, r: f64, a: f64) -> Point {
    pt(c.x + r * a.cos(), c.y + r * a.sin())
}

fn dist(a: Point, b: Point) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// เส้นตั้งฉากหน่วยของ start→end (ทิศเดียวกับ offset ของ Dimension)
fn perp(start: Point, end: Point) -> (f64, f64) {
    let (dx, dy) = (end.x - start.x, end.y - start.y);
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    (-dy / len, dx / len)
}

impl ElementData {
    /// ตำแหน่งจุดจับทั้งหมด (ลำดับคงที่ตามชนิด ใช้เป็น index ใน `with_grip`)
    pub fn grips(&self) -> Vec<Point> {
        match self {
            ElementData::Line { start, end } => vec![*start, *end, mid(*start, *end)],
            ElementData::Circle { center, radius } => vec![
                *center,
                pt(center.x + radius, center.y),
                pt(center.x, center.y + radius),
                pt(center.x - radius, center.y),
                pt(center.x, center.y - radius),
            ],
            ElementData::Arc { center, radius, start_angle, end_angle } => vec![
                *center,
                polar(*center, *radius, *start_angle),
                polar(*center, *radius, *end_angle),
                polar(*center, *radius, (start_angle + end_angle) / 2.0),
            ],
            ElementData::Polyline { points, .. } => points.clone(),
            ElementData::Spline { fit } => fit.clone(),
            ElementData::Text { pos, .. } | ElementData::Insert { pos, .. } | ElementData::Point { pos } => {
                vec![*pos]
            }
            ElementData::Dimension { start, end, offset } => {
                let (px, py) = perp(*start, *end);
                let m = mid(*start, *end);
                vec![*start, *end, pt(m.x + px * offset, m.y + py * offset)]
            }
            ElementData::Dim2 { kind, p } => match kind {
                DimKind::Angular => p.to_vec(),
                DimKind::Radius | DimKind::Diameter => p[..3].to_vec(),
            },
            ElementData::Fill { .. } | ElementData::Hatch { .. } => Vec::new(),
        }
    }

    /// สำเนาที่ลากจุดจับ `i` ไปที่ `to` (None = ไม่มีจุดจับนี้ หรือผลเสื่อม)
    pub fn with_grip(&self, i: usize, to: Point) -> Option<ElementData> {
        let mut out = self.clone();
        match &mut out {
            ElementData::Line { start, end } => match i {
                0 => *start = to,
                1 => *end = to,
                2 => {
                    let m = mid(*start, *end);
                    let (dx, dy) = (to.x - m.x, to.y - m.y);
                    *start = pt(start.x + dx, start.y + dy);
                    *end = pt(end.x + dx, end.y + dy);
                }
                _ => return None,
            },
            ElementData::Circle { center, radius } => match i {
                0 => *center = to,
                1..=4 => {
                    let r = dist(*center, to);
                    if r < 1e-9 {
                        return None;
                    }
                    *radius = r;
                }
                _ => return None,
            },
            ElementData::Arc { center, radius, start_angle, end_angle } => match i {
                0 => *center = to,
                1 | 2 => {
                    if dist(*center, to) < 1e-9 {
                        return None;
                    }
                    let a = (to.y - center.y).atan2(to.x - center.x).rem_euclid(TAU);
                    let (s, e) = (start_angle.rem_euclid(TAU), end_angle.rem_euclid(TAU));
                    let (s, e) = if i == 1 { (a, e) } else { (s, a) };
                    let span = (e - s).rem_euclid(TAU);
                    if span < 1e-6 {
                        return None;
                    }
                    *start_angle = s;
                    *end_angle = s + span;
                }
                3 => {
                    let r = dist(*center, to);
                    if r < 1e-9 {
                        return None;
                    }
                    *radius = r;
                }
                _ => return None,
            },
            ElementData::Polyline { points, .. } => *points.get_mut(i)? = to,
            ElementData::Spline { fit } => *fit.get_mut(i)? = to,
            ElementData::Text { pos, .. } | ElementData::Insert { pos, .. } | ElementData::Point { pos } => {
                if i != 0 {
                    return None;
                }
                *pos = to;
            }
            ElementData::Dimension { start, end, offset } => match i {
                0 => *start = to,
                1 => *end = to,
                2 => {
                    let (px, py) = perp(*start, *end);
                    *offset = (to.x - start.x) * px + (to.y - start.y) * py;
                }
                _ => return None,
            },
            ElementData::Dim2 { kind, p } => {
                let n = if *kind == DimKind::Angular { 4 } else { 3 };
                if i >= n {
                    return None;
                }
                p[i] = to;
            }
            ElementData::Fill { .. } | ElementData::Hatch { .. } => return None,
        }
        Some(out)
    }
}

impl Engine {
    /// จุดจับของวัตถุที่เลือก (ว่างถ้าเลือกเกิน MAX_GRIP_OBJECTS ชิ้น)
    pub fn grips(&self) -> Vec<Grip> {
        let sel: Vec<&DrawingElement> = self
            .history
            .iter()
            .filter(|e| e.is_selected && self.layers.get(e.layer).is_some_and(|l| l.visible && !l.locked))
            .collect();
        if sel.len() > MAX_GRIP_OBJECTS {
            return Vec::new();
        }
        let all: Vec<Grip> = sel
            .iter()
            .flat_map(|e| {
                e.data
                    .grips()
                    .into_iter()
                    .enumerate()
                    .map(move |(index, pos)| Grip { id: e.id, index, pos })
            })
            .collect();
        if all.len() > MAX_GRIPS {
            return Vec::new();
        }
        all
    }

    /// จุดจับที่ใกล้ (wx, wy) ที่สุดภายในรัศมี tol (หน่วยโลก)
    pub fn grip_at(&self, wx: f64, wy: f64, tol: f64) -> Option<Grip> {
        let here = pt(wx, wy);
        self.grips()
            .into_iter()
            .map(|g| (dist(g.pos, here), g))
            .filter(|(d, _)| *d <= tol)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, g)| g)
    }

    /// ยกเลิกการลากจุดจับ (Esc): คืนแบบเป็นก่อนเริ่มลาก โดยไม่ทิ้งรอยใน Redo
    pub fn cancel_grip_drag(&mut self) {
        self.finish_move();
        if let Some(prev) = self.undo_stack.pop() {
            self.dirty = self.dirty_before_cp;
            self.redo_stack = std::mem::take(&mut self.redo_before_cp);
            self.restore(prev);
        }
    }

    /// ลากจุดจับไปที่ `to` (เรียกซ้ำได้ระหว่างลาก; ต้อง `checkpoint()` เองก่อนเริ่ม และ `finish_move()` ตอนจบ)
    /// คืน true ถ้าวัตถุเปลี่ยน
    pub fn drag_grip(&mut self, id: u64, index: usize, to: Point) -> bool {
        let Some(i) = self.index_of(id) else { return false };
        let Some(new) = self.history[i].data.with_grip(index, to) else { return false };
        if !self.index_stale {
            self.moving = vec![id];
            self.index_stale = true;
        }
        self.sel_rev += 1;
        self.history[i].data = new;
        true
    }
}
