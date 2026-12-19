//! Engine: move, rotate, scale, mirror, array
use super::*;

impl Engine {
    /// Move / Copy ด้วยระยะ (dx, dy): copy = สร้างสำเนา (ต้นฉบับยังเลือกอยู่) คืนจำนวนชิ้น
    pub fn displace_selected(&mut self, dx: f64, dy: f64, copy: bool) -> usize {
        if !(dx.is_finite() && dy.is_finite()) || dx.hypot(dy) < 1e-12 {
            return 0;
        }
        let ids: Vec<u64> = self.history.iter().filter(|e| e.is_selected).map(|e| e.id).collect();
        if ids.is_empty() {
            return 0;
        }
        self.checkpoint();
        if copy {
            let copies: Vec<DrawingElement> = self
                .history
                .iter()
                .filter(|e| e.is_selected)
                .map(|e| e.cloned_with_offset(0, dx, dy))
                .collect();
            for mut c in copies {
                c.id = self.get_next_id();
                self.add_element(c);
            }
        } else {
            for e in self.history.iter_mut().filter(|e| e.is_selected) {
                e.data.translate(dx, dy);
            }
            self.rebuild_index();
        }
        self.hovered_id = None;
        ids.len()
    }

    /// ภาพเงาของ Move / Copy (ว่างถ้าเลือกเกิน limit ชิ้น)
    pub fn displace_preview(&self, dx: f64, dy: f64, limit: usize) -> Vec<ElementData> {
        self.preview_with(limit, &|e| {
            let mut c = e.clone();
            c.translate(dx, dy);
            c
        })
    }

    pub fn move_selected(&mut self, dx: f64, dy: f64) {
        self.sel_rev += 1;
        if !self.index_stale {
            self.moving = self.history.iter().filter(|e| e.is_selected).map(|e| e.id).collect();
            self.index_stale = true;
        }
        for el in self.history.iter_mut().filter(|e| e.is_selected) {
            el.data.translate(dx, dy);
        }
    }

    /// จบการลากย้าย: สร้าง spatial index ให้ตรงตำแหน่งใหม่
    pub fn finish_move(&mut self) {
        if self.index_stale {
            self.index_stale = false;
            self.moving.clear();
            self.rebuild_index();
        }
    }

    pub fn move_and_snap_selected(&mut self, dx: f64, dy: f64, snap_enabled: bool) {
        self.move_selected(dx, dy);
        if !snap_enabled {
            return;
        }

        let ref_point = self
            .history
            .iter()
            .find(|e| e.is_selected)
            .map(|e| {
                let p = e.data.ref_point();
                (p.x, p.y)
            });

        if let Some((rx, ry)) = ref_point {
            let (snx, sny) = self.get_snapped_pos(rx, ry, snap_enabled);
            let snap_dx = snx - rx;
            let snap_dy = sny - ry;
            if snap_dx.abs() > 0.001 || snap_dy.abs() > 0.001 {
                self.move_selected(snap_dx, snap_dy);
            }
        }
    }

    /// เหมือน mirror_selected แต่ระบุวัตถุด้วย id (animation เลือกไว้ตอนคลิก)
    pub fn mirror_ids(&mut self, ids: &[u64], a: Point, b: Point, keep: bool) -> usize {
        if (b.x - a.x).hypot(b.y - a.y) < 1e-9 {
            return 0;
        }
        let sel: Vec<usize> = ids.iter().filter_map(|&id| self.index_of(id)).collect();
        if sel.is_empty() {
            return 0;
        }
        self.checkpoint();
        if keep {
            let copies: Vec<DrawingElement> = sel
                .iter()
                .map(|&i| {
                    let e = &self.history[i];
                    DrawingElement {
                        id: 0,
                        is_selected: false,
                        layer: e.layer,
                        color: e.color,
                        style: e.style.clone(),
                        data: e.data.mirrored(a, b),
                    }
                })
                .collect();
            for mut c in copies {
                c.id = self.get_next_id();
                self.add_element(c);
            }
        } else {
            for &i in &sel {
                let m = self.history[i].data.mirrored(a, b);
                self.history[i].data = m;
            }
            self.rebuild_index();
        }
        sel.len()
    }

