//! ชนิดวัตถุในแบบ (ElementData, DrawingElement, Layer, Point) และการแปลงพื้นฐาน
use super::*;

#[derive(Debug, Clone)]
pub struct DrawingElement {
    pub id: u64,
    pub is_selected: bool,
    pub layer: usize,
    pub color: Option<Rgb>,
    pub style: crate::linestyle::ElementStyle,
    pub data: ElementData,
}

/// วัตถุที่ copy ไว้ (ข้ามแท็บได้): เก็บ layer ทั้งก้อนเพื่อสร้างให้ถ้าแบบปลายทางยังไม่มี
#[derive(Debug, Clone)]
pub struct ClipItem {
    pub layer: Layer,
    pub color: Option<Rgb>,
    pub style: crate::linestyle::ElementStyle,
    pub data: ElementData,
}

/// กรอบรวม (min_x, min_y, max_x, max_y) ของที่ copy ไว้
pub fn clip_bounds(items: &[ClipItem]) -> Option<(f64, f64, f64, f64)> {
    let mut r: Option<(f64, f64, f64, f64)> = None;
    for it in items {
        let el = DrawingElement {
            id: 0,
            is_selected: false,
            layer: 0,
            color: None,
            style: Default::default(),
            data: it.data.clone(),
        };
        let b = el.bounding_box();
        if !(b.min_x.is_finite() && b.max_x.is_finite() && b.min_y.is_finite() && b.max_y.is_finite()) {
            continue;
        }
        r = Some(match r {
            None => (b.min_x, b.min_y, b.max_x, b.max_y),
            Some((a, bb, c, d)) => (a.min(b.min_x), bb.min(b.min_y), c.max(b.max_x), d.max(b.max_y)),
        });
    }
    r
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub(super) history: Vec<DrawingElement>,
    pub(super) layers: Vec<Layer>,
    pub(super) current_layer: usize,
}

#[derive(Debug, Clone)]
pub enum ElementData {
    Line { start: Point, end: Point },
    Circle { center: Point, radius: f64 },
    Dimension { start: Point, end: Point, offset: f64 },
    /// มุมเป็นเรเดียน หมุนทวนเข็ม (CCW) จาก start ไป end และ end > start เสมอ
    Arc { center: Point, radius: f64, start_angle: f64, end_angle: f64 },
    Polyline { points: Vec<Point>, closed: bool },
    /// พื้นที่ทึบ/hatch: หลาย loop (even-odd) filled=false → วาดแต่เส้นขอบ
    Fill { loops: Vec<Vec<Point>>, filled: bool },
    /// Hatch ลายเส้น: loops (even-odd) + รูปแบบ; เส้นลายสร้างตอนวาด
    Hatch { loops: Vec<Vec<Point>>, spec: HatchSpec },
    /// ข้อความ: pos = จุดยึด, height = ความสูงตัวพิมพ์ใหญ่, rotation เรเดียนทวนเข็ม,
    /// text ขึ้นบรรทัดใหม่ด้วย '\n', width > 0 = ตัดบรรทัดที่ความกว้างนี้ (MTEXT)
    Text {
        pos: Point,
        height: f64,
        rotation: f64,
        text: String,
        halign: HAlign,
        valign: VAlign,
        width: f64,
    },
}

