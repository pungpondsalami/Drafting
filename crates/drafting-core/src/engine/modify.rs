//! อัลกอริทึมแก้ไขรูปทรง: offset, trim, extend, break, fillet/chamfer
use super::*;

/// ผลคำนวณ Fillet / Chamfer (ยังไม่แก้ข้อมูล)
pub(super) struct CornerPlan {
    pub(super) info: CornerInfo,
    pub(super) i1: usize,
    pub(super) i2: usize,
    pub(super) t1: Point,
    pub(super) t2: Point,
    pub(super) extra: Option<ElementData>,
}

/// ผลของ Fillet / Chamfer ที่ใช้เล่นแอนิเมชัน "มุมยุบ"
#[derive(Debug, Clone)]
pub struct CornerInfo {
    pub ids: Vec<u64>, // เส้นสองเส้น + วัตถุใหม่ (ส่วนโค้ง/เส้นตัดมุม) ถ้ามี
    pub x: Point,      // จุดตัดของเส้นสองเส้น
    pub u1: (f64, f64),
    pub u2: (f64, f64),
    pub e1: Point, // ปลายที่เก็บไว้ของแต่ละเส้น
    pub e2: Point,
    pub ang: f64,
    pub v: f64,
    pub chamfer: bool,
    pub tdist: f64,
}

impl CornerInfo {
    /// ภาพมุมตอนยุบไปแล้ว e (0 = มุมแหลมเดิม, 1 = ผลลัพธ์จริง)
    pub fn ghost(&self, e: f64) -> Vec<ElementData> {
        let td = self.tdist * e;
        let x = self.x;
        let t1 = Point { x: x.x + self.u1.0 * td, y: x.y + self.u1.1 * td };
        let t2 = Point { x: x.x + self.u2.0 * td, y: x.y + self.u2.1 * td };
        let mut out = vec![
            ElementData::Line { start: t1, end: self.e1 },
            ElementData::Line { start: t2, end: self.e2 },
        ];
        if self.chamfer {
            if td > 1e-12 {
                out.push(ElementData::Line { start: t1, end: t2 });
            }
        } else {
            let v = self.v * e;
            if v > 1e-9 {
                let bis = (self.u1.0 + self.u2.0, self.u1.1 + self.u2.1);
                let bl = bis.0.hypot(bis.1);
                let cdist = v / (self.ang / 2.0).sin();
                let c = Point { x: x.x + bis.0 / bl * cdist, y: x.y + bis.1 / bl * cdist };
                let aa = (t1.y - c.y).atan2(t1.x - c.x);
                let ab = (t2.y - c.y).atan2(t2.x - c.x);
                let pi = std::f64::consts::PI;
                let dd = (ab - aa + pi).rem_euclid(TAU) - pi;
                let (s, span) = if dd >= 0.0 { (aa, dd) } else { (ab, -dd) };
                let s = s.rem_euclid(TAU);
                out.push(ElementData::Arc {
                    center: c,
                    radius: v,
                    start_angle: s,
                    end_angle: s + span,
                });
            }
        }
        out
    }
}

pub(super) fn offset_radius(c: Point, r: f64, side: Point, dist: f64) -> Result<f64, &'static str> {
    let dc = (side.x - c.x).hypot(side.y - c.y);
    let nr = if dc < r { r - dist } else { r + dist };
    if nr <= 1e-9 {
        Err("Distance is larger than the radius")
    } else {
        Ok(nr)
    }
}

pub(super) fn line_line(p1: Point, u1: (f64, f64), p2: Point, u2: (f64, f64)) -> Option<Point> {
    let den = u1.0 * u2.1 - u1.1 * u2.0;
    if den.abs() < 1e-9 {
        return None; // ขนานกัน
    }
    let t = ((p2.x - p1.x) * u2.1 - (p2.y - p1.y) * u2.0) / den;
    Some(Point { x: p1.x + u1.0 * t, y: p1.y + u1.1 * t })
}

