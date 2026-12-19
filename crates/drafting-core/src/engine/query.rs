//! Engine: คำสั่งสอบถาม (AA area, LI list)
use super::*;

impl Engine {
    /// Area: พื้นที่และเส้นรอบรูปของวัตถุปิดที่คลิก → (พื้นที่, เส้นรอบรูป, ชนิด)
    /// คลิกตรงเส้น หรือคลิกข้างในวัตถุปิด (ซ้อนกันเลือกชิ้นที่เล็กสุด)
    pub fn area_at(&self, wx: f64, wy: f64) -> Result<(f64, f64, &'static str), &'static str> {
        const ERR: &str = "Click on or inside a closed object (circle, closed polyline or hatch)";
        let p = Point { x: wx, y: wy };
        if let Some(i) = self.pick_at(wx, wy).and_then(|id| self.index_of(id)) {
            if let Some(r) = closed_area(&self.history[i].data) {
                return Ok(r);
            }
        }
        let mut best: Option<(f64, f64, &'static str)> = None;
        for i in 0..self.history.len() {
            if !self.pickable(i) {
                continue;
            }
            let d = &self.history[i].data;
            let inside = match d {
                ElementData::Circle { center, radius } => (p.x - center.x).hypot(p.y - center.y) < *radius,
                ElementData::Polyline { points, closed: true } if points.len() >= 3 => {
                    point_in_loops(p, std::slice::from_ref(points))
                }
                ElementData::Hatch { .. } | ElementData::Fill { .. } => d.fill_contains(p),
                _ => false,
            };
            if !inside {
                continue;
            }
            if let Some(r) = closed_area(d) {
                if best.map_or(true, |b| r.0 < b.0) {
                    best = Some(r);
                }
            }
        }
        best.ok_or(ERR)
    }

    /// List: รายละเอียดของวัตถุที่เลือก (สูงสุด 8 ชิ้น)
    pub fn list_selected(&self) -> String {
        let f = |v: f64| format!("{:.3}", v);
        let sel: Vec<&DrawingElement> = self.history.iter().filter(|e| e.is_selected).collect();
        if sel.is_empty() {
            return "Select objects first, then LIST (LI)".to_string();
        }
        let mut lines: Vec<String> = Vec::new();
        for e in sel.iter().take(8) {
            let layer = &self.layers[e.layer].name;
            let body = match &e.data {
                ElementData::Line { start, end } => {
                    let (dx, dy) = (end.x - start.x, end.y - start.y);
                    format!(
                        "LINE  ({}, {}) → ({}, {})  length {}  angle {}°",
                        f(start.x),
                        f(start.y),
                        f(end.x),
                        f(end.y),
                        f(dx.hypot(dy)),
                        f(dy.atan2(dx).to_degrees().rem_euclid(360.0))
                    )
                }
                ElementData::Circle { center, radius } => format!(
                    "CIRCLE  center ({}, {})  radius {}  circumference {}  area {}",
                    f(center.x),
                    f(center.y),
                    f(*radius),
                    f(TAU * radius),
                    f(std::f64::consts::PI * radius * radius)
                ),
                ElementData::Arc { center, radius, start_angle, end_angle } => format!(
                    "ARC  center ({}, {})  radius {}  {}° → {}°  length {}",
                    f(center.x),
                    f(center.y),
                    f(*radius),
                    f(start_angle.to_degrees().rem_euclid(360.0)),
                    f(end_angle.to_degrees()),
                    f(radius * (end_angle - start_angle))
                ),
                ElementData::Polyline { points, closed } => {
                    let mut s = format!(
                        "POLYLINE  {} points  {}  length {}",
                        points.len(),
                        if *closed { "closed" } else { "open" },
                        f(loop_len(points, *closed))
                    );
                    if *closed && points.len() >= 3 {
                        s.push_str(&format!("  area {}", f(loop_area_signed(points).abs())));
                    }
                    s
                }
                ElementData::Spline { fit } => format!(
                    "SPLINE  {} fit points  length {}",
                    fit.len(),
                    f(loop_len(&crate::nurbs::spline_polyline(fit), false))
                ),
                ElementData::Insert { def, pos, scale, rotation, flip } => format!(
                    "BLOCK  \"{}\"  at ({}, {})  scale {}  rotation {}°{}",
                    def.name,
                    f(pos.x),
                    f(pos.y),
                    f(*scale),
                    f(rotation.to_degrees().rem_euclid(360.0)),
                    if *flip { "  mirrored" } else { "" }
                ),
                ElementData::Dimension { start, end, .. } => {
                    format!("DIMENSION  {}", f((end.x - start.x).hypot(end.y - start.y)))
                }
                ElementData::Dim2 { kind, p } => format!(
                    "DIMENSION {}  {}",
                    match kind {
                        DimKind::Radius => "radius",
                        DimKind::Diameter => "diameter",
                        DimKind::Angular => "angular",
                    },
                    dim2_label(*kind, p).unwrap_or_default()
                ),
                ElementData::Text { pos, height, text, .. } => format!(
                    "TEXT  \"{}\"  at ({}, {})  height {}",
                    text.lines().next().unwrap_or(""),
                    f(pos.x),
                    f(pos.y),
                    f(*height)
                ),
                ElementData::Point { pos } => format!("POINT  ({}, {})", f(pos.x), f(pos.y)),
                ElementData::Fill { loops, .. } => format!("FILL  {} loop(s)", loops.len()),
                ElementData::Hatch { loops, .. } => format!("HATCH  {} loop(s)", loops.len()),
            };
            lines.push(format!("{}   [{}]", body, layer));
        }
        if sel.len() > 8 {
            lines.push(format!("… and {} more", sel.len() - 8));
        }
        lines.join("\n")
    }
}
