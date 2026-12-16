//! Engine: มุมมอง, ซูมให้พอดี, auto-pan, element ที่มองเห็น
use super::*;

impl Engine {
    pub fn get_visible_elements(&self, viewport_bounds: BoundingBox) -> Vec<&DrawingElement> {
        let mut hits = Vec::new();
        // เล็กกว่า 0.5 พิกเซลทั้งสองแกน = มองไม่เห็น ไม่ต้องสร้างคำสั่งวาด
        let min_extent = 0.5 / self.camera.scale.max(1e-9);
        self.spatial_index.query_min(&viewport_bounds, min_extent, &mut hits);
        let mut ids: Vec<u64> = hits.into_iter().copied().collect();
        // กำลังลากย้าย: index ยังเป็นตำแหน่งเดิม จึงเติมชิ้นที่ย้ายและอยู่ในจอตอนนี้เข้าไปเอง
        for &id in &self.moving {
            if let Some(i) = self.index_of(id) {
                let b = self.history[i].bounding_box();
                if b.max_x >= viewport_bounds.min_x
                    && b.min_x <= viewport_bounds.max_x
                    && b.max_y >= viewport_bounds.min_y
                    && b.min_y <= viewport_bounds.max_y
                {
                    ids.push(id);
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        // anim_hidden อาจมีหลายพันตัว: ใช้ HashSet เมื่อมากกว่าไม่กี่ตัว (Vec::contains เป็น O(n) ต่อวัตถุ)
        let hidden_set: Option<std::collections::HashSet<u64>> =
            (self.anim_hidden.len() > 8).then(|| self.anim_hidden.iter().copied().collect());
        ids.into_iter()
            .filter_map(|id| self.index_of(id).map(|i| &self.history[i]))
            .filter(|e| self.layers[e.layer].visible)
            .filter(|e| match &hidden_set {
                Some(h) => !h.contains(&e.id),
                None => !self.anim_hidden.contains(&e.id),
            })
            .collect()
    }

    /// เลขที่เปลี่ยนเมื่อสิ่งที่มีผลต่อคำสั่งวาดเปลี่ยน (ไม่รวมกล้อง) ใช้ข้ามการสร้างคำสั่งวาดซ้ำ
    pub fn scene_rev(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.sel_rev.hash(&mut h);
        self.history.len().hash(&mut h);
        self.id_counter.hash(&mut h);
        self.anim_hidden.hash(&mut h);
        if self.apply_anim.is_playing {
            self.apply_anim.timer.to_bits().hash(&mut h);
        }
        for l in &self.layers {
            l.visible.hash(&mut h);
            l.color.hash(&mut h);
            l.weight.to_bits().hash(&mut h);
            if let Some(t) = &l.linetype {
                t.name.hash(&mut h);
                for p in &t.pattern {
                    p.to_bits().hash(&mut h);
                }
            }
        }
        h.finish()
    }

    pub fn get_all_elements(&self) -> Vec<&DrawingElement> {
        self.history.iter().collect()
    }

    /// ซูมเข้าได้ลึกสุดเท่าไร: แบบใหญ่ → เพดานต่ำลง (แต่ไม่ต่ำกว่า 50 เท่าของเดิม)
    pub(super) fn zoom_limit(&self) -> f64 {
        let diag = self
            .fit_bounds()
            .map(|(a, b)| (b.x - a.x).hypot(b.y - a.y))
            .unwrap_or(0.0);
        if !(diag > 0.0) {
            return MAX_SCALE;
        }
        (SAFE_SCREEN_PX / diag).clamp(50.0, MAX_SCALE)
    }

    pub fn step(&mut self, current_time: u64) -> bool {
        let dt = if let Some(last) = self.last_update_time {
            (current_time - last) as f64 / 1_000_000.0
        } else {
            self.last_update_time = Some(current_time);
            return false;
        };

        self.last_update_time = Some(current_time);
        let dt = dt.min(0.1);
        let key = (self.history.len(), self.id_counter);
        if key != self.zoom_cap_key {
            self.zoom_cap_key = key;
            self.camera.max_scale = self.zoom_limit();
        }

        let camera_changed = self.camera.update(dt);
        let mut array_changed = false;
        let lerp_factor = (dt * 15.0).min(1.0);

        if self.apply_anim.is_playing {
            self.apply_anim.timer += dt;
            if self.apply_anim.timer >= self.apply_anim.total_duration {
                self.apply_anim.is_playing = false;
            }
            array_changed = true;
        }

        let dx = self.array_settings.spacing_x - self.array_settings.anim_spacing_x;
        if dx.abs() > 0.01 {
            self.array_settings.anim_spacing_x += dx * lerp_factor;
            array_changed = true;
        }

        let dy = self.array_settings.spacing_y - self.array_settings.anim_spacing_y;
        if dy.abs() > 0.01 {
            self.array_settings.anim_spacing_y += dy * lerp_factor;
            array_changed = true;
        }

        let ds = self.array_settings.target_anim_scale - self.array_settings.anim_scale;
        if ds.abs() > 0.001 {
            self.array_settings.anim_scale += ds * lerp_factor;
            array_changed = true;
        } else {
            self.array_settings.anim_scale = self.array_settings.target_anim_scale;
        }

        let dp = 1.0 - self.array_settings.polar_t;
        if dp > 0.001 {
            self.array_settings.polar_t += dp * lerp_factor;
            array_changed = true;
        } else {
            self.array_settings.polar_t = 1.0;
        }

        camera_changed || array_changed
    }

    pub fn get_elements_bounds(&self) -> Option<(Point, Point)> {
        self.spatial_index.get_root_bounds().map(|b| {
            (
                Point {
                    x: b.min_x,
                    y: b.min_y,
                },
                Point {
                    x: b.max_x,
                    y: b.max_y,
                },
            )
        })
    }

    /// ขอบเขตของงานหลัก: ตัดวัตถุที่หลุดไกลสุดขอบ (0.2% ต่อด้าน) ออก
    pub fn fit_bounds(&self) -> Option<(Point, Point)> {
        let n = self.history.len();
        if n < 100 {
            return self.get_elements_bounds();
        }
        let bbs: Vec<_> = self.history.iter().map(|e| e.bounding_box()).collect();
        let mut xs: Vec<f64> = bbs.iter().map(|b| (b.min_x + b.max_x) * 0.5).collect();
        let mut ys: Vec<f64> = bbs.iter().map(|b| (b.min_y + b.max_y) * 0.5).collect();
        let cmp = |a: &f64, b: &f64| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal);
        xs.sort_by(cmp);
        ys.sort_by(cmp);
        let lo = (n as f64 * 0.002) as usize;
        let hi = n - 1 - lo;
        let (x0, x1, y0, y1) = (xs[lo], xs[hi], ys[lo], ys[hi]);
        let mut r: Option<(f64, f64, f64, f64)> = None;
        for b in &bbs {
            let (cx, cy) = ((b.min_x + b.max_x) * 0.5, (b.min_y + b.max_y) * 0.5);
            if cx < x0 || cx > x1 || cy < y0 || cy > y1 {
                continue;
            }
            r = Some(match r {
                None => (b.min_x, b.min_y, b.max_x, b.max_y),
                Some((a, bb, c, d)) => (a.min(b.min_x), bb.min(b.min_y), c.max(b.max_x), d.max(b.max_y)),
            });
        }
        match r {
            Some((a, b, c, d)) if (c - a).is_finite() && (d - b).is_finite() => {
                let trimmed = (Point { x: a, y: b }, Point { x: c, y: d });
                match self.get_elements_bounds() {
                    // ตัดทิ้งก็ต่อเมื่อมีของหลุดไกลจริง (ขอบเขตเต็มกว้างกว่างานหลักเกิน 3 เท่า)
                    Some(full)
                        if (full.1.x - full.0.x).hypot(full.1.y - full.0.y)
                            <= 3.0 * (c - a).hypot(d - b) =>
                    {
                        Some(full)
                    }
                    _ => Some(trimmed),
                }
            }
            _ => self.get_elements_bounds(),
        }
    }

    pub fn zoom_to_fit(&mut self, screen_w: f64, screen_h: f64) {
        if let Some((min_p, max_p)) = self.fit_bounds() {
            self.camera
                .focus_on_area(min_p, max_p, (screen_w, screen_h));
        }
    }

    /// Zoom Extents จริง: ทุกชิ้น รวมที่หลุดไกล
    pub fn zoom_to_extents(&mut self, screen_w: f64, screen_h: f64) {
        if let Some((min_p, max_p)) = self.get_elements_bounds() {
            self.camera
                .focus_on_area(min_p, max_p, (screen_w, screen_h));
        }
    }

    pub fn update_auto_pan(&mut self, x: f64, y: f64, width: f64, height: f64) {
        let margin = 40.0;
        let mut dx = 0.0;
        let mut dy = 0.0;

        if x < margin {
            dx = 10.0;
        } else if x > width - margin {
            dx = -10.0;
        }
        if y < margin {
            dy = 10.0;
        } else if y > height - margin {
            dy = -10.0;
        }

        self.camera.target_offset.0 += dx;
        self.camera.target_offset.1 += dy;
    }
}