pub(super) fn offset_polyline(
    points: &[Point],
    closed: bool,
    side: Point,
    dist: f64,
) -> Result<Vec<Point>, &'static str> {
    // ตัดจุดซ้ำติดกันออกก่อน
    let mut pts: Vec<Point> = Vec::with_capacity(points.len());
    for p in points {
        if pts.last().map_or(true, |l| (l.x - p.x).hypot(l.y - p.y) > 1e-9) {
            pts.push(*p);
        }
    }
    if closed && pts.len() > 1 {
        let (f, l) = (pts[0], pts[pts.len() - 1]);
        if (f.x - l.x).hypot(f.y - l.y) <= 1e-9 {
            pts.pop();
        }
    }
    let n = pts.len();
    if n < 2 || (closed && n < 3) {
        return Err("Polyline is too short to offset");
    }
    let segs = if closed { n } else { n - 1 };

    let dirs: Vec<(f64, f64)> = (0..segs)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let l = (b.x - a.x).hypot(b.y - a.y);
            ((b.x - a.x) / l, (b.y - a.y) / l)
        })
        .collect();

    // ด้านที่เลือก: ดูจากส่วนที่อยู่ใกล้เมาส์ที่สุด
    let mut best = (f64::MAX, 1.0_f64);
    for i in 0..segs {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let d = dist_point_seg(side, a, b);
        if d < best.0 {
            let side_dot = -dirs[i].1 * (side.x - a.x) + dirs[i].0 * (side.y - a.y);
            best = (d, if side_dot >= 0.0 { 1.0 } else { -1.0 });
        }
    }
    let sign = best.1;

    let normal = |i: usize| (-dirs[i].1 * sign * dist, dirs[i].0 * sign * dist);
    let base = |i: usize| {
        let (ox, oy) = normal(i);
        Point { x: pts[i].x + ox, y: pts[i].y + oy }
    };

    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let p = if !closed && k == 0 {
            base(0)
        } else if !closed && k == n - 1 {
            let (ox, oy) = normal(n - 2);
            Point { x: pts[k].x + ox, y: pts[k].y + oy }
        } else {
            let prev = (k + n - 1) % n;
            line_line(base(prev), dirs[prev], base(k), dirs[k]).unwrap_or_else(|| {
                let (ox, oy) = normal(prev);
                Point { x: pts[k].x + ox, y: pts[k].y + oy }
            })
        };
        out.push(p);
    }

    // ถ้าส่วนไหนกลับทิศ แปลว่าระยะใหญ่เกินรูป
    for i in 0..segs {
        let (a, b) = (out[i], out[(i + 1) % n]);
        if (b.x - a.x) * dirs[i].0 + (b.y - a.y) * dirs[i].1 <= 1e-9 {
            return Err("Distance is too large for this shape");
        }
    }
    Ok(out)
}

pub(super) fn offset_data(data: &ElementData, side: Point, dist: f64) -> Result<ElementData, &'static str> {
    match data {
        ElementData::Line { start, end } => {
            let len = (end.x - start.x).hypot(end.y - start.y);
            if len < 1e-9 {
                return Err("Line has zero length");
            }
            let (ux, uy) = ((end.x - start.x) / len, (end.y - start.y) / len);
            let side_dot = -uy * (side.x - start.x) + ux * (side.y - start.y);
            let s = if side_dot >= 0.0 { 1.0 } else { -1.0 };
            let (ox, oy) = (-uy * s * dist, ux * s * dist);
            Ok(ElementData::Line {
                start: Point { x: start.x + ox, y: start.y + oy },
                end: Point { x: end.x + ox, y: end.y + oy },
            })
        }
        ElementData::Circle { center, radius } => Ok(ElementData::Circle {
            center: *center,
            radius: offset_radius(*center, *radius, side, dist)?,
        }),
        ElementData::Arc { center, radius, start_angle, end_angle } => Ok(ElementData::Arc {
            center: *center,
            radius: offset_radius(*center, *radius, side, dist)?,
            start_angle: *start_angle,
            end_angle: *end_angle,
        }),
        ElementData::Polyline { points, closed } => Ok(ElementData::Polyline {
            points: offset_polyline(points, *closed, side, dist)?,
            closed: *closed,
        }),
        ElementData::Dimension { .. } | ElementData::Dim2 { .. } => Err("Dimensions can't be offset"),
        ElementData::Fill { .. } => Err("Filled shapes can't be offset"),
        ElementData::Hatch { .. } => Err("Hatches can't be offset"),
        ElementData::Text { .. } => Err("Text can't be offset"),
        ElementData::Point { .. } => Err("Points can't be offset"),
        ElementData::Spline { .. } => Err("Explode the spline first (XP) to offset it"),
        ElementData::Insert { .. } => Err("Blocks can't be offset (explode first)"),
    }
}

