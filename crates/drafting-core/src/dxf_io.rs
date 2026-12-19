//! อ่าน/เขียน DXF (acadrust) <-> ElementData ของ engine
//! ย้ายมาจาก window.rs เพื่อให้ frontend ทุกตัวใช้ร่วมกัน
use crate::engine::{BlockDef, ClipItem, ElementData, Point};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use crate::layout::{LayoutSpec, PaperItem};

pub fn spline_points(
    degree: usize,
    knots: &[f64],
    ctrl: &[(f64, f64)],
    weights: &[f64],
) -> Option<Vec<Point>> {
    let n = ctrl.len();
    if degree == 0 || n <= degree || knots.len() != n + degree + 1 {
        return None;
    }
    // พิกัด homogeneous (x*w, y*w, w) ใช้ได้ทั้ง B-spline ธรรมดาและ NURBS
    let rational = weights.len() == n;
    let hp: Vec<[f64; 3]> = ctrl
        .iter()
        .enumerate()
        .map(|(i, (x, y))| {
            let w = if rational { weights[i] } else { 1.0 };
            [x * w, y * w, w]
        })
        .collect();

    let (u0, u1) = (knots[degree], knots[n]);
    if !(u1 > u0) {
        return None;
    }

    let eval = |u: f64, k: usize| -> Point {
        let mut d: Vec<[f64; 3]> = (0..=degree).map(|j| hp[j + k - degree]).collect();
        for r in 1..=degree {
            for j in (r..=degree).rev() {
                let i = j + k - degree;
                let denom = knots[i + degree + 1 - r] - knots[i];
                let a = if denom.abs() < 1e-14 { 0.0 } else { (u - knots[i]) / denom };
                for c in 0..3 {
                    d[j][c] = d[j - 1][c] * (1.0 - a) + d[j][c] * a;
                }
            }
        }
        let p = d[degree];
        let w = if p[2].abs() < 1e-14 { 1.0 } else { p[2] };
        Point { x: p[0] / w, y: p[1] / w }
    };

    const PER_SPAN: usize = 8;
    let mut out = Vec::new();
    for k in degree..n {
        let (a, b) = (knots[k], knots[k + 1]);
        if !(b > a) {
            continue; // ช่วงว่าง (knot ซ้ำ)
        }
        let last = k == n - 1;
        for s in 0..PER_SPAN {
            out.push(eval(a + (b - a) * s as f64 / PER_SPAN as f64, k));
        }
        if last {
            out.push(eval(b, k)); // ปลายสุด
        }
    }
    if out.len() >= 2 { Some(out) } else { None }
}

/// SPLINE จากไฟล์ → Spline ที่แก้จุด fit ได้ ถ้าเส้นโค้งที่เราคำนวณจากจุด fit ตรงกับเส้นในไฟล์
/// (ไม่ปิด, กำลัง 3, จุด fit 2..=MAX_FIT); ไม่งั้นเก็บเป็น polyline ตามเส้นในไฟล์
fn spline_element(s: &acadrust::entities::Spline, file_curve: Vec<Point>) -> ElementData {
    let polyline = |points: Vec<Point>| ElementData::Polyline { points, closed: false };
    let fit: Vec<Point> = s.fit_points.iter().map(|v| Point { x: v.x, y: v.y }).collect();
    let fit = crate::nurbs::dedup(&fit);
    if s.flags.closed || s.flags.periodic || s.flags.rational || fit.len() < 2 || fit.len() > crate::nurbs::MAX_FIT {
        return polyline(file_curve);
    }
    let Some(ours) = crate::nurbs::interpolate(&fit) else { return polyline(file_curve) };
    if s.control_points.is_empty() {
        return ElementData::Spline { fit }; // ไฟล์มีแต่จุด fit: เส้นโค้งของเราคือการอ่านที่ดีที่สุด
    }
    if s.degree != 3 {
        return polyline(file_curve);
    }
    let ours = ours.sample();
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for p in &file_curve {
        lo = (lo.0.min(p.x), lo.1.min(p.y));
        hi = (hi.0.max(p.x), hi.1.max(p.y));
    }
    let tol = ((hi.0 - lo.0).hypot(hi.1 - lo.1) * 1e-3).max(1e-9);
    let near = |p: &Point| {
        ours.windows(2).any(|w| {
            let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
            let l2 = dx * dx + dy * dy;
            let t = if l2 < 1e-24 { 0.0 } else { (((p.x - w[0].x) * dx + (p.y - w[0].y) * dy) / l2).clamp(0.0, 1.0) };
            (p.x - (w[0].x + t * dx)).hypot(p.y - (w[0].y + t * dy)) <= tol
        })
    };
    if file_curve.iter().all(near) {
        ElementData::Spline { fit }
    } else {
        polyline(file_curve)
    }
}

/// เส้นผ่านจุด fit (ใช้เมื่อ spline ไม่มี control points)
pub fn polyline_through(pts: &[(f64, f64)]) -> Vec<Point> {
    pts.iter().map(|(x, y)| Point { x: *x, y: *y }).collect()
}

/// มุม e' = e + n·TAU ที่เล็กสุดที่ > s (เหมือนวนบวก TAU แต่ไม่ค้างเมื่อค่าใหญ่/ไม่จำกัด)
fn wrap_above(s: f64, e: f64) -> f64 {
    use std::f64::consts::TAU;
    if !(s.is_finite() && e.is_finite()) {
        return if s.is_finite() { s + TAU } else { TAU };
    }
    if e > s {
        return e;
    }
    let mut r = e + (((s - e) / TAU).floor() + 1.0) * TAU;
    if r <= s {
        r += TAU;
    }
    r
}

