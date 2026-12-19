//! Engine: offset, fillet/chamfer, trim/extend, explode, break, join, stretch
use super::*;

impl Engine {
    pub fn offset_pick(&mut self, wx: f64, wy: f64) -> Option<u64> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        if matches!(
            self.history[i].data,
            ElementData::Dimension { .. } | ElementData::Dim2 { .. } | ElementData::Fill { .. } | ElementData::Hatch { .. } | ElementData::Text { .. }
        ) {
            return None;
        }
        self.deselect_all();
        self.history[i].is_selected = true;
        Some(id)
    }

    pub fn offset_preview(&self, id: u64, side: Point, dist: f64) -> Option<ElementData> {
        let i = self.index_of(id)?;
        offset_data(&self.history[i].data, side, dist).ok()
    }

    /// เส้นตรง (Line) ใต้เมาส์ สำหรับ Fillet / Chamfer
    pub fn corner_pick(&self, wx: f64, wy: f64) -> Option<u64> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        matches!(self.history[i].data, ElementData::Line { .. }).then_some(id)
    }

    /// คำนวณ Fillet (chamfer = false, v = รัศมี) หรือ Chamfer (v = ระยะตัดมุมตามแต่ละเส้น) โดยไม่แก้ข้อมูล
    /// ส่วนที่คลิก (p1, p2) คือส่วนที่เก็บไว้; v = 0 ของ Fillet = ต่อมุมให้ชนกันเฉยๆ
    pub(super) fn corner_plan(
        &self,
        id1: u64,
        p1: Point,
        id2: u64,
        p2: Point,
        v: f64,
        chamfer: bool,
    ) -> Result<CornerPlan, &'static str> {
        if id1 == id2 {
            return Err("Pick two different lines");
        }
        let i1 = self.index_of(id1).ok_or("Object no longer exists")?;
        let i2 = self.index_of(id2).ok_or("Object no longer exists")?;
        let (ElementData::Line { start: a1, end: b1 }, ElementData::Line { start: a2, end: b2 }) =
            (&self.history[i1].data, &self.history[i2].data)
        else {
            return Err("Fillet / Chamfer works on two straight lines");
        };
        let (a1, b1, a2, b2) = (*a1, *b1, *a2, *b2);
        let (d1x, d1y) = (b1.x - a1.x, b1.y - a1.y);
        let (d2x, d2y) = (b2.x - a2.x, b2.y - a2.y);
        let (l1, l2) = (d1x.hypot(d1y), d2x.hypot(d2y));
        let den = d1x * d2y - d1y * d2x;
        if l1 < 1e-12 || l2 < 1e-12 || den.abs() < 1e-9 * l1 * l2 {
            return Err("Lines are parallel");
        }
        let t = ((a2.x - a1.x) * d2y - (a2.y - a1.y) * d2x) / den;
        let x = Point { x: a1.x + d1x * t, y: a1.y + d1y * t };
        // ทิศจากจุดตัดไปทางด้านที่คลิก
        let dir = |dx: f64, dy: f64, l: f64, p: Point| {
            let s = (p.x - x.x) * dx + (p.y - x.y) * dy;
            let sg = if s >= 0.0 { 1.0 } else { -1.0 };
            (dx / l * sg, dy / l * sg)
        };
        let u1 = dir(d1x, d1y, l1, p1);
        let u2 = dir(d2x, d2y, l2, p2);
        // ปลายที่เก็บไว้ (ไกลจุดตัดสุดไปทางด้านที่คลิก) และระยะจากจุดตัด
        let far = |a: Point, b: Point, u: (f64, f64)| {
            let sa = (a.x - x.x) * u.0 + (a.y - x.y) * u.1;
            let sb = (b.x - x.x) * u.0 + (b.y - x.y) * u.1;
            if sa >= sb { (a, sa) } else { (b, sb) }
        };
        let (e1, s1) = far(a1, b1, u1);
        let (e2, s2) = far(a2, b2, u2);
        let ang = (u1.0 * u2.0 + u1.1 * u2.1).clamp(-1.0, 1.0).acos(); // มุมระหว่างสองแขน
        if ang < 1e-6 || std::f64::consts::PI - ang < 1e-6 {
            return Err("Lines are parallel");
        }
        let v = if v.is_finite() { v.max(0.0) } else { 0.0 };
        let tdist = if chamfer {
            v
        } else if v <= 1e-12 {
            0.0
        } else {
            v / (ang / 2.0).tan()
        };
        if tdist > 1e-12 && (tdist > s1 - 1e-6 || tdist > s2 - 1e-6) {
            return Err("Lines are too short for this size");
        }
        let t1 = Point { x: x.x + u1.0 * tdist, y: x.y + u1.1 * tdist };
        let t2 = Point { x: x.x + u2.0 * tdist, y: x.y + u2.1 * tdist };
        let extra = if !chamfer && v > 1e-12 {
            let bis = (u1.0 + u2.0, u1.1 + u2.1);
            let bl = bis.0.hypot(bis.1);
            let cdist = v / (ang / 2.0).sin();
            let c = Point { x: x.x + bis.0 / bl * cdist, y: x.y + bis.1 / bl * cdist };
            let aa = (t1.y - c.y).atan2(t1.x - c.x);
            let ab = (t2.y - c.y).atan2(t2.x - c.x);
            let dd = (ab - aa + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI;
            let (s, span) = if dd >= 0.0 { (aa, dd) } else { (ab, -dd) };
            let s = s.rem_euclid(TAU);
            Some(ElementData::Arc { center: c, radius: v, start_angle: s, end_angle: s + span })
        } else if chamfer && tdist > 1e-12 {
            Some(ElementData::Line { start: t1, end: t2 })
        } else {
            None
        };
        Ok(CornerPlan {
            info: CornerInfo { ids: vec![id1, id2], x, u1, u2, e1, e2, ang, v, chamfer, tdist },
            i1,
            i2,
            t1,
            t2,
            extra,
        })
    }

    /// พรีวิว: คืนข้อมูลสำหรับวาด ghost (ไม่แก้แบบ)
    pub fn corner_preview(
        &self,
        id1: u64,
        p1: Point,
        id2: u64,
        p2: Point,
        v: f64,
        chamfer: bool,
    ) -> Result<CornerInfo, &'static str> {
        self.corner_plan(id1, p1, id2, p2, v, chamfer).map(|p| p.info)
    }

    /// ทำ Fillet / Chamfer จริง
    pub fn corner_apply(
        &mut self,
        id1: u64,
        p1: Point,
        id2: u64,
        p2: Point,
        v: f64,
        chamfer: bool,
    ) -> Result<CornerInfo, &'static str> {
        let CornerPlan { mut info, i1, i2, t1, t2, extra } =
            self.corner_plan(id1, p1, id2, p2, v, chamfer)?;
        let (layer, color, style) =
            (self.history[i1].layer, self.history[i1].color, self.history[i1].style.clone());
        self.checkpoint();
        self.history[i1].data = ElementData::Line { start: t1, end: info.e1 };
        self.history[i2].data = ElementData::Line { start: t2, end: info.e2 };
        if let Some(data) = extra {
            let id = self.get_next_id();
            info.ids.push(id);
            self.add_element(DrawingElement { id, is_selected: false, layer, color, style, data });
        }
        self.rebuild_index();
        Ok(info)
    }

    pub fn offset_apply(&mut self, id: u64, side: Point, dist: f64) -> Result<(), &'static str> {
        self.offset_apply_new(id, side, dist).map(|_| ())
    }

    /// เหมือน offset_apply แต่คืน id ของวัตถุที่สร้างใหม่
    pub fn offset_apply_new(
        &mut self,
        id: u64,
        side: Point,
        dist: f64,
    ) -> Result<u64, &'static str> {
        let i = self.index_of(id).ok_or("Object no longer exists")?;
        let data = offset_data(&self.history[i].data, side, dist)?;
        let (layer, color, style) =
            (self.history[i].layer, self.history[i].color, self.history[i].style.clone());
        self.checkpoint();
        let id = self.get_next_id();
        self.add_element(DrawingElement { id, is_selected: false, layer, color, style, data });
        Ok(id)
    }

    pub(super) fn cutters_in(&self, skip_id: u64, area: &BoundingBox) -> Vec<Prim> {
        let mut hits = Vec::new();
        self.spatial_index.query(area, &mut hits);
        hits.into_iter()
            .copied()
            .filter(|&id| id != skip_id)
            .filter_map(|id| self.index_of(id))
            .filter(|&i| self.layer_visible(i))
            .flat_map(|i| prims(&self.history[i].data))
            .collect()
    }

    pub(super) fn trim_cutters(&self, id: u64, i: usize) -> Vec<Prim> {
        let b = self.history[i].bounding_box();
        let pad = 1e-6 * (1.0 + (b.max_x - b.min_x).max(b.max_y - b.min_y));
        let area = BoundingBox {
            min_x: b.min_x - pad,
            min_y: b.min_y - pad,
            max_x: b.max_x + pad,
            max_y: b.max_y + pad,
        };
        self.cutters_in(id, &area)
    }

    pub(super) fn extend_cutters(&self, id: u64, i: usize) -> (Vec<Prim>, f64) {
        let diag = self
            .get_elements_bounds()
            .map(|(a, b)| (b.x - a.x).hypot(b.y - a.y))
            .unwrap_or(0.0);
        let reach = diag + 1.0;
        let cutters = match extend_area(&self.history[i].data, reach) {
            Some(area) => self.cutters_in(id, &area),
            None => Vec::new(),
        };
        (cutters, reach)
    }

    pub fn trim_at(&mut self, wx: f64, wy: f64) -> Result<(), &'static str> {
        let id = self.pick_at(wx, wy).ok_or("Click on an object to trim")?;
        let i = self.index_of(id).ok_or("Object no longer exists")?;
        let cutters = self.trim_cutters(id, i);
        let (pieces, _) = trim_data(&self.history[i].data, Point { x: wx, y: wy }, &cutters)?;
        let (layer, color, style) =
            (self.history[i].layer, self.history[i].color, self.history[i].style.clone());
        self.checkpoint();
        self.history.remove(i);
        for data in pieces {
            let nid = self.get_next_id();
            self.history.push(DrawingElement {
                id: nid,
                is_selected: false,
                layer,
                color,
                style: style.clone(),
                data,
            });
        }
        self.rebuild_index();
        Ok(())
    }

    pub fn extend_at(&mut self, wx: f64, wy: f64) -> Result<(), &'static str> {
        let id = self.pick_at(wx, wy).ok_or("Click on an object to extend")?;
        let i = self.index_of(id).ok_or("Object no longer exists")?;
        let (cutters, reach) = self.extend_cutters(id, i);
        let (new, _) = extend_data(&self.history[i].data, Point { x: wx, y: wy }, &cutters, reach)?;
        self.checkpoint();
        self.history[i].data = new;
        self.rebuild_index();
        Ok(())
    }

    pub fn trim_preview(&self, wx: f64, wy: f64) -> Option<ElementData> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        let cutters = self.trim_cutters(id, i);
        trim_data(&self.history[i].data, Point { x: wx, y: wy }, &cutters).ok().map(|(_, r)| r)
    }

    pub fn extend_preview(&self, wx: f64, wy: f64) -> Option<ElementData> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        let (cutters, reach) = self.extend_cutters(id, i);
        extend_data(&self.history[i].data, Point { x: wx, y: wy }, &cutters, reach)
            .ok()
            .map(|(_, a)| a)
    }

    /// แตก Polyline ที่เลือกเป็นเส้นตรงทีละช่วง (ผลลัพธ์ยังถูกเลือกอยู่) คืนจำนวน polyline ที่แตก
    pub fn explode_selected(&mut self) -> usize {
        let ids: std::collections::HashSet<u64> = self
            .history
            .iter()
            .filter(|e| e.is_selected && matches!(e.data, ElementData::Polyline { .. } | ElementData::Spline { .. } | ElementData::Insert { .. }))
            .map(|e| e.id)
            .collect();
        if ids.is_empty() {
            return 0;
        }
        self.checkpoint();
        let mut news = Vec::new();
        for el in self.history.iter().filter(|e| ids.contains(&e.id)) {
            if let ElementData::Spline { fit } = &el.data {
                // Spline → โพลีไลน์ (ยังต่อเนื่อง) ให้ offset/trim ได้ต่อ
                let points = crate::nurbs::spline_polyline(fit);
                if points.len() >= 2 {
                    news.push((el.layer, el.color, el.style.clone(), ElementData::Polyline { points, closed: false }));
                }
            }
            if let ElementData::Polyline { points, closed } = &el.data {
                let n = points.len();
                let segs = if *closed { n } else { n.saturating_sub(1) };
                for i in 0..segs {
                    let (a, b) = (points[i], points[(i + 1) % n]);
                    if (a.x - b.x).hypot(a.y - b.y) > 1e-12 {
                        news.push((el.layer, el.color, el.style.clone(), ElementData::Line { start: a, end: b }));
                    }
                }
            }
        }
        // Insert → วัตถุข้างในหนึ่งชั้น (บล็อกซ้อนยังเป็น Insert) ของที่อยู่ layer 0/ByLayer สืบทอดจาก Insert
        let inserts: Vec<DrawingElement> = self
            .history
            .iter()
            .filter(|e| ids.contains(&e.id) && matches!(e.data, ElementData::Insert { .. }))
            .cloned()
            .collect();
        for el in &inserts {
            if let ElementData::Insert { def, pos, scale, rotation, flip } = &el.data {
                for it in &def.items {
                    let li = if it.layer.name == "0" { el.layer } else { self.layer_index_or_add(&it.layer) };
                    let style = if it.style == crate::linestyle::ElementStyle::default() {
                        el.style.clone()
                    } else {
                        it.style.clone()
                    };
                    news.push((li, it.color.or(el.color), style, def.place(&it.data, *pos, *scale, *rotation, *flip)));
                }
            }
        }
        self.history.retain(|e| !ids.contains(&e.id));
        for (layer, color, style, data) in news {
            let id = self.get_next_id();
            self.history.push(DrawingElement { id, is_selected: true, layer, color, style, data });
        }
        self.rebuild_index();
        self.hovered_id = None;
        ids.len()
    }

    /// วัตถุที่ Break ได้ใต้จุดนี้ (Line / Circle / Arc / Polyline)
    pub fn break_pick(&self, wx: f64, wy: f64) -> Option<u64> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        matches!(
            self.history[i].data,
            ElementData::Line { .. }
                | ElementData::Circle { .. }
                | ElementData::Arc { .. }
                | ElementData::Polyline { .. }
        )
        .then_some(id)
    }

    /// Break: ตัดส่วนระหว่างจุด p1 → p2 ออกจากวัตถุ (Circle/Polyline ปิด ตัดตามทิศ p1 ไป p2)
    pub fn break_apply(&mut self, id: u64, p1: Point, p2: Point) -> Result<(), &'static str> {
        let i = self.index_of(id).ok_or("Object no longer exists")?;
        let pieces = break_data(&self.history[i].data, p1, p2)?;
        let (layer, color, style) =
            (self.history[i].layer, self.history[i].color, self.history[i].style.clone());
        self.checkpoint();
        self.history.remove(i);
        for data in pieces {
            let nid = self.get_next_id();
            self.history.push(DrawingElement {
                id: nid,
                is_selected: false,
                layer,
                color,
                style: style.clone(),
                data,
            });
        }
        self.hovered_id = None;
        self.rebuild_index();
        Ok(())
    }

    /// Join: เชื่อม Line / Polyline เปิด ที่เลือกไว้และปลายชนกัน เป็นเส้นเดียว (วนกลับมาชนตัวเอง = ปิด)
    /// คืนจำนวนกลุ่มที่เชื่อมได้
    pub fn join_selected(&mut self) -> usize {
        let diag = self
            .get_elements_bounds()
            .map(|(a, b)| (b.x - a.x).hypot(b.y - a.y))
            .unwrap_or(0.0);
        let eps = 1e-6 * (1.0 + diag);
        let near = |a: Point, b: Point| (a.x - b.x).hypot(a.y - b.y) <= eps;

        // (จุด, id ของวัตถุต้นทาง, ตำแหน่งใน history ของชิ้นแรก)
        let mut chains: Vec<(Vec<Point>, Vec<u64>, usize)> = Vec::new();
        for (i, e) in self.history.iter().enumerate().filter(|(_, e)| e.is_selected) {
            match &e.data {
                ElementData::Line { start, end } => chains.push((vec![*start, *end], vec![e.id], i)),
                ElementData::Polyline { points, closed: false } if points.len() >= 2 => {
                    chains.push((points.clone(), vec![e.id], i))
                }
                _ => {}
            }
        }

        let mut merged = true;
        while merged {
            merged = false;
            'scan: for i in 0..chains.len() {
                for j in (i + 1)..chains.len() {
                    let (a_first, a_last) = (chains[i].0[0], chains[i].0[chains[i].0.len() - 1]);
                    let (b_first, b_last) = (chains[j].0[0], chains[j].0[chains[j].0.len() - 1]);
                    let case = if near(a_last, b_first) {
                        1
                    } else if near(a_last, b_last) {
                        2
                    } else if near(a_first, b_last) {
                        3
                    } else if near(a_first, b_first) {
                        4
                    } else {
                        0
                    };
                    if case == 0 {
                        continue;
                    }
                    let (mut bp, bids, bi) = chains.remove(j);
                    let a = &mut chains[i];
                    match case {
                        1 => a.0.extend(bp.into_iter().skip(1)),
                        2 => {
                            bp.reverse();
                            a.0.extend(bp.into_iter().skip(1));
                        }
                        3 => {
                            bp.extend(a.0.drain(..).skip(1));
                            a.0 = bp;
                        }
                        _ => {
                            bp.reverse();
                            bp.extend(a.0.drain(..).skip(1));
                            a.0 = bp;
                        }
                    }
                    a.1.extend(bids);
                    a.2 = a.2.min(bi);
                    merged = true;
                    break 'scan;
                }
            }
        }

        // (layer, color, style, data, ids ที่ถูกแทน)
        let mut results: Vec<(usize, Option<Rgb>, crate::linestyle::ElementStyle, ElementData, Vec<u64>)> =
            Vec::new();
        for (mut pts, ids, first) in chains.into_iter().filter(|c| c.1.len() >= 2) {
            let closed = pts.len() >= 4 && near(pts[0], pts[pts.len() - 1]);
            if closed {
                pts.pop();
            }
            // ทิ้งจุดกลางที่อยู่ในแนวเดียวกัน (เส้นตรงสองท่อนต่อกัน → เส้นตรงเส้นเดียว)
            let mut k = 1;
            while k + 1 < pts.len() {
                let (a, b, c) = (pts[k - 1], pts[k], pts[k + 1]);
                let (v1, v2) = ((b.x - a.x, b.y - a.y), (c.x - b.x, c.y - b.y));
                let (l1, l2) = (v1.0.hypot(v1.1), v2.0.hypot(v2.1));
                let cross = v1.0 * v2.1 - v1.1 * v2.0;
                let dot = v1.0 * v2.0 + v1.1 * v2.1;
                if l1 > 0.0 && l2 > 0.0 && cross.abs() <= 1e-9 * l1 * l2 && dot > 0.0 {
                    pts.remove(k);
                } else {
                    k += 1;
                }
            }
            let data = if !closed && pts.len() == 2 {
                ElementData::Line { start: pts[0], end: pts[1] }
            } else {
                ElementData::Polyline { points: pts, closed }
            };
            let e = &self.history[first];
            results.push((e.layer, e.color, e.style.clone(), data, ids));
        }
        if results.is_empty() {
            return 0;
        }

        self.checkpoint();
        let gone: std::collections::HashSet<u64> =
            results.iter().flat_map(|r| r.4.iter().copied()).collect();
        self.history.retain(|e| !gone.contains(&e.id));
        let n = results.len();
        for (layer, color, style, data, _) in results {
            let id = self.get_next_id();
            self.history.push(DrawingElement { id, is_selected: true, layer, color, style, data });
        }
        self.hovered_id = None;
        self.rebuild_index();
        n
    }

    /// Stretch: วัตถุที่เลือกไว้ จุดที่อยู่ในกรอบ crossing ล่าสุดขยับไป (dx, dy) จุดอื่นอยู่ที่เดิม
    /// คืนจำนวนวัตถุที่เปลี่ยน
    pub fn stretch_selected(&mut self, dx: f64, dy: f64) -> usize {
        let Some(r) = self.last_sel_box else { return 0 };
        if dx.abs() < 1e-12 && dy.abs() < 1e-12 {
            return 0;
        }
        let changes: Vec<(usize, ElementData)> = self
            .history
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_selected)
            .filter_map(|(i, e)| e.data.stretched(r, dx, dy).map(|d| (i, d)))
            .collect();
        if changes.is_empty() {
            return 0;
        }
        self.checkpoint();
        let n = changes.len();
        for (i, d) in changes {
            self.history[i].data = d;
        }
        self.last_sel_box = None;
        self.rebuild_index();
        n
    }

    /// ภาพเงาของ Stretch (ว่างถ้ามีเกิน limit ชิ้นเพื่อไม่ให้หน่วง)
    pub fn stretch_preview(&self, dx: f64, dy: f64, limit: usize) -> Vec<ElementData> {
        let Some(r) = self.last_sel_box else { return Vec::new() };
        let mut out = Vec::new();
        for e in self.history.iter().filter(|e| e.is_selected) {
            if let Some(d) = e.data.stretched(r, dx, dy) {
                out.push(d);
                if out.len() > limit {
                    return Vec::new();
                }
            }
        }
        out
    }

    // ---------------- Query / Move-Copy ----------------
}