pub(super) const TRIM_EPS: f64 = 1e-9;

pub(super) fn trim_data(
    data: &ElementData,
    click: Point,
    cutters: &[Prim],
) -> Result<(Vec<ElementData>, ElementData), &'static str> {
    pub(super) const NO_EDGE: &str = "No cutting edge crosses this part";
    match data {
        ElementData::Line { start, end } => {
            let (dx, dy) = (end.x - start.x, end.y - start.y);
            let len2 = dx * dx + dy * dy;
            if len2 < 1e-18 {
                return Err("Line has zero length");
            }
            let t_of = |p: Point| ((p.x - start.x) * dx + (p.y - start.y) * dy) / len2;
            let me = Prim::Seg(*start, *end);
            let mut ts: Vec<f64> = cutters
                .iter()
                .flat_map(|c| intersect_prims(&me, c))
                .map(t_of)
                .filter(|t| *t > TRIM_EPS && *t < 1.0 - TRIM_EPS)
                .collect();
            ts.sort_by(f64::total_cmp);
            let tc = t_of(click).clamp(0.0, 1.0);
            let lo = ts.iter().copied().filter(|t| *t < tc).last();
            let hi = ts.iter().copied().find(|t| *t > tc);
            if lo.is_none() && hi.is_none() {
                return Err(NO_EDGE);
            }
            let at = |t: f64| Point { x: start.x + dx * t, y: start.y + dy * t };
            let mut out = Vec::new();
            if let Some(l) = lo {
                out.push(ElementData::Line { start: *start, end: at(l) });
            }
            if let Some(h) = hi {
                out.push(ElementData::Line { start: at(h), end: *end });
            }
            let removed = ElementData::Line { start: at(lo.unwrap_or(0.0)), end: at(hi.unwrap_or(1.0)) };
            Ok((out, removed))
        }
        ElementData::Circle { center, radius } => {
            let me = Prim::Circle { c: *center, r: *radius };
            let ang = |p: Point| (p.y - center.y).atan2(p.x - center.x).rem_euclid(TAU);
            let mut angs: Vec<f64> = cutters
                .iter()
                .flat_map(|c| intersect_prims(&me, c))
                .map(ang)
                .collect();
            angs.sort_by(f64::total_cmp);
            angs.dedup_by(|a, b| (*a - *b).abs() < TRIM_EPS);
            if angs.len() < 2 {
                return Err("A circle needs two cutting edges to be trimmed");
            }
            let ac = ang(click);
            // ช่วงที่ครอบจุดคลิก = (prev, next) ส่วนนี้จะถูกตัดทิ้ง
            let prev = angs.iter().copied().filter(|a| *a <= ac).last().unwrap_or(angs[angs.len() - 1]);
            let next = angs.iter().copied().find(|a| *a > ac).unwrap_or(angs[0]);
            let mut e = prev;
            while e <= next {
                e += TAU;
            }
            let mut re = next;
            while re <= prev {
                re += TAU;
            }
            Ok((
                vec![ElementData::Arc { center: *center, radius: *radius, start_angle: next, end_angle: e }],
                ElementData::Arc { center: *center, radius: *radius, start_angle: prev, end_angle: re },
            ))
        }
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            let span = end_angle - start_angle;
            let me = Prim::Arc { c: *center, r: *radius, s: *start_angle, e: *end_angle };
            let u_of = |p: Point| ((p.y - center.y).atan2(p.x - center.x) - start_angle).rem_euclid(TAU);
            let mut us: Vec<f64> = cutters
                .iter()
                .flat_map(|c| intersect_prims(&me, c))
                .map(u_of)
                .filter(|u| *u > TRIM_EPS && *u < span - TRIM_EPS)
                .collect();
            us.sort_by(f64::total_cmp);
            let mut uc = u_of(click);
            if uc > span {
                uc = if uc - span > TAU - uc { 0.0 } else { span };
            }
            let lo = us.iter().copied().filter(|u| *u < uc).last();
            let hi = us.iter().copied().find(|u| *u > uc);
            if lo.is_none() && hi.is_none() {
                return Err(NO_EDGE);
            }
            let mut out = Vec::new();
            if let Some(l) = lo {
                out.push(ElementData::Arc {
                    center: *center,
                    radius: *radius,
                    start_angle: *start_angle,
                    end_angle: start_angle + l,
                });
            }
            if let Some(h) = hi {
                out.push(ElementData::Arc {
                    center: *center,
                    radius: *radius,
                    start_angle: start_angle + h,
                    end_angle: *end_angle,
                });
            }
            let removed = ElementData::Arc {
                center: *center,
                radius: *radius,
                start_angle: start_angle + lo.unwrap_or(0.0),
                end_angle: start_angle + hi.unwrap_or(span),
            };
            Ok((out, removed))
        }
        ElementData::Polyline { points, closed } => trim_polyline(points, *closed, click, cutters),
        ElementData::Dimension { .. } | ElementData::Dim2 { .. } => Err("Dimensions can't be trimmed"),
        ElementData::Fill { .. } => Err("Filled shapes can't be trimmed"),
        ElementData::Hatch { .. } => Err("Hatches can't be trimmed"),
        ElementData::Text { .. } => Err("Text can't be trimmed"),
        ElementData::Point { .. } => Err("Points can't be trimmed"),
        ElementData::Spline { .. } => Err("Explode the spline first (XP) to trim it"),
        ElementData::Insert { .. } => Err("Blocks can't be trimmed (explode first)"),
    }
}

