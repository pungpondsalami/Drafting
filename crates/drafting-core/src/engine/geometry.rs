//! เรขาคณิตพื้นฐาน: จุดตัด, ระยะ, ส่วนโค้ง, พื้นที่
use super::*;

/// ตัดเส้นให้เหลือเฉพาะส่วนในกรอบ (Liang–Barsky) None = ไม่ตัดกรอบเลย
pub(super) fn clip_line(
    (x1, y1): (f64, f64),
    (x2, y2): (f64, f64),
    (rx0, ry0, rx1, ry1): (f64, f64, f64, f64),
) -> Option<((f64, f64), (f64, f64))> {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [
        (-dx, x1 - rx0.min(rx1)),
        (dx, rx0.max(rx1) - x1),
        (-dy, y1 - ry0.min(ry1)),
        (dy, ry0.max(ry1) - y1),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                t0 = t0.max(r);
            } else {
                if r < t0 {
                    return None;
                }
                t1 = t1.min(r);
            }
        }
    }
    Some(((x1 + dx * t0, y1 + dy * t0), (x1 + dx * t1, y1 + dy * t1)))
}

pub(super) fn seg_seg(a1: Point, a2: Point, b1: Point, b2: Point) -> Option<Point> {
    let (dx1, dy1) = (a2.x - a1.x, a2.y - a1.y);
    let (dx2, dy2) = (b2.x - b1.x, b2.y - b1.y);
    let denom = dx1 * dy2 - dy1 * dx2;
    if denom.abs() < 1e-12 {
        return None; // ขนานกัน
    }
    let (ex, ey) = (b1.x - a1.x, b1.y - a1.y);
    let t = (ex * dy2 - ey * dx2) / denom;
    let u = (ex * dy1 - ey * dx1) / denom;
    let range = -1e-9..=1.0 + 1e-9;
    if range.contains(&t) && range.contains(&u) {
        Some(Point { x: a1.x + dx1 * t, y: a1.y + dy1 * t })
    } else {
        None
    }
}

pub(super) fn seg_circle(a1: Point, a2: Point, c: Point, r: f64) -> Vec<Point> {
    let (dx, dy) = (a2.x - a1.x, a2.y - a1.y);
    let (fx, fy) = (a1.x - c.x, a1.y - c.y);
    let a = dx * dx + dy * dy;
    if a < 1e-12 {
        return vec![];
    }
    let b = 2.0 * (fx * dx + fy * dy);
    let cc = fx * fx + fy * fy - r * r;
    let disc = b * b - 4.0 * a * cc;
    if disc < 0.0 {
        return vec![];
    }
    let sq = disc.sqrt();
    let range = -1e-9..=1.0 + 1e-9;
    let mut out = Vec::new();
    for t in [(-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a)] {
        if range.contains(&t) {
            out.push(Point { x: a1.x + dx * t, y: a1.y + dy * t });
        }
    }
    out
}

