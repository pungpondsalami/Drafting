//! เส้นบอกขนาด: รัศมี / เส้นผ่านศูนย์กลาง / มุม (กำหนดด้วยจุดล้วน ๆ จึงหมุน/ย่อ/สะท้อนได้ตรง ๆ)
//! และชุดเส้น/ลูกศร/ข้อความที่วาดตามสไตล์ของแบบ (DimStyle) ใช้ร่วมกับ dimension แบบ Linear
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DimKind {
    /// p0 = จุดศูนย์กลาง, p1 = จุดบนวงกลม, p2 = ตำแหน่งข้อความ
    Radius,
    /// p0 = จุดศูนย์กลาง, p1 = จุดบนวงกลมฝั่งที่ชี้ไปหาข้อความ, p2 = ตำแหน่งข้อความ
    Diameter,
    /// p0 = จุดยอดมุม, p1/p2 = จุดบนแขนทั้งสอง, p3 = ตำแหน่งของส่วนโค้ง (เลือกว่ามุมไหนในสี่มุม)
    Angular,
}

/// หัวเส้นบอกขนาด
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowKind {
    /// ลูกศรทึบ
    Filled,
    /// ลูกศรเปิด (รูป V)
    Open,
    /// ขีดเอียง 45° (แบบงานสถาปัตย์)
    Tick,
    /// จุดทึบ
    Dot,
}

/// ตำแหน่งตัวเลข
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPlace {
    /// เหนือเส้นมิติ
    Above,
    /// กลางเส้น (เส้นถูกตัดเว้นที่ให้ตัวเลข)
    InLine,
}

/// สไตล์ dimension ของทั้งแบบ (หน่วยเดียวกับแบบ)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DimStyle {
    pub arrow: ArrowKind,
    pub arrow_size: f64,
    pub text_height: f64,
    pub text_place: TextPlace,
}

impl Default for DimStyle {
    fn default() -> Self {
        Self { arrow: ArrowKind::Filled, arrow_size: 2.5, text_height: 3.5, text_place: TextPlace::Above }
    }
}

#[derive(Debug, Clone)]
pub enum DimPrim {
    Line(Point, Point),
    /// มุมเรเดียน CCW, end > start
    Arc { center: Point, radius: f64, start: f64, end: f64 },
    /// รูปหลายเหลี่ยม: filled = ทึบ, ไม่ทึบ = เส้นต่อกัน (ไม่ปิด)
    Poly { pts: Vec<Point>, filled: bool },
    /// ข้อความ: rotation เรเดียน (CCW), valign Bottom = ตัวอักษรอยู่เหนือจุด, Middle = กลางจุด
    Text { pos: Point, text: String, height: f64, rotation: f64, valign: VAlign },
}

fn hyp(a: Point, b: Point) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

fn at(c: Point, ang: f64, r: f64) -> Point {
    Point { x: c.x + ang.cos() * r, y: c.y + ang.sin() * r }
}

fn ang(a: Point, b: Point) -> f64 {
    (b.y - a.y).atan2(b.x - a.x)
}

/// ความกว้างข้อความโดยประมาณ (ไว้เว้นช่องบนเส้น)
fn text_width(text: &str, height: f64) -> f64 {
    text.chars().count() as f64 * height * 0.6
}

/// มุมของข้อความที่อ่านง่าย: อยู่ในช่วง (-90°, 90°]
fn readable(a: f64) -> f64 {
    let a = a.rem_euclid(TAU);
    let a = if a > std::f64::consts::PI { a - TAU } else { a };
    if a > std::f64::consts::FRAC_PI_2 + 1e-9 {
        a - std::f64::consts::PI
    } else if a <= -std::f64::consts::FRAC_PI_2 + 1e-9 {
        a + std::f64::consts::PI
    } else {
        a
    }
}

