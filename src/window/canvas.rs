//! สร้างแท็บแบบใหม่: canvas + gesture เมาส์/คีย์บอร์ด/สกรอลล์
use super::*;

impl DraftingWindow {
    pub fn create_new_tab(&self, title: &str) {
        let imp = self.imp();
        let canvas = gtk::DrawingArea::builder()
            .hexpand(true)
            .vexpand(true)
            .focusable(true)
            .can_focus(true)
            .cursor(&gdk::Cursor::from_name("none", None).unwrap())
            .build();

        let page = imp.tab_view.add_page(&canvas, None);
        page.set_title(title);

        let data = crate::engine::Engine::new();
        imp.pages
            .borrow_mut()
            .insert(page.clone(), RefCell::new(data));

        // --- 1. Zoom (Scroll) ---
        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
        scroll.connect_scroll(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[upgrade_or]
            glib::Propagation::Stop,
            move |ctrl, dx, dy| {
                // ทัชแพด (หน่วยพิกเซล) = เลื่อน, ล้อเมาส์หรือ Ctrl+scroll = ซูม
                let touchpad = ctrl.unit() == gdk::ScrollUnit::Surface;
                let ctrl_down = ctrl
                    .current_event_state()
                    .contains(gdk::ModifierType::CONTROL_MASK);
                if !touchpad && dy == 0.0 {
                    return glib::Propagation::Proceed; // ล้อเอียงของเมาส์
                }
                let pages = obj.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();
                    let (mx, my) = obj.imp().mouse_pos.get();

                    if touchpad && !ctrl_down {
                        const PAN_GAIN: f64 = 1.5;
                        d.camera.target_offset.0 -= dx * PAN_GAIN;
                        d.camera.target_offset.1 -= dy * PAN_GAIN;
                        d.camera.offset = d.camera.target_offset;
                    } else if dy < 0.0 {
                        d.camera.zoom_in_at(mx, my);
                    } else {
                        d.camera.zoom_out_at(mx, my);
                    }
                }
                // redraw: touchpad pan ตั้ง offset ตรง ๆ tick ไม่เห็นว่าเปลี่ยน — สั่งวาดเอง
                page.child().queue_draw();
                glib::Propagation::Stop
            }
        ));
        canvas.add_controller(scroll);

        // --- 1b. Pan: กดปุ่มกลาง (ล้อ) ค้างแล้วลาก ---
        let pan = gtk::GestureDrag::builder().button(2).build();
        let pan_origin: Rc<std::cell::Cell<(f64, f64)>> = Rc::new(std::cell::Cell::new((0.0, 0.0)));
        pan.connect_drag_begin(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[strong]
            pan_origin,
            move |_, _, _| {
                let pages = obj.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    pan_origin.set(d_ref.borrow().camera.target_offset);
                }
            }
        ));
        pan.connect_drag_update(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[strong]
            pan_origin,
            move |_, dx, dy| {
                {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        let (ox, oy) = pan_origin.get();
                        let to = (ox + dx, oy + dy);
                        d.camera.target_offset = to;
                        d.camera.offset = to; // ตามเมาส์ทันที ไม่หน่วง
                    }
                }
                page.child().queue_draw();
            }
        ));
        canvas.add_controller(pan);

        // Space + ปุ่มซ้ายลาก
        let pan1 = gtk::GestureDrag::builder().button(1).build();
        let pan1_on: Rc<std::cell::Cell<bool>> = Rc::new(std::cell::Cell::new(false));
        pan1.connect_drag_begin(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[strong]
            pan_origin,
            #[strong]
            pan1_on,
            move |_, _, _| {
                let on = obj.imp().space_down.get();
                pan1_on.set(on);
                if on {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        pan_origin.set(d_ref.borrow().camera.target_offset);
                    }
                }
            }
        ));
        pan1.connect_drag_update(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[strong]
            pan_origin,
            #[strong]
            pan1_on,
            move |_, dx, dy| {
                if !pan1_on.get() {
                    return;
                }
                {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        let (ox, oy) = pan_origin.get();
                        let to = (ox + dx, oy + dy);
                        d.camera.target_offset = to;
                        d.camera.offset = to;
                    }
                }
                page.child().queue_draw();
            }
        ));
        canvas.add_controller(pan1);

        // ทัชแพด: pinch ซูมรอบจุดกึ่งกลางนิ้ว
        let pinch = gtk::GestureZoom::new();
        let pinch_base: Rc<std::cell::Cell<f64>> = Rc::new(std::cell::Cell::new(1.0));
        pinch.connect_begin(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[strong]
            pinch_base,
            move |_, _| {
                let pages = obj.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    pinch_base.set(d_ref.borrow().camera.target_scale);
                }
            }
        ));
        pinch.connect_scale_changed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[strong]
            pinch_base,
            move |g, scale| {
                let Some((sx, sy)) = g.bounding_box_center() else { return };
                let pages = obj.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();
                    let cam = &mut d.camera;
                    let wx = (sx - cam.target_offset.0) / cam.target_scale;
                    let wy = -(sy - cam.target_offset.1) / cam.target_scale;
                    cam.target_scale = (pinch_base.get() * scale).clamp(crate::engine::MIN_SCALE, crate::engine::MAX_SCALE);
                    cam.target_offset.0 = sx - wx * cam.target_scale;
                    cam.target_offset.1 = sy + wy * cam.target_scale;
                }
                // redraw: touchpad pinch
                page.child().queue_draw();
            }
        ));
        canvas.add_controller(pinch);

        // --- 2. Smooth Animation (Tick) ---
        canvas.add_tick_callback(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[upgrade_or]
            glib::ControlFlow::Continue,
            move |area, clock| {
                // แท็บที่ซ่อนอยู่ไม่ต้องทำอะไร (กันแย่ง animation ของแท็บที่เปิด และประหยัด CPU)
                if obj.imp().tab_view.selected_page().as_ref() != Some(&page) {
                    return glib::ControlFlow::Continue;
                }
                obj.sync_tool_buttons();
                obj.sync_selection_ui();
                obj.sync_props_ui();
                let pages = obj.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();

                    // เรียกใช้ฟังก์ชัน step ของ Engine
                    if d.step(clock.frame_time() as u64) {
                        area.queue_draw();
                    }

                    // Mirror: เดินเวลา แล้วสะท้อนจริงตอนจบ
                    let mut mirror_done: Option<MirrorAnim> = None;
                    {
                        let mut slot = obj.imp().mirror_anim.borrow_mut();
                        let is_current =
                            obj.imp().tab_view.selected_page().as_ref() == Some(&page);
                        if let Some(m) = slot.as_mut().filter(|_| is_current) {
                            let now = clock.frame_time();
                            let start = *m.start_us.get_or_insert(now);
                            m.t = ((now - start) as f64 / 1_000_000.0 / MIRROR_ANIM_SECS).min(1.0);
                            let finished = m.t >= 1.0;
                            if finished {
                                mirror_done = slot.take();
                            }
                            area.queue_draw();
                        }
                    }
                    if let Some(m) = mirror_done {
                        d.mirror_ids(
                            &m.ids,
                            Point { x: m.a.0, y: m.a.1 },
                            Point { x: m.b.0, y: m.b.1 },
                            m.keep,
                        );
                        area.queue_draw();
                    }

                    // Rotate / Scale: เดินเวลา แล้วแปลงจริงตอนจบ
                    let mut xform_done: Option<XformAnim> = None;
                    {
                        let mut slot = obj.imp().xform_anim.borrow_mut();
                        let is_current =
                            obj.imp().tab_view.selected_page().as_ref() == Some(&page);
                        if let Some(m) = slot.as_mut().filter(|_| is_current) {
                            let now = clock.frame_time();
                            let start = *m.start_us.get_or_insert(now);
                            m.t = ((now - start) as f64 / 1_000_000.0 / XFORM_ANIM_SECS).min(1.0);
                            let finished = m.t >= 1.0;
                            if finished {
                                xform_done = slot.take();
                            }
                            area.queue_draw();
                        }
                    }
                    if xform_done.is_some() {
                        d.anim_hidden.clear();
                        area.queue_draw();
                    }

                    // Fillet / Chamfer: มุมยุบ
                    let mut corner_done = false;
                    {
                        let mut slot = obj.imp().corner_anim.borrow_mut();
                        if let Some((_, start, t)) = slot.as_mut() {
                            let now = clock.frame_time();
                            let s0 = *start.get_or_insert(now);
                            *t = ((now - s0) as f64 / 1_000_000.0 / CORNER_ANIM_SECS).min(1.0);
                            if *t >= 1.0 {
                                corner_done = true;
                            }
                            area.queue_draw();
                        }
                        if corner_done {
                            *slot = None;
                        }
                    }
                    if corner_done {
                        area.queue_draw();
                    }
                    // พรีวิว Fillet/Chamfer: ซ่อนเส้นเดิมสองเส้นไว้ ให้เห็นแต่ ghost
                    {
                        let want: Option<Vec<u64>> =
                            obj.imp().corner_prev.borrow().as_ref().map(|p| p.info.ids.clone());
                        match want {
                            Some(ids) => {
                                if d.anim_hidden != ids {
                                    d.anim_hidden = ids;
                                    area.queue_draw();
                                }
                                obj.imp().corner_hidden.set(true);
                            }
                            None => {
                                if obj.imp().corner_hidden.replace(false) {
                                    d.anim_hidden.clear();
                                    area.queue_draw();
                                }
                            }
                        }
                    }
                    {
                        let mut slot = obj.imp().corner_prev.borrow_mut();
                        let mut drop_it = false;
                        if let Some(p) = slot.as_mut() {
                            let animating = if p.dir > 0.0 { p.t < 1.0 } else { true };
                            if animating {
                                let now = clock.frame_time();
                                let dt = p
                                    .last_us
                                    .map_or(0.0, |l| ((now - l) as f64 / 1_000_000.0).min(0.1));
                                p.last_us = Some(now);
                                p.t = (p.t + p.dir * dt / CORNER_PREVIEW_SECS).clamp(0.0, 1.0);
                                if p.dir < 0.0 && p.t <= 0.0 {
                                    drop_it = true; // คลายจนกลับเป็นของเดิมแล้ว
                                }
                                area.queue_draw();
                            } else {
                                p.last_us = None;
                            }
                        }
                        if drop_it {
                            *slot = None;
                        }
                    }

                    let anim_copy = *obj.imp().offset_anim.borrow();
                    if let Some(mut a) = anim_copy {
                        let now = clock.frame_time();
                        let start = a.start_us.unwrap_or(now);
                        a.start_us = Some(start);
                        a.t = ((now - start) as f64 / 1_000_000.0 / OFFSET_ANIM_SECS).min(1.0);

                        if a.t >= 1.0 {
                            // แอนิเมชันจบ: โชว์วัตถุจริงที่ทำไว้แล้วตั้งแต่ตอนคลิก
                            d.anim_hidden.retain(|&i| i != a.new_id);
                            *obj.imp().offset_anim.borrow_mut() = None;
                        } else {
                            *obj.imp().offset_anim.borrow_mut() = Some(a);
                        }
                        area.queue_draw();
                    }

                    // กันวัตถุค้างซ่อน (เช่นยกเลิกเครื่องมือกลางแอนิเมชัน)
                    if obj.imp().offset_anim.borrow().is_none()
                        && obj.imp().xform_anim.borrow().is_none()
                        && obj.imp().corner_anim.borrow().is_none()
                        && obj.imp().corner_prev.borrow().is_none()
                        && !obj.imp().corner_hidden.get()
                        && !d.anim_hidden.is_empty()
                    {
                        d.anim_hidden.clear();
                        area.queue_draw();
                    }

                    let imp = obj.imp();
                    let active = imp.tab_view.selected_page().as_ref() == Some(&page)
                        && imp.current_mode.get() == DrawingMode::Offset
                        && imp.offset_anim.borrow().is_none();
                    match (active, imp.offset_source.get()) {
                        (true, Some(id)) => {
                            let now = clock.frame_time();
                            let last = imp.last_frame_us.replace(now);
                            let dt = if last == 0 { 0.016 } else { ((now - last) as f64 / 1e6).min(0.1) };

                            let (mx, my) = imp.mouse_pos.get();
                            let target = d.camera.screen_to_world(mx, my);
                            let dist = imp.offset_distance.get();
                            let mut stable = imp.offset_stable.get().unwrap_or(target);

                            // ฝั่งของเมาส์ตอนนี้ต่างจากฝั่งที่ ghost แสดงอยู่ไหม
                            let differs = dist > 0.0 && {
                                let a = d.offset_preview(id, Point { x: stable.0, y: stable.1 }, dist);
                                let b = d.offset_preview(id, Point { x: target.0, y: target.1 }, dist);
                                format!("{:?}", a) != format!("{:?}", b)
                            };

                            let mut k = imp.offset_k.get();
                            let mut phase = imp.offset_phase.get();
                            if differs && phase != 1 {
                                phase = 1;
                            }
                            match phase {
                                1 => {
                                    k -= dt / OFFSET_FLIP_SECS;
                                    if k <= 0.0 {
                                        k = 0.0;
                                        stable = target; // สลับฝั่งตอนหดจนสุด
                                        phase = 2;
                                    }
                                }
                                2 => {
                                    k += dt / OFFSET_FLIP_SECS;
                                    if k >= 1.0 {
                                        k = 1.0;
                                        phase = 0;
                                    }
                                    if !differs {
                                        stable = target;
                                    }
                                }
                                _ => {
                                    if !differs {
                                        stable = target;
                                    }
                                }
                            }
                            imp.offset_stable.set(Some(stable));
                            imp.offset_k.set(k);
                            imp.offset_phase.set(phase);
                            imp.offset_fade.set((imp.offset_fade.get() + dt / 0.12).min(1.0));
                            area.queue_draw();
                        }
                        _ => imp.last_frame_us.set(0),
                    }
                }
                glib::ControlFlow::Continue
            }
        ));

        // --- 3. Mouse Motion ---
        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[weak]
            canvas,
            move |controller, x, y| {
                obj.imp().mouse_pos.set((x, y));

                let pages = obj.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();
                    let (w, h) = (canvas.width() as f64, canvas.height() as f64);
                    if obj.imp().auto_pan_enabled.get() {
                        d.update_auto_pan(x, y, w, h);
                    }

                    if obj.imp().current_mode.get() == DrawingMode::Select {
                        if let Some((gid, gi)) = obj.imp().grip_drag.get() {
                            // กำลังลากจุดจับ: ตามจุด snap (ไม่นับวัตถุที่เลือกเอง)
                            let pressed = controller
                                .current_event_state()
                                .contains(gdk::ModifierType::BUTTON1_MASK);
                            if pressed {
                                let (wx, wy) = d.camera.screen_to_world(x, y);
                                let (tx, ty, _) = d.get_input_snap_ex(
                                    wx,
                                    wy,
                                    obj.imp().snap_enabled.get(),
                                    &obj.imp().snap_settings.get(),
                                    true,
                                );
                                if d.drag_grip(gid, gi, Point { x: tx, y: ty }) {
                                    obj.imp().grip_moved.set(true);
                                }
                            }
                            canvas.queue_draw();
                            return;
                        }
                        let (wx, wy) = d.camera.screen_to_world(x, y);
                        d.hover_at(wx, wy);
                        obj.imp()
                            .grip_hover
                            .set(d.grip_at(wx, wy, 7.0 / d.camera.scale).map(|g| (g.id, g.index)));

                        if let Some((sx, sy)) = obj.imp().drag_start.get() {
                            let dist = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
                            if dist > 5.0 {
                                // ถ้า mode ไม่ใช่ Move ให้ทำ selection box
                                obj.imp().is_dragging.set(true);
                            }
                        }
                    }

                    if obj.imp().current_mode.get() == DrawingMode::PrintWindow {
                        if let Some((sx, sy)) = obj.imp().drag_start.get() {
                            if ((x - sx).powi(2) + (y - sy).powi(2)).sqrt() > 5.0 {
                                obj.imp().is_dragging.set(true);
                            }
                        }
                    }

                    if obj.imp().current_mode.get() == DrawingMode::Move {
                        // เช็ค button 1 (left click) กำลัง press อยู่มั้ย
                        let is_pressed = controller
                            .current_event_state()
                            .contains(gdk::ModifierType::BUTTON1_MASK);

                        if !is_pressed {
                            d.finish_move();
                            obj.imp().move_base.set(None);
                            obj.imp().current_mode.set(DrawingMode::Select);
                            obj.imp().drag_start.set(None);
                        } else if let Some((bx, by)) = obj.imp().move_base.get() {
                            // ย้ายตามจุด snap (object snap → กริด) ลบจุดจับ
                            let (wx, wy) = d.camera.screen_to_world(x, y);
                            let (tx, ty, _) = d.get_input_snap_ex(
                                wx,
                                wy,
                                obj.imp().snap_enabled.get(),
                                &obj.imp().snap_settings.get(),
                                true,
                            );
                            let want = (tx - bx, ty - by);
                            let (ax, ay) = obj.imp().move_applied.get();
                            if (want.0 - ax).abs() > 1e-12 || (want.1 - ay).abs() > 1e-12 {
                                d.move_selected(want.0 - ax, want.1 - ay);
                                obj.imp().move_applied.set(want);
                            }
                        } else if let Some((sx, sy)) = obj.imp().drag_start.get() {
                            let (wx1, wy1) = d.camera.screen_to_world(sx, sy);
                            let (wx2, wy2) = d.camera.screen_to_world(x, y);
                            let dx = wx2 - wx1;
                            let dy = wy2 - wy1;
                            d.move_selected(dx, dy);
                            obj.imp().drag_start.set(Some((x, y)));
                        }
                    }
                }

                canvas.queue_draw();
            }
        ));
        canvas.add_controller(motion);

        // --- 4. Drawing (Click) ---
        let click = gtk::GestureClick::builder().button(1).build();
        click.connect_pressed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            #[weak]
            canvas,
            move |gesture, _, x, y| {
                canvas.grab_focus();
                let imp = obj.imp();
                imp.is_mouse_pressed.set(true);
                imp.zoom_prompt.set(false);
                if imp.space_down.get() {
                    imp.space_pan.set(true); // ให้ตอนปล่อยปุ่มรู้ว่าเป็นการเลื่อน
                    return;
                }
                let pages = imp.pages.borrow();

                if imp.current_mode.get() == DrawingMode::Move {
                    // snap ตำแหน่งสุดท้ายแล้วออกจาก Move mode
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        d.dirty = true;
                        d.finish_move();
                        imp.move_base.set(None);
                    }
                    imp.current_mode.set(DrawingMode::Select);
                    imp.drag_start.set(None);
                    page.child().queue_draw();
                    return;
                }

                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();

                    // 1. แปลงพิกัดจอเป็นพิกัดโลก
                    let (wx, wy) = d.camera.screen_to_world(x, y);
                    obj.sync_snap_from(&d);

                    // 2. เช็คโหมดปัจจุบัน
                    match imp.current_mode.get() {
                        DrawingMode::Select => {
                            let (_wx, _wy) = d.camera.screen_to_world(x, y);
                            imp.drag_start.set(Some((x, y)));
                            imp.drag_world.set(Some((_wx, _wy)));
                            imp.is_dragging.set(false);

                            // Grips: กดโดนจุดจับของวัตถุที่เลือก → ลากแก้วัตถุนั้นโดยตรง
                            if let Some(g) = d.grip_at(_wx, _wy, 7.0 / d.camera.scale) {
                                d.checkpoint();
                                imp.grip_drag.set(Some((g.id, g.index)));
                                imp.grip_moved.set(false);
                                imp.drag_start.set(None);
                                canvas.queue_draw();
                                return;
                            }

                            let hit_selected = d
                                .hovered_id
                                .map(|id| d.history.iter().any(|e| e.id == id && e.is_selected))
                                .unwrap_or(false);

                            if hit_selected {
                                d.checkpoint(); // ก่อนเริ่มย้าย
                                let (bx, by, _) = d.get_input_snap_ex(
                                    wx,
                                    wy,
                                    imp.snap_enabled.get(),
                                    &imp.snap_settings.get(),
                                    false,
                                );
                                imp.move_base.set(Some((bx, by)));
                                imp.move_applied.set((0.0, 0.0));
                                obj.imp().current_mode.set(DrawingMode::Move);
                            }
                        }

                        DrawingMode::Line | DrawingMode::Circle => {
                            // Logic การวาดเดิม (มิติ: คลิกแรกเก็บจุดเริ่ม)
                            if imp.start_pos.get().is_none() {
                                let (sx, sy, _) = d.get_input_snap(wx, wy, imp.snap_enabled.get(), &imp.snap_settings.get());
                                imp.start_pos.set(Some((sx, sy)));
                            }
                        }

                        DrawingMode::Array => {
                            // แปลงพิกัดเมาส์ (x, y) จากหน้าจอเป็นพิกัดโลก (world) ก่อนใช้
                            let (world_x, world_y) = d.camera.screen_to_world(x, y);

                            if obj.array_is_path() {
                                // Path: คลิกเลือกเส้น / โพลีไลน์ / ส่วนโค้ง / วงกลมเป็นเส้นทาง แล้วดูตัวอย่าง ยืนยันด้วย Apply
                                match d.pick_path_at(wx, wy) {
                                    Some(id) => {
                                        imp.array_path.set(Some(id));
                                        obj.array_path_set();
                                    }
                                    None => {
                                        *imp.offset_msg.borrow_mut() =
                                            "Click a line, arc, circle or polyline".into();
                                    }
                                }
                            } else if obj.array_is_polar() {
                                // Polar: คลิก = กำหนด/ย้ายจุดศูนย์กลาง (snap ตามปกติ) แล้วดูตัวอย่าง ยืนยันด้วย Apply
                                let (sx, sy, _) = d.get_input_snap(wx, wy, imp.snap_enabled.get(), &imp.snap_settings.get());
                                imp.array_center.set(Some((sx, sy)));
                                d.array_settings.polar_t = 0.0;
                                obj.array_polar_center_set();
                            } else if let Some(base) = imp.array_base_pos.get() {
                                // --- จังหวะที่ 2: คลิกเพื่อ "ยืนยัน" ---
                                // base ในที่นี้คือ (f64, f64) ต้องเข้าถึงด้วย .0 และ .1
                                let dx = world_x - base.0;
                                let dy = world_y - base.1;

                                let rows = imp.spin_rows.value() as i32;
                                let cols = imp.spin_cols.value() as i32;

                                d.apply_array_grid(rows, cols, dx, dy);

                                imp.array_base_pos.set(None);
                                imp.current_mode.set(DrawingMode::Select);
                            } else {
                                // --- จังหวะที่ 1: คลิกเพื่อ "เลือกจุดเริ่ม" ---
                                let (wx, wy) = d.camera.screen_to_world(x, y);
                                imp.array_base_pos.set(Some((wx, wy)));

                                // เซ็ตค่า anim ให้เท่ากับค่าเป้าหมายปัจจุบันทันที เพื่อให้มันไม่ "พุ่ง" มาจาก 0
                                d.array_settings.anim_spacing_x = d.array_settings.spacing_x;
                                d.array_settings.anim_spacing_y = d.array_settings.spacing_y;
                                d.array_settings.anim_scale = 1.0;
                            }
                        }
                        DrawingMode::Dimension => {
                            let step = imp.dimension_step.get();
                            let (sx, sy, sk) =
                                d.get_input_snap(wx, wy, imp.snap_enabled.get(), &imp.snap_settings.get());
                            let (sx, sy) = if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            let p = Point { x: sx, y: sy };
                            match step {
                                0 => {
                                    imp.dim_temp_start.set(Some(p));
                                    imp.dimension_step.set(1);
                                    imp.start_pos.set(Some((sx, sy))); // ใช้ preview เดิม
                                }
                                1 => {
                                    imp.dim_temp_end.set(Some(p));
                                    imp.dimension_step.set(2);
                                }
                                2 => {
                                    if let (Some(start), Some(end)) = (
                                        imp.dim_temp_start.get(),
                                        imp.dim_temp_end.get(),
                                    ) {
                                        // offset = ระยะห่างจากเส้น start-end ไปยัง mouse
                                        let dx_line = end.x - start.x;
                                        let dy_line = end.y - start.y;
                                        let len = (dx_line*dx_line + dy_line*dy_line).sqrt().max(0.001);
                                        // perpendicular direction
                                        let px = -dy_line / len;
                                        let py =  dx_line / len;
                                        // project mouse onto perpendicular
                                        let dmx = wx - start.x;
                                        let dmy = wy - start.y;
                                        let offset = dmx * px + dmy * py;

                                        d.checkpoint();
                                        d.push_new(ElementData::Dimension { start, end, offset });
                                        // reset
                                        imp.start_pos.set(None);
                                        imp.dimension_step.set(0);
                                        imp.dim_temp_start.set(None);
                                        imp.dim_temp_end.set(None);
                                        imp.current_mode.set(DrawingMode::Select);
                                    }
                                }
                                _ => {}
                            }
                        }
                        DrawingMode::Arc => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let mut pts = imp.pending_points.borrow_mut();
                            pts.push(Point { x: sx, y: sy });
                            if pts.len() == 3 {
                                if let Some((center, radius, s, e)) =
                                    arc_from_three_points(pts[0], pts[1], pts[2])
                                {
                                    d.checkpoint();
                                    d.push_new(ElementData::Arc { center, radius, start_angle: s, end_angle: e });
                                }
                                pts.clear();
                            }
                        }
                        DrawingMode::Polyline => {
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) = if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            let p = Point { x: sx, y: sy };
                            let mut pts = imp.pending_points.borrow_mut();
                            let close = pts.len() >= 3 && {
                                let f = pts[0];
                                (p.x - f.x).hypot(p.y - f.y) <= 8.0 / d.camera.scale
                            };
                            if close {
                                let points: Vec<Point> = pts.drain(..).collect();
                                d.checkpoint();
                                d.push_new(ElementData::Polyline { points, closed: true });
                            } else if pts
                                .last()
                                .map_or(true, |l| (l.x - p.x).hypot(l.y - p.y) > 1e-9)
                            {
                                pts.push(p);
                            }
                        }

                        DrawingMode::Offset => {
                            let dist = imp.offset_distance.get();
                            if dist <= 0.0 {
                                *imp.offset_msg.borrow_mut() =
                                    "Type a distance in the command bar first".into();
                            } else if imp.offset_anim.borrow().is_some() {
                            } else if let Some(id) = imp.offset_source.get() {
                                let side = Point { x: wx, y: wy };
                                if d.offset_preview(id, side, dist).is_some() {
                                    // ทำจริงทันที แล้วเล่น ghost ทับระหว่างที่วัตถุใหม่ถูกซ่อน
                                    match d.offset_apply_new(id, side, dist) {
                                        Ok(new_id) => {
                                            d.deselect_all();
                                            d.anim_hidden = vec![new_id];
                                            *imp.offset_anim.borrow_mut() = Some(OffsetAnim {
                                                source: id,
                                                new_id,
                                                side: (wx, wy),
                                                dist,
                                                start_us: None,
                                                t: 0.0,
                                            });
                                            imp.offset_source.set(None);
                                            imp.offset_fade.set(0.0);
                                            imp.offset_msg.borrow_mut().clear();
                                        }
                                        Err(msg) => *imp.offset_msg.borrow_mut() = msg.into(),
                                    }
                                } else if let Err(msg) = d.offset_apply(id, side, dist) {
                                    *imp.offset_msg.borrow_mut() = msg.into();
                                }
                            } else if let Some(id) = d.offset_pick(wx, wy) {
                                imp.offset_source.set(Some(id));
                                imp.offset_fade.set(0.0);
                                imp.offset_msg.borrow_mut().clear();
                            }
                        }

                        DrawingMode::Trim | DrawingMode::Extend => {
                            let swap = gesture.current_event_state().contains(gdk::ModifierType::SHIFT_MASK)
                                || imp.shift_down.get();
                            let trimming = (imp.current_mode.get() == DrawingMode::Trim) != swap;
                            let r = if trimming { d.trim_at(wx, wy) } else { d.extend_at(wx, wy) };
                            match r {
                                Ok(()) => imp.offset_msg.borrow_mut().clear(),
                                Err(m) => *imp.offset_msg.borrow_mut() = m.into(),
                            }
                        }

                        DrawingMode::Mirror => {
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) =
                                if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((ax, ay)) => {
                                    if (sx - ax).hypot(sy - ay) > 1e-9 {
                                        let keep = !(gesture
                                            .current_event_state()
                                            .contains(gdk::ModifierType::SHIFT_MASK)
                                            || imp.shift_down.get());
                                        let ids: Vec<u64> = d
                                            .history
                                            .iter()
                                            .filter(|e| e.is_selected)
                                            .map(|e| e.id)
                                            .collect();
                                        if imp.mirror_anim.borrow().is_some() {
                                            d.mirror_selected(
                                                Point { x: ax, y: ay },
                                                Point { x: sx, y: sy },
                                                keep,
                                            );
                                        } else if !ids.is_empty() {
                                            *imp.mirror_anim.borrow_mut() = Some(MirrorAnim {
                                                boxed: ids.len() > 3000,
                                                ids,
                                                a: (ax, ay),
                                                b: (sx, sy),
                                                keep,
                                                start_us: None,
                                                t: 0.0,
                                            });
                                        }
                                        imp.start_pos.set(None);
                                        imp.current_mode.set(DrawingMode::Select);
                                    }
                                }
                            }
                        }

                        DrawingMode::Fillet | DrawingMode::Chamfer => {
                            let chamfer = imp.current_mode.get() == DrawingMode::Chamfer;
                            match d.corner_pick(wx, wy) {
                                None => *imp.offset_msg.borrow_mut() = "Click on a straight line (EXPLODE polylines first: xp)".into(),
                                Some(id) => match imp.corner_first.get() {
                                    None => {
                                        imp.corner_first.set(Some((id, (wx, wy))));
                                        imp.offset_msg.borrow_mut().clear();
                                    }
                                    Some((id1, (x1, y1))) => {
                                        let v = if chamfer {
                                            imp.chamfer_d.get()
                                        } else {
                                            imp.fillet_r.get()
                                        };
                                        match d.corner_apply(
                                            id1,
                                            Point { x: x1, y: y1 },
                                            id,
                                            Point { x: wx, y: wy },
                                            v,
                                            chamfer,
                                        ) {
                                            Ok(info) => {
                                                imp.corner_first.set(None);
                                                imp.offset_msg.borrow_mut().clear();
                                                // ทำจริงแล้ว: ghost ของพรีวิว fade หาย (ของจริงขึ้นมาทันที)
                                                *imp.corner_prev.borrow_mut() = None;
                                                if info.tdist > 1e-12 {
                                                    *imp.corner_anim.borrow_mut() = Some((info, None, 0.0));
                                                }
                                            }
                                            Err(m) => *imp.offset_msg.borrow_mut() = m.into(),
                                        }
                                    }
                                },
                            }
                        }

                        DrawingMode::Rotate | DrawingMode::Scale => {
                            let rotate = imp.current_mode.get() == DrawingMode::Rotate;
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) = if sk.is_none() && rotate {
                                obj.ortho_apply((sx, sy))
                            } else {
                                (sx, sy)
                            };
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((bx, by)) => {
                                    let copy = gesture
                                        .current_event_state()
                                        .contains(gdk::ModifierType::SHIFT_MASK)
                                        || imp.shift_down.get();
                                    let dist = (sx - bx).hypot(sy - by);
                                    let value = if rotate {
                                        (sy - by).atan2(sx - bx)
                                    } else {
                                        dist * d.camera.scale / 100.0
                                    };
                                    let valid = if rotate { dist > 1e-9 } else { value > 1e-3 };
                                    let ids: Vec<u64> = d
                                        .history
                                        .iter()
                                        .filter(|e| e.is_selected)
                                        .map(|e| e.id)
                                        .collect();
                                    let done =
                                        valid && !ids.is_empty() && imp.xform_anim.borrow().is_none();
                                    if done {
                                        // ทำจริงทันที แล้วเล่นแอนิเมชันย้อนจากสภาพเดิมไปสภาพใหม่
                                        let c = Point { x: bx, y: by };
                                        let many = ids.len() > 3000;
                                        let out = if rotate {
                                            d.rotate_ids(&ids, c, value, copy)
                                        } else {
                                            d.scale_ids(&ids, c, value, copy)
                                        };
                                        if !out.is_empty() && (!many || !copy) {
                                            if !many {
                                                d.anim_hidden = out.clone();
                                            }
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
                                    if done {
                                        imp.start_pos.set(None);
                                        imp.current_mode.set(DrawingMode::Select);
                                    }
                                }
                            }
                        }

                        DrawingMode::Hatch => {
                            let (spec, solid) = obj.hatch_ui_spec();
                            match d.hatch_at(wx, wy, spec, solid) {
                                Ok(_) => imp.offset_msg.borrow_mut().clear(),
                                Err(m) => *imp.offset_msg.borrow_mut() = m.into(),
                            }
                        }

                        DrawingMode::Text => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let at = Point { x: sx, y: sy };
                            let scale = d.camera.scale;
                            // เปิดกล่องหลังจบการจัดการคลิกนี้ (ตอนนี้ engine ยังถูกยืมอยู่)
                            glib::idle_add_local_once(glib::clone!(
                                #[weak]
                                obj,
                                move || obj.prompt_new_text(at, scale)
                            ));
                        }

                        DrawingMode::Rectangle | DrawingMode::Ellipse => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((ax, ay)) => {
                                    if (sx - ax).abs() > 1e-9 && (sy - ay).abs() > 1e-9 {
                                        let (x0, x1) = (ax.min(sx), ax.max(sx));
                                        let (y0, y1) = (ay.min(sy), ay.max(sy));
                                        let data = if imp.current_mode.get() == DrawingMode::Rectangle {
                                            ElementData::Polyline {
                                                points: vec![
                                                    Point { x: x0, y: y0 },
                                                    Point { x: x1, y: y0 },
                                                    Point { x: x1, y: y1 },
                                                    Point { x: x0, y: y1 },
                                                ],
                                                closed: true,
                                            }
                                        } else {
                                            ellipse_in_box(x0, y0, x1, y1)
                                        };
                                        d.checkpoint();
                                        d.push_new(data);
                                        imp.start_pos.set(None);
                                    }
                                }
                            }
                        }

                        DrawingMode::PlacePoint => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            d.checkpoint();
                            d.push_new(ElementData::Point { pos: Point { x: sx, y: sy } });
                        }

                        DrawingMode::Spline => {
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) = if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            let p = Point { x: sx, y: sy };
                            let mut pts = imp.pending_points.borrow_mut();
                            let close = imp.spline_closed.get()
                                && pts.len() >= 3
                                && (p.x - pts[0].x).hypot(p.y - pts[0].y) <= 8.0 / d.camera.scale;
                            if close {
                                let fit: Vec<Point> = pts.drain(..).collect();
                                if let Some(data) = spline_through(&fit, true) {
                                    d.checkpoint();
                                    d.push_new(data);
                                }
                            } else if pts.last().map_or(true, |l| (l.x - p.x).hypot(l.y - p.y) > 1e-9) {
                                pts.push(p);
                            }
                        }

                        DrawingMode::Polygon => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((ax, ay)) => {
                                    let (n, circ) = imp.polygon_cfg.get();
                                    let n = if n < 3 { 6 } else { n };
                                    if let Some(data) =
                                        polygon(Point { x: ax, y: ay }, Point { x: sx, y: sy }, n, circ)
                                    {
                                        d.checkpoint();
                                        d.push_new(data);
                                        imp.start_pos.set(None);
                                    }
                                }
                            }
                        }

                        DrawingMode::Break => match imp.corner_first.get() {
                            None => match d.break_pick(wx, wy) {
                                Some(id) => {
                                    let (sx, sy, _) = d.get_input_snap(
                                        wx,
                                        wy,
                                        imp.snap_enabled.get(),
                                        &imp.snap_settings.get(),
                                    );
                                    imp.corner_first.set(Some((id, (sx, sy))));
                                    imp.offset_msg.borrow_mut().clear();
                                }
                                None => {
                                    *imp.offset_msg.borrow_mut() =
                                        "Click on a line, circle, arc or polyline".into()
                                }
                            },
                            Some((id, (x1, y1))) => {
                                let (sx, sy, _) = d.get_input_snap(
                                    wx,
                                    wy,
                                    imp.snap_enabled.get(),
                                    &imp.snap_settings.get(),
                                );
                                match d.break_apply(id, Point { x: x1, y: y1 }, Point { x: sx, y: sy }) {
                                    Ok(()) => {
                                        imp.corner_first.set(None);
                                        imp.offset_msg.borrow_mut().clear();
                                    }
                                    Err(m) => *imp.offset_msg.borrow_mut() = m.into(),
                                }
                            }
                        },

                        DrawingMode::Stretch => {
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) = if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((bx, by)) => {
                                    if d.stretch_selected(sx - bx, sy - by) == 0 {
                                        *imp.offset_msg.borrow_mut() =
                                            "Nothing to stretch: an object needs a point inside the window".into();
                                    } else {
                                        imp.offset_msg.borrow_mut().clear();
                                    }
                                    imp.start_pos.set(None);
                                    imp.current_mode.set(DrawingMode::Select);
                                }
                            }
                        }

                        DrawingMode::PrintWindow => {
                            // print_snap: มุมเริ่มตามจุด snap
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (px, py) = if imp.zoom_window.get() {
                                (x, y)
                            } else {
                                d.camera.world_to_screen(sx, sy)
                            };
                            imp.drag_start.set(Some((px, py)));
                            imp.drag_world.set(Some(d.camera.screen_to_world(px, py)));
                            imp.is_dragging.set(false);
                        }

                        DrawingMode::Distance => {
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) = if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((ax, ay)) => {
                                    let (dx, dy) = (sx - ax, sy - ay);
                                    *imp.offset_msg.borrow_mut() = format!(
                                        "Distance = {:.4}    ΔX = {:.4}    ΔY = {:.4}    Angle = {:.2}°",
                                        dx.hypot(dy),
                                        dx,
                                        dy,
                                        dy.atan2(dx).to_degrees().rem_euclid(360.0)
                                    );
                                    imp.start_pos.set(None);
                                    imp.current_mode.set(DrawingMode::Select);
                                }
                            }
                        }

                        DrawingMode::Area => {
                            *imp.offset_msg.borrow_mut() = match d.area_at(wx, wy) {
                                Ok((a, p, kind)) => {
                                    format!("{} area = {:.4}    perimeter = {:.4}", kind, a, p)
                                }
                                Err(m) => m.to_string(),
                            };
                            imp.current_mode.set(DrawingMode::Select);
                        }

                        DrawingMode::MoveBase | DrawingMode::CopyBase => {
                            let (sx, sy, sk) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let (sx, sy) = if sk.is_none() { obj.ortho_apply((sx, sy)) } else { (sx, sy) };
                            match imp.start_pos.get() {
                                None => imp.start_pos.set(Some((sx, sy))),
                                Some((bx, by)) => {
                                    let copy = imp.current_mode.get() == DrawingMode::CopyBase;
                                    if d.displace_selected(sx - bx, sy - by, copy) == 0 {
                                        *imp.offset_msg.borrow_mut() = "Pick a different second point".into();
                                    } else if !copy {
                                        imp.start_pos.set(None);
                                        imp.current_mode.set(DrawingMode::Select);
                                    }
                                }
                            }
                        }

                        DrawingMode::DimRadius | DrawingMode::DimDiameter => {
                            let diam = imp.current_mode.get() == DrawingMode::DimDiameter;
                            match imp.dim_round.get() {
                                None => match d.round_at(wx, wy) {
                                    Some((c, r)) => imp.dim_round.set(Some((c.x, c.y, r))),
                                    None => {
                                        *imp.offset_msg.borrow_mut() = "Click a circle or an arc".into();
                                    }
                                },
                                Some((cx, cy, r)) => {
                                    let (sx, sy, _) = d.get_input_snap(
                                        wx,
                                        wy,
                                        imp.snap_enabled.get(),
                                        &imp.snap_settings.get(),
                                    );
                                    if let Some(data) = crate::engine::radial_dim(diam, Point { x: cx, y: cy }, r, Point { x: sx, y: sy }) {
                                        d.push_new(data);
                                    }
                                    imp.dim_round.set(None);
                                }
                            }
                        }

                        DrawingMode::DimAngular => {
                            let n = imp.dim_ang.borrow().len();
                            if n < 2 {
                                match d.straight_at(wx, wy) {
                                    Some(l) => imp.dim_ang.borrow_mut().push((l, Point { x: wx, y: wy })),
                                    None => {
                                        *imp.offset_msg.borrow_mut() = "Click a straight line".into();
                                    }
                                }
                            } else {
                                let (sx, sy, _) = d.get_input_snap(
                                    wx,
                                    wy,
                                    imp.snap_enabled.get(),
                                    &imp.snap_settings.get(),
                                );
                                let picks = imp.dim_ang.borrow().clone();
                                match crate::engine::angular_dim(
                                    picks[0].0,
                                    picks[0].1,
                                    picks[1].0,
                                    picks[1].1,
                                    Point { x: sx, y: sy },
                                ) {
                                    Ok(data) => {
                                        d.push_new(data);
                                    }
                                    Err(m) => *imp.offset_msg.borrow_mut() = m.to_string(),
                                }
                                imp.dim_ang.borrow_mut().clear();
                            }
                        }

                        DrawingMode::MatchProp => {
                            let sample = imp.match_sample.borrow().clone();
                            match sample {
                                None => match d.sample_props_at(wx, wy) {
                                    Some(s) => *imp.match_sample.borrow_mut() = Some(s),
                                    None => {
                                        *imp.offset_msg.borrow_mut() =
                                            "Click the object to copy properties from".into();
                                    }
                                },
                                Some(s) => match d.paste_props_at(wx, wy, &s) {
                                    Ok(true) => {}
                                    Ok(false) => {
                                        *imp.offset_msg.borrow_mut() = "Already the same".into();
                                    }
                                    Err(m) => *imp.offset_msg.borrow_mut() = m.to_string(),
                                },
                            }
                        }

                        DrawingMode::BlockBase => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let name = imp.block_name.borrow().clone();
                            let base = Point { x: sx, y: sy };
                            *imp.offset_msg.borrow_mut() = if imp.block_redefine.replace(false) {
                                match d.redefine_block(&name, base) {
                                    Ok(_) => format!("Block \"{}\" redefined", name),
                                    Err(e) => e,
                                }
                            } else {
                                match d.make_block(&name, base) {
                                    Ok(_) => format!("Block \"{}\" created", name),
                                    Err(e) => e,
                                }
                            };
                            imp.current_mode.set(DrawingMode::Select);
                        }

                        DrawingMode::InsertAt => {
                            let (sx, sy, _) = d.get_input_snap(
                                wx,
                                wy,
                                imp.snap_enabled.get(),
                                &imp.snap_settings.get(),
                            );
                            let params = imp.insert_params.borrow().clone();
                            match params {
                                Some((name, scale, rot)) => {
                                    if let Err(e) =
                                        d.insert_block(&name, Point { x: sx, y: sy }, scale, rot.to_radians())
                                    {
                                        *imp.offset_msg.borrow_mut() = e;
                                        imp.current_mode.set(DrawingMode::Select);
                                    }
                                }
                                None => imp.current_mode.set(DrawingMode::Select),
                            }
                        }

                        DrawingMode::Move => {}
                    }
                }
                canvas.queue_draw();
            }
        ));

        click.connect_released(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            move |gesture, _, x, y| {
                let is_shift = gesture
                    .current_event_state()
                    .contains(gdk::ModifierType::SHIFT_MASK);
                let imp = obj.imp();
                imp.is_mouse_pressed.set(false);
                if imp.space_pan.replace(false) {
                    return;
                }

                // Grips: ปล่อยจุดจับ = จบการลาก (แค่คลิกโดยไม่ลาก → ทิ้ง checkpoint)
                if imp.grip_drag.take().is_some() {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        if !imp.grip_moved.get() {
                            d.discard_last_checkpoint();
                        }
                        d.finish_move();
                    }
                    imp.grip_moved.set(false);
                    imp.drag_start.set(None);
                    imp.is_dragging.set(false);
                    page.child().queue_draw();
                    return;
                }

                if imp.current_mode.get() == DrawingMode::Move {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        if imp.move_applied.get() != (0.0, 0.0) {
                            d.dirty = true;
                        } else {
                            // แค่คลิก ไม่ได้ลาก: ทิ้ง checkpoint ที่เปิดไว้ตอนกด
                            d.discard_last_checkpoint();
                        }
                        d.finish_move();
                        imp.move_base.set(None);
                    }
                    imp.current_mode.set(DrawingMode::Select);
                    imp.drag_start.set(None);
                    page.child().queue_draw();
                    return;
                }

                // --- ลากกรอบซูม (Z > W) ---
                if imp.current_mode.get() == DrawingMode::PrintWindow && imp.zoom_window.get() {
                    let start = imp.drag_start.get();
                    let start_w = imp.drag_world.get();
                    let dragging = imp.is_dragging.get();
                    imp.drag_start.set(None);
                    imp.is_dragging.set(false);
                    if let (true, Some((sx, sy))) = (dragging, start) {
                        if (x - sx).abs() >= 4.0 && (y - sy).abs() >= 4.0 {
                            imp.zoom_window.set(false);
                            imp.current_mode.set(DrawingMode::Select);
                            obj.zoom_do(|d, w, h| {
                                let a = start_w.unwrap_or_else(|| d.camera.screen_to_world(sx, sy));
                                let b = d.camera.screen_to_world(x, y);
                                d.camera.focus_on_area(
                                    Point { x: a.0.min(b.0), y: a.1.min(b.1) },
                                    Point { x: a.0.max(b.0), y: a.1.max(b.1) },
                                    (w, h),
                                );
                            });
                        }
                    }
                    page.child().queue_draw();
                    return;
                }

                // --- ลากกรอบเลือกพื้นที่พิมพ์ ---
                if imp.current_mode.get() == DrawingMode::PrintWindow {
                    if imp.is_dragging.get() {
                        if let (Some((sx, sy)), Some(req)) = (imp.drag_start.get(), imp.print_req.get()) {
                            let rect = {
                                let pages = imp.pages.borrow();
                                pages.get(&page).and_then(|d_ref| {
                                    let d = d_ref.borrow();
                                    let a = imp.drag_world.get().unwrap_or_else(|| d.camera.screen_to_world(sx, sy));
                                    let b0 = d.camera.screen_to_world(x, y);
                                    let (bx, by, _) = d.get_input_snap_ex(
                                        b0.0,
                                        b0.1,
                                        imp.snap_enabled.get(),
                                        &imp.snap_settings.get(),
                                        false,
                                    );
                                    let b = (bx, by);
                                    let r = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
                                    // เล็กกว่า 4 px บนจอ = ลากพลาด ไม่พิมพ์
                                    ((r.2 - r.0) * d.camera.scale >= 4.0 && (r.3 - r.1) * d.camera.scale >= 4.0)
                                        .then_some(r)
                                })
                            };
                            imp.drag_start.set(None);
                            imp.is_dragging.set(false);
                            imp.print_req.set(None);
                            imp.current_mode.set(DrawingMode::Select);
                            if rect.is_none() {
                                *imp.offset_msg.borrow_mut() = "Print window is too small".into();
                            }
                            if let Some(rect) = rect {
                                glib::idle_add_local_once(glib::clone!(
                                    #[weak]
                                    obj,
                                    move || obj.run_print(req.0, req.1, false, req.2, req.3, Some(rect))
                                ));
                            }
                        }
                    } else {
                        imp.drag_start.set(None);
                    }
                    page.child().queue_draw();
                    return;
                }

                // --- Select mode แยกออกมาก่อนเลย ---
                if imp.current_mode.get() == DrawingMode::Select {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        if imp.is_dragging.get() {
                            if let Some((sx, sy)) = imp.drag_start.get() {
                                let (wx1, wy1) =
                                    imp.drag_world.get().unwrap_or_else(|| d.camera.screen_to_world(sx, sy));
                                let (wx2, wy2) = d.camera.screen_to_world(x, y);
                                let (sx, _) = d.camera.world_to_screen(wx1, wy1);
                                let crossing = x < sx;
                                d.select_in_box(wx1, wy1, wx2, wy2, crossing, is_shift);
                            }
                        } else {
                            // คลิกธรรมดา
                            let (wx, wy) = d.camera.screen_to_world(x, y);
                            d.select_at(wx, wy, is_shift);
                        }
                    }
                    imp.drag_start.set(None);
                    imp.is_dragging.set(false);
                    page.child().queue_draw();
                    return;
                }

                // --- Line/Circle mode ---
                if let Some((sx, sy)) = imp.start_pos.get() {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        let (wx, wy) = d.camera.screen_to_world(x, y);
                        obj.sync_snap_from(&d);
                        let (ex, ey, ek) = d.get_input_snap(
                            wx,
                            wy,
                            imp.snap_enabled.get(),
                            &imp.snap_settings.get(),
                        );
                        let (ex, ey) = if ek.is_none() { obj.ortho_apply((ex, ey)) } else { (ex, ey) };

                        match imp.current_mode.get() {
                            DrawingMode::Line => {
                                d.checkpoint();
                                d.push_new(ElementData::Line {
                                    start: Point { x: sx, y: sy },
                                    end: Point { x: ex, y: ey },
                                });
                                imp.start_pos.set(Some((ex, ey)));
                            }
                            DrawingMode::Circle => {
                                let dx = ex - sx;
                                let dy = ey - sy;
                                let radius = (dx * dx + dy * dy).sqrt();
                                d.checkpoint();
                                d.push_new(ElementData::Circle {
                                    center: Point { x: sx, y: sy },
                                    radius,
                                });
                                imp.start_pos.set(None);
                            }
                            _ => {}
                        }
                        page.child().queue_draw();
                    }
                }
            }
        ));
        canvas.add_controller(click);

        // คลิกขวา = เมนูบริบท (ทำงานเฉพาะโหมด Select)
        let ctx = gtk::GestureClick::builder().button(3).build();
        ctx.connect_pressed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            canvas,
            move |_, _, x, y| {
                canvas.grab_focus();
                obj.show_context_menu(&canvas, x, y);
            }
        ));
        canvas.add_controller(ctx);

        // --- 4b. ดับเบิลคลิก: แก้ Text / Hatch ---
        let dbl = gtk::GestureClick::builder().button(1).build();
        dbl.connect_pressed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            move |_, n_press, x, y| {
                if n_press != 2 {
                    return;
                }
                // ให้ตัวจัดการคลิกหลักทำงานจบก่อน (มันอาจเริ่มโหมดย้ายไปแล้ว)
                glib::idle_add_local_once(glib::clone!(
                    #[weak]
                    obj,
                    #[weak]
                    page,
                    move || obj.edit_at(&page, x, y)
                ));
            }
        ));
        canvas.add_controller(dbl);

        // --- 5. Draw Function ---
        let state: std::rc::Rc<RefCell<SceneState>> =
            std::rc::Rc::new(RefCell::new(SceneState::default()));
        canvas.set_draw_func(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            #[weak]
            page,
            move |_, cr, w, h| {
                obj.draw_page(&page, cr, w as f64, h as f64, &state);
            }
        ));

        imp.tab_view.set_selected_page(&page);
        canvas.grab_focus();
    }
}