pub(super) fn extend_data(
    data: &ElementData,
    click: Point,
    cutters: &[Prim],
    reach: f64,
) -> Result<(ElementData, ElementData), &'static str> {
    pub(super) const NO_EDGE: &str = "No boundary found to extend to";
    match data {
        ElementData::Line { start, end } => {
            let (dx, dy) = (end.x - start.x, end.y - start.y);
            let len = dx.hypot(dy);
            if len < 1e-9 {
                return Err("Line has zero length");
            }
            let (ux, uy) = (dx / len, dy / len);
            let t = ((click.x - start.x) * dx + (click.y - start.y) * dy) / (len * len);
            let from_end = t >= 0.5;
            let (origin, dir) = if from_end { (*end, (ux, uy)) } else { (*start, (-ux, -uy)) };
            let ray = Prim::Seg(origin, Point { x: origin.x + dir.0 * reach, y: origin.y + dir.1 * reach });
            let best = cutters
                .iter()
                .flat_map(|c| intersect_prims(&ray, c))
                .map(|p| (p.x - origin.x) * dir.0 + (p.y - origin.y) * dir.1)
                .filter(|d| *d > 1e-7)
                .fold(f64::MAX, f64::min);
            if best == f64::MAX {
                return Err(NO_EDGE);
            }
            let np = Point { x: origin.x + dir.0 * best, y: origin.y + dir.1 * best };
            let added = ElementData::Line { start: origin, end: np };
            Ok((
                if from_end {
                    ElementData::Line { start: *start, end: np }
                } else {
                    ElementData::Line { start: np, end: *end }
                },
                added,
            ))
        }
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            let span = end_angle - start_angle;
            let gap = TAU - span;
            if gap < TRIM_EPS {
                return Err("Arc is already a full circle");
            }
            let ang = |p: Point| (p.y - center.y).atan2(p.x - center.x);
            let uc = (ang(click) - start_angle).rem_euclid(TAU);
            let from_end = if uc <= span { uc >= span / 2.0 } else { uc - span <= TAU - uc };
            let me = Prim::Circle { c: *center, r: *radius };
            let best = cutters
                .iter()
                .flat_map(|c| intersect_prims(&me, c))
                .map(|p| {
                    let a = ang(p);
                    if from_end { (a - end_angle).rem_euclid(TAU) } else { (start_angle - a).rem_euclid(TAU) }
                })
                .filter(|d| *d > TRIM_EPS && *d < gap - TRIM_EPS)
                .fold(f64::MAX, f64::min);
            if best == f64::MAX {
                return Err(NO_EDGE);
            }
            let (c, r) = (*center, *radius);
            Ok(if from_end {
                (
                    ElementData::Arc { center: c, radius: r, start_angle: *start_angle, end_angle: end_angle + best },
                    ElementData::Arc { center: c, radius: r, start_angle: *end_angle, end_angle: end_angle + best },
                )
            } else {
                (
                    ElementData::Arc { center: c, radius: r, start_angle: start_angle - best, end_angle: *end_angle },
                    ElementData::Arc { center: c, radius: r, start_angle: start_angle - best, end_angle: *start_angle },
                )
            })
        }
        ElementData::Circle { .. } => Err("Circles can't be extended"),
        ElementData::Polyline { points, closed } => extend_polyline(points, *closed, click, cutters, reach),
        ElementData::Dimension { .. } | ElementData::Dim2 { .. } => Err("Dimensions can't be extended"),
        ElementData::Fill { .. } => Err("Filled shapes can't be extended"),
        ElementData::Hatch { .. } => Err("Hatches can't be extended"),
        ElementData::Text { .. } => Err("Text can't be extended"),
        ElementData::Point { .. } => Err("Points can't be extended"),
        ElementData::Spline { .. } => Err("Explode the spline first (XP) to extend it"),
        ElementData::Insert { .. } => Err("Blocks can't be extended (explode first)"),
    }
}