impl ElementData {
    pub fn translate(&mut self, dx: f64, dy: f64) {
        match self {
            ElementData::Line { start, end } | ElementData::Dimension { start, end, .. } => {
                start.x += dx;
                start.y += dy;
                end.x += dx;
                end.y += dy;
            }
            ElementData::Circle { center, .. } | ElementData::Arc { center, .. } => {
                center.x += dx;
                center.y += dy;
            }
            ElementData::Polyline { points, .. } => {
                for p in points {
                    p.x += dx;
                    p.y += dy;
                }
            }
            ElementData::Text { pos, .. } => {
                pos.x += dx;
                pos.y += dy;
            }
            ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } => {
                for p in loops.iter_mut().flatten() {
                    p.x += dx;
                    p.y += dy;
                }
            }
        }
    }

    /// ย่อ/ขยายรอบจุด c ด้วยตัวคูณ k > 0 (ความสูงตัวอักษร รัศมี ระยะ offset และระยะห่างลายก็คูณด้วย)
    pub fn scale_about(&mut self, c: Point, k: f64) {
        if !(k.is_finite() && k > 0.0) {
            return;
        }
        let sp = |p: &mut Point| {
            p.x = c.x + (p.x - c.x) * k;
            p.y = c.y + (p.y - c.y) * k;
        };
        match self {
            ElementData::Line { start, end } => {
                sp(start);
                sp(end);
            }
            ElementData::Dimension { start, end, offset } => {
                sp(start);
                sp(end);
                *offset *= k;
            }
            ElementData::Circle { center, radius } | ElementData::Arc { center, radius, .. } => {
                sp(center);
                *radius *= k;
            }
            ElementData::Polyline { points, .. } => points.iter_mut().for_each(|p| sp(p)),
            ElementData::Text { pos, height, width, .. } => {
                sp(pos);
                *height *= k;
                *width *= k;
            }
            ElementData::Fill { loops, .. } => loops.iter_mut().flatten().for_each(|p| sp(p)),
            ElementData::Hatch { loops, spec } => {
                loops.iter_mut().flatten().for_each(|p| sp(p));
                spec.spacing *= k;
            }
        }
    }

    pub fn ref_point(&self) -> Point {
        match self {
            ElementData::Line { start, .. } | ElementData::Dimension { start, .. } => *start,
            ElementData::Circle { center, .. } | ElementData::Arc { center, .. } => *center,
            ElementData::Polyline { points, .. } => {
                points.first().copied().unwrap_or(Point { x: 0.0, y: 0.0 })
            }
            ElementData::Text { pos, .. } => *pos,
            ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } => loops
                .iter()
                .flatten()
                .next()
                .copied()
                .unwrap_or(Point { x: 0.0, y: 0.0 }),
        }
    }
}

impl ElementData {
    /// Stretch: จุดที่อยู่ในกรอบ r = (min_x, min_y, max_x, max_y) ขยับตาม (dx, dy) จุดอื่นอยู่ที่เดิม
    /// วงกลม/ส่วนโค้ง/ข้อความ ขยับทั้งชิ้นเมื่อจุดอ้างอิง (ศูนย์กลาง/จุดวาง) อยู่ในกรอบ
    /// None = ไม่มีอะไรขยับ
    pub fn stretched(&self, r: (f64, f64, f64, f64), dx: f64, dy: f64) -> Option<ElementData> {
        let inside = |p: &Point| p.x >= r.0 && p.x <= r.2 && p.y >= r.1 && p.y <= r.3;
        let mv = |p: &Point| if inside(p) { Point { x: p.x + dx, y: p.y + dy } } else { *p };
        let mut out = self.clone();
        let mut moved = false;
        match &mut out {
            ElementData::Line { start, end } | ElementData::Dimension { start, end, .. } => {
                moved = inside(start) || inside(end);
                let (s, e) = (mv(start), mv(end));
                *start = s;
                *end = e;
            }
            ElementData::Circle { center, .. } | ElementData::Arc { center, .. } => {
                if inside(center) {
                    moved = true;
                    center.x += dx;
                    center.y += dy;
                }
            }
            ElementData::Polyline { points, .. } => {
                for p in points.iter_mut() {
                    if inside(p) {
                        moved = true;
                        p.x += dx;
                        p.y += dy;
                    }
                }
            }
            ElementData::Text { pos, .. } => {
                if inside(pos) {
                    moved = true;
                    pos.x += dx;
                    pos.y += dy;
                }
            }
            ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } => {
                for p in loops.iter_mut().flatten() {
                    if inside(p) {
                        moved = true;
                        p.x += dx;
                        p.y += dy;
                    }
                }
            }
        }
        moved.then_some(out)
    }
}

/// สะท้อนจุด p ข้ามเส้นตรงที่ผ่าน a และ b
pub fn reflect_point(p: Point, a: Point, b: Point) -> Point {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-24 {
        return p;
    }
    let t = ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2;
    let (fx, fy) = (a.x + dx * t, a.y + dy * t);
    Point { x: 2.0 * fx - p.x, y: 2.0 * fy - p.y }
}