/// มุม e' = e - n·TAU ที่ใหญ่สุดที่ < s
fn wrap_below(s: f64, e: f64) -> f64 {
    use std::f64::consts::TAU;
    if !(s.is_finite() && e.is_finite()) {
        return if s.is_finite() { s - TAU } else { -TAU };
    }
    if e < s {
        return e;
    }
    let mut r = e - (((e - s) / TAU).floor() + 1.0) * TAU;
    if r >= s {
        r -= TAU;
    }
    r
}

pub fn ellipse_points(
    center: (f64, f64),
    major: (f64, f64),
    ratio: f64,
    start: f64,
    end: f64,
) -> (Vec<Point>, bool) {
    let minor = (-major.1 * ratio, major.0 * ratio);
    let e = wrap_above(start, end);
    let span = e - start;
    let full = (span - std::f64::consts::TAU).abs() < 1e-6;
    let steps = ((span / std::f64::consts::TAU * 96.0).ceil() as usize).max(16);
    let count = if full { steps } else { steps + 1 };
    let pts = (0..count)
        .map(|i| {
            let t = start + span * i as f64 / steps as f64;
            Point {
                x: center.0 + major.0 * t.cos() + minor.0 * t.sin(),
                y: center.1 + major.1 * t.cos() + minor.1 * t.sin(),
            }
        })
        .collect();
    (pts, full)
}

// arm ใหม่ใน match ของ dxf_to_elements (ก่อน `_ => ...`)
//
// EntityType::Spline(s) => {
//     let ctrl: Vec<(f64, f64)> = s.control_points.iter().map(|v| (v.x, v.y)).collect();
//     let pts = spline_points(s.degree.max(0) as usize, &s.knots, &ctrl, &s.weights)
//         .or_else(|| {
//             let src: Vec<(f64, f64)> = if s.fit_points.len() >= 2 {
//                 s.fit_points.iter().map(|v| (v.x, v.y)).collect()
//             } else {
//                 ctrl.clone()
//             };
//             (src.len() >= 2).then(|| polyline_through(&src))
//         });
//     match pts {
//         Some(points) => out.push(ElementData::Polyline { points, closed: false }),
//         None => skipped += 1,
//     }
// }
// EntityType::Ellipse(el) => {
//     let (points, full) = ellipse_points(
//         (el.center.x, el.center.y),
//         (el.major_axis.x, el.major_axis.y),
//         el.minor_axis_ratio,
//         el.start_parameter,
//         el.end_parameter,
//     );
//     out.push(ElementData::Polyline { points, closed: full });
// }

/// bulge = tan(มุมโค้ง/4), บวก = ทวนเข็ม (CCW) จาก p1 ไป p2
pub fn bulge_segment(p1: Point, p2: Point, bulge: f64) -> ElementData {
    let (dx, dy) = (p2.x - p1.x, p2.y - p1.y);
    let c = dx.hypot(dy);
    if bulge.abs() < 1e-9 || c < 1e-12 {
        return ElementData::Line { start: p1, end: p2 };
    }
    let (lx, ly) = (-dy / c, dx / c); // เวกเตอร์ซ้ายของคอร์ด
    let k = (c / 2.0) * (1.0 - bulge * bulge) / (2.0 * bulge);
    let center = Point {
        x: (p1.x + p2.x) / 2.0 + lx * k,
        y: (p1.y + p2.y) / 2.0 + ly * k,
    };
    let radius = c * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
    let a1 = (p1.y - center.y).atan2(p1.x - center.x);
    let a2 = (p2.y - center.y).atan2(p2.x - center.x);
    let (s, mut e) = if bulge > 0.0 { (a1, a2) } else { (a2, a1) };
    e = wrap_above(s, e);
    ElementData::Arc { center, radius, start_angle: s, end_angle: e }
}

pub fn sample_arc(c: Point, r: f64, a0: f64, a1: f64, ccw: bool) -> Vec<Point> {
    let e = if ccw { wrap_above(a0, a1) } else { wrap_below(a0, a1) };
    let span = e - a0;
    let steps = ((span.abs() / std::f64::consts::TAU * 64.0).ceil() as usize).max(4);
    (0..=steps)
        .map(|i| {
            let a = a0 + span * i as f64 / steps as f64;
            Point { x: c.x + r * a.cos(), y: c.y + r * a.sin() }
        })
        .collect()
}

/// ช่วง bulge จาก p1 ไป p2 เป็นจุดต่อเนื่อง (รวมปลายทั้งสอง)
pub fn bulge_points(p1: Point, p2: Point, bulge: f64) -> Vec<Point> {
    match bulge_segment(p1, p2, bulge) {
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            let mut v = sample_arc(center, radius, start_angle, end_angle, true);
            // bulge ลบ: bulge_segment สลับหัวท้ายไว้ ให้หันกลับให้ตรงทิศ p1→p2
            if bulge < 0.0 {
                v.reverse();
            }
            v
        }
        _ => vec![p1, p2],
    }
}

pub fn push_unique(out: &mut Vec<Point>, p: Point) {
    if out.last().map_or(true, |l| (l.x - p.x).hypot(l.y - p.y) > 1e-9) {
        out.push(p);
    }
}