pub(super) fn merge_opt(a: Option<BoundingBox>, b: Option<BoundingBox>) -> Option<BoundingBox> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.merge(&b)),
        (a, b) => a.or(b),
    }
}

pub(super) fn extend_area(data: &ElementData, reach: f64) -> Option<BoundingBox> {
    let ray = |o: Point, from: Point| -> Option<BoundingBox> {
        let (dx, dy) = (o.x - from.x, o.y - from.y);
        let l = dx.hypot(dy);
        if l < 1e-12 {
            return None;
        }
        Some(BoundingBox::from_points(
            o.x,
            o.y,
            o.x + dx / l * reach,
            o.y + dy / l * reach,
        ))
    };
    match data {
        ElementData::Line { start, end } => merge_opt(ray(*end, *start), ray(*start, *end)),
        ElementData::Polyline { points, closed: false } if points.len() >= 2 => {
            let n = points.len();
            merge_opt(ray(points[n - 1], points[n - 2]), ray(points[0], points[1]))
        }
        ElementData::Arc { center, radius, .. } => Some(BoundingBox {
            min_x: center.x - radius,
            min_y: center.y - radius,
            max_x: center.x + radius,
            max_y: center.y + radius,
        }),
        _ => None,
    }
}

// ---------------- Polyline ----------------

