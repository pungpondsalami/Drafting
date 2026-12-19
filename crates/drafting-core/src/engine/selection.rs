//! Engine: เลือก/hover/ลบ, copy-paste
use super::*;

impl Engine {
    pub(super) fn pick_at(&self, wx: f64, wy: f64) -> Option<u64> {
        let tol = 6.0 / self.camera.scale;
        let query_box = BoundingBox {
            min_x: wx - tol,
            min_y: wy - tol,
            max_x: wx + tol,
            max_y: wy + tol,
        };
        let mut hits = Vec::new();
        self.spatial_index.query(&query_box, &mut hits);

        let p = Point { x: wx, y: wy };
        let mut best: Option<(f64, u64)> = None;
        for id in hits.into_iter().copied() {
            let Some(i) = self.index_of(id) else { continue };
            if !self.pickable(i) {
                continue;
            }
            let mut d = self.history[i].data.distance_to(p);
            // คลิกข้างในพื้นที่ทึบเลือกได้ แต่ให้เส้นที่อยู่ใกล้ ๆ ชนะ
            if d > tol * 0.9 && self.history[i].data.fill_contains(p) {
                d = tol * 0.9;
            }
            if d > tol {
                continue;
            }
            let better = match best {
                None => true,
                Some((bd, bid)) => d < bd - 1e-9 || ((d - bd).abs() <= 1e-9 && id > bid),
            };
            if better {
                best = Some((d, id));
            }
        }
        best.map(|(_, id)| id)
    }

    pub fn select_at(&mut self, world_x: f64, world_y: f64, add_to_selection: bool) {
        self.finish_move();
        self.sel_rev += 1;
        self.last_sel_box = None;
        let top = self.pick_at(world_x, world_y);

        if !add_to_selection {
            for el in &mut self.history {
                el.is_selected = false;
            }
        }
        if let Some(i) = top.and_then(|id| self.index_of(id)) {
            self.history[i].is_selected = true;
        }
    }

    pub fn hover_at(&mut self, world_x: f64, world_y: f64) {
        self.finish_move();
        self.hovered_id = self.pick_at(world_x, world_y);
    }

    pub fn delete_selected(&mut self) -> usize {
        let n = self.history.iter().filter(|e| e.is_selected).count();
        if n == 0 {
            return 0;
        }
        self.checkpoint();
        self.history.retain(|e| !e.is_selected);
        self.hovered_id = None;
        self.rebuild_index();
        n
    }

    pub fn select_in_box(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        crossing: bool,
        add_to_selection: bool,
    ) {
        self.sel_rev += 1;
        self.last_sel_box = crossing.then(|| (x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2)));
        let sel_box = BoundingBox::from_points(x1, y1, x2, y2);

        if !add_to_selection {
            for el in &mut self.history {
                el.is_selected = false;
            }
        }

        let mut hits = Vec::new();
        self.spatial_index.query(&sel_box, &mut hits);
        let hit_ids: Vec<u64> = hits.into_iter().copied().collect();