/// edge เดียวของ hatch boundary → จุด (ตามทิศของ edge)
pub fn hatch_edge_points(e: &acadrust::entities::BoundaryEdge) -> Vec<Point> {
    use acadrust::entities::BoundaryEdge as E;
    match e {
        E::Line(l) => vec![
            Point { x: l.start.x, y: l.start.y },
            Point { x: l.end.x, y: l.end.y },
        ],
        E::CircularArc(a) => sample_arc(
            Point { x: a.center.x, y: a.center.y },
            a.radius,
            a.start_angle,
            a.end_angle,
            a.counter_clockwise,
        ),
        E::EllipticArc(a) => {
            let (mut pts, _) = ellipse_points(
                (a.center.x, a.center.y),
                (a.major_axis_endpoint.x, a.major_axis_endpoint.y),
                a.minor_axis_ratio,
                a.start_angle,
                a.end_angle,
            );
            if !a.counter_clockwise {
                pts.reverse();
            }
            pts
        }
        E::Spline(s) => {
            let src: Vec<(f64, f64)> = if s.fit_points.len() >= 2 {
                s.fit_points.iter().map(|v| (v.x, v.y)).collect()
            } else {
                s.control_points.iter().map(|v| (v.x, v.y)).collect()
            };
            polyline_through(&src)
        }
        E::Polyline(p) => {
            let n = p.vertices.len();
            let segs = if p.is_closed { n } else { n.saturating_sub(1) };
            let mut out = Vec::new();
            for i in 0..segs {
                let (a, b) = (p.vertices[i], p.vertices[(i + 1) % n]);
                let (pa, pb) = (Point { x: a.x, y: a.y }, Point { x: b.x, y: b.y });
                for q in bulge_points(pa, pb, a.z) {
                    push_unique(&mut out, q);
                }
            }
            if n == 1 {
                out.push(Point { x: p.vertices[0].x, y: p.vertices[0].y });
            }
            out
        }
    }
}

/// Solid/Trace → พื้นที่ทึบ (ใช้ลำดับมุมตามขอบจริง)
pub fn fill_from_solid(s: &acadrust::entities::Solid) -> ElementData {
    let pts: Vec<Point> =
        s.boundary_corners().iter().map(|v| Point { x: v.x, y: v.y }).collect();
    ElementData::Fill { loops: vec![pts], filled: true }
}

/// Hatch → loops ของขอบเขต (วาดทึบถ้าเป็น solid/gradient, ไม่งั้นวาดแค่ขอบ)
pub fn fill_from_hatch(h: &acadrust::entities::Hatch) -> Option<ElementData> {
    let mut loops: Vec<Vec<Point>> = Vec::new();
    for path in &h.paths {
        let mut pts: Vec<Point> = Vec::new();
        for edge in &path.edges {
            let mut seg = hatch_edge_points(edge);
            if seg.is_empty() {
                continue;
            }
            // edge ที่ต่อมาเป็นทิศกลับ → กลับด้านให้ต่อกันได้
            if let Some(last) = pts.last() {
                let d = |p: &Point| (p.x - last.x).hypot(p.y - last.y);
                if d(&seg[0]) > d(&seg[seg.len() - 1]) {
                    seg.reverse();
                }
            }
            for q in seg {
                push_unique(&mut pts, q);
            }
        }
        if pts.len() >= 2 {
            if let (Some(f), Some(l)) = (pts.first().copied(), pts.last().copied()) {
                if pts.len() > 2 && (f.x - l.x).hypot(f.y - l.y) < 1e-9 {
                    pts.pop();
                }
            }
        }
        if pts.len() >= 3 {
            loops.push(pts);
        }
    }
    if loops.is_empty() {
        return None;
    }
    let filled = h.is_solid || h.gradient_color.enabled;
    Some(ElementData::Fill { loops, filled })
}

pub type Rgb = (u8, u8, u8);

pub struct Imported {
    pub layers: Vec<crate::engine::Layer>,
    pub items: Vec<(ElementData, usize, Option<Rgb>, crate::linestyle::ElementStyle)>,
    pub skipped: usize,
    pub layouts: Vec<crate::layout::LayoutSpec>,
    /// นิยามบล็อกที่ใช้ในไฟล์ (ไว้ลงไลบรารีของแบบ)
    pub blocks: Vec<std::sync::Arc<crate::engine::BlockDef>>,
    /// สไตล์ dimension ที่ Drafting เขียนไว้ในไฟล์ (ไฟล์จากโปรแกรมอื่น = None → ใช้ค่าเริ่มต้น)
    pub dim_style: Option<crate::engine::DimStyle>,
}

pub fn dxf_to_elements(doc: &acadrust::CadDocument) -> Imported {
    use crate::engine::Layer;
    use std::collections::HashMap;
    let lt_map = crate::linestyle::linetype_map(doc);
    let global_lt_scale = if doc.header.linetype_scale > 0.0 { doc.header.linetype_scale } else { 1.0 };
    let mut layers: Vec<Layer> = vec![Layer::new("0", (255, 255, 255))];
    let mut index: HashMap<String, usize> = HashMap::from([("0".to_string(), 0)]);
    for l in doc.layers.iter() {
        let color = l.color.rgb().unwrap_or((255, 255, 255));
        let (visible, locked) = (l.is_visible(), l.is_locked());
        match index.get(&l.name.to_lowercase()) {
            Some(&i) => {
                layers[i].color = color;
                layers[i].visible = visible;
                layers[i].locked = locked;
                (layers[i].weight, layers[i].linetype) = crate::linestyle::layer_style(l, &lt_map);
            }
            None => {
                index.insert(l.name.to_lowercase(), layers.len());
                let (weight, linetype) = crate::linestyle::layer_style(l, &lt_map);
                layers.push(Layer { name: l.name.clone(), color, visible, locked, weight, linetype });
            }
        }
    }

    let mut st = ConvState {
        layers,
        index,
        lt_map,
        global_lt_scale,
        items: Vec::new(),
        skipped: 0,
        defs: HashMap::new(),
        building: HashSet::new(),
        lib: Vec::new(),
    };
    // DIMENSION และ INSERT ที่ทำเป็นบล็อกอ้างอิงไม่ได้ ถูกแตกเป็นวัตถุธรรมดาก่อน (INSERT ที่ทำได้คงไว้เป็น ElementData::Insert)
    let flat = crate::blocks::flatten_model_space_keeping(doc, &|i| {
        crate::blocks::block_insert_params(doc, i).is_some()
    });
    convert_entities(doc, &flat, &mut st);
    let ConvState { layers, items, skipped, lib, .. } = st;
    let mut layouts = crate::layout::read_layouts(doc);
    read_paper_items(doc, &mut layouts);
    Imported { layers, items, skipped, layouts, blocks: lib, dim_style: read_dim_style(doc) }
}