pub(super) fn circle_circle(c1: Point, r1: f64, c2: Point, r2: f64) -> Vec<Point> {
    let (dx, dy) = (c2.x - c1.x, c2.y - c1.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 1e-9 || d > r1 + r2 || d < (r1 - r2).abs() {
        return vec![];
    }
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let (mx, my) = (c1.x + a * dx / d, c1.y + a * dy / d);
    vec![
        Point { x: mx - h * dy / d, y: my + h * dx / d },
        Point { x: mx + h * dy / d, y: my - h * dx / d },
    ]
}

pub(super) fn intersect_elements(a: &ElementData, b: &ElementData) -> Vec<Point> {
    use ElementData::*;
    match (a, b) {
        (Line { start: a1, end: a2 }, Line { start: b1, end: b2 }) => {
            seg_seg(*a1, *a2, *b1, *b2).into_iter().collect()
        }
        (Line { start, end }, Circle { center, radius })
        | (Circle { center, radius }, Line { start, end }) => {
            seg_circle(*start, *end, *center, *radius)
        }
        (Circle { center: c1, radius: r1 }, Circle { center: c2, radius: r2 }) => {
            circle_circle(*c1, *r1, *c2, *r2)
        }
        _ => vec![],
    }
}

pub fn angle_in_range(a: f64, start: f64, end: f64) -> bool {
    (a - start).rem_euclid(TAU) <= (end - start) + 1e-9
}

pub fn arc_point(c: Point, r: f64, a: f64) -> Point {
    Point { x: c.x + r * a.cos(), y: c.y + r * a.sin() }
}

pub fn arc_from_three_points(p1: Point, p2: Point, p3: Point) -> Option<(Point, f64, f64, f64)> {
    let d = 2.0 * (p1.x * (p2.y - p3.y) + p2.x * (p3.y - p1.y) + p3.x * (p1.y - p2.y));
    if d.abs() < 1e-9 {
        return None; // สามจุดอยู่ในแนวเส้นตรง
    }
    let (s1, s2, s3) = (
        p1.x * p1.x + p1.y * p1.y,
        p2.x * p2.x + p2.y * p2.y,
        p3.x * p3.x + p3.y * p3.y,
    );
    let ux = (s1 * (p2.y - p3.y) + s2 * (p3.y - p1.y) + s3 * (p1.y - p2.y)) / d;
    let uy = (s1 * (p3.x - p2.x) + s2 * (p1.x - p3.x) + s3 * (p2.x - p1.x)) / d;
    let center = Point { x: ux, y: uy };
    let radius = (p1.x - ux).hypot(p1.y - uy);
    let ang = |p: Point| (p.y - uy).atan2(p.x - ux);

    let ccw = (p2.x - p1.x) * (p3.y - p2.y) - (p2.y - p1.y) * (p3.x - p2.x) > 0.0;
    let (start, mut end) = if ccw { (ang(p1), ang(p3)) } else { (ang(p3), ang(p1)) };
    while end <= start {
        end += TAU;
    }
    Some((center, radius, start, end))
}

pub(super) fn arc_bounds(c: Point, r: f64, s: f64, e: f64) -> BoundingBox {
    let mut pts = vec![arc_point(c, r, s), arc_point(c, r, e)];
    for k in 0..4 {
        let a = k as f64 * FRAC_PI_2;
        if angle_in_range(a, s, e) {
            pts.push(arc_point(c, r, a));
        }
    }
    let mut b = BoundingBox { min_x: f64::MAX, min_y: f64::MAX, max_x: f64::MIN, max_y: f64::MIN };
    for p in pts {
        b.min_x = b.min_x.min(p.x);
        b.min_y = b.min_y.min(p.y);
        b.max_x = b.max_x.max(p.x);
        b.max_y = b.max_y.max(p.y);
    }
    b
}

pub(super) enum Prim {
    Seg(Point, Point),
    Circle { c: Point, r: f64 },
    Arc { c: Point, r: f64, s: f64, e: f64 },
}

pub(super) fn prims(d: &ElementData) -> Vec<Prim> {
    match d {
        ElementData::Line { start, end } => vec![Prim::Seg(*start, *end)],
        ElementData::Circle { center, radius } => vec![Prim::Circle { c: *center, r: *radius }],
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            vec![Prim::Arc { c: *center, r: *radius, s: *start_angle, e: *end_angle }]
        }
        ElementData::Polyline { points, closed } => {
            let n = points.len();
            let segs = if *closed { n } else { n.saturating_sub(1) };
            (0..segs).map(|i| Prim::Seg(points[i], points[(i + 1) % n])).collect()
        }
        ElementData::Dimension { .. } | ElementData::Fill { .. } | ElementData::Hatch { .. } | ElementData::Text { .. } => vec![],
    }
}

pub(super) fn on_arc(p: Point, c: Point, s: f64, e: f64) -> bool {
    angle_in_range((p.y - c.y).atan2(p.x - c.x), s, e)
}

pub(super) fn intersect_prims(a: &Prim, b: &Prim) -> Vec<Point> {
    use Prim::*;
    match (a, b) {
        (Seg(a1, a2), Seg(b1, b2)) => seg_seg(*a1, *a2, *b1, *b2).into_iter().collect(),
        (Seg(a1, a2), Circle { c, r }) | (Circle { c, r }, Seg(a1, a2)) => {
            seg_circle(*a1, *a2, *c, *r)
        }
        (Seg(a1, a2), Arc { c, r, s, e }) | (Arc { c, r, s, e }, Seg(a1, a2)) => {
            seg_circle(*a1, *a2, *c, *r)
                .into_iter()
                .filter(|p| on_arc(*p, *c, *s, *e))
                .collect()
        }
        (Circle { c: c1, r: r1 }, Circle { c: c2, r: r2 }) => circle_circle(*c1, *r1, *c2, *r2),
        (Circle { c: c1, r: r1 }, Arc { c: c2, r: r2, s, e })
        | (Arc { c: c2, r: r2, s, e }, Circle { c: c1, r: r1 }) => {
            circle_circle(*c1, *r1, *c2, *r2)
                .into_iter()
                .filter(|p| on_arc(*p, *c2, *s, *e))
                .collect()
        }
        (Arc { c: c1, r: r1, s: s1, e: e1 }, Arc { c: c2, r: r2, s: s2, e: e2 }) => {
            circle_circle(*c1, *r1, *c2, *r2)
                .into_iter()
                .filter(|p| on_arc(*p, *c1, *s1, *e1) && on_arc(*p, *c2, *s2, *e2))
                .collect()
        }
    }
}

