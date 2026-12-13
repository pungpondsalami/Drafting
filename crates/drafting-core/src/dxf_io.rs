//! อ่าน/เขียน DXF (acadrust) <-> ElementData ของ engine
//! ย้ายมาจาก window.rs เพื่อให้ frontend ทุกตัวใช้ร่วมกัน
use crate::engine::{ClipItem, ElementData, Point, linear_dimension_geometry};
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
}

pub fn dxf_to_elements(doc: &acadrust::CadDocument) -> Imported {
    use crate::engine::Layer;
    use acadrust::EntityType;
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

    let mut items = Vec::new();
    let mut skipped = 0usize;

    // INSERT (ซ้อนได้) และ DIMENSION ถูกแตกเป็นวัตถุธรรมดาก่อน
    let flat = crate::blocks::flatten_model_space(doc);
    for e in &flat {
        let c = e.common();
        let lname = if c.layer.is_empty() { "0" } else { c.layer.as_str() };
        let li = *index.entry(lname.to_lowercase()).or_insert_with(|| {
            layers.push(Layer::new(lname, (255, 255, 255)));
            layers.len() - 1
        });
        // ByLayer / ByBlock → None (ใช้สีของ layer), Index / Rgb → สีของวัตถุเอง
        let col = c.color.rgb();
        let style = crate::linestyle::entity_style(c, &lt_map, global_lt_scale);

        let mut out: Vec<ElementData> = Vec::new();
        match e {
            EntityType::Line(l) => out.push(ElementData::Line {
                start: Point { x: l.start.x, y: l.start.y },
                end: Point { x: l.end.x, y: l.end.y },
            }),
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
                    Some(points) => out.push(ElementData::Polyline { points, closed: false }),
                    None => skipped += 1,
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
                None => skipped += 1,
            },

            EntityType::Text(t) => match crate::text::from_dxf_text(t) {
                Some(d) => out.push(d),
                None => skipped += 1,
            },
            EntityType::MText(m) => match crate::text::from_dxf_mtext(m) {
                Some(d) => out.push(d),
                None => skipped += 1,
            },

            _ => skipped += 1,
        }
        for data in out {
            items.push((data, li, col, style.clone()));
        }
    }
    let mut layouts = crate::layout::read_layouts(doc);
    read_paper_items(doc, &mut layouts);
    Imported { layers, items, skipped, layouts }
}

pub fn to_ac_color(c: Rgb) -> acadrust::Color {
    if c == (255, 255, 255) {
        acadrust::Color::Index(7)
    } else {
        acadrust::Color::Rgb { r: c.0, g: c.1, b: c.2 }
    }
}

pub fn engine_to_dxf_bytes(data: &crate::engine::Engine) -> Result<Vec<u8>, String> {
    use acadrust::entities::{
        Arc, BoundaryEdge, BoundaryPath, Circle, Hatch, Line, LwPolyline, LwVertex, PolylineEdge, Solid,
    };
    use acadrust::tables::Layer as AcLayer;
    use acadrust::{CadDocument, DxfWriter, EntityType, Vector2, Vector3};

    let mut doc = CadDocument::new();

    crate::linestyle::ensure_linetypes(
        &mut doc,
        data.layers
            .iter()
            .filter_map(|l| l.linetype.as_ref())
            .chain(data.history.iter().filter_map(|e| e.style.linetype.as_ref())),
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

    for el in data.get_all_elements() {
        let layer_name = data.layers[el.layer].name.clone();
        let color = el.color.map(to_ac_color);
        let style = el.style.clone();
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
            doc.add_entity(e).map(|_| ()).map_err(|e| e.to_string())
        };
        let line = |a: Point, b: Point| {
            let mut l = Line::new();
            l.start = Vector3::new(a.x, a.y, 0.0);
            l.end = Vector3::new(b.x, b.y, 0.0);
            EntityType::Line(l)
        };

        match &el.data {
            ElementData::Line { start, end } => push(line(*start, *end))?,
            ElementData::Circle { center, radius } => push(EntityType::Circle(
                Circle::from_center_radius(Vector3::new(center.x, center.y, 0.0), *radius),
            ))?,
            ElementData::Dimension { start, end, offset } => {
                if let Some(g) = linear_dimension_geometry(*start, *end, *offset) {
                    push(line(g.start, g.dim_from))?;
                    push(line(g.end, g.dim_to))?;
                    push(line(g.dim_from, g.dim_to))?;
                }
            }
            // acadrust เก็บมุม Arc เป็นเรเดียนเหมือนเรา (DxfWriter แปลงเป็นองศาเอง)
            ElementData::Arc { center, radius, start_angle, end_angle } => {
                push(EntityType::Arc(Arc::from_center_radius_angles(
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
            ElementData::Polyline { points, closed } => {
                let mut p = LwPolyline::new();
                p.vertices = points.iter().map(|q| LwVertex::from_coords(q.x, q.y)).collect();
                p.is_closed = *closed;
                push(EntityType::LwPolyline(p))?
            }
        }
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
        let clips: Vec<ClipItem> = sp.items.iter().map(|p| p.item.clone()).collect();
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