/// หัวเส้น: tip = ปลายหัว, dir = ทิศที่ตัวหัวยื่นเข้าไปในเส้น
fn arrow_prims(kind: ArrowKind, tip: Point, dir: f64, size: f64) -> Vec<DimPrim> {
    if !(size.is_finite() && size > 0.0) {
        return Vec::new();
    }
    match kind {
        ArrowKind::Filled | ArrowKind::Open => {
            let base = at(tip, dir, size);
            let half = size / 6.0;
            let (l, r) = (at(base, dir + std::f64::consts::FRAC_PI_2, half), at(base, dir - std::f64::consts::FRAC_PI_2, half));
            if kind == ArrowKind::Filled {
                vec![DimPrim::Poly { pts: vec![tip, l, r], filled: true }]
            } else {
                vec![DimPrim::Poly { pts: vec![l, tip, r], filled: false }]
            }
        }
        ArrowKind::Tick => {
            let u = dir + std::f64::consts::FRAC_PI_4;
            vec![DimPrim::Line(at(tip, u, -size / 2.0), at(tip, u, size / 2.0))]
        }
        ArrowKind::Dot => {
            let pts = (0..16).map(|i| at(tip, TAU * i as f64 / 16.0, size / 2.0)).collect();
            vec![DimPrim::Poly { pts, filled: true }]
        }
    }
}

/// เส้นตรง a→b ที่เว้นช่วงกลาง (ยาว gap รอบจุด mid) ถ้ายาวพอ; ไม่งั้นเส้นเต็ม
fn broken_line(a: Point, b: Point, mid: Point, gap: f64, out: &mut Vec<DimPrim>) {
    let len = hyp(a, b);
    if gap <= 0.0 || len <= gap + 1e-9 || len < 1e-9 {
        out.push(DimPrim::Line(a, b));
        return;
    }
    let u = ((b.x - a.x) / len, (b.y - a.y) / len);
    let t = (mid.x - a.x) * u.0 + (mid.y - a.y) * u.1;
    let (t0, t1) = ((t - gap / 2.0).max(0.0), (t + gap / 2.0).min(len));
    if t0 > 1e-9 {
        out.push(DimPrim::Line(a, Point { x: a.x + u.0 * t0, y: a.y + u.1 * t0 }));
    }
    if t1 < len - 1e-9 {
        out.push(DimPrim::Line(Point { x: a.x + u.0 * t1, y: a.y + u.1 * t1 }, b));
    }
}

/// ข้อความที่วางบนเส้นตรงทิศ a (a = ทิศของเส้น) ที่จุด mid
fn text_on_line(text: String, mid: Point, line_ang: f64, st: &DimStyle) -> DimPrim {
    let rot = readable(line_ang);
    match st.text_place {
        TextPlace::Above => {
            let up = rot + std::f64::consts::FRAC_PI_2;
            DimPrim::Text { pos: at(mid, up, st.text_height * 0.35), text, height: st.text_height, rotation: rot, valign: VAlign::Bottom }
        }
        TextPlace::InLine => DimPrim::Text { pos: mid, text, height: st.text_height, rotation: rot, valign: VAlign::Middle },
    }
}

/// Dimension แบบ Linear (aligned): เส้นขยาย 2 เส้น + เส้นมิติ + หัว 2 ข้าง + ตัวเลข
pub fn linear_dim_prims(start: Point, end: Point, offset: f64, st: &DimStyle) -> Vec<DimPrim> {
    let mut out = Vec::new();
    let Some(g) = linear_dimension_geometry(start, end, offset) else { return out };
    out.push(DimPrim::Line(g.start, g.dim_from));
    out.push(DimPrim::Line(g.end, g.dim_to));
    let a = ang(g.dim_from, g.dim_to);
    let label = format!("{:.2}", hyp(start, end));
    let mid = Point { x: (g.dim_from.x + g.dim_to.x) / 2.0, y: (g.dim_from.y + g.dim_to.y) / 2.0 };
    let gap = if st.text_place == TextPlace::InLine { text_width(&label, st.text_height) + st.text_height * 0.6 } else { 0.0 };
    broken_line(g.dim_from, g.dim_to, mid, gap, &mut out);
    out.extend(arrow_prims(st.arrow, g.dim_from, a, st.arrow_size));
    out.extend(arrow_prims(st.arrow, g.dim_to, a + std::f64::consts::PI, st.arrow_size));
    out.push(text_on_line(label, mid, a, st));
    out
}