    /// แปลงวัตถุที่เลือกด้วย f; keep = เก็บต้นฉบับไว้ (สร้างสำเนา) คืนจำนวนชิ้นที่ทำ
    pub(super) fn transform_selected_with(
        &mut self,
        keep: bool,
        f: &dyn Fn(&ElementData) -> ElementData,
    ) -> usize {
        let ids: Vec<u64> =
            self.history.iter().filter(|e| e.is_selected).map(|e| e.id).collect();
        self.transform_ids_with(&ids, keep, f).len()
    }

    /// เหมือน transform_selected_with แต่ระบุวัตถุด้วย id (แอนิเมชันเลือกไว้ตอนคลิก)
    pub(super) fn transform_ids_with(
        &mut self,
        ids: &[u64],
        keep: bool,
        f: &dyn Fn(&ElementData) -> ElementData,
    ) -> Vec<u64> {
        let sel: Vec<usize> = ids.iter().filter_map(|&id| self.index_of(id)).collect();
        if sel.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<u64> = Vec::new();
        self.checkpoint();
        if keep {
            let copies: Vec<DrawingElement> = sel
                .iter()
                .map(|&i| {
                    let e = &self.history[i];
                    DrawingElement {
                        id: 0,
                        is_selected: false,
                        layer: e.layer,
                        color: e.color,
                        style: e.style.clone(),
                        data: f(&e.data),
                    }
                })
                .collect();
            for mut c in copies {
                c.id = self.get_next_id();
                out.push(c.id);
                self.add_element(c);
            }
        } else {
            for &i in &sel {
                let m = f(&self.history[i].data);
                self.history[i].data = m;
                out.push(self.history[i].id);
            }
            self.rebuild_index();
        }
        out
    }

    /// หมุนวัตถุที่เลือกรอบจุด c ด้วยมุม ang (เรเดียน)
    pub fn rotate_selected(&mut self, c: Point, ang: f64, keep: bool) -> usize {
        if !ang.is_finite() {
            return 0;
        }
        self.transform_selected_with(keep, &|e| e.rotated(c, ang))
    }

    /// คืน id ของวัตถุผลลัพธ์ (ถ้า keep = id ของสำเนาใหม่)
    pub fn rotate_ids(&mut self, ids: &[u64], c: Point, ang: f64, keep: bool) -> Vec<u64> {
        if !ang.is_finite() {
            return Vec::new();
        }
        self.transform_ids_with(ids, keep, &|e| e.rotated(c, ang))
    }

    pub fn scale_ids(&mut self, ids: &[u64], c: Point, k: f64, keep: bool) -> Vec<u64> {
        if !(k.is_finite() && k > 0.0) {
            return Vec::new();
        }
        self.transform_ids_with(ids, keep, &|e| e.scaled(c, k))
    }

    /// ย่อ/ขยายวัตถุที่เลือกรอบจุด c ด้วยตัวคูณ k > 0
    pub fn scale_selected(&mut self, c: Point, k: f64, keep: bool) -> usize {
        if !(k.is_finite() && k > 0.0) {
            return 0;
        }
        self.transform_selected_with(keep, &|e| e.scaled(c, k))
    }

    pub(super) fn preview_with(&self, limit: usize, f: &dyn Fn(&ElementData) -> ElementData) -> Vec<ElementData> {
        let sel: Vec<&DrawingElement> =
            self.history.iter().filter(|e| e.is_selected).take(limit + 1).collect();
        if sel.len() > limit {
            return Vec::new();
        }
        sel.iter().map(|e| f(&e.data)).collect()
    }

    pub fn rotate_preview(&self, c: Point, ang: f64, limit: usize) -> Vec<ElementData> {
        self.preview_with(limit, &|e| e.rotated(c, ang))
    }

    pub fn scale_preview(&self, c: Point, k: f64, limit: usize) -> Vec<ElementData> {
        self.preview_with(limit, &|e| e.scaled(c, k))
    }

    /// ภาพเงาของวัตถุที่เลือกหลังสะท้อน (ว่างถ้าเลือกมากกว่า limit ชิ้น เพื่อไม่ให้หน่วง)
    pub fn mirror_preview(&self, a: Point, b: Point, limit: usize) -> Vec<ElementData> {
        let sel: Vec<&DrawingElement> =
            self.history.iter().filter(|e| e.is_selected).take(limit + 1).collect();
        if sel.len() > limit {
            return Vec::new();
        }
        sel.iter().map(|e| e.data.mirrored(a, b)).collect()
    }