/// สถานะระหว่างแปลงเอนทิตี DXF → ElementData (ใช้ร่วมกันระหว่างโมเดลกับนิยามบล็อก)
struct ConvState {
    layers: Vec<crate::engine::Layer>,
    index: HashMap<String, usize>,
    lt_map: HashMap<String, crate::linestyle::Lt>,
    global_lt_scale: f64,
    items: Vec<(ElementData, usize, Option<Rgb>, crate::linestyle::ElementStyle)>,
    skipped: usize,
    /// ชื่อบล็อก (ตัวเล็ก) → นิยามที่สร้างแล้ว
    defs: HashMap<String, Option<Arc<BlockDef>>>,
    /// บล็อกที่กำลังสร้าง (กันอ้างวน)
    building: HashSet<String>,
    lib: Vec<Arc<BlockDef>>,
}

/// สร้างนิยามบล็อกจากเอนทิตีในไฟล์ (แคชตามชื่อ); None = ไม่พบ/อ้างวน/ซ้อนลึกเกิน
fn block_def_for(doc: &acadrust::CadDocument, name: &str, st: &mut ConvState) -> Option<Arc<BlockDef>> {
    use acadrust::EntityType;
    let key = name.to_lowercase();
    if let Some(d) = st.defs.get(&key) {
        return d.clone();
    }
    if st.building.len() >= crate::engine::MAX_BLOCK_DEPTH as usize || !st.building.insert(key.clone()) {
        return None;
    }
    let br = doc.block_records.get(name)?;
    let base = Point { x: br.base_point.x, y: br.base_point.y };
    let ents: Vec<EntityType> = doc
        .entities_in_block(name)
        .filter(|e| {
            !matches!(
                e,
                EntityType::Block(_) | EntityType::BlockEnd(_) | EntityType::AttributeDefinition(_)
            )
        })
        .cloned()
        .collect();
    let mut flat = Vec::new();
    for e in &ents {
        crate::blocks::flatten_entity_keeping(
            doc,
            e,
            &|i| crate::blocks::block_insert_params(doc, i).is_some(),
            &mut flat,
        );
    }
    let saved = std::mem::take(&mut st.items);
    convert_entities(doc, &flat, st);
    let made = std::mem::replace(&mut st.items, saved);
    st.building.remove(&key);
    let items: Vec<ClipItem> = made
        .into_iter()
        .map(|(data, li, color, style)| ClipItem {
            layer: st.layers.get(li).cloned().unwrap_or_else(|| crate::engine::Layer::new("0", (255, 255, 255))),
            color,
            style,
            data,
        })
        .collect();
    let def = Arc::new(BlockDef::new(&br.name, base, items));
    st.defs.insert(key, Some(def.clone()));
    st.lib.push(def.clone());
    Some(def)
}

/// แปลงเอนทิตีเป็นวัตถุของ engine (ผลลง st.items)
fn convert_entities(doc: &acadrust::CadDocument, ents: &[acadrust::EntityType], st: &mut ConvState) {
    use acadrust::EntityType;
    for e in ents {
        let c = e.common();
        let lname = if c.layer.is_empty() { "0" } else { c.layer.as_str() };
        let li = *st.index.entry(lname.to_lowercase()).or_insert_with(|| {
            st.layers.push(crate::engine::Layer::new(lname, (255, 255, 255)));
            st.layers.len() - 1
        });
        // ByLayer / ByBlock → None (ใช้สีของ layer), Index / Rgb → สีของวัตถุเอง
        let col = c.color.rgb();
        let style = crate::linestyle::entity_style(c, &st.lt_map, st.global_lt_scale);

        let mut out: Vec<ElementData> = Vec::new();
        match e {
            EntityType::Line(l) => out.push(ElementData::Line {
                start: Point { x: l.start.x, y: l.start.y },
                end: Point { x: l.end.x, y: l.end.y },
            }),
            EntityType::Point(p) if !lname.eq_ignore_ascii_case("defpoints") => {
                out.push(ElementData::Point { pos: Point { x: p.location.x, y: p.location.y } })
            }
            EntityType::Circle(c) => out.push(crate::blocks::circle_element(c)),
            EntityType::Arc(a) => out.push(crate::blocks::arc_element(a)),
            EntityType::LwPolyline(p) if p.vertices.len() >= 2 => {
                let pts: Vec<Point> = p.vertices.iter()
                    .map(|v| Point { x: v.location.x, y: v.location.y })
                    .collect();
                if p.vertices.iter().any(|v| v.bulge.abs() > 1e-9) {
                    let n = pts.len();
                    let segs = if p.is_closed { n } else { n - 1 };
                    for i in 0..segs {
                        out.push(bulge_segment(pts[i], pts[(i + 1) % n], p.vertices[i].bulge));
                    }
                } else {
                    out.push(ElementData::Polyline { points: pts, closed: p.is_closed });
                }
            }

            EntityType::Spline(s) => {
                let ctrl: Vec<(f64, f64)> = s.control_points.iter().map(|v| (v.x, v.y)).collect();
                let pts = spline_points(s.degree.max(0) as usize, &s.knots, &ctrl, &s.weights)
                    .or_else(|| {
                        let src: Vec<(f64, f64)> = if s.fit_points.len() >= 2 {
                            s.fit_points.iter().map(|v| (v.x, v.y)).collect()
                        } else {
                            ctrl.clone()
                        };
                        (src.len() >= 2).then(|| polyline_through(&src))
                    });
                match pts {
                    Some(points) => out.push(spline_element(s, points)),
                    None => st.skipped += 1,
                }
            }
            EntityType::Ellipse(el) if crate::blocks::ellipse_round(el).is_some() => {
                out.extend(crate::blocks::ellipse_round(el));
            }
            EntityType::Ellipse(el) => {
                let (points, full) = ellipse_points(
                    (el.center.x, el.center.y),
                    (el.major_axis.x, el.major_axis.y),
                    el.minor_axis_ratio,
                    el.start_parameter,
                    el.end_parameter,
                );
                out.push(ElementData::Polyline { points, closed: full });
            }

            EntityType::Solid(s) => out.push(fill_from_solid(s)),
            EntityType::Hatch(h) => match fill_from_hatch(h) {
                Some(d) => out.push(d),
                None => st.skipped += 1,
            },

            EntityType::Text(t) => match crate::text::from_dxf_text(t) {
                Some(d) => out.push(d),
                None => st.skipped += 1,
            },
            EntityType::MText(m) => match crate::text::from_dxf_mtext(m) {
                Some(d) => out.push(d),
                None => st.skipped += 1,
            },

            EntityType::Insert(ins) => {
                let made = crate::blocks::block_insert_params(doc, ins).and_then(|(scale, flip)| {
                    block_def_for(doc, &ins.block_name, st).map(|def| ElementData::Insert {
                        def,
                        pos: Point { x: ins.insert_point.x, y: ins.insert_point.y },
                        scale,
                        rotation: ins.rotation,
                        flip,
                    })
                });
                match made {
                    Some(d) => out.push(d),
                    None => st.skipped += 1,
                }
            }
            _ => st.skipped += 1,
        }
        for data in out {
            st.items.push((data, li, col, style.clone()));
        }
    }
}