impl ElementData {
    /// สำเนาที่หมุนรอบจุด c ด้วยมุม ang เรเดียน (ทวนเข็ม)
    pub fn rotated(&self, c: Point, ang: f64) -> ElementData {
        let (s, co) = ang.sin_cos();
        let r = |p: &Point| Point {
            x: c.x + (p.x - c.x) * co - (p.y - c.y) * s,
            y: c.y + (p.x - c.x) * s + (p.y - c.y) * co,
        };
        match self {
            ElementData::Line { start, end } => ElementData::Line { start: r(start), end: r(end) },
            ElementData::Circle { center, radius } => {
                ElementData::Circle { center: r(center), radius: *radius }
            }
            ElementData::Dimension { start, end, offset } => {
                ElementData::Dimension { start: r(start), end: r(end), offset: *offset }
            }
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                let span = end_angle - start_angle;
                let a0 = (start_angle + ang).rem_euclid(TAU);
                ElementData::Arc {
                    center: r(center),
                    radius: *radius,
                    start_angle: a0,
                    end_angle: a0 + span,
                }
            }
            ElementData::Polyline { points, closed } => ElementData::Polyline {
                points: points.iter().map(r).collect(),
                closed: *closed,
            },
            ElementData::Fill { loops, filled } => ElementData::Fill {
                loops: loops.iter().map(|l| l.iter().map(r).collect()).collect(),
                filled: *filled,
            },
            ElementData::Hatch { loops, spec } => ElementData::Hatch {
                loops: loops.iter().map(|l| l.iter().map(r).collect()).collect(),
                spec: HatchSpec { angle: spec.angle + ang, ..*spec },
            },
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                ElementData::Text {
                    pos: r(pos),
                    height: *height,
                    rotation: rotation + ang,
                    text: text.clone(),
                    halign: *halign,
                    valign: *valign,
                    width: *width,
                }
            }
        }
    }

    /// สำเนาที่ย่อ/ขยายรอบจุด c ด้วยตัวคูณ k
    pub fn scaled(&self, c: Point, k: f64) -> ElementData {
        let mut e = self.clone();
        e.scale_about(c, k);
        e
    }
}