    /// สะท้อนวัตถุที่เลือกข้ามเส้น a→b; keep = เก็บต้นฉบับไว้ (สร้างสำเนา) คืนจำนวนชิ้นที่ทำ
    pub fn mirror_selected(&mut self, a: Point, b: Point, keep: bool) -> usize {
        if (b.x - a.x).hypot(b.y - a.y) < 1e-9 {
            return 0;
        }
        let sel: Vec<usize> = (0..self.history.len()).filter(|&i| self.history[i].is_selected).collect();
        if sel.is_empty() {
            return 0;
        }
        self.checkpoint();
        if keep {
            let copies: Vec<DrawingElement> = sel
                .iter()
                .map(|&i| {
                    let e = &self.history[i];
                    DrawingElement {
                        id: 0,
                        is_selected: false,
                        layer: e.layer,
                        color: e.color,
                        style: e.style.clone(),
                        data: e.data.mirrored(a, b),
                    }
                })
                .collect();
            for mut c in copies {
                c.id = self.get_next_id();
                self.add_element(c);
            }
        } else {
            for &i in &sel {
                let m = self.history[i].data.mirrored(a, b);
                self.history[i].data = m;
            }
            self.rebuild_index();
        }
        sel.len()
    }

    pub fn commit_array(&mut self) {
        self.apply_array_grid(
            self.array_settings.rows,
            self.array_settings.cols,
            self.array_settings.spacing_x,
            self.array_settings.spacing_y,
        );
        self.show_array_ui = false; // ปิด UI เมื่อเสร็จสิ้น
    }

    pub fn cancel_array_preview(&mut self) {
        self.array_settings.target_anim_scale = 0.0;
    }