pub(super) fn poly_segs(n: usize, closed: bool) -> usize {
    if closed { n } else { n.saturating_sub(1) }
}

/// จุดบน polyline ที่พารามิเตอร์ s (จำนวนเต็ม = ลำดับ vertex, ทศนิยม = สัดส่วนบน segment)
pub(super) fn poly_point_at(pts: &[Point], closed: bool, s: f64) -> Point {
    let n = pts.len();
    let segs = poly_segs(n, closed);
    let mut s = s;
    if closed && s >= segs as f64 {
        s -= segs as f64;
    }
    let i = (s.floor().max(0.0) as usize).min(segs - 1);
    let t = s - i as f64;
    let (a, b) = (pts[i], pts[(i + 1) % n]);
    Point { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t }
}

/// ท่อนของ polyline จากพารามิเตอร์ sa ถึง sb (sb > sa, closed อนุญาตให้ sb เกินรอบได้)
pub(super) fn poly_sub(pts: &[Point], closed: bool, sa: f64, sb: f64) -> Vec<Point> {
    let n = pts.len();
    let mut out = vec![poly_point_at(pts, closed, sa)];
    let mut m = sa.floor() as i64 + 1;
    while (m as f64) < sb - 1e-9 {
        if (m as f64) > sa + 1e-9 {
            out.push(pts[(m as usize) % n]);
        }
        m += 1;
    }
    out.push(poly_point_at(pts, closed, sb));
    out.dedup_by(|a, b| (a.x - b.x).hypot(a.y - b.y) < 1e-9);
    out
}

/// พารามิเตอร์ของจุดบน polyline ที่ใกล้จุดคลิกที่สุด
pub(super) fn poly_click_param(pts: &[Point], closed: bool, click: Point) -> f64 {
    let n = pts.len();
    let mut best = (f64::MAX, 0.0);
    for i in 0..poly_segs(n, closed) {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len2 = dx * dx + dy * dy;
        let t = if len2 < 1e-18 {
            0.0
        } else {
            (((click.x - a.x) * dx + (click.y - a.y) * dy) / len2).clamp(0.0, 1.0)
        };
        let d = (click.x - (a.x + dx * t)).hypot(click.y - (a.y + dy * t));
        if d < best.0 {
            best = (d, i as f64 + t);
        }
    }
    best.1
}