impl ElementData {
    /// สำเนาที่สะท้อนข้ามเส้น a→b (ข้อความ: ย้ายตำแหน่ง แต่ไม่กลับด้านตัวอักษร)
    pub fn mirrored(&self, a: Point, b: Point) -> ElementData {
        let r = |p: &Point| reflect_point(*p, a, b);
        let phi = (b.y - a.y).atan2(b.x - a.x);
        match self {
            ElementData::Line { start, end } => ElementData::Line { start: r(start), end: r(end) },
            ElementData::Circle { center, radius } => {
                ElementData::Circle { center: r(center), radius: *radius }
            }
            // การสะท้อนกลับด้านซ้าย-ขวา: offset ต้องกลับเครื่องหมายเพื่อให้เส้นมิติอยู่ฝั่งที่สะท้อนถูก
            ElementData::Dimension { start, end, offset } => {
                ElementData::Dimension { start: r(start), end: r(end), offset: -*offset }
            }
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                let span = end_angle - start_angle;
                let s = (2.0 * phi - end_angle).rem_euclid(TAU);
                ElementData::Arc { center: r(center), radius: *radius, start_angle: s, end_angle: s + span }
            }
            ElementData::Polyline { points, closed } => ElementData::Polyline {
                points: points.iter().map(r).collect(),
                closed: *closed,
            },
            ElementData::Fill { loops, filled } => ElementData::Fill {
                loops: loops.iter().map(|l| l.iter().map(r).collect()).collect(),
                filled: *filled,
            },
            ElementData::Hatch { loops, spec } => ElementData::Hatch {
                loops: loops.iter().map(|l| l.iter().map(r).collect()).collect(),
                // เส้นลายที่ทำมุม θ สะท้อนข้ามแกนมุม φ จะเป็นมุม 2φ − θ
                spec: HatchSpec { angle: 2.0 * phi - spec.angle, ..*spec },
            },
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                ElementData::Text {
                    pos: r(pos),
                    height: *height,
                    rotation: *rotation,
                    text: text.clone(),
                    halign: *halign,
                    valign: *valign,
                    width: *width,
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl From<(f64, f64)> for Point {
    fn from(p: (f64, f64)) -> Self {
        Point { x: p.0, y: p.1 }
    }
}

pub type Rgb = (u8, u8, u8);

#[derive(Debug, Clone)]
pub struct Layer {
    pub name: String,
    pub color: Rgb,
    pub visible: bool,
    pub locked: bool,
    /// ความหนาเส้นเริ่มต้นของ layer (มม.)
    pub weight: f64,
    /// None = เส้นทึบ
    pub linetype: Option<crate::linestyle::Lt>,
}

impl Layer {
    pub fn new(name: &str, color: Rgb) -> Self {
        Self {
            name: name.to_string(),
            color,
            visible: true,
            locked: false,
            weight: crate::linestyle::DEFAULT_WEIGHT,
            linetype: None,
        }
    }
}

impl DrawingElement {
    pub fn bounding_box(&self) -> BoundingBox {
        match &self.data {
            ElementData::Line { start, end } => {
                BoundingBox::from_points(start.x, start.y, end.x, end.y)
            }
            ElementData::Circle { center, radius } => BoundingBox {
                min_x: center.x - radius,
                min_y: center.y - radius,
                max_x: center.x + radius,
                max_y: center.y + radius,
            },
            ElementData::Dimension { start, end, offset } => {
                if let Some(g) = linear_dimension_geometry(*start, *end, *offset) {
                    BoundingBox {
                        min_x: g.start.x.min(g.end.x).min(g.dim_from.x).min(g.dim_to.x),
                        min_y: g.start.y.min(g.end.y).min(g.dim_from.y).min(g.dim_to.y),
                        max_x: g.start.x.max(g.end.x).max(g.dim_from.x).max(g.dim_to.x),
                        max_y: g.start.y.max(g.end.y).max(g.dim_from.y).max(g.dim_to.y),
                    }
                } else {
                    BoundingBox::from_points(start.x, start.y, end.x, end.y)
                }
            }
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                arc_bounds(*center, *radius, *start_angle, *end_angle)
            }
            ElementData::Polyline { points, .. } => {
                let mut b = BoundingBox {
                    min_x: f64::MAX,
                    min_y: f64::MAX,
                    max_x: f64::MIN,
                    max_y: f64::MIN,
                };
                for p in points {
                    b.min_x = b.min_x.min(p.x);
                    b.min_y = b.min_y.min(p.y);
                    b.max_x = b.max_x.max(p.x);
                    b.max_y = b.max_y.max(p.y);
                }
                b
            }
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                text::bbox(*pos, *height, *rotation, text, *halign, *valign, *width)
            }
            ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } => {
                let mut b = BoundingBox {
                    min_x: f64::MAX,
                    min_y: f64::MAX,
                    max_x: f64::MIN,
                    max_y: f64::MIN,
                };
                for p in loops.iter().flatten() {
                    b.min_x = b.min_x.min(p.x);
                    b.min_y = b.min_y.min(p.y);
                    b.max_x = b.max_x.max(p.x);
                    b.max_y = b.max_y.max(p.y);
                }
                if b.min_x > b.max_x {
                    b = BoundingBox { min_x: 0.0, min_y: 0.0, max_x: 0.0, max_y: 0.0 };
                }
                b
            }
        }
    }

    pub fn cloned_with_offset(&self, id: u64, dx: f64, dy: f64) -> Self {
        let mut new_el = self.clone();
        new_el.id = id;
        new_el.is_selected = false; // ตัวก๊อปปี้ไม่ต้องติดสถานะเลือก
        new_el.data.translate(dx, dy);
        new_el
    }
}