pub fn to_ac_color(c: Rgb) -> acadrust::Color {
    if c == (255, 255, 255) {
        acadrust::Color::Index(7)
    } else {
        acadrust::Color::Rgb { r: c.0, g: c.1, b: c.2 }
    }
}

/// รวบรวมนิยามบล็อกที่ใช้ (รวมที่ซ้อนอยู่ข้างใน, ของที่ถูกอ้างถึงก่อน) พร้อมตั้งชื่อไม่ซ้ำ
/// (นิยามคนละตัวที่ชื่อชนกัน เช่น วางข้ามแท็บ จะได้ชื่อ _2, _3) คีย์ของ map = ตำแหน่ง Arc
fn collect_block_defs(data: &crate::engine::Engine) -> (Vec<(String, Arc<BlockDef>)>, HashMap<usize, String>) {
    fn visit(
        def: &Arc<BlockDef>,
        depth: u8,
        order: &mut Vec<(String, Arc<BlockDef>)>,
        names: &mut HashMap<usize, String>,
        used: &mut HashSet<String>,
    ) {
        let key = Arc::as_ptr(def) as usize;
        if names.contains_key(&key) || depth >= crate::engine::MAX_BLOCK_DEPTH {
            return;
        }
        for it in &def.items {
            if let ElementData::Insert { def: inner, .. } = &it.data {
                visit(inner, depth + 1, order, names, used);
            }
        }
        if names.contains_key(&key) {
            return; // อ้างวน
        }
        let mut name = def.name.clone();
        let mut n = 2;
        while !used.insert(name.to_lowercase()) {
            name = format!("{}_{}", def.name, n);
            n += 1;
        }
        names.insert(key, name.clone());
        order.push((name, def.clone()));
    }
    let mut order = Vec::new();
    let mut names = HashMap::new();
    let mut used = HashSet::new();
    for b in &data.blocks {
        visit(b, 0, &mut order, &mut names, &mut used);
    }
    for el in data.get_all_elements() {
        if let ElementData::Insert { def, .. } = &el.data {
            visit(def, 0, &mut order, &mut names, &mut used);
        }
    }
    (order, names)
}

/// เขียนนิยามบล็อกหนึ่งตัว (BLOCK_RECORD + เอนทิตีข้างใน) ลง doc
fn write_block_def(
    doc: &mut acadrust::CadDocument,
    name: &str,
    def: &BlockDef,
    names: &HashMap<usize, String>,
    dstyle: &crate::engine::DimStyle,
) -> Result<(), String> {
    use acadrust::tables::{BlockRecord, Layer as AcLayer};
    use acadrust::Vector3;
    let mut br = BlockRecord::new(name);
    br.base_point = Vector3::new(def.base.x, def.base.y, 0.0);
    br.handle = doc.allocate_handle();
    br.block_entity_handle = doc.allocate_handle();
    br.block_end_handle = doc.allocate_handle();
    let handle = br.handle;
    doc.block_records.add(br).map_err(|e| e.to_string())?;
    for it in &def.items {
        if !doc.layers.contains(&it.layer.name) {
            let mut nl = AcLayer::new(it.layer.name.clone());
            nl.color = to_ac_color(it.layer.color);
            nl.flags.off = !it.layer.visible;
            nl.flags.locked = it.layer.locked;
            nl.line_weight = crate::linestyle::to_ac_weight(it.layer.weight);
            nl.line_type = crate::linestyle::ac_linetype_name(&it.layer.linetype);
            doc.layers.add(nl).map_err(|e| e.to_string())?;
        }
        write_element(doc, &it.layer.name, it.color, &it.style, &it.data, Some(handle), names, dstyle)?;
    }
    Ok(())
}