/// ส่วนโค้งของมุม: (จุดยอด, รัศมี, มุมเริ่ม, ช่วงมุม, มุมแขน 1, มุมแขน 2)
fn angular_arc(p: &[Point; 4]) -> Option<(Point, f64, f64, f64, f64, f64)> {
    let v = p[0];
    let r = hyp(v, p[3]);
    if r < 1e-9 || hyp(v, p[1]) < 1e-9 || hyp(v, p[2]) < 1e-9 {
        return None;
    }
    let (a1, a2, aq) = (ang(v, p[1]), ang(v, p[2]), ang(v, p[3]));
    let s12 = (a2 - a1).rem_euclid(TAU);
    if s12 < 1e-9 || TAU - s12 < 1e-9 {
        return None;
    }
    let rel = (aq - a1).rem_euclid(TAU);
    let (start, span) = if rel <= s12 { (a1, s12) } else { (a2, TAU - s12) };
    Some((v, r, start, span, a1, a2))
}

/// ค่าที่วัดได้ (รัศมี / เส้นผ่านศูนย์กลาง / องศา) พร้อมข้อความ
pub fn dim2_label(kind: DimKind, p: &[Point; 4]) -> Option<String> {
    match kind {
        DimKind::Radius => Some(format!("R{:.2}", hyp(p[0], p[1]))),
        DimKind::Diameter => Some(format!("\u{2300}{:.2}", 2.0 * hyp(p[0], p[1]))),
        DimKind::Angular => angular_arc(p).map(|(_, _, _, span, _, _)| format!("{:.2}\u{b0}", span.to_degrees())),
    }
}

pub fn dim2_prims(kind: DimKind, p: &[Point; 4], st: &DimStyle) -> Vec<DimPrim> {
    let mut out = Vec::new();
    match kind {
        DimKind::Radius | DimKind::Diameter => {
            let (c, t, q) = (p[0], p[1], p[2]);
            let r = hyp(c, t);
            if r < 1e-9 {
                return out;
            }
            let a = if hyp(c, q) > 1e-9 { ang(c, q) } else { ang(c, t) };
            let reach = r.max(hyp(c, q));
            let end = at(c, a, reach);
            let diameter = kind == DimKind::Diameter;
            let from = if diameter { at(c, a, -r) } else { c };
            let label = dim2_label(kind, p).unwrap_or_default();
            let mid = Point { x: (from.x + end.x) / 2.0, y: (from.y + end.y) / 2.0 };
            let gap = if st.text_place == TextPlace::InLine { text_width(&label, st.text_height) + st.text_height * 0.6 } else { 0.0 };
            broken_line(from, end, mid, gap, &mut out);
            // หัวที่วงกลม (ชี้เข้าหาเส้นมิติ): รัศมีอยู่ที่จุดบนวงกลม ตัวหัวอยู่ด้านนอกถ้าเส้นยื่นเลยวงกลม
            let body = if reach > r + 1e-9 { a } else { a + std::f64::consts::PI };
            out.extend(arrow_prims(st.arrow, at(c, a, r), body, st.arrow_size));
            if diameter {
                out.extend(arrow_prims(st.arrow, at(c, a, -r), a, st.arrow_size));
            }
            out.push(text_on_line(label, mid, a, st));
        }
        DimKind::Angular => {
            let Some((v, r, start, span, a1, a2)) = angular_arc(p) else { return out };
            let end = start + span;
            let label = dim2_label(kind, p).unwrap_or_default();
            let mid_a = start + span / 2.0;
            // InLine: ตัดส่วนโค้งให้ว่างรอบข้อความ (ถ้ามุมกว้างพอ)
            let gap_a = if st.text_place == TextPlace::InLine { (text_width(&label, st.text_height) + st.text_height * 0.6) / r } else { 0.0 };
            if gap_a > 0.0 && gap_a < span * 0.9 {
                out.push(DimPrim::Arc { center: v, radius: r, start, end: mid_a - gap_a / 2.0 });
                out.push(DimPrim::Arc { center: v, radius: r, start: mid_a + gap_a / 2.0, end });
            } else {
                out.push(DimPrim::Arc { center: v, radius: r, start, end });
            }
            for (q, a) in [(p[1], a1), (p[2], a2)] {
                if r > hyp(v, q) {
                    out.push(DimPrim::Line(q, at(v, a, r)));
                }
            }
            // หัวที่ปลายส่วนโค้ง ชี้ตามแนวสัมผัสเข้าหากลางโค้ง
            out.extend(arrow_prims(st.arrow, at(v, start, r), start + std::f64::consts::FRAC_PI_2, st.arrow_size));
            out.extend(arrow_prims(st.arrow, at(v, end, r), end - std::f64::consts::FRAC_PI_2, st.arrow_size));
            let mp = at(v, mid_a, r);
            match st.text_place {
                TextPlace::Above => out.push(DimPrim::Text {
                    pos: at(v, mid_a, r + st.text_height * 0.35),
                    text: label,
                    height: st.text_height,
                    rotation: 0.0,
                    valign: VAlign::Bottom,
                }),
                TextPlace::InLine => out.push(DimPrim::Text { pos: mp, text: label, height: st.text_height, rotation: 0.0, valign: VAlign::Middle }),
            }
        }
    }
    out
}