    pub fn get_array_preview_grid(
        &self,
        rows: i32,
        cols: i32,
        _dx: f64,
        _dy: f64,
    ) -> Vec<RenderCommand> {
        let mut previews = Vec::new();
        // ใช้ค่า anim จาก engine แทนเพื่อความนุ่มนวล
        let anim_dx = self.array_settings.anim_spacing_x;
        let anim_dy = self.array_settings.anim_spacing_y;

        let selected_elements: Vec<&DrawingElement> =
            self.history.iter().filter(|e| e.is_selected).collect();

        if selected_elements.is_empty() {
            return previews;
        }

        // ตัวอย่างล่วงหน้าเยอะเกินไปทำให้ UI หน่วงทุกเฟรม (100×100 × 50 ชิ้น ≈ 500k คำสั่ง) → ตัดที่เพดาน
        const MAX_PREVIEW_CMDS: usize = 20_000;

        'grid: for r in 0..rows {
            for c in 0..cols {
                if r == 0 && c == 0 {
                    continue;
                }
                if previews.len() >= MAX_PREVIEW_CMDS {
                    break 'grid;
                }

                let offset_x = c as f64 * anim_dx;
                let offset_y = r as f64 * anim_dy;

                for el in &selected_elements {
                    match &el.data {
                        ElementData::Line { start, end } => {
                            let mid_x = (start.x + end.x) / 2.0;
                            let mid_y = (start.y + end.y) / 2.0;
                            let s = self.array_settings.anim_scale;
                            let new_start_x = mid_x + (start.x - mid_x) * s + offset_x;
                            let new_start_y = mid_y + (start.y - mid_y) * s + offset_y;
                            let new_end_x = mid_x + (end.x - mid_x) * s + offset_x;
                            let new_end_y = mid_y + (end.y - mid_y) * s + offset_y;
                            let s_screen = self.camera.world_to_screen(new_start_x, new_start_y);
                            let e_screen = self.camera.world_to_screen(new_end_x, new_end_y);
                            previews.push(RenderCommand::Line {
                                x1: s_screen.0,
                                y1: s_screen.1,
                                x2: e_screen.0,
                                y2: e_screen.1,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Circle { center, radius } => {
                            let c = self
                                .camera
                                .world_to_screen(center.x + offset_x, center.y + offset_y);
                            let r_screen =
                                radius * self.camera.scale * self.array_settings.anim_scale;
                            previews.push(RenderCommand::Circle {
                                cx: c.0,
                                cy: c.1,
                                radius: r_screen,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Arc { center, radius, start_angle, end_angle } => {
                            let c = self
                                .camera
                                .world_to_screen(center.x + offset_x, center.y + offset_y);
                            previews.push(RenderCommand::Arc {
                                cx: c.0,
                                cy: c.1,
                                radius: radius * self.camera.scale * self.array_settings.anim_scale,
                                start_angle: *start_angle,
                                end_angle: *end_angle,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Polyline { points, closed } => {
                            let pts = points
                                .iter()
                                .map(|p| {
                                    self.camera.world_to_screen(p.x + offset_x, p.y + offset_y)
                                })
                                .collect();
                            previews.push(RenderCommand::Polyline {
                                points: pts,
                                closed: *closed,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Spline { fit } => {
                            let pts = crate::nurbs::spline_polyline(fit)
                                .iter()
                                .map(|p| self.camera.world_to_screen(p.x + offset_x, p.y + offset_y))
                                .collect();
                            previews.push(RenderCommand::Polyline {
                                points: pts,
                                closed: false,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Fill { loops, filled } => {
                            let loops = loops
                                .iter()
                                .map(|l| {
                                    l.iter()
                                        .map(|p| {
                                            self.camera
                                                .world_to_screen(p.x + offset_x, p.y + offset_y)
                                        })
                                        .collect()
                                })
                                .collect();
                            previews.push(RenderCommand::Fill {
                                loops,
                                filled: *filled,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Dimension { .. } | ElementData::Dim2 { .. } | ElementData::Hatch { .. } | ElementData::Point { .. } => {
                            // Skip dimension in array preview for now
                        }
                        ElementData::Insert { .. } => {
                            // บล็อก: แสดงเป็นกรอบรอบวัตถุ
                            let b = el.bounding_box();
                            let pts = [
                                (b.min_x, b.min_y),
                                (b.max_x, b.min_y),
                                (b.max_x, b.max_y),
                                (b.min_x, b.max_y),
                            ]
                            .iter()
                            .map(|&(x, y)| self.camera.world_to_screen(x + offset_x, y + offset_y))
                            .collect();
                            previews.push(RenderCommand::Polyline {
                                points: pts,
                                closed: true,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                        ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                            let p = self.camera.world_to_screen(pos.x + offset_x, pos.y + offset_y);
                            previews.push(RenderCommand::Text {
                                x: p.0,
                                y: p.1,
                                em_px: height * text::EM_PER_HEIGHT * self.camera.scale,
                                rotation: *rotation,
                                wrap_px: width * self.camera.scale,
                                text: text.clone(),
                                halign: *halign,
                                valign: *valign,
                                is_selected: true,
                                color: (1.0, 1.0, 1.0),
                            });
                        }
                    }
                }
            }
        }
        previews
    }

    /// มุม (เรเดียน) ของสำเนาแต่ละชิ้นในแถววงกลม (ไม่รวมต้นฉบับ)
    /// ครบวง (|total| >= 360°) แบ่งเท่ากันโดยไม่ซ้ำจุดแรก; ไม่ครบวงชิ้นสุดท้ายอยู่ปลายมุม
    fn polar_angles(count: i32, total: f64) -> Vec<f64> {
        let n = count.clamp(1, 10_000) as usize;
        if n < 2 || !total.is_finite() {
            return Vec::new();
        }
        let full = total.abs() >= std::f64::consts::TAU - 1e-9;
        let step = if full { total / n as f64 } else { total / (n - 1) as f64 };
        (1..n).map(|k| step * k as f64).collect()
    }

    /// สำเนาที่มุม a: rotate = หมุนวัตถุไปด้วย, ไม่ใช่ = วัตถุคงทิศ ย้ายจุดกึ่งกลางกล่องไปตามวง
    fn polar_data(data: &ElementData, center: Point, a: f64, rotate: bool, g: Point) -> ElementData {
        if rotate {
            return data.rotated(center, a);
        }
        let (s, c) = a.sin_cos();
        let (rx, ry) = (g.x - center.x, g.y - center.y);
        let (nx, ny) = (center.x + rx * c - ry * s, center.y + rx * s + ry * c);
        let mut d = data.clone();
        d.translate(nx - g.x, ny - g.y);
        d
    }

    /// ภาพเงาของ Polar Array (ไม่รวมต้นฉบับ) เลือกเยอะเกิน limit → แสดงเป็นกรอบแทน
    pub fn polar_array_preview(
        &self,
        center: Point,
        count: i32,
        total: f64,
        rotate: bool,
        limit: usize,
    ) -> Vec<ElementData> {
        // ตัวอย่างกวาดออกตามอนิเมชั่น: มุมของทุกสำเนาคูณด้วยความคืบหน้า
        let sweep = self.array_settings.polar_t.clamp(0.0, 1.0);
        let angles: Vec<f64> = Self::polar_angles(count, total).into_iter().map(|a| a * sweep).collect();
        if angles.is_empty() {
            return Vec::new();
        }
        let Some((p0, p1)) = self.selection_bbox() else { return Vec::new() };
        let g = Point { x: (p0.x + p1.x) / 2.0, y: (p0.y + p1.y) / 2.0 };
        let sel: Vec<&DrawingElement> =
            self.history.iter().filter(|e| e.is_selected).take(limit + 1).collect();
        if sel.is_empty() {
            return Vec::new();
        }
        if sel.len().saturating_mul(angles.len()) > limit {
            let boxed = ElementData::Polyline {
                points: vec![p0, Point { x: p1.x, y: p0.y }, p1, Point { x: p0.x, y: p1.y }],
                closed: true,
            };
            return angles.iter().map(|&a| Self::polar_data(&boxed, center, a, rotate, g)).collect();
        }
        let mut out = Vec::with_capacity(sel.len() * angles.len());
        for &a in &angles {
            for e in &sel {
                out.push(Self::polar_data(&e.data, center, a, rotate, g));
            }
        }
        out
    }

    /// Polar Array ของวัตถุที่เลือก: count = จำนวนรวมรวมต้นฉบับ, total = มุมรวม (เรเดียน, ลบ = ตามเข็ม)
    /// คืนจำนวนสำเนาที่สร้าง (0 = ไม่ทำอะไร และไม่สร้างจุด Undo)
    pub fn apply_array_polar(&mut self, center: Point, count: i32, total: f64, rotate: bool) -> usize {
        if !(center.x.is_finite() && center.y.is_finite()) {
            return 0;
        }
        let angles = Self::polar_angles(count, total);
        let originals: Vec<DrawingElement> =
            self.history.iter().filter(|e| e.is_selected).cloned().collect();
        if angles.is_empty() || originals.is_empty() {
            return 0;
        }
        let Some((p0, p1)) = self.selection_bbox() else { return 0 };
        let g = Point { x: (p0.x + p1.x) / 2.0, y: (p0.y + p1.y) / 2.0 };
        self.checkpoint();
        let mut new_elements = Vec::with_capacity(originals.len() * angles.len());
        for &a in &angles {
            for el in &originals {
                let mut n = el.clone();
                n.id = self.get_next_id();
                n.is_selected = false;
                n.data = Self::polar_data(&el.data, center, a, rotate, g);
                new_elements.push(n);
            }
        }
        let made = new_elements.len();
        let reveal_order: Vec<u64> = new_elements.iter().map(|e| e.id).collect();
        for el in new_elements {
            self.add_element(el);
        }
        let total_duration = 0.8_f64;
        let stagger_delay = (total_duration / made as f64).min(0.05);
        self.apply_anim = ApplyAnimation {
            is_playing: true,
            timer: 0.0,
            total_duration: total_duration + 0.2,
            stagger_delay,
            elements_to_reveal: reveal_order,
        };
        made
    }

    pub fn apply_array_grid(&mut self, rows: i32, cols: i32, dx: f64, dy: f64) {
        // โคลนต้นฉบับครั้งเดียว (เดิมค้นใน history ใหม่ทุกสำเนา: O(rows·cols·sel·N))
        let originals: Vec<DrawingElement> =
            self.history.iter().filter(|e| e.is_selected).cloned().collect();
        if originals.is_empty() {
            return; // ไม่มีอะไรให้ทำสำเนา — อย่าสร้างจุด Undo เปล่า
        }
        self.checkpoint();
        let mut new_elements = Vec::new();

        for r in 0..rows {
            for c in 0..cols {
                if r == 0 && c == 0 {
                    continue;
                }
                let offset_x = c as f64 * dx;
                let offset_y = r as f64 * dy;
                for el in &originals {
                    let new_id = self.get_next_id();
                    new_elements.push(el.cloned_with_offset(new_id, offset_x, offset_y));
                }
            }
        }

        let reveal_order: Vec<u64> = new_elements.iter().map(|e| e.id).collect();
        let total = reveal_order.len() as i32;

        for el in new_elements {
            self.add_element(el);
        }
        let total_duration = 0.8_f64;
        let stagger_delay = (total_duration / total as f64).min(0.05);
        self.apply_anim = ApplyAnimation {
            is_playing: true,
            timer: 0.0,
            total_duration: total_duration + 0.2,
            stagger_delay,
            elements_to_reveal: reveal_order,
        };
    }
}