/// เขียนวัตถุหนึ่งชิ้นลง doc (owner = Some(handle ของ block record) → เขียนเข้านิยามบล็อก ไม่ใช่ model space)
fn write_element(
    doc: &mut acadrust::CadDocument,
    layer_name: &str,
    color: Option<Rgb>,
    style: &crate::linestyle::ElementStyle,
    data: &ElementData,
    owner: Option<acadrust::Handle>,
    names: &HashMap<usize, String>,
    dstyle: &crate::engine::DimStyle,
) -> Result<(), String> {
    // dimension → เส้น/ส่วนโค้ง/ลูกศร/ข้อความธรรมดา (DXF: %%c = Ø, %%d = °)
    if let Some(parts) = crate::engine::dim_elements(data, dstyle) {
        for mut part in parts {
            if let ElementData::Text { text, .. } = &mut part {
                *text = text.replace('\u{2300}', "%%c").replace('\u{b0}', "%%d");
            }
            write_element(doc, layer_name, color, style, &part, owner, names, dstyle)?;
        }
        return Ok(());
    }
    use acadrust::entities::{
        Arc as AcArc, BoundaryEdge, BoundaryPath, Circle, Hatch, Line, LwPolyline, LwVertex, PolylineEdge, Solid,
    };
    use acadrust::{EntityType, Vector2, Vector3};
    {
        let layer_name = layer_name.to_string();
        let color = color.map(to_ac_color);
        let style = style.clone();
        let mut push = |mut e: EntityType| -> Result<(), String> {
            {
                let c = e.common_mut();
                c.layer = layer_name.clone();
                if let Some(col) = &color {
                    c.color = col.clone();
                }
                if let Some(w) = style.weight {
                    c.line_weight = crate::linestyle::to_ac_weight(w);
                }
                if let Some(lt) = &style.linetype {
                    c.linetype = lt.name.clone();
                }
                c.linetype_scale = style.lt_scale;
            }
            if let Some(h) = owner {
                e.common_mut().owner_handle = h;
            }
            doc.add_entity(e).map(|_| ()).map_err(|e| e.to_string())
        };
        let line = |a: Point, b: Point| {
            let mut l = Line::new();
            l.start = Vector3::new(a.x, a.y, 0.0);
            l.end = Vector3::new(b.x, b.y, 0.0);
            EntityType::Line(l)
        };

        match data {
            ElementData::Line { start, end } => push(line(*start, *end))?,
            ElementData::Circle { center, radius } => push(EntityType::Circle(
                Circle::from_center_radius(Vector3::new(center.x, center.y, 0.0), *radius),
            ))?,
            // acadrust เก็บมุม Arc เป็นเรเดียนเหมือนเรา (DxfWriter แปลงเป็นองศาเอง)
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                push(EntityType::Arc(AcArc::from_center_radius_angles(
                    Vector3::new(center.x, center.y, 0.0),
                    *radius,
                    *start_angle,
                    *end_angle,
                )))?
            }
            ElementData::Fill { loops, filled } => {
                let v3 = |p: &Point| Vector3::new(p.x, p.y, 0.0);
                let simple = loops.len() == 1 && (loops[0].len() == 3 || loops[0].len() == 4);
                if *filled && simple {
                    // ลำดับมุมที่เก็บใน DXF: 1, 2, 4, 3 (สลับสองตัวท้าย)
                    let l = &loops[0];
                    let sol = if l.len() == 3 {
                        Solid::triangle(v3(&l[0]), v3(&l[1]), v3(&l[2]))
                    } else {
                        Solid::new(v3(&l[0]), v3(&l[1]), v3(&l[3]), v3(&l[2]))
                    };
                    push(EntityType::Solid(sol))?;
                } else if *filled {
                    let mut h = Hatch::solid();
                    for l in loops {
                        let mut path = BoundaryPath::external();
                        path.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(
                            l.iter().map(|p| Vector2::new(p.x, p.y)).collect(),
                            true,
                        )));
                        h.add_path(path);
                    }
                    push(EntityType::Hatch(Box::new(h)))?;
                } else {
                    for l in loops {
                        let mut p = LwPolyline::new();
                        p.vertices = l.iter().map(|q| LwVertex::from_coords(q.x, q.y)).collect();
                        p.is_closed = true;
                        push(EntityType::LwPolyline(p))?;
                    }
                }
            }
            ElementData::Hatch { loops, spec } => {
                // DXF ที่เราเขียนยังไม่มี pattern → บันทึกเป็นเส้นลายแต่ละเส้น (LINE)
                match crate::hatch::pattern_segments(loops, spec, None) {
                    Some(segs) => {
                        for (a, b) in segs {
                            push(line(a, b))?;
                        }
                    }
                    None => eprintln!("Hatch is too dense to save as lines; skipped"),
                }
            }
            ElementData::Text { pos, height, rotation, text, halign, valign, width } => push(
                crate::text::to_dxf_entity(*pos, *height, *rotation, text, *halign, *valign, *width),
            )?,
            // dimension ทุกชนิดถูกแตกเป็นวัตถุธรรมดาก่อนถึงตรงนี้ (ดู write_element ด้านบน)
            ElementData::Dimension { .. } | ElementData::Dim2 { .. } => {}
            ElementData::Point { pos } => push(EntityType::Point(acadrust::entities::Point::from_coords(pos.x, pos.y, 0.0)))?,
            ElementData::Spline { fit } => match crate::nurbs::interpolate(fit) {
                Some(b) => {
                    let mut s = acadrust::entities::Spline::new();
                    s.degree = 3;
                    s.flags.planar = true;
                    s.knots = b.knots.clone();
                    s.control_points = b.ctrl.iter().map(|c| Vector3::new(c.x, c.y, 0.0)).collect();
                    s.fit_points = crate::nurbs::dedup(fit).iter().map(|c| Vector3::new(c.x, c.y, 0.0)).collect();
                    push(EntityType::Spline(s))?
                }
                None => {
                    let points = crate::nurbs::dedup(fit);
                    let mut p = LwPolyline::new();
                    p.vertices = points.iter().map(|q| LwVertex::from_coords(q.x, q.y)).collect();
                    push(EntityType::LwPolyline(p))?
                }
            },
            ElementData::Polyline { points, closed } => {
                let mut p = LwPolyline::new();
                p.vertices = points.iter().map(|q| LwVertex::from_coords(q.x, q.y)).collect();
                p.is_closed = *closed;
                push(EntityType::LwPolyline(p))?
            }
            ElementData::Insert { def, pos, scale, rotation, flip } => {
                // นิยามที่ไม่อยู่ในตารางชื่อ (ซ้อนลึกเกิน/อ้างวน) → ข้าม
                if let Some(name) = names.get(&(Arc::as_ptr(def) as usize)) {
                    let mut ins = acadrust::entities::Insert::new(name.clone(), Vector3::new(pos.x, pos.y, 0.0));
                    ins.set_x_scale(if *flip { -*scale } else { *scale });
                    ins.set_y_scale(*scale);
                    ins.set_z_scale(*scale);
                    ins.rotation = *rotation;
                    push(EntityType::Insert(ins))?
                }
            }
        }

    }
    Ok(())
}

