//! สลับเครื่องมือ, snap/ortho, ค่าที่พิมพ์ระหว่างใช้เครื่องมือ, ยกเลิกคำสั่ง
use super::*;

impl DraftingWindow {
    /// ตั้งค่ารัศมี Fillet / ระยะ Chamfer
    pub(super) fn set_corner_value(&self, chamfer: bool, v: f64) {
        let imp = self.imp();
        if !v.is_finite() || v < 0.0 || (chamfer && v <= 0.0) {
            *imp.offset_msg.borrow_mut() = "Value must be greater than 0".into();
            return;
        }
        if chamfer {
            imp.chamfer_d.set(v);
        } else {
            imp.fillet_r.set(v);
        }
        imp.offset_msg.borrow_mut().clear();
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().queue_draw();
        }
    }

    /// พิมพ์องศา/ตัวคูณใน command bar ตอน Rotate / Scale (หลังคลิกจุดฐานแล้ว)
    /// ตั้งจุดอ้างอิงให้ Perpendicular / Tangent ตามคำสั่งที่กำลังทำ
    pub(super) fn snap_base(&self) -> Option<(f64, f64)> {
        let imp = self.imp();
        match imp.current_mode.get() {
            DrawingMode::Line
            | DrawingMode::Circle
            | DrawingMode::Rectangle
            | DrawingMode::Ellipse
            | DrawingMode::Polygon
            | DrawingMode::Mirror
            | DrawingMode::Rotate
            | DrawingMode::Scale
            | DrawingMode::Stretch
            | DrawingMode::Distance
            | DrawingMode::MoveBase
            | DrawingMode::CopyBase => imp.start_pos.get(),
            DrawingMode::Dimension if imp.dimension_step.get() == 1 => imp.start_pos.get(),
            DrawingMode::Polyline | DrawingMode::Arc | DrawingMode::Spline => {
                imp.pending_points.borrow().last().map(|p| (p.x, p.y))
            }
            _ => None,
        }
    }

    pub(super) fn sync_snap_from(&self, d: &crate::engine::Engine) {
        d.snap_from.set(self.snap_base().map(|(x, y)| Point { x, y }));
    }

    /// Move / Copy: พิมพ์ระยะ (ไปทางเมาส์) หรือ dx,dy แล้ว Enter คืน true ถ้าเป็นตัวเลขที่ใช้ได้
    pub(super) fn apply_typed_displacement(&self, text: &str) -> bool {
        let imp = self.imp();
        let Some((bx, by)) = imp.start_pos.get() else { return false };
        let nums: Vec<f64> = text
            .split(',')
            .map(|s| s.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .unwrap_or_default();
        if nums.is_empty() || nums.len() > 2 || nums.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let (dx, dy) = if nums.len() == 2 {
            (nums[0], nums[1])
        } else {
            let (mx, my) = imp.mouse_pos.get();
            let (wx, wy) = self
                .with_engine(|d| d.camera.screen_to_world(mx, my))
                .unwrap_or((bx + 1.0, by));
            let (mut ux, mut uy) = (wx - bx, wy - by);
            if imp.ortho.get() {
                if ux.abs() >= uy.abs() {
                    uy = 0.0;
                } else {
                    ux = 0.0;
                }
            }
            let l = ux.hypot(uy);
            let (ux, uy) = if l < 1e-12 { (1.0, 0.0) } else { (ux / l, uy / l) };
            (ux * nums[0], uy * nums[0])
        };
        let copy = imp.current_mode.get() == DrawingMode::CopyBase;
        let n = self.with_engine(|d| d.displace_selected(dx, dy, copy)).unwrap_or(0);
        if n == 0 {
            *imp.offset_msg.borrow_mut() = "Nothing moved".into();
        } else if !copy {
            imp.start_pos.set(None);
            imp.current_mode.set(DrawingMode::Select);
        }
        true
    }

    pub(super) fn apply_typed_transform(&self, v: f64) {
        let imp = self.imp();
        let mode = imp.current_mode.get();
        let Some((bx, by)) = imp.start_pos.get() else { return };
        let copy = imp.shift_down.get();
        let ids: Vec<u64> = self
            .with_engine(|d| d.history.iter().filter(|e| e.is_selected).map(|e| e.id).collect())
            .unwrap_or_default();
        let rotate = mode == DrawingMode::Rotate;
        let value = if rotate { v.to_radians() } else { v };
        let valid = value.is_finite() && (rotate || value > 0.0);
        if valid && !ids.is_empty() && imp.xform_anim.borrow().is_none() {
            let c = Point { x: bx, y: by };
            let many = ids.len() > 3000;
            let out = self
                .with_engine(|d| {
                    let out = if rotate {
                        d.rotate_ids(&ids, c, value, copy)
                    } else {
                        d.scale_ids(&ids, c, value, copy)
                    };
                    if !many {
                        d.anim_hidden = out.clone();
                    }
                    out
                })
                .unwrap_or_default();
            if !out.is_empty() && (!many || !copy) {
                *imp.xform_anim.borrow_mut() = Some(XformAnim {
                    rotate,
                    boxed: many,
                    ids: if many { Vec::new() } else { out },
                    base: (bx, by),
                    value,
                    keep: copy,
                    start_us: None,
                    t: 0.0,
                });
            }
        }
        imp.start_pos.set(None);
        imp.current_mode.set(DrawingMode::Select);
    }

    pub fn set_tool(&self, mode: DrawingMode) {
        let imp = self.imp();
        let mut mode = mode;
        let mut hint = String::new();
        if matches!(
            mode,
            DrawingMode::Mirror
                | DrawingMode::Rotate
                | DrawingMode::Scale
                | DrawingMode::MoveBase
                | DrawingMode::CopyBase
        ) {
            let any = imp
                .tab_view
                .selected_page()
                .and_then(|p| {
                    imp.pages
                        .borrow()
                        .get(&p)
                        .map(|d| d.borrow().history.iter().any(|e| e.is_selected))
                })
                .unwrap_or(false);
            if !any {
                hint = match mode {
                    DrawingMode::Rotate => "Select objects first, then Rotate (RO)",
                    DrawingMode::Scale => "Select objects first, then Scale (SC)",
                    DrawingMode::MoveBase => "Select objects first, then Move (M)",
                    DrawingMode::CopyBase => "Select objects first, then Copy (CO)",
                    _ => "Select objects first, then Mirror (MI)",
                }
                .to_string();
                mode = DrawingMode::Select;
            }
        }
        if mode == DrawingMode::Stretch {
            let ok = imp
                .tab_view
                .selected_page()
                .and_then(|p| {
                    imp.pages.borrow().get(&p).map(|d| {
                        let d = d.borrow();
                        d.last_sel_box.is_some() && d.history.iter().any(|e| e.is_selected)
                    })
                })
                .unwrap_or(false);
            if !ok {
                hint = "Window-select objects first (drag right to left), then Stretch (ST)".to_string();
                mode = DrawingMode::Select;
            }
        }
        if mode != DrawingMode::PrintWindow {
            imp.print_req.set(None);
            imp.zoom_window.set(false);
        }
        imp.zoom_prompt.set(false);
        imp.current_mode.set(mode);
        if mode != DrawingMode::Select {
            imp.last_tool.set(mode);
        }
        imp.start_pos.set(None);
        imp.dimension_step.set(0);
        imp.pending_points.borrow_mut().clear();
        imp.offset_source.set(None);
        imp.corner_first.set(None);
        imp.dim_round.set(None);
        imp.dim_ang.borrow_mut().clear();
        *imp.offset_anim.borrow_mut() = None;
        imp.offset_stable.set(None);
        imp.offset_k.set(1.0);
        imp.offset_phase.set(0);
        imp.offset_fade.set(0.0);
        imp.offset_msg.borrow_mut().clear();
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().queue_draw();
        }
        if !hint.is_empty() {
            *imp.offset_msg.borrow_mut() = hint;
            glib::timeout_add_local_once(
                std::time::Duration::from_millis(2500),
                glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    move || {
                        obj.imp().offset_msg.borrow_mut().clear();
                        if let Some(page) = obj.imp().tab_view.selected_page() {
                            page.child().queue_draw();
                        }
                    }
                ),
            );
        }
        self.sync_tool_buttons();
    }

    pub(super) fn set_shift(&self, down: bool) {
        let imp = self.imp();
        if imp.shift_down.replace(down) != down {
            if let Some(page) = imp.tab_view.selected_page() {
                page.child().queue_draw();
            }
        }
    }

    pub fn set_offset_distance(&self, v: f64) {
        let imp = self.imp();
        if v > 0.0 {
            imp.offset_distance.set(v);
            imp.offset_msg.borrow_mut().clear();
            if (imp.spin_offset_dist.value() - v).abs() > 1e-9 {
                imp.spin_offset_dist.set_value(v); // จากช่องคำสั่ง `of 25`
            }
        } else {
            *imp.offset_msg.borrow_mut() = "Distance must be greater than 0".into();
        }
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().queue_draw();
        }
    }

    /// ให้ปุ่มของเครื่องมือที่ใช้อยู่ขึ้นสถานะ active (เรียกจาก tick ทุกเฟรม แต่ทำงานเฉพาะตอนโหมดเปลี่ยน)
    pub(super) fn sync_tool_buttons(&self) {
        let imp = self.imp();
        if imp.btn_ortho.is_active() != imp.ortho.get() {
            imp.btn_ortho.set_active(imp.ortho.get());
        }
        let mode = imp.current_mode.get();
        if imp.synced_mode.get() == Some(mode) {
            return;
        }
        imp.synced_mode.set(Some(mode));
        imp.revealer_hatch.set_reveal_child(mode == DrawingMode::Hatch);
        if mode == DrawingMode::Hatch {
            // แผงขวาอยู่ตำแหน่งเดียวกัน: เข้า Hatch แล้ว Layers/Properties ปิด
            imp.btn_layers.set_active(false);
            if let Some(b) = imp.props_btn.borrow().as_ref() {
                b.set_active(false);
            }
        }

        let offset_page_shown =
            imp.right_dock.visible_child_name().as_deref() == Some("offset_settings");

        if mode == DrawingMode::Offset {
            imp.right_dock.set_visible_child_name("offset_settings");
            glib::timeout_add_local_once(
                std::time::Duration::from_millis(50),
                glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    move || {
                        if obj.imp().current_mode.get() == DrawingMode::Offset {
                            obj.imp().revealer_offset_ui.set_reveal_child(true);
                        }
                    }
                ),
            );
        } else {
            // เลื่อนออกก่อน แล้วค่อยสลับ stack กลับ (เหมือน Array)
            imp.revealer_offset_ui.set_reveal_child(false);
            if offset_page_shown {
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(300),
                    glib::clone!(
                        #[weak(rename_to = obj)]
                        self,
                        move || {
                            let imp = obj.imp();
                            if imp.current_mode.get() != DrawingMode::Offset
                                && imp.right_dock.visible_child_name().as_deref()
                                    == Some("offset_settings")
                            {
                                imp.right_dock.set_visible_child_name("default");
                            }
                        }
                    ),
                );
            }
        }

        let buttons: [(&gtk::Button, DrawingMode); 22] = [
            (&imp.btn_select, DrawingMode::Select),
            (&imp.btn_line, DrawingMode::Line),
            (&imp.btn_circle, DrawingMode::Circle),
            (&imp.btn_arc, DrawingMode::Arc),
            (&imp.btn_polyline, DrawingMode::Polyline),
            (&imp.btn_array, DrawingMode::Array),
            (&imp.btn_offset, DrawingMode::Offset),
            (&imp.btn_trim, DrawingMode::Trim),
            (&imp.btn_extend, DrawingMode::Extend),
            (&imp.btn_rectangle, DrawingMode::Rectangle),
            (&imp.btn_ellipse, DrawingMode::Ellipse),
            (&imp.btn_break, DrawingMode::Break),
            (&imp.btn_stretch, DrawingMode::Stretch),
            (&imp.btn_mirror, DrawingMode::Mirror),
            (&imp.btn_rotate, DrawingMode::Rotate),
            (&imp.btn_scale, DrawingMode::Scale),
            (&imp.btn_fillet, DrawingMode::Fillet),
            (&imp.btn_chamfer, DrawingMode::Chamfer),
            (&imp.btn_hatch, DrawingMode::Hatch),
            (&imp.btn_text, DrawingMode::Text),
            (&imp.btn_move, DrawingMode::MoveBase),
            (&imp.btn_copy, DrawingMode::CopyBase),
        ];

        if matches!(mode, DrawingMode::Polygon | DrawingMode::PlacePoint | DrawingMode::Spline) {
            imp.btn_shapes.add_css_class("tool-active");
        } else {
            imp.btn_shapes.remove_css_class("tool-active");
        }

        if matches!(
            mode,
            DrawingMode::Dimension | DrawingMode::DimRadius | DrawingMode::DimDiameter | DrawingMode::DimAngular
        ) {
            imp.btn_dimension.add_css_class("tool-active");
        } else {
            imp.btn_dimension.remove_css_class("tool-active");
        }

        if matches!(mode, DrawingMode::BlockBase | DrawingMode::InsertAt) {
            imp.btn_blocks.add_css_class("tool-active");
        } else {
            imp.btn_blocks.remove_css_class("tool-active");
        }

        for (btn, m) in buttons {
            // ระหว่างลากย้าย (Move) ถือว่ายังอยู่ใน Select
            let active = m == mode || (m == DrawingMode::Select && mode == DrawingMode::Move);
            if active {
                btn.add_css_class("tool-active");
            } else {
                btn.remove_css_class("tool-active");
            }
        }
    }

    /// ยกเลิกสิ่งที่ค้างอยู่แล้วกลับ Select (Esc = deselect ด้วย, ปุ่ม Select = ไม่ deselect)
    pub fn cancel_action(&self, deselect: bool) {
        let imp = self.imp();
        // กำลังลากจุดจับ: Esc ยกเลิกแค่การลาก (คืนรูปเดิม) ไม่ยกเลิกการเลือก
        if imp.grip_drag.take().is_some() {
            imp.grip_moved.set(false);
            if let Some(page) = imp.tab_view.selected_page() {
                if let Some(d_ref) = imp.pages.borrow().get(&page) {
                    d_ref.borrow_mut().cancel_grip_drag();
                }
                page.child().queue_draw();
            }
            return;
        }
        imp.start_pos.set(None);
        imp.pending_points.borrow_mut().clear();
        imp.offset_source.set(None);
        imp.corner_first.set(None);
        imp.dim_round.set(None);
        imp.dim_ang.borrow_mut().clear();
        *imp.offset_anim.borrow_mut() = None;
        imp.offset_fade.set(0.0);
        imp.offset_msg.borrow_mut().clear();
        imp.dimension_step.set(0);
        imp.dim_temp_start.set(None);
        imp.dim_temp_end.set(None);
        imp.drag_start.set(None);
        imp.is_dragging.set(false);
        imp.print_req.set(None);
        imp.zoom_window.set(false);
        imp.zoom_prompt.set(false);
        imp.current_mode.set(DrawingMode::Select);

        // ปิด revealer ก่อน แล้วค่อย switch stack
        imp.revealer_array_ui.set_reveal_child(false);
        glib::timeout_add_local_once(
            std::time::Duration::from_millis(300),
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move || obj.imp().right_dock.set_visible_child_name("default")
            ),
        );

        if let Some(page) = imp.tab_view.selected_page() {
            page.child().grab_focus();
            if deselect {
                let pages = imp.pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    d_ref.borrow_mut().deselect_all();
                }
            }
            page.child().queue_draw();
        }
    }

    /// จบ polyline แบบเปิด (กด Enter)
    pub(super) fn finish_polyline(&self) {
        let imp = self.imp();
        let points: Vec<Point> = imp.pending_points.borrow_mut().drain(..).collect();
        if points.len() < 2 {
            return;
        }
        if let Some(page) = imp.tab_view.selected_page() {
            {
                let pages = imp.pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();
                    d.checkpoint();
                    d.push_new(ElementData::Polyline { points, closed: false });
                }
            }
            page.child().queue_draw();
        }
    }

    /// จบ spline (กด Enter): เส้นโค้งผ่านทุกจุดที่คลิก
    pub(super) fn finish_spline(&self) {
        let imp = self.imp();
        let fit: Vec<Point> = imp.pending_points.borrow_mut().drain(..).collect();
        let data = {
            // เส้นเปิดเป็น Spline จริง (จุด fit แก้ได้ ส่งออก DXF SPLINE); เส้นปิดยังเป็นโพลีไลน์
            let pts = drafting_core::nurbs::dedup(&fit);
            if !imp.spline_closed.get() && pts.len() >= 2 && pts.len() <= drafting_core::nurbs::MAX_FIT {
                Some(ElementData::Spline { fit: pts })
            } else {
                spline_through(&fit, imp.spline_closed.get())
            }
        };
        if let Some(page) = imp.tab_view.selected_page() {
            match data {
                Some(data) => {
                    {
                        let pages = imp.pages.borrow();
                        if let Some(d_ref) = pages.get(&page) {
                            let mut d = d_ref.borrow_mut();
                            d.checkpoint();
                            d.push_new(data);
                        }
                    }
                }
                None => {
                    *imp.offset_msg.borrow_mut() = if imp.spline_closed.get() {
                        "A closed spline needs at least 3 points".into()
                    } else {
                        "A spline needs at least 2 points".into()
                    };
                }
            }
            page.child().queue_draw();
        }
    }

    /// จุดอ้างอิงของ Ortho: จุดก่อนหน้าของเส้น/polyline ที่กำลังวาด
    pub(super) fn ortho_base(&self) -> Option<(f64, f64)> {
        let imp = self.imp();
        if !imp.ortho.get() {
            return None;
        }
        match imp.current_mode.get() {
            DrawingMode::Line => imp.start_pos.get(),
            DrawingMode::Mirror
            | DrawingMode::Rotate
            | DrawingMode::Stretch
            | DrawingMode::MoveBase
            | DrawingMode::CopyBase
            | DrawingMode::Distance => imp.start_pos.get(),
            DrawingMode::Dimension if imp.dimension_step.get() == 1 => imp.start_pos.get(),
            DrawingMode::Polyline => imp.pending_points.borrow().last().map(|p| (p.x, p.y)),
            _ => None,
        }
    }

    /// ล็อกจุดให้อยู่แนวนอนหรือแนวตั้งจากจุดอ้างอิง (ตามแกนที่ห่างมากกว่า)
    pub(super) fn ortho_apply(&self, p: (f64, f64)) -> (f64, f64) {
        match self.ortho_base() {
            Some((bx, by)) => {
                if (p.0 - bx).abs() >= (p.1 - by).abs() {
                    (p.0, by)
                } else {
                    (bx, p.1)
                }
            }
            None => p,
        }
    }

    /// โฟกัสอยู่ในช่องที่รับข้อความ (ช่องคำสั่ง, spin ของ Array) หรือไม่
    pub(super) fn is_typing(&self) -> bool {
        gtk::prelude::GtkWindowExt::focus(self)
            .map_or(false, |w| w.is::<gtk::Editable>() || w.is::<gtk::TextView>())
    }

    pub(super) fn sync_snap_settings(&self) {
        let imp = self.imp();
        imp.snap_settings.set(SnapSettings {
            endpoint: imp.chk_snap_endpoint.is_active(),
            midpoint: imp.chk_snap_midpoint.is_active(),
            center: imp.chk_snap_center.is_active(),
            quadrant: imp.chk_snap_quadrant.is_active(),
            intersection: imp.chk_snap_intersection.is_active(),
            perpendicular: imp.chk_snap_perp.is_active(),
            tangent: imp.chk_snap_tangent.is_active(),
            nearest: imp.chk_snap_nearest.is_active(),
        });
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().queue_draw();
        }
    }

    // ---------------- Hatch / Text ----------------
}