impl ElementData {
    /// ระยะจากจุดถึงเส้นจริงของชิ้นงาน (หน่วยโลก)
    pub fn distance_to(&self, p: Point) -> f64 {
        match self {
            ElementData::Line { start, end } => dist_point_seg(p, *start, *end),
            ElementData::Circle { center, radius } => {
                ((p.x - center.x).hypot(p.y - center.y) - radius).abs()
            }
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                let a = (p.y - center.y).atan2(p.x - center.x);
                if angle_in_range(a, *start_angle, *end_angle) {
                    ((p.x - center.x).hypot(p.y - center.y) - radius).abs()
                } else {
                    let s = arc_point(*center, *radius, *start_angle);
                    let e = arc_point(*center, *radius, *end_angle);
                    (p.x - s.x).hypot(p.y - s.y).min((p.x - e.x).hypot(p.y - e.y))
                }
            }
            ElementData::Polyline { points, closed } => {
                let n = points.len();
                if n == 1 {
                    return (p.x - points[0].x).hypot(p.y - points[0].y);
                }
                let segs = if *closed { n } else { n.saturating_sub(1) };
                (0..segs)
                    .map(|i| dist_point_seg(p, points[i], points[(i + 1) % n]))
                    .fold(f64::MAX, f64::min)
            }
            ElementData::Dimension { start, end, offset } => dimension_segments(*start, *end, *offset)
                .into_iter()
                .map(|(a, b)| dist_point_seg(p, a, b))
                .fold(f64::MAX, f64::min),
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                text::edge_distance(p, *pos, *height, *rotation, text, *halign, *valign, *width)
            }
            // คลิกใกล้เส้นขอบต้องได้เส้นก่อน: hatch เลือกได้เฉพาะคลิกข้างใน (ดู fill_contains)
            ElementData::Hatch { .. } => f64::MAX,
            ElementData::Fill { loops, .. } => loops
                .iter()
                .map(|l| dist_to_loop(p, l))
                .fold(f64::MAX, f64::min),
        }
    }

    /// จุดอยู่ในพื้นที่ทึบหรือไม่ (ใช้เลือกด้วยการคลิกข้างใน)
    pub fn fill_contains(&self, p: Point) -> bool {
        match self {
            ElementData::Fill { loops, filled: true } => point_in_loops(p, loops),
            ElementData::Hatch { loops, .. } => point_in_loops(p, loops),
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                text::contains(p, *pos, *height, *rotation, text, *halign, *valign, *width)
            }
            _ => false,
        }
    }

    /// สำหรับ crossing select: ส่วนใดส่วนหนึ่งของเส้นอยู่ในกรอบหรือไม่
    pub fn touches_rect(&self, r: &BoundingBox) -> bool {
        match self {
            ElementData::Line { start, end } => seg_hits_rect(*start, *end, r),
            ElementData::Circle { center, radius } => {
                let nx = center.x.clamp(r.min_x, r.max_x);
                let ny = center.y.clamp(r.min_y, r.max_y);
                let dmin = (center.x - nx).hypot(center.y - ny);
                let dmax = [
                    (r.min_x, r.min_y),
                    (r.max_x, r.min_y),
                    (r.max_x, r.max_y),
                    (r.min_x, r.max_y),
                ]
                .iter()
                .map(|(x, y)| (center.x - x).hypot(center.y - y))
                .fold(0.0, f64::max);
                dmin <= *radius && *radius <= dmax
            }
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                const N: usize = 128;
                let pts: Vec<Point> = (0..=N)
                    .map(|i| {
                        let a = start_angle + (end_angle - start_angle) * i as f64 / N as f64;
                        arc_point(*center, *radius, a)
                    })
                    .collect();
                pts.windows(2).any(|w| seg_hits_rect(w[0], w[1], r))
            }
            ElementData::Polyline { points, closed } => {
                let n = points.len();
                if n == 1 {
                    return seg_hits_rect(points[0], points[0], r);
                }
                let segs = if *closed { n } else { n.saturating_sub(1) };
                (0..segs).any(|i| seg_hits_rect(points[i], points[(i + 1) % n], r))
            }
            ElementData::Dimension { start, end, offset } => dimension_segments(*start, *end, *offset)
                .into_iter()
                .any(|(a, b)| seg_hits_rect(a, b, r)),
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                let c = text::corners(*pos, *height, *rotation, text, *halign, *valign, *width);
                let centre = Point { x: (r.min_x + r.max_x) / 2.0, y: (r.min_y + r.max_y) / 2.0 };
                (0..4).any(|i| seg_hits_rect(c[i], c[(i + 1) % 4], r))
                    || text::contains(centre, *pos, *height, *rotation, text, *halign, *valign, *width)
            }
            ElementData::Hatch { loops, .. } => {
                let edge_hit = loops.iter().any(|l| {
                    let n = l.len();
                    n >= 2 && (0..n).any(|i| seg_hits_rect(l[i], l[(i + 1) % n], r))
                });
                edge_hit
                    || point_in_loops(
                        Point { x: (r.min_x + r.max_x) / 2.0, y: (r.min_y + r.max_y) / 2.0 },
                        loops,
                    )
            }
            ElementData::Fill { loops, filled } => {
                let edge_hit = loops.iter().any(|l| {
                    let n = l.len();
                    n >= 2 && (0..n).any(|i| seg_hits_rect(l[i], l[(i + 1) % n], r))
                });
                edge_hit
                    || (*filled
                        && point_in_loops(
                            Point { x: (r.min_x + r.max_x) / 2.0, y: (r.min_y + r.max_y) / 2.0 },
                            loops,
                        ))
            }
        }
    }
}