const ARROW_MARKERS: [(&str, crate::engine::ArrowKind); 4] = [
    ("DRAFTING_ARROW_FILLED", crate::engine::ArrowKind::Filled),
    ("DRAFTING_ARROW_OPEN", crate::engine::ArrowKind::Open),
    ("DRAFTING_ARROW_TICK", crate::engine::ArrowKind::Tick),
    ("DRAFTING_ARROW_DOT", crate::engine::ArrowKind::Dot),
];

/// ลงสไตล์ dimension: ค่ามาตรฐานใน DIMSTYLE "Standard" (DIMASZ/DIMTXT/DIMTAD/DIMTSZ)
/// + DIMSTYLE ว่างชื่อพิเศษบอกชนิดหัว (DXF ไม่เก็บชนิดหัวแบบที่อ่านกลับได้)
fn write_dim_style(doc: &mut acadrust::CadDocument, st: &crate::engine::DimStyle) {
    use crate::engine::{ArrowKind, TextPlace};
    if let Some(ds) = doc.dim_styles.get_mut("Standard") {
        ds.dimasz = st.arrow_size;
        ds.dimtxt = st.text_height;
        ds.dimtad = if st.text_place == TextPlace::Above { 1 } else { 0 };
        ds.dimtsz = if st.arrow == ArrowKind::Tick { st.arrow_size } else { 0.0 };
    }
    if let Some((name, _)) = ARROW_MARKERS.iter().find(|(_, k)| *k == st.arrow) {
        doc.dim_styles.add_or_replace(acadrust::tables::DimStyle::new(*name));
    }
}

fn read_dim_style(doc: &acadrust::CadDocument) -> Option<crate::engine::DimStyle> {
    use crate::engine::{DimStyle, TextPlace};
    let arrow = doc.dim_styles.iter().find_map(|s| {
        ARROW_MARKERS.iter().find(|(n, _)| s.name.eq_ignore_ascii_case(n)).map(|(_, k)| *k)
    })?;
    let ds = doc.dim_styles.get("Standard")?;
    let d = DimStyle::default();
    let pos = |v: f64, dflt: f64| if v.is_finite() && v > 0.0 { v } else { dflt };
    Some(DimStyle {
        arrow,
        arrow_size: pos(ds.dimasz, d.arrow_size),
        text_height: pos(ds.dimtxt, d.text_height),
        text_place: if ds.dimtad == 0 { TextPlace::InLine } else { TextPlace::Above },
    })
}

pub fn engine_to_dxf_bytes(data: &crate::engine::Engine) -> Result<Vec<u8>, String> {
    use acadrust::tables::Layer as AcLayer;
    use acadrust::{CadDocument, DxfWriter};

    let mut doc = CadDocument::new();
    write_dim_style(&mut doc, &data.dim_style);

    let (defs, names) = collect_block_defs(data);
    let block_lts: Vec<&crate::linestyle::Lt> = defs
        .iter()
        .flat_map(|(_, d)| d.items.iter())
        .flat_map(|i| i.style.linetype.as_ref().into_iter().chain(i.layer.linetype.as_ref()))
        .collect();
    crate::linestyle::ensure_linetypes(
        &mut doc,
        data.layers
            .iter()
            .filter_map(|l| l.linetype.as_ref())
            .chain(data.history.iter().filter_map(|e| e.style.linetype.as_ref()))
            .chain(block_lts),
    );

    // ตาราง layer ("0" มีอยู่แล้วในไฟล์ใหม่ → แก้ของเดิม ไม่เพิ่มซ้ำ)
    for l in &data.layers {
        if let Some(ex) = doc.layers.get_mut(&l.name) {
            ex.color = to_ac_color(l.color);
            ex.flags.off = !l.visible;
            ex.flags.locked = l.locked;
            ex.line_weight = crate::linestyle::to_ac_weight(l.weight);
            ex.line_type = crate::linestyle::ac_linetype_name(&l.linetype);
        } else {
            let mut nl = AcLayer::new(l.name.clone());
            nl.color = to_ac_color(l.color);
            nl.flags.off = !l.visible;
            nl.flags.locked = l.locked;
            nl.line_weight = crate::linestyle::to_ac_weight(l.weight);
            nl.line_type = crate::linestyle::ac_linetype_name(&l.linetype);
            doc.layers.add(nl)?;
        }
    }

    for (name, def) in &defs {
        write_block_def(&mut doc, name, def, &names, &data.dim_style)?;
    }
    for el in data.get_all_elements() {
        write_element(&mut doc, &data.layers[el.layer].name, el.color, &el.style, &el.data, None, &names, &data.dim_style)?;
    }

    crate::layout::write_layouts(&mut doc, &data.layouts)?;
    write_paper_items(&mut doc, &data.layouts)?;

    DxfWriter::new(&doc).write_to_vec().map_err(|e| e.to_string())
}