        for id in hit_ids {
            let Some(i) = self.index_of(id) else { continue };
            if !self.pickable(i) {
                continue;
            }
            let el = &mut self.history[i];
            let hit = if crossing {
                el.data.touches_rect(&sel_box)
            } else {
                let bb = el.bounding_box();
                bb.min_x >= sel_box.min_x
                    && bb.max_x <= sel_box.max_x
                    && bb.min_y >= sel_box.min_y
                    && bb.max_y <= sel_box.max_y
            };
            if hit {
                el.is_selected = true;
            }
        }
    }

    /// เลือกทุกวัตถุที่มองเห็นและไม่ล็อก (Ctrl+A); คืนจำนวนที่เลือก
    pub fn select_all(&mut self) -> usize {
        self.finish_move();
        self.sel_rev += 1;
        self.last_sel_box = None;
        let mut n = 0;
        for i in 0..self.history.len() {
            let ok = self.pickable(i);
            self.history[i].is_selected = ok;
            n += ok as usize;
        }
        n
    }

    /// วัตถุใต้จุดนี้ (id, เลือกอยู่หรือไม่) — ใช้กับเมนูคลิกขวา
    pub fn object_at(&self, wx: f64, wy: f64) -> Option<(u64, bool)> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        Some((id, self.history[i].is_selected))
    }

    /// มีวัตถุที่เลือกอยู่กี่ชิ้น / มีชิ้นที่ Explode ได้ (polyline, spline, block) ไหม
    pub fn selection_summary(&self) -> (usize, bool) {
        let mut n = 0;
        let mut can = false;
        for e in self.history.iter().filter(|e| e.is_selected) {
            n += 1;
            can |= matches!(e.data, ElementData::Polyline { .. } | ElementData::Spline { .. } | ElementData::Insert { .. });
        }
        (n, can)
    }

    pub fn deselect_all(&mut self) {
        self.sel_rev += 1;
        self.last_sel_box = None;
        for el in &mut self.history {
            el.is_selected = false;
        }
    }

    /// ข้อมูลของวัตถุตาม id (ข้ามตัวที่ไม่มีแล้ว)
    pub fn data_by_ids(&self, ids: &[u64]) -> Vec<&ElementData> {
        ids.iter()
            .filter_map(|&id| self.index_of(id))
            .map(|i| &self.history[i].data)
            .collect()
    }

    /// กรอบรวมของวัตถุที่เลือก (แคชตาม sel_rev ไม่คำนวณซ้ำทุกเฟรม)
    pub fn selection_bbox(&self) -> Option<(Point, Point)> {
        let c = self.sel_bbox_cache.get();
        if c.0 == self.sel_rev && c.1 == self.history.len() {
            return c.2.map(|(a, b, x, y)| (Point { x: a, y: b }, Point { x, y }));
        }
        let mut r: Option<(f64, f64, f64, f64)> = None;
        for e in self.history.iter().filter(|e| e.is_selected) {
            let b = e.bounding_box();
            if !(b.min_x.is_finite() && b.max_x.is_finite() && b.min_y.is_finite() && b.max_y.is_finite()) {
                continue;
            }
            r = Some(match r {
                None => (b.min_x, b.min_y, b.max_x, b.max_y),
                Some((a, bb, c2, d)) => (a.min(b.min_x), bb.min(b.min_y), c2.max(b.max_x), d.max(b.max_y)),
            });
        }
        self.sel_bbox_cache.set((self.sel_rev, self.history.len(), r));
        r.map(|(a, b, x, y)| (Point { x: a, y: b }, Point { x, y }))
    }

    /// Copy: ทำสำเนาวัตถุที่เลือก (ไม่แตะแบบ)
    pub fn copy_selected(&self) -> Vec<ClipItem> {
        self.history
            .iter()
            .filter(|e| e.is_selected)
            .map(|e| ClipItem {
                layer: self.layers[e.layer].clone(),
                color: e.color,
                style: e.style.clone(),
                data: e.data.clone(),
            })
            .collect()
    }

    /// Paste: วางสำเนาเลื่อน (dx, dy) แล้วเลือกชิ้นที่วาง; layer ชื่อเดียวกันใช้ของเดิม ไม่มีก็สร้าง
    pub fn paste_items(&mut self, items: &[ClipItem], dx: f64, dy: f64) -> usize {
        if items.is_empty() {
            return 0;
        }
        self.checkpoint();
        for el in &mut self.history {
            el.is_selected = false;
        }
        for it in items {
            if let ElementData::Insert { def, .. } = &it.data {
                self.register_block(def.clone());
            }
            let li = match self.layers.iter().position(|l| l.name.eq_ignore_ascii_case(&it.layer.name)) {
                Some(i) => i,
                None => {
                    self.layers.push(it.layer.clone());
                    self.layers.len() - 1
                }
            };
            let mut data = it.data.clone();
            data.translate(dx, dy);
            let id = self.get_next_id();
            self.add_element(DrawingElement {
                id,
                is_selected: true,
                layer: li,
                color: it.color,
                style: it.style.clone(),
                data,
            });
        }
        self.sel_rev += 1;
        items.len()
    }
}