/// ส่วนของเส้นสำหรับ hit-test / bbox (ใช้สไตล์เริ่มต้น; เฉพาะเส้น/ส่วนโค้ง/ตำแหน่งข้อความ)
fn geometry_segments(prims: Vec<DimPrim>) -> Vec<(Point, Point)> {
    let mut v = Vec::new();
    for prim in prims {
        match prim {
            DimPrim::Line(a, b) => v.push((a, b)),
            DimPrim::Arc { center, radius, start, end } => {
                let n = (((end - start) / (std::f64::consts::PI / 36.0)).ceil() as usize).clamp(2, 144);
                for i in 0..n {
                    let a0 = start + (end - start) * i as f64 / n as f64;
                    let a1 = start + (end - start) * (i + 1) as f64 / n as f64;
                    v.push((at(center, a0, radius), at(center, a1, radius)));
                }
            }
            DimPrim::Text { pos, .. } => v.push((pos, pos)),
            DimPrim::Poly { .. } => {}
        }
    }
    v
}

pub fn dim2_segments(kind: DimKind, p: &[Point; 4]) -> Vec<(Point, Point)> {
    let mut v = geometry_segments(dim2_prims(kind, p, &DimStyle { text_place: TextPlace::Above, ..DimStyle::default() }));
    if v.is_empty() {
        v.push((p[0], p[1]));
    }
    v
}

/// ชุดวัตถุธรรมดา (Line/Arc/Polyline/Fill/Text) ของ dimension ทุกชนิด ไว้ส่งออก DXF; ไม่ใช่ dimension → None
pub fn dim_elements(data: &ElementData, st: &DimStyle) -> Option<Vec<ElementData>> {
    let prims = match data {
        ElementData::Dimension { start, end, offset } => linear_dim_prims(*start, *end, *offset, st),
        ElementData::Dim2 { kind, p } => dim2_prims(*kind, p, st),
        _ => return None,
    };
    Some(
        prims
            .into_iter()
            .map(|pr| match pr {
                DimPrim::Line(a, b) => ElementData::Line { start: a, end: b },
                DimPrim::Arc { center, radius, start, end } => {
                    let s0 = start.rem_euclid(TAU);
                    ElementData::Arc { center, radius, start_angle: s0, end_angle: s0 + (end - start) }
                }
                DimPrim::Poly { pts, filled: true } => ElementData::Fill { loops: vec![pts], filled: true },
                DimPrim::Poly { pts, filled: false } => ElementData::Polyline { points: pts, closed: false },
                DimPrim::Text { pos, text, height, rotation, valign } => ElementData::Text {
                    pos,
                    height,
                    rotation,
                    text,
                    halign: HAlign::Center,
                    valign,
                    width: 0.0,
                },
            })
            .collect(),
    )
}