/// เขียนของบนกระดาษลง paper space ของ layout ใน DXF
/// (ใช้ตัวแปลงเดียวกับโมเดล: แปลงผ่าน Engine ชั่วคราว แล้วย้ายเอนทิตีเข้า layout)
pub fn write_paper_items(doc: &mut acadrust::CadDocument, specs: &[LayoutSpec]) -> Result<(), String> {
    for sp in specs {
        if sp.items.is_empty() {
            continue;
        }
        let mut e = crate::engine::Engine::new();
        // บล็อกอ้างอิงใช้ใน paper space ไม่ได้ (นิยามอยู่ฝั่งโมเดล) → แตกเป็นวัตถุธรรมดา
        let clips: Vec<ClipItem> = sp
            .items
            .iter()
            .flat_map(|p| {
                let it = &p.item;
                it.data.leaves().into_iter().map(move |data| ClipItem {
                    layer: it.layer.clone(),
                    color: it.color,
                    style: it.style.clone(),
                    data,
                })
            })
            .collect();
        e.paste_items(&clips, 0.0, 0.0);
        let bytes = engine_to_dxf_bytes(&e)?;
        let tmp = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes))
            .and_then(|r| r.read())
            .map_err(|e| e.to_string())?;
        for l in tmp.layers.iter() {
            if !doc.layers.contains(&l.name) {
                let _ = doc.layers.add(l.clone());
            }
        }
        for lt in tmp.line_types.iter() {
            if !doc.line_types.contains(&lt.name) {
                let _ = doc.line_types.add(lt.clone());
            }
        }
        for ent in tmp.entities() {
            let mut en = ent.clone();
            en.common_mut().handle = acadrust::Handle::NULL;
            en.common_mut().owner_handle = acadrust::Handle::NULL;
            doc.add_entity_to_layout(en, &sp.name).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// อ่านของบนกระดาษ (เท่าที่โปรแกรมรองรับ) จาก paper space ของแต่ละ layout
pub fn read_paper_items(doc: &acadrust::CadDocument, specs: &mut [LayoutSpec]) {
    use acadrust::objects::ObjectType;
    use acadrust::{CadDocument, EntityType, Handle};
    for sp in specs.iter_mut() {
        let Some(br) = doc.objects.values().find_map(|o| match o {
            ObjectType::Layout(l) if l.name == sp.name => Some(l.block_record),
            _ => None,
        }) else {
            continue;
        };
        let mut tmp = CadDocument::new();
        for l in doc.layers.iter() {
            if !tmp.layers.contains(&l.name) {
                let _ = tmp.layers.add(l.clone());
            } else if let Some(t) = tmp.layers.get_mut(&l.name) {
                t.color = l.color.clone();
            }
        }
        for lt in doc.line_types.iter() {
            if !tmp.line_types.contains(&lt.name) {
                let _ = tmp.line_types.add(lt.clone());
            }
        }
        let mut n = 0usize;
        for e in doc.entities() {
            if matches!(e, EntityType::Viewport(_)) || e.common().owner_handle != br {
                continue;
            }
            let mut en = e.clone();
            en.common_mut().handle = Handle::NULL;
            en.common_mut().owner_handle = Handle::NULL;
            if tmp.add_entity(en).is_ok() {
                n += 1;
            }
        }
        if n == 0 {
            continue;
        }
        let imp = dxf_to_elements(&tmp);
        for (i, (data, li, color, style)) in imp.items.into_iter().enumerate() {
            let layer = imp
                .layers
                .get(li)
                .cloned()
                .unwrap_or_else(|| crate::engine::Layer::new("0", (255, 255, 255)));
            sp.items.push(PaperItem { group: i as u32 + 1, item: ClipItem { layer, color, style, data } });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, Layer};
    use crate::linestyle::ElementStyle;

    fn p(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn roundtrip(datas: Vec<ElementData>) -> Imported {
        let mut e = Engine::new();
        let clips: Vec<ClipItem> = datas
            .into_iter()
            .map(|data| ClipItem {
                layer: Layer::new("0", (255, 255, 255)),
                color: None,
                style: ElementStyle::default(),
                data,
            })
            .collect();
        e.paste_items(&clips, 0.0, 0.0);
        let bytes = engine_to_dxf_bytes(&e).expect("write dxf");
        let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes))
            .and_then(|r| r.read())
            .expect("read dxf");
        dxf_to_elements(&doc)
    }

    #[test]
    fn line_circle_arc_polyline_roundtrip() {
        let imp = roundtrip(vec![
            ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 5.0) },
            ElementData::Circle { center: p(3.0, 4.0), radius: 2.5 },
            ElementData::Arc { center: p(1.0, 1.0), radius: 4.0, start_angle: 0.0, end_angle: 1.5 },
            ElementData::Polyline { points: vec![p(0.0, 0.0), p(5.0, 0.0), p(5.0, 5.0)], closed: true },
        ]);
        assert_eq!(imp.skipped, 0);
        assert_eq!(imp.items.len(), 4);
        let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let mut kinds = [false; 4];
        for (d, ..) in &imp.items {
            match d {
                ElementData::Line { start, end } => {
                    kinds[0] = close(start.x, 0.0) && close(end.x, 10.0) && close(end.y, 5.0)
                }
                ElementData::Circle { center, radius } => {
                    kinds[1] = close(center.x, 3.0) && close(center.y, 4.0) && close(*radius, 2.5)
                }
                ElementData::Arc { radius, start_angle, end_angle, .. } => {
                    kinds[2] = close(*radius, 4.0) && close(*start_angle, 0.0) && close(*end_angle, 1.5)
                }
                ElementData::Polyline { points, closed } => kinds[3] = *closed && points.len() == 3,
                _ => {}
            }
        }
        assert_eq!(kinds, [true; 4], "{:?}", imp.items.iter().map(|i| &i.0).collect::<Vec<_>>());
    }
}