pub(super) fn dist_point_seg(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 < 1e-18 {
        0.0
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0)
    };
    (p.x - (a.x + t * dx)).hypot(p.y - (a.y + t * dy))
}

pub(super) fn seg_hits_rect(a: Point, b: Point, r: &BoundingBox) -> bool {
    let inside =
        |p: Point| p.x >= r.min_x && p.x <= r.max_x && p.y >= r.min_y && p.y <= r.max_y;
    if inside(a) || inside(b) {
        return true;
    }
    let c = [
        Point { x: r.min_x, y: r.min_y },
        Point { x: r.max_x, y: r.min_y },
        Point { x: r.max_x, y: r.max_y },
        Point { x: r.min_x, y: r.max_y },
    ];
    (0..4).any(|i| seg_seg(a, b, c[i], c[(i + 1) % 4]).is_some())
}

pub(super) fn dimension_segments(start: Point, end: Point, offset: f64) -> Vec<(Point, Point)> {
    match linear_dimension_geometry(start, end, offset) {
        Some(g) => vec![(g.start, g.dim_from), (g.end, g.dim_to), (g.dim_from, g.dim_to)],
        None => vec![(start, end)],
    }
}

pub(super) fn dist_to_loop(p: Point, l: &[Point]) -> f64 {
    let n = l.len();
    match n {
        0 => f64::MAX,
        1 => (p.x - l[0].x).hypot(p.y - l[0].y),
        _ => (0..n)
            .map(|i| dist_point_seg(p, l[i], l[(i + 1) % n]))
            .fold(f64::MAX, f64::min),
    }
}

/// even-odd: จุดอยู่ข้างในถ้าตัดขอบเป็นจำนวนคี่
pub(super) fn point_in_loops(p: Point, loops: &[Vec<Point>]) -> bool {
    let mut inside = false;
    for l in loops {
        let n = l.len();
        if n < 3 {
            continue;
        }
        let mut j = n - 1;
        for i in 0..n {
            let (a, b) = (l[i], l[j]);
            if (a.y > p.y) != (b.y > p.y)
                && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
            {
                inside = !inside;
            }
            j = i;
        }
    }
    inside
}

/// ตีนเส้นตั้งฉากจากจุด f ลงบนส่วนของเส้นตรง a→b (เฉพาะที่ตกบนส่วนนั้น)
pub(super) fn foot_on_seg(f: Point, a: Point, b: Point) -> Option<Point> {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-18 {
        return None;
    }
    let t = ((f.x - a.x) * dx + (f.y - a.y) * dy) / l2;
    if !(-1e-9..=1.0 + 1e-9).contains(&t) {
        return None;
    }
    Some(Point { x: a.x + dx * t, y: a.y + dy * t })
}

/// จุดบนวงกลมที่เส้นรัศมีผ่านจุด f (ตั้งฉากกับวงกลม): ใกล้สุดและไกลสุด
pub(super) fn circle_perp(f: Point, c: Point, r: f64) -> Vec<Point> {
    let (vx, vy) = (f.x - c.x, f.y - c.y);
    let l = vx.hypot(vy);
    if l < 1e-9 {
        return vec![];
    }
    let (ux, uy) = (vx / l, vy / l);
    vec![
        Point { x: c.x + ux * r, y: c.y + uy * r },
        Point { x: c.x - ux * r, y: c.y - uy * r },
    ]
}

/// จุดสัมผัสของเส้นสัมผัสวงกลมที่ลากจากจุด f (ว่างถ้า f อยู่ในหรือบนวงกลม)
pub(super) fn circle_tangent(f: Point, c: Point, r: f64) -> Vec<Point> {
    let (vx, vy) = (f.x - c.x, f.y - c.y);
    let l = vx.hypot(vy);
    if r <= 0.0 || l <= r + 1e-9 {
        return vec![];
    }
    let th = vy.atan2(vx);
    let al = (r / l).acos();
    [th + al, th - al]
        .iter()
        .map(|a| Point { x: c.x + r * a.cos(), y: c.y + r * a.sin() })
        .collect()
}