/// พารามิเตอร์ของทุกจุดที่ cutters ตัด polyline (เรียงและตัดซ้ำแล้ว)
pub(super) fn poly_cuts(pts: &[Point], closed: bool, cutters: &[Prim]) -> Vec<f64> {
    let n = pts.len();
    let mut cuts = Vec::new();
    for i in 0..poly_segs(n, closed) {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len2 = dx * dx + dy * dy;
        if len2 < 1e-18 {
            continue;
        }
        let me = Prim::Seg(a, b);
        for c in cutters {
            for p in intersect_prims(&me, c) {
                let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0);
                cuts.push(i as f64 + t);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    cuts
}

pub(super) fn trim_polyline(
    pts: &[Point],
    closed: bool,
    click: Point,
    cutters: &[Prim],
) -> Result<(Vec<ElementData>, ElementData), &'static str> {
    let n = pts.len();
    if n < 2 || (closed && n < 3) {
        return Err("Polyline is too short to trim");
    }
    let segs = poly_segs(n, closed) as f64;
    let mut cuts = poly_cuts(pts, closed, cutters);
    let sc = poly_click_param(pts, closed, click);
    let mk = |v: Vec<Point>| ElementData::Polyline { points: v, closed: false };

    if !closed {
        cuts.retain(|s| *s > TRIM_EPS && *s < segs - TRIM_EPS);
        let lo = cuts.iter().copied().filter(|s| *s < sc).last();
        let hi = cuts.iter().copied().find(|s| *s > sc);
        if lo.is_none() && hi.is_none() {
            return Err("No cutting edge crosses this part");
        }
        let mut out = Vec::new();
        if let Some(l) = lo {
            let v = poly_sub(pts, false, 0.0, l);
            if v.len() >= 2 {
                out.push(mk(v));
            }
        }
        if let Some(h) = hi {
            let v = poly_sub(pts, false, h, segs);
            if v.len() >= 2 {
                out.push(mk(v));
            }
        }
        let removed = mk(poly_sub(pts, false, lo.unwrap_or(0.0), hi.unwrap_or(segs)));
        Ok((out, removed))
    } else {
        // จุดตัดที่ s≈0 กับ s≈segs คือจุดเดียวกัน
        if cuts.len() >= 2 && cuts[0] < TRIM_EPS && segs - cuts[cuts.len() - 1] < TRIM_EPS {
            cuts.pop();
        }
        if cuts.len() < 2 {
            return Err("A closed polyline needs two cutting edges to be trimmed");
        }
        let prev = cuts.iter().copied().filter(|s| *s <= sc).last().unwrap_or(cuts[cuts.len() - 1]);
        let next = cuts.iter().copied().find(|s| *s > sc).unwrap_or(cuts[0]);
        let mut e = prev;
        while e <= next {
            e += segs;
        }
        let mut re = next;
        while re <= prev {
            re += segs;
        }
        let kept = poly_sub(pts, true, next, e);
        let removed = poly_sub(pts, true, prev, re);
        Ok((vec![mk(kept)], mk(removed)))
    }
}

pub(super) fn extend_polyline(
    pts: &[Point],
    closed: bool,
    click: Point,
    cutters: &[Prim],
    reach: f64,
) -> Result<(ElementData, ElementData), &'static str> {
    if closed {
        return Err("Closed polylines can't be extended");
    }
    let n = pts.len();
    if n < 2 {
        return Err("Polyline is too short to extend");
    }
    let (d0, d1) = (
        (click.x - pts[0].x).hypot(click.y - pts[0].y),
        (click.x - pts[n - 1].x).hypot(click.y - pts[n - 1].y),
    );
    let from_end = d1 <= d0;
    let (origin, prev) = if from_end { (pts[n - 1], pts[n - 2]) } else { (pts[0], pts[1]) };
    let (dx, dy) = (origin.x - prev.x, origin.y - prev.y);
    let len = dx.hypot(dy);
    if len < 1e-12 {
        return Err("End segment has zero length");
    }
    let dir = (dx / len, dy / len);
    let ray = Prim::Seg(origin, Point { x: origin.x + dir.0 * reach, y: origin.y + dir.1 * reach });
    let best = cutters
        .iter()
        .flat_map(|c| intersect_prims(&ray, c))
        .map(|p| (p.x - origin.x) * dir.0 + (p.y - origin.y) * dir.1)
        .filter(|d| *d > 1e-7)
        .fold(f64::MAX, f64::min);
    if best == f64::MAX {
        return Err("No boundary found to extend to");
    }
    let np = Point { x: origin.x + dir.0 * best, y: origin.y + dir.1 * best };
    let mut new_pts = pts.to_vec();
    if from_end {
        new_pts[n - 1] = np;
    } else {
        new_pts[0] = np;
    }
    Ok((
        ElementData::Polyline { points: new_pts, closed: false },
        ElementData::Line { start: origin, end: np },
    ))
}