/// รัศมี/เส้นผ่านศูนย์กลาง ของวงกลมศูนย์กลาง c รัศมี r โดยวางข้อความที่ q
pub fn radial_dim(diameter: bool, c: Point, r: f64, q: Point) -> Option<ElementData> {
    if !(r.is_finite() && r > 1e-9) {
        return None;
    }
    let a = if hyp(c, q) > 1e-9 { ang(c, q) } else { 0.0 };
    Some(ElementData::Dim2 {
        kind: if diameter { DimKind::Diameter } else { DimKind::Radius },
        p: [c, at(c, a, r), q, q],
    })
}

/// มุมระหว่างเส้นตรงสองเส้น (ปลายเส้นที่ให้มา) — pick1/pick2 คือจุดที่คลิกบนเส้น ใช้เลือกแขนด้านที่คลิก
/// q = ตำแหน่งส่วนโค้ง (เลือกว่ามุมไหนในสี่มุม)
pub fn angular_dim(
    l1: (Point, Point),
    pick1: Point,
    l2: (Point, Point),
    pick2: Point,
    q: Point,
) -> Result<ElementData, &'static str> {
    let d1 = (l1.1.x - l1.0.x, l1.1.y - l1.0.y);
    let d2 = (l2.1.x - l2.0.x, l2.1.y - l2.0.y);
    let (n1, n2) = (d1.0.hypot(d1.1), d2.0.hypot(d2.1));
    if n1 < 1e-9 || n2 < 1e-9 {
        return Err("Line is too short");
    }
    let (u1, u2) = ((d1.0 / n1, d1.1 / n1), (d2.0 / n2, d2.1 / n2));
    let det = u1.0 * u2.1 - u1.1 * u2.0;
    if det.abs() < 1e-9 {
        return Err("Lines are parallel");
    }
    // l1.0 + u1 * t = l2.0 + u2 * s
    let (wx, wy) = (l2.0.x - l1.0.x, l2.0.y - l1.0.y);
    let t = (wx * u2.1 - wy * u2.0) / det;
    let v = Point { x: l1.0.x + u1.0 * t, y: l1.0.y + u1.1 * t };
    let along = |u: (f64, f64), pick: Point| (pick.x - v.x) * u.0 + (pick.y - v.y) * u.1;
    let (t1, t2) = (along(u1, pick1), along(u2, pick2));
    if t1.abs() < 1e-9 || t2.abs() < 1e-9 {
        return Err("Click away from the corner");
    }
    let p1 = Point { x: v.x + u1.0 * t1, y: v.y + u1.1 * t1 };
    let p2 = Point { x: v.x + u2.0 * t2, y: v.y + u2.1 * t2 };
    if hyp(v, q) < 1e-9 {
        return Err("Pick the arc position away from the corner");
    }
    Ok(ElementData::Dim2 { kind: DimKind::Angular, p: [v, p1, p2, q] })
}

impl Engine {
    /// วงกลม/ส่วนโค้งที่จุดนี้: (ศูนย์กลาง, รัศมี)
    pub fn round_at(&self, wx: f64, wy: f64) -> Option<(Point, f64)> {
        let i = self.index_of(self.pick_at(wx, wy)?)?;
        match &self.history[i].data {
            ElementData::Circle { center, radius } | ElementData::Arc { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        }
    }

    /// เส้นตรง (Line) ที่จุดนี้: (ปลายเส้น 2 จุด)
    pub fn straight_at(&self, wx: f64, wy: f64) -> Option<(Point, Point)> {
        let i = self.index_of(self.pick_at(wx, wy)?)?;
        match &self.history[i].data {
            ElementData::Line { start, end } => Some((*start, *end)),
            _ => None,
        }
    }
}

impl Engine {
    /// ตั้งสไตล์ dimension ของทั้งแบบ (Undo ได้); ค่าไม่ถูกต้องถูกปรับให้อยู่ในช่วงใช้ได้
    pub fn set_dim_style(&mut self, mut s: DimStyle) -> bool {
        let fix = |v: f64, d: f64| if v.is_finite() && v > 0.0 { v } else { d };
        s.arrow_size = fix(s.arrow_size, 2.5);
        s.text_height = fix(s.text_height, 3.5);
        if s == self.dim_style {
            return false;
        }
        self.checkpoint();
        self.dim_style = s;
        true
    }
}
