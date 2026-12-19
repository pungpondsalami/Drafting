//! Engine: grid snap และ object snap
use super::*;

impl Engine {
    pub fn get_snapped_pos(&self, wx: f64, wy: f64, is_enabled: bool) -> (f64, f64) {
        if !is_enabled {
            return (wx, wy);
        }

        let scale = self.camera.scale;
        let grid_base = 100.0;
        let lod = scale.log10().floor();
        let step_major = grid_base / 10.0f64.powf(lod);
        let step_minor = step_major / 10.0;

        // snap ที่ช่องย่อยทุกช่อง (ช่องย่อยเป็นพหุคูณของกัน เส้นหลักจึงถูก snap ได้ด้วย)
        // ซูมออกจนช่องย่อยถี่เกิน 8 px ค่อยถอยไป snap ที่ช่องหลัก
        let step = if step_minor * scale >= 8.0 { step_minor } else { step_major };
        ((wx / step).round() * step, (wy / step).round() * step)
    }

    pub fn find_object_snap(
        &self,
        wx: f64,
        wy: f64,
        settings: &SnapSettings,
    ) -> Option<(Point, SnapKind)> {
        self.find_object_snap_ex(wx, wy, settings, false)
    }

    /// exclude_selected = ไม่จับวัตถุที่เลือกอยู่ (ใช้ตอน Move เพราะมันกำลังเคลื่อนตามเมาส์)
    pub fn find_object_snap_ex(
        &self,
        wx: f64,
        wy: f64,
        settings: &SnapSettings,
        exclude_selected: bool,
    ) -> Option<(Point, SnapKind)> {
        let tol = 12.0 / self.camera.scale;
        let query_box = BoundingBox {
            min_x: wx - tol,
            min_y: wy - tol,
            max_x: wx + tol,
            max_y: wy + tol,
        };
        let mut hits = Vec::new();
        self.spatial_index.query(&query_box, &mut hits);

        let elems: Vec<&ElementData> = hits
            .into_iter()
            .copied()
            .filter_map(|id| self.index_of(id))
            .filter(|&i| self.layer_visible(i))
            .filter(|&i| !(exclude_selected && self.history[i].is_selected))
            .map(|i| &self.history[i].data)
            .collect();

        let mut best: Option<(f64, Point, SnapKind)> = None;
        let mut consider = |p: Point, kind: SnapKind| {
            if !settings.allows(kind) {
                return;
            }
            let d = ((p.x - wx).powi(2) + (p.y - wy).powi(2)).sqrt();
            if d > tol {
                return;
            }
            // จุดสำคัญ (endpoint/center/intersection) ได้แต้มต่อเล็กน้อย
            let bonus = match kind {
                SnapKind::Endpoint
                | SnapKind::Center
                | SnapKind::Intersection
                | SnapKind::Perpendicular
                | SnapKind::Tangent => tol * 0.25,
                _ => 0.0,
            };
            let score = d - bonus;
            if best.map_or(true, |(s, _, _)| score < s) {
                best = Some((score, p, kind));
            }
        };

        // Insert → จับจุดของวัตถุข้างใน
        let mut leaf_store: Vec<ElementData> = Vec::new();
        for d in &elems {
            if matches!(d, ElementData::Insert { .. }) {
                d.leaves_into(&mut leaf_store, 0);
            }
        }
        let elems: Vec<&ElementData> = elems
            .into_iter()
            .filter(|d| !matches!(d, ElementData::Insert { .. }))
            .chain(leaf_store.iter())
            .collect();

        for data in &elems {
            match data {
                ElementData::Insert { .. } => {}
                ElementData::Point { pos } => consider(*pos, SnapKind::Endpoint),
                ElementData::Line { start, end } => {
                    consider(*start, SnapKind::Endpoint);
                    consider(*end, SnapKind::Endpoint);
                    consider(
                        Point { x: (start.x + end.x) / 2.0, y: (start.y + end.y) / 2.0 },
                        SnapKind::Midpoint,
                    );
                }
                ElementData::Circle { center, radius } => {
                    consider(*center, SnapKind::Center);
                    consider(Point { x: center.x + radius, y: center.y }, SnapKind::Quadrant);
                    consider(Point { x: center.x - radius, y: center.y }, SnapKind::Quadrant);
                    consider(Point { x: center.x, y: center.y + radius }, SnapKind::Quadrant);
                    consider(Point { x: center.x, y: center.y - radius }, SnapKind::Quadrant);
                }
                ElementData::Dimension { start, end, .. } => {
                    consider(*start, SnapKind::Endpoint);
                    consider(*end, SnapKind::Endpoint);
                }
                ElementData::Dim2 { kind, p } => {
                    for (a, b) in dim2_segments(*kind, p) {
                        consider(a, SnapKind::Endpoint);
                        consider(b, SnapKind::Endpoint);
                    }
                }
                ElementData::Arc { center, radius, start_angle, end_angle } => {
                    consider(*center, SnapKind::Center);
                    consider(arc_point(*center, *radius, *start_angle), SnapKind::Endpoint);
                    consider(arc_point(*center, *radius, *end_angle), SnapKind::Endpoint);
                    consider(
                        arc_point(*center, *radius, (*start_angle + *end_angle) / 2.0),
                        SnapKind::Midpoint,
                    );
                    for k in 0..4 {
                        let a = k as f64 * FRAC_PI_2;
                        if angle_in_range(a, *start_angle, *end_angle) {
                            consider(arc_point(*center, *radius, a), SnapKind::Quadrant);
                        }
                    }
                }
                ElementData::Text { pos, .. } => consider(*pos, SnapKind::Endpoint),
                ElementData::Hatch { .. } => {}
                ElementData::Fill { loops, .. } => {
                    for p in loops.iter().flatten().take(256) {
                        consider(*p, SnapKind::Endpoint);
                    }
                }
                ElementData::Spline { fit } => {
                    for p in fit {
                        consider(*p, SnapKind::Endpoint);
                    }
                }
                ElementData::Polyline { points, closed } => {
                    for p in points {
                        consider(*p, SnapKind::Endpoint);
                    }
                    let n = points.len();
                    let segs = if *closed { n } else { n.saturating_sub(1) };
                    for i in 0..segs {
                        let (a, b) = (points[i], points[(i + 1) % n]);
                        consider(
                            Point { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0 },
                            SnapKind::Midpoint,
                        );
                    }
                }
            }
        }

        // Perpendicular / Tangent: ต้องมีจุดอ้างอิง (จุดก่อนหน้าของคำสั่งที่กำลังทำ)
        if let Some(f) = self.snap_from.get() {
            for data in &elems {
                for prim in prims(data) {
                    match prim {
                        Prim::Seg(a, b) => {
                            if let Some(p) = foot_on_seg(f, a, b) {
                                consider(p, SnapKind::Perpendicular);
                            }
                        }
                        Prim::Circle { c, r } => {
                            for p in circle_perp(f, c, r) {
                                consider(p, SnapKind::Perpendicular);
                            }
                            for p in circle_tangent(f, c, r) {
                                consider(p, SnapKind::Tangent);
                            }
                        }
                        Prim::Arc { c, r, s, e } => {
                            for p in circle_perp(f, c, r).into_iter().filter(|p| on_arc(*p, c, s, e)) {
                                consider(p, SnapKind::Perpendicular);
                            }
                            for p in circle_tangent(f, c, r).into_iter().filter(|p| on_arc(*p, c, s, e)) {
                                consider(p, SnapKind::Tangent);
                            }
                        }
                    }
                }
            }
        }

        if settings.intersection {
            let n = elems.len().min(32);
            let lists: Vec<Vec<Prim>> = elems[..n].iter().map(|d| prims(d)).collect();
            for i in 0..n {
                for j in (i + 1)..n {
                    for a in &lists[i] {
                        for b in &lists[j] {
                            for p in intersect_prims(a, b) {
                                consider(p, SnapKind::Intersection);
                            }
                        }
                    }
                }
            }
        }

        // Nearest: จุดบนเส้นที่ใกล้เมาส์สุด ใช้เมื่อไม่มี snap อื่นเลย
        if best.is_none() && settings.nearest {
            let cur = Point { x: wx, y: wy };
            let mut nb: Option<(f64, Point)> = None;
            for data in &elems {
                for prim in prims(data) {
                    if let Some(p) = nearest_on_prim(cur, &prim) {
                        let d = (p.x - wx).hypot(p.y - wy);
                        if d <= tol && nb.map_or(true, |(bd, _)| d < bd) {
                            nb = Some((d, p));
                        }
                    }
                }
            }
            if let Some((d, p)) = nb {
                best = Some((d, p, SnapKind::Nearest));
            }
        }

        best.map(|(_, p, k)| (p, k))
    }

    pub fn get_input_snap(
        &self,
        wx: f64,
        wy: f64,
        enabled: bool,
        settings: &SnapSettings,
    ) -> (f64, f64, Option<SnapKind>) {
        self.get_input_snap_ex(wx, wy, enabled, settings, false)
    }

    pub fn get_input_snap_ex(
        &self,
        wx: f64,
        wy: f64,
        enabled: bool,
        settings: &SnapSettings,
        exclude_selected: bool,
    ) -> (f64, f64, Option<SnapKind>) {
        if !enabled {
            return (wx, wy, None);
        }
        if let Some((p, kind)) = self.find_object_snap_ex(wx, wy, settings, exclude_selected) {
            return (p.x, p.y, Some(kind));
        }
        let (x, y) = self.get_snapped_pos(wx, wy, true);
        (x, y, None)
    }
}