/// ชิ้นที่เหลือหลังตัดช่วง p1 → p2 ออก (Break)
pub(super) fn break_data(data: &ElementData, p1: Point, p2: Point) -> Result<Vec<ElementData>, &'static str> {
    pub(super) const SAME: &str = "Pick two different points";
    match data {
        ElementData::Line { start, end } => {
            let (dx, dy) = (end.x - start.x, end.y - start.y);
            let len2 = dx * dx + dy * dy;
            if len2 < 1e-18 {
                return Err("Line has zero length");
            }
            let t = |p: Point| (((p.x - start.x) * dx + (p.y - start.y) * dy) / len2).clamp(0.0, 1.0);
            let (mut a, mut b) = (t(p1), t(p2));
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            if b - a < TRIM_EPS {
                return Err(SAME);
            }
            let at = |t: f64| Point { x: start.x + dx * t, y: start.y + dy * t };
            let mut out = Vec::new();
            if a > TRIM_EPS {
                out.push(ElementData::Line { start: *start, end: at(a) });
            }
            if b < 1.0 - TRIM_EPS {
                out.push(ElementData::Line { start: at(b), end: *end });
            }
            Ok(out)
        }
        ElementData::Circle { center, radius } => {
            let ang = |p: Point| (p.y - center.y).atan2(p.x - center.x).rem_euclid(TAU);
            let (a1, a2) = (ang(p1), ang(p2));
            if (a1 - a2).abs() < TRIM_EPS {
                return Err(SAME);
            }
            // ตัดทวนเข็มจาก a1 ไป a2 → เหลือส่วนโค้งจาก a2 ไป a1
            let mut end = a1;
            while end <= a2 {
                end += TAU;
            }
            Ok(vec![ElementData::Arc { center: *center, radius: *radius, start_angle: a2, end_angle: end }])
        }
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            let span = end_angle - start_angle;
            let u_of = |p: Point| {
                let u = ((p.y - center.y).atan2(p.x - center.x) - start_angle).rem_euclid(TAU);
                if u > span {
                    if u - span > TAU - u { 0.0 } else { span }
                } else {
                    u
                }
            };
            let (mut a, mut b) = (u_of(p1), u_of(p2));
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            if b - a < TRIM_EPS {
                return Err(SAME);
            }
            let mut out = Vec::new();
            if a > TRIM_EPS {
                out.push(ElementData::Arc {
                    center: *center,
                    radius: *radius,
                    start_angle: *start_angle,
                    end_angle: start_angle + a,
                });
            }
            if b < span - TRIM_EPS {
                out.push(ElementData::Arc {
                    center: *center,
                    radius: *radius,
                    start_angle: start_angle + b,
                    end_angle: *end_angle,
                });
            }
            Ok(out)
        }
        ElementData::Polyline { points, closed } => {
            let n = points.len();
            if n < 2 || (*closed && n < 3) {
                return Err("Polyline is too short to break");
            }
            let segs = poly_segs(n, *closed) as f64;
            let (mut s1, mut s2) = (
                poly_click_param(points, *closed, p1),
                poly_click_param(points, *closed, p2),
            );
            let mk = |v: Vec<Point>| ElementData::Polyline { points: v, closed: false };
            if !*closed {
                if s1 > s2 {
                    std::mem::swap(&mut s1, &mut s2);
                }
                if s2 - s1 < TRIM_EPS {
                    return Err(SAME);
                }
                let mut out = Vec::new();
                if s1 > TRIM_EPS {
                    let v = poly_sub(points, false, 0.0, s1);
                    if v.len() >= 2 {
                        out.push(mk(v));
                    }
                }
                if s2 < segs - TRIM_EPS {
                    let v = poly_sub(points, false, s2, segs);
                    if v.len() >= 2 {
                        out.push(mk(v));
                    }
                }
                Ok(out)
            } else {
                if (s1 - s2).abs() < TRIM_EPS {
                    return Err(SAME);
                }
                // ตัดช่วงจาก s1 ไป s2 ตามทิศของ polyline → เหลือจาก s2 วนไปถึง s1
                if s2 < s1 {
                    s2 += segs;
                }
                let v = poly_sub(points, true, s2, s1 + segs);
                if v.len() < 2 {
                    return Err(SAME);
                }
                Ok(vec![mk(v)])
            }
        }
        _ => Err("Break works on lines, circles, arcs and polylines"),
    }
}

// ---------------- Osnap: Perpendicular / Tangent / Nearest ----------------