/// จุดบนเส้นที่ใกล้จุด p ที่สุด
pub(super) fn nearest_on_prim(p: Point, prim: &Prim) -> Option<Point> {
    match prim {
        Prim::Seg(a, b) => {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l2 = dx * dx + dy * dy;
            let t = if l2 < 1e-18 {
                0.0
            } else {
                (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0)
            };
            Some(Point { x: a.x + dx * t, y: a.y + dy * t })
        }
        Prim::Circle { c, r } => {
            let (vx, vy) = (p.x - c.x, p.y - c.y);
            let l = vx.hypot(vy);
            if l < 1e-12 {
                None
            } else {
                Some(Point { x: c.x + vx / l * r, y: c.y + vy / l * r })
            }
        }
        Prim::Arc { c, r, s, e } => {
            let (vx, vy) = (p.x - c.x, p.y - c.y);
            let l = vx.hypot(vy);
            if l > 1e-12 && on_arc(p, *c, *s, *e) {
                Some(Point { x: c.x + vx / l * r, y: c.y + vy / l * r })
            } else {
                let (ps, pe) = (arc_point(*c, *r, *s), arc_point(*c, *r, *e));
                if (p.x - ps.x).hypot(p.y - ps.y) <= (p.x - pe.x).hypot(p.y - pe.y) {
                    Some(ps)
                } else {
                    Some(pe)
                }
            }
        }
    }
}

/// พื้นที่ของ loop (shoelace, มีเครื่องหมายตามทิศ)
pub(super) fn loop_area_signed(pts: &[Point]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 0.0;
    }
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        s += a.x * b.y - b.x * a.y;
    }
    s / 2.0
}

/// ความยาวเส้นรอบ/ความยาวของ polyline
pub(super) fn loop_len(pts: &[Point], closed: bool) -> f64 {
    let n = pts.len();
    let segs = if closed { n } else { n.saturating_sub(1) };
    (0..segs)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            (b.x - a.x).hypot(b.y - a.y)
        })
        .sum()
}

/// พื้นที่ / เส้นรอบรูป / ชนิด ของวัตถุปิด (None = ไม่ใช่วัตถุปิด)
pub(super) fn closed_area(data: &ElementData) -> Option<(f64, f64, &'static str)> {
    match data {
        ElementData::Circle { radius, .. } => {
            Some((std::f64::consts::PI * radius * radius, TAU * radius, "Circle"))
        }
        ElementData::Polyline { points, closed: true } if points.len() >= 3 => {
            Some((loop_area_signed(points).abs(), loop_len(points, true), "Polyline"))
        }
        ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } if !loops.is_empty() => {
            // loop แรก = ขอบนอก ที่เหลือ = รู
            let outer = loop_area_signed(&loops[0]).abs();
            let holes: f64 = loops[1..].iter().map(|l| loop_area_signed(l).abs()).sum();
            let perim: f64 = loops.iter().map(|l| loop_len(l, true)).sum();
            Some(((outer - holes).max(0.0), perim, "Hatch"))
        }
        _ => None,
    }
}

// ---------------- Diagnostics ----------------

pub(super) fn prim_distance(p: Point, prim: &Prim) -> f64 {
    match prim {
        Prim::Seg(a, b) => dist_point_seg(p, *a, *b),
        Prim::Circle { c, r } => ((p.x - c.x).hypot(p.y - c.y) - r).abs(),
        Prim::Arc { c, r, s, e } => {
            let a = (p.y - c.y).atan2(p.x - c.x);
            if angle_in_range(a, *s, *e) {
                ((p.x - c.x).hypot(p.y - c.y) - r).abs()
            } else {
                let (ps, pe) = (arc_point(*c, *r, *s), arc_point(*c, *r, *e));
                (p.x - ps.x).hypot(p.y - ps.y).min((p.x - pe.x).hypot(p.y - pe.y))
            }
        }
    }
}

pub(super) fn sample_target(data: &ElementData) -> Vec<Point> {
    match data {
        ElementData::Line { start, end } => (0..=20)
            .map(|i| {
                let t = i as f64 / 20.0;
                Point { x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t }
            })
            .collect(),
        ElementData::Circle { center, radius } => (0..128)
            .map(|i| arc_point(*center, *radius, TAU * i as f64 / 128.0))
            .collect(),
        ElementData::Arc { center, radius, start_angle, end_angle } => (0..=64)
            .map(|i| arc_point(*center, *radius, start_angle + (end_angle - start_angle) * i as f64 / 64.0))
            .collect(),
        ElementData::Polyline { points, .. } => points.clone(),
        ElementData::Dimension { .. } | ElementData::Fill { .. } | ElementData::Hatch { .. } | ElementData::Text { .. } => vec![],
    }
}

/// จุดบนวัตถุที่อยู่ใกล้เส้นตัดอื่นที่สุด คืน (ระยะ, จุดนั้น) — ใช้ดีบักตอน "No cutting edge"
pub(super) fn closest_approach(data: &ElementData, cutters: &[Prim]) -> Option<(f64, Point)> {
    let mut best: Option<(f64, Point)> = None;
    for s in sample_target(data) {
        for c in cutters {
            let d = prim_distance(s, c);
            if best.map_or(true, |(b, _)| d < b) {
                best = Some((d, s));
            }
        }
    }
    best
}
