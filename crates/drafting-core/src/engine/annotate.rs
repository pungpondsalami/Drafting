//! Engine: hatch และข้อความ
use super::*;

impl Engine {
    /// หาพื้นที่ปิดที่ครอบจุด (wx, wy) จากเส้น วงกลม ส่วนโค้ง polyline ของวัตถุที่มองเห็น
    pub fn hatch_region(&self, wx: f64, wy: f64) -> Result<hatch::Region, &'static str> {
        let Some(root) = self.spatial_index.get_root_bounds() else {
            return Err("Nothing to hatch");
        };
        let diag = (root.max_x - root.min_x).hypot(root.max_y - root.min_y);
        let eps = (diag * 1e-9).max(1e-7);

        // เส้นของแต่ละวัตถุ (แคช) + index ย่อยสำหรับวัตถุที่มีหลายเส้น (polyline ยาว ๆ)
        let mut cache: std::collections::HashMap<
            u64,
            (Vec<hatch::Seg>, Option<SpatialIndex<usize>>),
        > = std::collections::HashMap::new();
        let mut fetch = |bb: &BoundingBox| -> Vec<hatch::Seg> {
            let mut hits = Vec::new();
            self.spatial_index.query(bb, &mut hits);
            let ids: Vec<u64> = hits.into_iter().copied().collect();
            let mut out = Vec::new();
            for id in ids {
                let ent = cache.entry(id).or_insert_with(|| {
                    let mut v = Vec::new();
                    if let Some(i) = self.index_of(id) {
                        if self.layer_visible(i) {
                            hatch::element_segs(id, &self.history[i].data, &mut v);
                        }
                    }
                    let tree = if v.len() > 64 {
                        let mut t = SpatialIndex::new(8);
                        for (k, s) in v.iter().enumerate() {
                            t.insert(k, s.bbox());
                        }
                        Some(t)
                    } else {
                        None
                    };
                    (v, tree)
                });
                match &ent.1 {
                    Some(t) => {
                        let mut near = Vec::new();
                        t.query(bb, &mut near);
                        for k in near {
                            let s = ent.0[*k];
                            if s.bbox().intersects(bb) {
                                out.push(s);
                            }
                        }
                    }
                    None => out.extend(ent.0.iter().filter(|s| s.bbox().intersects(bb)).copied()),
                }
            }
            out
        };
        let mut region = hatch::find_region(&mut fetch, Point { x: wx, y: wy }, &root, eps)?;

        // เกาะที่เป็นวงกลม / polyline ปิด อยู่ข้างในทั้งหมดแต่รังสีไม่โดน
        let mut ob = BoundingBox {
            min_x: f64::MAX,
            min_y: f64::MAX,
            max_x: f64::MIN,
            max_y: f64::MIN,
        };
        for p in &region.outer {
            ob.min_x = ob.min_x.min(p.x);
            ob.min_y = ob.min_y.min(p.y);
            ob.max_x = ob.max_x.max(p.x);
            ob.max_y = ob.max_y.max(p.y);
        }
        let mut hits = Vec::new();
        self.spatial_index.query(&ob, &mut hits);
        let mut ids: Vec<u64> = hits.into_iter().copied().collect();
        ids.sort_unstable();
        let mut added = 0;
        for id in ids {
            if added >= 500 {
                break;
            }
            if region.used.contains(&id) {
                continue;
            }
            let Some(i) = self.index_of(id) else { continue };
            if !self.layer_visible(i) {
                continue;
            }
            let pts: Vec<Point> = match &self.history[i].data {
                ElementData::Circle { center, radius } if *radius > eps => {
                    hatch::circle_points(*center, *radius)
                }
                ElementData::Polyline { points, closed: true } if points.len() >= 3 => points.clone(),
                _ => continue,
            };
            if pts.iter().all(|p| hatch::point_in_poly(*p, &region.outer)) {
                region.holes.push(pts);
                added += 1;
            }
        }
        Ok(region)
    }

    /// สร้าง hatch (solid = Fill ทึบ) ในพื้นที่ปิดที่ครอบจุดนี้
    pub fn hatch_at(
        &mut self,
        wx: f64,
        wy: f64,
        spec: HatchSpec,
        solid: bool,
    ) -> Result<u64, &'static str> {
        if !solid && !(spec.spacing > 0.0 && spec.spacing.is_finite() && spec.angle.is_finite()) {
            return Err("Hatch spacing must be greater than 0");
        }
        self.finish_move();
        let region = self.hatch_region(wx, wy)?;
        let mut loops = vec![region.outer];
        loops.extend(region.holes);
        self.checkpoint();
        let data = if solid {
            ElementData::Fill { loops, filled: true }
        } else {
            ElementData::Hatch { loops, spec }
        };
        Ok(self.push_new(data))
    }

    /// แก้รูปแบบ hatch (คืน false ถ้าไม่ใช่ hatch)
    pub fn set_hatch_spec(&mut self, id: u64, new: HatchSpec) -> bool {
        let Some(i) = self.index_of(id) else { return false };
        match &self.history[i].data {
            ElementData::Hatch { spec, .. } if *spec == new => return true,
            ElementData::Hatch { .. } => {}
            _ => return false,
        }
        if !(new.spacing > 0.0 && new.spacing.is_finite() && new.angle.is_finite()) {
            return false;
        }
        self.checkpoint();
        if let ElementData::Hatch { spec, .. } = &mut self.history[i].data {
            *spec = new;
        }
        true
    }

    /// เพิ่มข้อความ (หลายบรรทัด → ยึดมุมซ้ายบน, บรรทัดเดียว → ยึดเส้นฐานซ้าย)
    pub fn add_text(&mut self, pos: Point, text: String, height: f64, rotation: f64) -> Option<u64> {
        if text.trim().is_empty() || !(height > 0.0 && height.is_finite()) || !rotation.is_finite() {
            return None;
        }
        let valign = if text.contains('\n') { VAlign::Top } else { VAlign::Baseline };
        self.checkpoint();
        Some(self.push_new(ElementData::Text {
            pos,
            height,
            rotation,
            text,
            halign: HAlign::Left,
            valign,
            width: 0.0,
        }))
    }

    /// แก้ข้อความ ความสูง และมุมของ Text (คืน false ถ้าไม่ใช่ Text หรือค่าไม่ถูกต้อง)
    pub fn set_text(&mut self, id: u64, new_text: String, new_height: f64, new_rot: f64) -> bool {
        let Some(i) = self.index_of(id) else { return false };
        if !matches!(self.history[i].data, ElementData::Text { .. })
            || new_text.trim().is_empty()
            || !(new_height > 0.0 && new_height.is_finite())
            || !new_rot.is_finite()
        {
            return false;
        }
        self.checkpoint();
        if let ElementData::Text { text, height, rotation, .. } = &mut self.history[i].data {
            *text = new_text;
            *height = new_height;
            *rotation = new_rot;
        }
        self.rebuild_index();
        true
    }

    /// วัตถุที่แก้ไขได้ (Text / Hatch) ใต้จุดนี้ สำหรับดับเบิลคลิก
    pub fn edit_target(&mut self, wx: f64, wy: f64) -> Option<(u64, ElementData)> {
        self.hover_at(wx, wy);
        let id = self.hovered_id?;
        let i = self.index_of(id)?;
        match &self.history[i].data {
            d @ (ElementData::Text { .. } | ElementData::Hatch { .. }) => Some((id, d.clone())),
            _ => None,
        }
    }
}
