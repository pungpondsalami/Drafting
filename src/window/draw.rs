//! วาด canvas: scene cache (วาดเบื้องหลัง), grid, ghost/preview ของเครื่องมือ
use super::*;

impl DraftingWindow {
    pub(super) fn draw_page(
        &self,
        page: &adw::TabPage,
        cr: &gtk::cairo::Context,
        w: f64,
        h: f64,
        state: &std::rc::Rc<RefCell<SceneState>>,
    ) {
        let imp = self.imp();
        let pages = imp.pages.borrow();
        let d_ref = match pages.get(page) {
            Some(r) => r,
            None => return,
        };

        {
            let mut dm = d_ref.borrow_mut();
            if cam_moving(&dm.camera) {
                let (ts, toff) = (dm.camera.target_scale, dm.camera.target_offset);
                let want_key: SceneKey =
                    (w as i32, h as i32, ts.to_bits(), toff.0.to_bits(), toff.1.to_bits());
                let go = {
                    let mut st = state.borrow_mut();
                    let differs = st.cache.as_ref().map_or(true, |c| c.key != want_key);
                    let since = match st.want {
                        Some((k, t)) if k == want_key => t,
                        _ => {
                            let now = std::time::Instant::now();
                            st.want = Some((want_key, now));
                            now
                        }
                    };
                    differs
                        && !st.pending
                        && since.elapsed() >= std::time::Duration::from_millis(80)
                };
                if go {
                    let (mx, my) = scene_margin(w, h);
                    let s2w = |x: f64, y: f64| ((x - toff.0) / ts, -(y - toff.1) / ts);
                    let commands = dm.render_commands_at_target(-mx, -my, w + mx, h + my);
                    let rev = dm.scene_rev() ^ crate::theme::rev_bit();
                    let (sx, sy) = cr.target().device_scale();
                    spawn_scene_build(
                        state,
                        page.child(),
                        SceneJob {
                            w,
                            h,
                            sx,
                            sy,
                            key: want_key,
                            rev,
                            light: crate::theme::is_light(),
                            tl: s2w(-mx, -my),
                            br: s2w(w + mx, h + my),
                            commands,
                        },
                    );
                }
            }
        }

        let d = d_ref.borrow();

        let cam = &d.camera;
        let scale = cam.scale;
        let (_ox, _oy) = cam.offset;
        let (rx, ry) = imp.mouse_pos.get();

        // --- Snap position ---
        self.sync_snap_from(&d);
        let (wx, wy) = cam.screen_to_world(rx, ry);
        let (sn_x, sn_y, snap_kind) = d.get_input_snap_ex(
            wx,
            wy,
            imp.snap_enabled.get(),
            &imp.snap_settings.get(),
            imp.current_mode.get() == DrawingMode::Move || imp.grip_drag.get().is_some(),
        );

        let (sn_x, sn_y) = if snap_kind.is_none() {
            self.ortho_apply((sn_x, sn_y))
        } else {
            (sn_x, sn_y)
        };

        paint_grid(cr, cam, w, h);

        let (mx, my) = scene_margin(w, h);
        let (ew, eh) = (w + 2.0 * mx, h + 2.0 * my);
        let cur_key: SceneKey = (
            w as i32,
            h as i32,
            cam.scale.to_bits(),
            cam.offset.0.to_bits(),
            cam.offset.1.to_bits(),
        );

        if !cam_moving(cam) {
            let rev = d.scene_rev() ^ crate::theme::rev_bit();
            let fresh = state
                .borrow()
                .cache
                .as_ref()
                .is_some_and(|c| c.key == cur_key && c.rev == rev);
            if !fresh {
                let cmds = d.get_render_commands_in(-mx, -my, w + mx, h + my);
                let (sx, sy) = cr.target().device_scale();
                let job = SceneJob {
                    w,
                    h,
                    sx,
                    sy,
                    key: cur_key,
                    rev,
                    light: crate::theme::is_light(),
                    tl: cam.screen_to_world(-mx, -my),
                    br: cam.screen_to_world(w + mx, h + my),
                    commands: cmds,
                };
                let (cheap, pending) = {
                    let st = state.borrow();
                    (st.last_cost < std::time::Duration::from_millis(8), st.pending)
                };
                if cheap {
                    let t0 = std::time::Instant::now();
                    if let Some(done) = render_scene_job(job) {
                        let mut st = state.borrow_mut();
                        install_scene(&mut st, done);
                        st.last_cost = t0.elapsed();
                    }
                } else if !pending {
                    spawn_scene_build(state, page.child(), job);
                }
            }
        }

        if let Some(c) = state.borrow().cache.as_ref() {
            if c.key.0 == w as i32 && c.key.1 == h as i32 {
                if c.key == cur_key {
                    let _ = cr.set_source_surface(&c.surface, -mx, -my);
                    let _ = cr.paint();
                } else {
                    let (p0x, p0y) = cam.world_to_screen(c.world_tl.0, c.world_tl.1);
                    let (p1x, p1y) = cam.world_to_screen(c.world_br.0, c.world_br.1);
                    cr.save().ok();
                    cr.translate(p0x, p0y);
                    cr.scale((p1x - p0x) / ew, (p1y - p0y) / eh);
                    cr.set_source_surface(&c.surface, 0.0, 0.0).ok();
                    cr.paint().ok();
                    cr.restore().ok();
                }
            }
        }
        let k = crate::theme::ink();
        cr.set_source_rgb(k, k, k);
        let lw = if scale < 0.2 { 1.0 } else { 2.0 };
        cr.set_line_width(lw);

        let draw_dim_preview = |cr: &gtk::cairo::Context,
        cam: &crate::engine::Camera,
        g: &crate::engine::DimensionGeometry| {
            let (a0x, a0y) = cam.world_to_screen(g.start.x,    g.start.y);
            let (a1x, a1y) = cam.world_to_screen(g.end.x,      g.end.y);
            let (dfx, dfy) = cam.world_to_screen(g.dim_from.x, g.dim_from.y);
            let (dtx, dty) = cam.world_to_screen(g.dim_to.x,   g.dim_to.y);

            // extension line 1
            cr.move_to(a0x, a0y); cr.line_to(dfx, dfy);
            let _ = cr.stroke();
            // extension line 2
            cr.move_to(a1x, a1y); cr.line_to(dtx, dty);
            let _ = cr.stroke();
            // dim line
            cr.move_to(dfx, dfy); cr.line_to(dtx, dty);
            let _ = cr.stroke();
        };

        // 5. Preview Drawing
        if let Some((sx, sy)) = imp.start_pos.get() {
            { let k = crate::theme::ink(); cr.set_source_rgba(k, k, k, 0.5); }

            match imp.current_mode.get() {
                DrawingMode::Line => {
                    let (psx, psy) = cam.world_to_screen(sx, sy);
                    let (pex, pey) = cam.world_to_screen(sn_x, sn_y);
                    cr.move_to(psx, psy);
                    cr.line_to(pex, pey);
                }

                DrawingMode::Circle => {
                    let r = ((sn_x - sx).powi(2) + (sn_y - sy).powi(2)).sqrt();
                    let (psx, psy) = cam.world_to_screen(sx, sy);
                    cr.arc(psx, psy, r * cam.scale, 0.0, 2.0 * std::f64::consts::PI);
                }

                // --- มีไว้คั่นหู ---
                DrawingMode::Select => {}
                DrawingMode::Array => {}
                DrawingMode::Move => {}
                DrawingMode::Arc | DrawingMode::Polyline | DrawingMode::Offset => {}
                DrawingMode::PlacePoint | DrawingMode::Spline => {}
                DrawingMode::Area => {}
                DrawingMode::Trim => {}
                DrawingMode::Extend => {}
                DrawingMode::Hatch | DrawingMode::Text => {}
                DrawingMode::BlockBase
                | DrawingMode::InsertAt
                | DrawingMode::MatchProp
                | DrawingMode::DimRadius
                | DrawingMode::DimDiameter
                | DrawingMode::DimAngular => {}
                DrawingMode::Fillet | DrawingMode::Chamfer => {}
                DrawingMode::Break | DrawingMode::PrintWindow => {}
                DrawingMode::Rectangle => {
                    let a = cam.world_to_screen(sx, sy);
                    let b = cam.world_to_screen(sn_x, sn_y);
                    cr.rectangle(a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs());
                }
                DrawingMode::Polygon => {
                    let (n, circ) = imp.polygon_cfg.get();
                    let n = if n < 3 { 6 } else { n };
                    if let Some(ElementData::Polyline { points, .. }) =
                        polygon(Point { x: sx, y: sy }, Point { x: sn_x, y: sn_y }, n, circ)
                    {
                        for (i, p) in points.iter().enumerate() {
                            let (px, py) = cam.world_to_screen(p.x, p.y);
                            if i == 0 {
                                cr.move_to(px, py);
                            } else {
                                cr.line_to(px, py);
                            }
                        }
                        cr.close_path();
                    }
                }
                DrawingMode::Ellipse => {
                    let a = cam.world_to_screen(sx, sy);
                    let b = cam.world_to_screen(sn_x, sn_y);
                    let (rx, ry) = ((a.0 - b.0).abs() / 2.0, (a.1 - b.1).abs() / 2.0);
                    if rx > 0.5 && ry > 0.5 {
                        cr.save().ok();
                        cr.new_sub_path();
                        cr.translate((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                        cr.scale(rx, ry);
                        cr.arc(0.0, 0.0, 1.0, 0.0, std::f64::consts::TAU);
                        cr.restore().ok(); // path อยู่ต่อ เส้นเขียนด้วยเมทริกซ์ปกติ ความหนาไม่เพี้ยน
                    }
                }
                DrawingMode::Mirror
                | DrawingMode::Rotate
                | DrawingMode::Scale
                | DrawingMode::Stretch
                | DrawingMode::Distance
                | DrawingMode::MoveBase
                | DrawingMode::CopyBase => {
                    let (psx, psy) = cam.world_to_screen(sx, sy);
                    let (pex, pey) = cam.world_to_screen(sn_x, sn_y);
                    cr.move_to(psx, psy);
                    cr.line_to(pex, pey);
                }

                // --- Dimension ---
                DrawingMode::Dimension => {
                    let step = imp.dimension_step.get();
                        match step {
                            1 => {
                                // step 1: วาด preview เส้นจาก start → mouse
                                if let Some(g) = linear_dimension_geometry(
                                    Point { x: sx, y: sy },
                                    Point { x: sn_x, y: sn_y },
                                    DEFAULT_DIMENSION_OFFSET,
                                ) {
                                    draw_dim_preview(cr, cam, &g);
                                }
                            }
                            2 => {
                                // step 2: จุดปลายล็อกแล้ว — ลาก offset ตาม mouse
                                if let (Some(start), Some(end)) = (
                                    imp.dim_temp_start.get(),
                                    imp.dim_temp_end.get(),
                                ) {
                                    // คำนวณ offset จาก mouse
                                    let dx_line = end.x - start.x;
                                    let dy_line = end.y - start.y;
                                    let len = (dx_line*dx_line + dy_line*dy_line).sqrt().max(0.001);
                                    let px = -dy_line / len;
                                    let py =  dx_line / len;
                                    let dmx = sn_x - start.x;
                                    let dmy = sn_y - start.y;
                                    let offset = dmx * px + dmy * py;

                                    if let Some(g) = linear_dimension_geometry(start, end, offset) {
                                        draw_dim_preview(cr, cam, &g);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
            }
            let _ = cr.stroke();
        }

        // --- Polar Array Preview ---
        let array_polar = imp.btn_array_polar.is_active();
        if array_polar && imp.current_mode.get() == DrawingMode::Array {
            if let Some((cx, cy)) = imp.array_center.get() {
                let (n, total, rot) = self.array_polar_params();
                let ghosts = d.polar_array_preview(Point { x: cx, y: cy }, n, total, rot, 3000);
                cr.new_path();
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.7);
                cr.set_line_width(1.5);
                let _ = cr.stroke();
                // เครื่องหมาย + ที่จุดศูนย์กลาง
                let (sx, sy) = cam.world_to_screen(cx, cy);
                cr.new_path();
                cr.move_to(sx - 7.0, sy);
                cr.line_to(sx + 7.0, sy);
                cr.move_to(sx, sy - 7.0);
                cr.line_to(sx, sy + 7.0);
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.95);
                cr.set_line_width(1.5);
                let _ = cr.stroke();
            }
        }

        // --- Path Array Preview ---
        let array_path = imp.btn_array_path.is_active();
        if array_path && imp.current_mode.get() == DrawingMode::Array {
            if let Some(id) = imp.array_path.get() {
                let (n, dist, divide, align) = self.array_path_params();
                // เส้นทางที่เลือก: ไฮไลต์ฟ้า
                if let Some(el) = d.history.iter().find(|e| e.id == id) {
                    cr.new_path();
                    trace_ghost(cr, cam, &el.data);
                    cr.set_source_rgba(0.2, 0.7, 1.0, 0.9);
                    cr.set_line_width(2.5);
                    let _ = cr.stroke();
                }
                let ghosts = d.path_array_preview(id, n, dist, divide, align, 3000);
                cr.new_path();
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.7);
                cr.set_line_width(1.5);
                let _ = cr.stroke();
            }
        }

        // --- Array Preview ---
        if !array_polar && !array_path && (imp.current_mode.get() == DrawingMode::Array || imp.is_cancelling_array.get()) {
            let _pages = imp.pages.borrow();
            let rows = imp.spin_rows.value() as i32;
            let cols = imp.spin_cols.value() as i32;
            let _dx = imp.spin_spacing_x.value();
            let _dy = imp.spin_spacing_y.value();

            let ghosts = d.get_array_preview_grid(rows, cols, 0.0, 0.0);

            for cmd in ghosts {
                match cmd {
                    RenderCommand::Line { x1, y1, x2, y2, .. } => {
                        cr.set_source_rgba(1.0, 0.5, 0.0, 0.4);
                        cr.set_line_width(1.5);
                        cr.move_to(x1, y1);
                        cr.line_to(x2, y2);
                        let _ = cr.stroke();
                    }
                    RenderCommand::Circle { cx, cy, radius, .. } => {
                        cr.set_source_rgba(1.0, 0.5, 0.0, 0.4);
                        cr.set_line_width(1.5);
                        cr.arc(cx, cy, radius, 0.0, 2.0 * std::f64::consts::PI);
                        let _ = cr.stroke();
                    }
                    RenderCommand::Arc { cx, cy, radius, start_angle, end_angle, .. } => {
                        cr.set_source_rgba(1.0, 0.5, 0.0, 0.4);
                        cr.set_line_width(1.5);
                        cr.arc_negative(cx, cy, radius, -start_angle, -end_angle);
                        let _ = cr.stroke();
                    }
                    RenderCommand::Polyline { points, closed, .. } => {
                        cr.set_source_rgba(1.0, 0.5, 0.0, 0.4);
                        cr.set_line_width(1.5);
                        for (i, (x, y)) in points.iter().enumerate() {
                            if i == 0 {
                                cr.move_to(*x, *y);
                            } else {
                                cr.line_to(*x, *y);
                            }
                        }
                        if closed {
                            cr.close_path();
                        }
                        let _ = cr.stroke();
                    }

                    RenderCommand::Fill { loops, .. } => {
                        cr.set_source_rgba(1.0, 0.5, 0.0, 0.4);
                        cr.set_line_width(1.5);
                        for l in &loops {
                            for (i, (x, y)) in l.iter().enumerate() {
                                if i == 0 {
                                    cr.move_to(*x, *y);
                                } else {
                                    cr.line_to(*x, *y);
                                }
                            }
                            cr.close_path();
                        }
                        let _ = cr.stroke();
                    }

                    RenderCommand::Dimension { .. } | RenderCommand::Style { .. } => {} // placeholder
                    RenderCommand::Text { x, y, em_px, rotation, wrap_px, text, halign, valign, .. } => {
                        cr.set_source_rgba(1.0, 0.5, 0.0, 0.4);
                        crate::renderer::draw_text(cr, x, y, em_px, rotation, wrap_px, &text, halign, valign);
                    }
                }
            }
        }

        // --- Arc / Polyline preview ---
        {
            let pending = imp.pending_points.borrow();
            let mode = imp.current_mode.get();
            if !pending.is_empty() && mode == DrawingMode::Spline {
                { let k = crate::theme::ink(); cr.set_source_rgba(k, k, k, 0.5); }
                cr.set_line_width(2.0);
                let mut fit: Vec<Point> = pending.clone();
                fit.push(Point { x: sn_x, y: sn_y });
                let closed_prev = imp.spline_closed.get() && fit.len() >= 3;
                let curve = if closed_prev {
                    spline_through(&fit, true)
                } else {
                    // เส้นเปิด = Spline จริง: ตัวอย่างเดียวกับที่จะวาดเมื่อกด Enter
                    Some(ElementData::Polyline { points: drafting_core::nurbs::spline_polyline(&fit), closed: false })
                };
                if let Some(ElementData::Polyline { points, .. }) = curve {
                    for (i, p) in points.iter().enumerate() {
                        let (px, py) = cam.world_to_screen(p.x, p.y);
                        if i == 0 {
                            cr.move_to(px, py);
                        } else {
                            cr.line_to(px, py);
                        }
                    }
                    if imp.spline_closed.get() && fit.len() >= 3 {
                        cr.close_path();
                    }
                }
                let _ = cr.stroke();
                // จุดที่คลิกแล้ว
                for q in pending.iter() {
                    let (px, py) = cam.world_to_screen(q.x, q.y);
                    cr.rectangle(px - 2.5, py - 2.5, 5.0, 5.0);
                }
                let _ = cr.fill();
            }
            if !pending.is_empty() && (mode == DrawingMode::Arc || mode == DrawingMode::Polyline) {
                { let k = crate::theme::ink(); cr.set_source_rgba(k, k, k, 0.5); }
                cr.set_line_width(2.0);
                let cursor = Point { x: sn_x, y: sn_y };
                let mut pts: Vec<Point> = pending.clone();
                match mode {
                    DrawingMode::Arc if pts.len() == 2 => {
                        if let Some((c, r, s, e)) = arc_from_three_points(pts[0], pts[1], cursor) {
                            let (cx, cy) = cam.world_to_screen(c.x, c.y);
                            cr.arc_negative(cx, cy, r * cam.scale, -s, -e);
                        } else {
                            pts.push(cursor);
                        }
                    }
                    _ => pts.push(cursor),
                }
                if !(mode == DrawingMode::Arc && pts.len() == 2 && pending.len() == 2) {
                    for (i, p) in pts.iter().enumerate() {
                        let (px, py) = cam.world_to_screen(p.x, p.y);
                        if i == 0 {
                            cr.move_to(px, py);
                        } else {
                            cr.line_to(px, py);
                        }
                    }
                }
                let _ = cr.stroke();
            }
        }

        // --- Offset preview ---
        if imp.current_mode.get() == DrawingMode::Offset {
            let anim = *imp.offset_anim.borrow();
            let (src, side, dist) = match anim {
                Some(a) => (
                    Some(a.source),
                    Point { x: a.side.0, y: a.side.1 },
                    a.dist, // ระยะเต็ม ไม่ขยายจาก 0 แล้ว
                ),
                None => {
                    let k = imp.offset_k.get();
                    let e = k * k * (3.0 - 2.0 * k); // smoothstep
                    let s = imp.offset_stable.get().unwrap_or((wx, wy));
                    (
                        imp.offset_source.get(),
                        Point { x: s.0, y: s.1 },
                        (imp.offset_distance.get() * e).max(1e-6),
                    )
                }
            };

            let alpha = if anim.is_some() { 1.0 } else { imp.offset_fade.get() };

            if let Some(id) = src {
                if let Some(data) = d.offset_preview(id, side, dist) {
                    cr.new_path();
                    let c = anim.map_or(0.0, |a| 1.0 - (1.0 - a.t).powi(3)); // 0 → 1 ตอนวาง
                    cr.set_source_rgba(1.0, 0.5 + 0.5 * c, c, 0.8 * alpha + 0.2 * c);
                    cr.set_line_width(1.5);
                    match data {
                        ElementData::Line { start, end } => {
                            let (a, b) = (cam.world_to_screen(start.x, start.y), cam.world_to_screen(end.x, end.y));
                            cr.move_to(a.0, a.1);
                            cr.line_to(b.0, b.1);
                        }
                        ElementData::Circle { center, radius } => {
                            let c = cam.world_to_screen(center.x, center.y);
                            cr.arc(c.0, c.1, radius * cam.scale, 0.0, std::f64::consts::TAU);
                        }
                        ElementData::Arc { center, radius, start_angle, end_angle } => {
                            let c = cam.world_to_screen(center.x, center.y);
                            cr.arc_negative(c.0, c.1, radius * cam.scale, -start_angle, -end_angle);
                        }
                        ElementData::Polyline { points, closed } => {
                            for (i, p) in points.iter().enumerate() {
                                let s = cam.world_to_screen(p.x, p.y);
                                if i == 0 { cr.move_to(s.0, s.1); } else { cr.line_to(s.0, s.1); }
                            }
                            if closed { cr.close_path(); }
                        }
                        _ => {}
                    }
                    let _ = cr.stroke();
                }
            }
        }

        // --- Trim / Extend preview ---
        {
            let mode = imp.current_mode.get();
            if matches!(mode, DrawingMode::Trim | DrawingMode::Extend) {
                let trimming = (mode == DrawingMode::Trim) != imp.shift_down.get();
                let prev = if trimming { d.trim_preview(wx, wy) } else { d.extend_preview(wx, wy) };
                if let Some(data) = prev {
                    cr.new_path();
                    if trimming {
                        cr.set_source_rgba(1.0, 0.25, 0.25, 0.9); // แดง = ส่วนที่จะหาย
                    } else {
                        cr.set_source_rgba(0.3, 1.0, 0.5, 0.9); // เขียว = ส่วนที่จะเพิ่ม
                    }
                    cr.set_line_width(3.0);
                    trace_element(cr, cam, &data);
                    let _ = cr.stroke();
                }
            }
        }

        // --- Mirror flip animation ---
        if let Some(m) = imp.mirror_anim.borrow().as_ref() {
            let ease = m.t * m.t * (3.0 - 2.0 * m.t);
            let mut s = (std::f64::consts::PI * ease).cos(); // +1 → -1
            if s.abs() < 1e-3 {
                s = 1e-3; // เมทริกซ์ห้ามเป็นศูนย์ ไม่งั้น Cairo เข้าสถานะ error
            }
            let (ax, ay) = cam.world_to_screen(m.a.0, m.a.1);
            let (bx, by) = cam.world_to_screen(m.b.0, m.b.1);
            let psi = (by - ay).atan2(bx - ax);
            cr.save().ok();
            cr.new_path();
            cr.translate(ax, ay);
            cr.rotate(psi);
            cr.scale(1.0, s);
            cr.rotate(-psi);
            cr.translate(-ax, -ay);
            if m.boxed {
                if let Some((p0, p1)) = d.selection_bbox() {
                    for (i, (x, y)) in [(p0.x, p0.y), (p1.x, p0.y), (p1.x, p1.y), (p0.x, p1.y)]
                        .iter()
                        .enumerate()
                    {
                        let (sx, sy) = cam.world_to_screen(*x, *y);
                        if i == 0 { cr.move_to(sx, sy); } else { cr.line_to(sx, sy); }
                    }
                    cr.close_path();
                }
            } else {
                for data in d.data_by_ids(&m.ids) {
                    trace_ghost(cr, cam, data);
                }
            }
            cr.restore().ok(); // path อยู่ต่อ แต่เส้นเขียนด้วยเมทริกซ์ปกติ ความหนาไม่เพี้ยน
            cr.set_source_rgba(1.0, 0.5, 0.0, 0.9);
            cr.set_line_width(1.5);
            let _ = cr.stroke();
        }

        // --- Fillet / Chamfer: ไฮไลต์เส้นแรกที่เลือก ---
        if matches!(imp.current_mode.get(), DrawingMode::Fillet | DrawingMode::Chamfer) {
            if let (Some((id1, _)), true) =
                (imp.corner_first.get(), imp.corner_prev.borrow().is_none())
            {
                cr.new_path();
                for data in d.data_by_ids(&[id1]) {
                    trace_ghost(cr, cam, data);
                }
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.95);
                cr.set_line_width(2.5);
                let _ = cr.stroke();
            }
        }

        // --- Fillet / Chamfer: พรีวิวผลลัพธ์ตอนเมาส์อยู่บนเส้นที่สอง ---
        {
            let mode = imp.current_mode.get();
            let mut info: Option<crate::engine::CornerInfo> = None;
            if matches!(mode, DrawingMode::Fillet | DrawingMode::Chamfer) {
                if let Some((id1, (x1, y1))) = imp.corner_first.get() {
                    if let Some(id2) = d.corner_pick(wx, wy).filter(|&i| i != id1) {
                        let ch = mode == DrawingMode::Chamfer;
                        let v = if ch { imp.chamfer_d.get() } else { imp.fillet_r.get() };
                        match d.corner_preview(
                            id1,
                            Point { x: x1, y: y1 },
                            id2,
                            Point { x: wx, y: wy },
                            v,
                            ch,
                        ) {
                            Ok(i) => info = Some(i),
                            // preview ทำทุกเฟรม: ห้ามตั้งข้อความ (จะกลายเป็น toast รัว) แจ้งตอนคลิกจริงแทน
                            Err(_) => {}
                        }
                    }
                }
            }
            let mut slot = imp.corner_prev.borrow_mut();
            match info {
                // เมาส์ออกจากเส้น: คลายกลับเป็นของเดิม (tick เป็นคนทิ้ง slot เมื่อคลายจบ)
                None => {
                    if let Some(p) = slot.as_mut() {
                        if p.dir > 0.0 {
                            p.dir = -1.0;
                            p.last_us = None;
                        }
                    }
                }
                Some(i) => {
                    let key = (
                        i.ids[1],
                        (i.u2.0 * 100.0).round() as i32,
                        (i.u2.1 * 100.0).round() as i32,
                    );
                    match slot.as_mut() {
                        Some(p) if p.key == key => {
                            p.info = i;
                            if p.dir < 0.0 {
                                p.dir = 1.0; // กลับมาเส้นเดิมระหว่างคลาย: ยุบต่อจากตรงนั้น
                                p.last_us = None;
                            }
                        }
                        _ => {
                            *slot = Some(CornerPrev { info: i, key, last_us: None, t: 0.0, dir: 1.0 })
                        }
                    }
                }
            }
            if let Some(p) = slot.as_ref() {
                let e = p.t * p.t * (3.0 - 2.0 * p.t);
                cr.new_path();
                for g in p.info.ghost(e) {
                    trace_ghost(cr, cam, &g);
                }
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.95);
                cr.set_line_width(2.0);
                let _ = cr.stroke();
            }
        }

        // --- Fillet / Chamfer: มุมยุบ ---
        if let Some((info, _, t)) = imp.corner_anim.borrow().as_ref() {
            let fade = (1.0 - t).max(0.0);
            cr.new_path();
            for g in info.ghost(1.0) {
                trace_ghost(cr, cam, &g);
            }
            cr.set_source_rgba(1.0, 0.5, 0.0, 0.9 * fade);
            cr.set_line_width(1.5);
            let _ = cr.stroke();
        }

        // --- Rotate / Scale animation ---
        if let Some(m) = imp.xform_anim.borrow().as_ref() {
            let e = m.t * m.t * (3.0 - 2.0 * m.t);
            let c = Point { x: m.base.0, y: m.base.1 };
            // วัตถุถูกแปลงจริงไปแล้ว: ghost เริ่มที่สภาพเดิม (ย้อนค่า) แล้วเลื่อนมาหาสภาพใหม่
            let ang = if m.rotate { -m.value * (1.0 - e) } else { 0.0 };
            let k = if m.rotate { 1.0 } else { m.value.max(1e-3).powf(-(1.0 - e)) };
            cr.new_path();
            if m.boxed {
                if let Some((p0, p1)) = d.selection_bbox() {
                    let (s, co) = ang.sin_cos();
                    for (i, (x, y)) in [(p0.x, p0.y), (p1.x, p0.y), (p1.x, p1.y), (p0.x, p1.y)]
                        .iter()
                        .enumerate()
                    {
                        let (dx, dy) = (x - c.x, y - c.y);
                        let (wx, wy) = if m.rotate {
                            (c.x + dx * co - dy * s, c.y + dx * s + dy * co)
                        } else {
                            (c.x + dx * k, c.y + dy * k)
                        };
                        let (sx, sy) = cam.world_to_screen(wx, wy);
                        if i == 0 {
                            cr.move_to(sx, sy);
                        } else {
                            cr.line_to(sx, sy);
                        }
                    }
                    cr.close_path();
                }
            } else {
                for data in d.data_by_ids(&m.ids) {
                    let g = if m.rotate { data.rotated(c, ang) } else { data.scaled(c, k) };
                    trace_ghost(cr, cam, &g);
                }
            }
            cr.set_source_rgba(1.0, 0.5, 0.0, 0.9);
            cr.set_line_width(1.5);
            let _ = cr.stroke();
        }

        // --- Dimension (radius / diameter / angular) ghost ---
        {
            let ghost = match imp.current_mode.get() {
                DrawingMode::DimRadius | DrawingMode::DimDiameter => imp.dim_round.get().and_then(|(cx, cy, r)| {
                    crate::engine::radial_dim(
                        imp.current_mode.get() == DrawingMode::DimDiameter,
                        Point { x: cx, y: cy },
                        r,
                        Point { x: sn_x, y: sn_y },
                    )
                }),
                DrawingMode::DimAngular => {
                    let picks = imp.dim_ang.borrow();
                    if picks.len() == 2 {
                        crate::engine::angular_dim(
                            picks[0].0,
                            picks[0].1,
                            picks[1].0,
                            picks[1].1,
                            Point { x: sn_x, y: sn_y },
                        )
                        .ok()
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(g) = ghost {
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.8);
                cr.set_line_width(1.5);
                trace_ghost(cr, cam, &g);
                let _ = cr.stroke();
            }
        }

        // --- Insert ghost ---
        if imp.current_mode.get() == DrawingMode::InsertAt {
            let params = imp.insert_params.borrow().clone();
            if let Some((name, scale, rot)) = params {
                let ghosts = d.insert_preview(&name, Point { x: sn_x, y: sn_y }, scale, rot.to_radians());
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.8);
                cr.set_line_width(1.5);
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                let _ = cr.stroke();
            }
        }

        // --- Mirror ghost ---
        if imp.current_mode.get() == DrawingMode::Mirror {
            if let Some((ax, ay)) = imp.start_pos.get() {
                let ghosts = d.mirror_preview(
                    Point { x: ax, y: ay },
                    Point { x: sn_x, y: sn_y },
                    3000,
                );
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.7);
                cr.set_line_width(1.5);
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                // เลือกเยอะจนไม่มี ghost → แสดงกรอบที่สะท้อนแล้วแทน
                if ghosts.is_empty() {
                    if let Some((p0, p1)) = d.selection_bbox() {
                        let (la, lb) = (Point { x: ax, y: ay }, Point { x: sn_x, y: sn_y });
                        for (i, (x, y)) in [(p0.x, p0.y), (p1.x, p0.y), (p1.x, p1.y), (p0.x, p1.y)]
                            .iter()
                            .enumerate()
                        {
                            let r = crate::engine::reflect_point(Point { x: *x, y: *y }, la, lb);
                            let (sx, sy) = cam.world_to_screen(r.x, r.y);
                            if i == 0 { cr.move_to(sx, sy); } else { cr.line_to(sx, sy); }
                        }
                        cr.close_path();
                    }
                }
                let _ = cr.stroke();
            }
        }

        // --- Stretch ghost ---
        if imp.current_mode.get() == DrawingMode::Stretch {
            if let Some((bx, by)) = imp.start_pos.get() {
                let ghosts = d.stretch_preview(sn_x - bx, sn_y - by, 3000);
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.7);
                cr.set_line_width(1.5);
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                let _ = cr.stroke();
            }
        }

        // --- Move / Copy ghost ---
        if matches!(imp.current_mode.get(), DrawingMode::MoveBase | DrawingMode::CopyBase) {
            if let Some((bx, by)) = imp.start_pos.get() {
                let ghosts = d.displace_preview(sn_x - bx, sn_y - by, 3000);
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.7);
                cr.set_line_width(1.5);
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                let _ = cr.stroke();
            }
        }

        // --- Break: จุดแรก ---
        if imp.current_mode.get() == DrawingMode::Break {
            if let Some((_, (x1, y1))) = imp.corner_first.get() {
                let (px, py) = cam.world_to_screen(x1, y1);
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.95);
                cr.set_line_width(2.0);
                cr.arc(px, py, 5.0, 0.0, std::f64::consts::TAU);
                let _ = cr.stroke();
            }
        }

        // --- Rotate / Scale ghost ---
        if matches!(imp.current_mode.get(), DrawingMode::Rotate | DrawingMode::Scale) {
            if let Some((bx, by)) = imp.start_pos.get() {
                let c = Point { x: bx, y: by };
                let dist = (sn_x - bx).hypot(sn_y - by);
                let ghosts = if imp.current_mode.get() == DrawingMode::Rotate {
                    d.rotate_preview(c, (sn_y - by).atan2(sn_x - bx), 3000)
                } else {
                    d.scale_preview(c, (dist * cam.scale / 100.0).max(1e-3), 3000)
                };
                cr.new_path();
                cr.set_source_rgba(1.0, 0.5, 0.0, 0.7);
                cr.set_line_width(1.5);
                for g in &ghosts {
                    trace_ghost(cr, cam, g);
                }
                // กรอบแทน ghost เมื่อเลือกเยอะจนไม่มี ghost (เหมือน Mirror)
                if ghosts.is_empty() {
                    if let Some((p0, p1)) = d.selection_bbox() {
                        let rotate = imp.current_mode.get() == DrawingMode::Rotate;
                        let (s, co) = (sn_y - by).atan2(sn_x - bx).sin_cos();
                        let k = (dist * cam.scale / 100.0).max(1e-3);
                        for (i, (x, y)) in [(p0.x, p0.y), (p1.x, p0.y), (p1.x, p1.y), (p0.x, p1.y)]
                            .iter()
                            .enumerate()
                        {
                            let (dx, dy) = (x - c.x, y - c.y);
                            let (qx, qy) = if rotate {
                                (c.x + dx * co - dy * s, c.y + dx * s + dy * co)
                            } else {
                                (c.x + dx * k, c.y + dy * k)
                            };
                            let (sx, sy) = cam.world_to_screen(qx, qy);
                            if i == 0 {
                                cr.move_to(sx, sy);
                            } else {
                                cr.line_to(sx, sy);
                            }
                        }
                        cr.close_path();
                    }
                }
                let _ = cr.stroke();
            }
        }

        // --- Grips: จุดจับของวัตถุที่เลือก ---
        if imp.current_mode.get() == DrawingMode::Select {
            let hot = imp.grip_drag.get().or(imp.grip_hover.get());
            cr.set_line_width(1.0);
            for g in d.grips() {
                let (gx, gy) = cam.world_to_screen(g.pos.x, g.pos.y);
                if gx < -8.0 || gy < -8.0 || gx > w + 8.0 || gy > h + 8.0 {
                    continue;
                }
                let is_hot = hot == Some((g.id, g.index));
                let r = if is_hot { 5.0 } else { 4.0 };
                cr.rectangle(gx.round() - r, gy.round() - r, 2.0 * r, 2.0 * r);
                if is_hot {
                    cr.set_source_rgb(1.0, 0.45, 0.0);
                } else {
                    cr.set_source_rgb(0.2, 0.55, 1.0);
                }
                let _ = cr.fill_preserve();
                cr.set_source_rgb(1.0, 1.0, 1.0);
                let _ = cr.stroke();
            }
        }

        // --- Selection Box ---
        if imp.is_dragging.get()
            && matches!(imp.current_mode.get(), DrawingMode::Select | DrawingMode::PrintWindow)
        {
            if let Some((sx0, sy0)) = imp.drag_start.get() {
                let (sx, sy) = imp
                    .drag_world
                    .get()
                    .map(|(a, b)| cam.world_to_screen(a, b))
                    .unwrap_or((sx0, sy0));
                let (mut mx, mut my) = imp.mouse_pos.get();
                if imp.current_mode.get() == DrawingMode::PrintWindow && !imp.zoom_window.get() {
                    (mx, my) = cam.world_to_screen(sn_x, sn_y);
                }
                let is_crossing = mx < sx; // ขวา→ซ้าย

                if is_crossing {
                    cr.set_source_rgba(0.0, 0.9, 0.3, 0.15); // เขียว fill
                } else {
                    cr.set_source_rgba(0.2, 0.6, 1.0, 0.15); // ฟ้า fill
                }
                cr.rectangle(sx, sy, mx - sx, my - sy);
                let _ = cr.fill();

                if is_crossing {
                    cr.set_source_rgba(0.0, 0.9, 0.3, 0.8); // เขียว border
                    // dashed line สำหรับ crossing
                    cr.set_dash(&[8.0, 4.0], 0.0);
                } else {
                    cr.set_source_rgba(0.2, 0.6, 1.0, 0.8); // ฟ้า border
                    cr.set_dash(&[], 0.0); // solid line
                }
                cr.set_line_width(1.0);
                cr.rectangle(sx, sy, mx - sx, my - sy);
                let _ = cr.stroke();
                cr.set_dash(&[], 0.0); // reset dash
            }
        }

        // Crosshair: เส้นสั้น (CURSORSIZE %) + pickbox ในโหมดที่เลือกวัตถุ
        {
            let (cx, cy) = cam.world_to_screen(sn_x, sn_y);
            let (cx, cy) = (cx.round() + 0.5, cy.round() + 0.5);
            let pct = imp.cursor_size.get();
            let half = if pct >= 100.0 { w.max(h) } else { w.min(h) * pct / 100.0 };
            cr.set_source_rgb(1.0, 0.0, 0.0);
            cr.set_line_width(1.0);
            cr.move_to((cx - half).max(0.0), cy);
            cr.line_to((cx + half).min(w), cy);
            cr.move_to(cx, (cy - half).max(0.0));
            cr.line_to(cx, (cy + half).min(h));
            let _ = cr.stroke();

            if matches!(
                imp.current_mode.get(),
                DrawingMode::Select
                    | DrawingMode::Move
                    | DrawingMode::Trim
                    | DrawingMode::Extend
                    | DrawingMode::Break
            ) {
                const PICK: f64 = 5.0; // ครึ่งหนึ่งของด้าน (px)
                cr.rectangle(cx - PICK, cy - PICK, 2.0 * PICK, 2.0 * PICK);
                let _ = cr.stroke();
            }
        }

        // Object snap marker
        if let Some(kind) = snap_kind {
            let (mx, my) = cam.world_to_screen(sn_x, sn_y);
            let r = 6.0;
            cr.set_source_rgb(0.0, 1.0, 0.4);
            cr.set_line_width(2.0);
            cr.new_path();
            match kind {
                SnapKind::Endpoint => cr.rectangle(mx - r, my - r, 2.0 * r, 2.0 * r),
                SnapKind::Midpoint => {
                    cr.move_to(mx, my - r);
                    cr.line_to(mx + r, my + r);
                    cr.line_to(mx - r, my + r);
                    cr.close_path();
                }
                SnapKind::Center => {
                    cr.new_sub_path();
                    cr.arc(mx, my, r, 0.0, 2.0 * std::f64::consts::PI);
                }
                SnapKind::Quadrant => {
                    cr.move_to(mx, my - r);
                    cr.line_to(mx + r, my);
                    cr.line_to(mx, my + r);
                    cr.line_to(mx - r, my);
                    cr.close_path();
                }
                SnapKind::Intersection => {
                    cr.move_to(mx - r, my - r);
                    cr.line_to(mx + r, my + r);
                    cr.move_to(mx + r, my - r);
                    cr.line_to(mx - r, my + r);
                }
                SnapKind::Perpendicular => {
                    cr.move_to(mx - r, my - r);
                    cr.line_to(mx - r, my + r);
                    cr.line_to(mx + r, my + r);
                    cr.rectangle(mx - r, my + r - 5.0, 5.0, 5.0);
                }
                SnapKind::Tangent => {
                    cr.new_sub_path();
                    cr.arc(mx, my + 2.0, r - 1.5, 0.0, 2.0 * std::f64::consts::PI);
                    cr.move_to(mx - r, my - r + 1.0);
                    cr.line_to(mx + r, my - r + 1.0);
                }
                SnapKind::Nearest => {
                    cr.move_to(mx - r, my - r);
                    cr.line_to(mx + r, my - r);
                    cr.line_to(mx - r, my + r);
                    cr.line_to(mx + r, my + r);
                    cr.close_path();
                }
            }
            let _ = cr.stroke();
        }

        // OSD
        let mode_text = match imp.current_mode.get() {
            DrawingMode::Line => "LINE",
            DrawingMode::Circle => "CIRCLE",
            DrawingMode::Select => "SELECT",
            DrawingMode::Array => "ARRAY (LINEAR)",
            DrawingMode::Move => "MOVE",
            DrawingMode::Dimension => "DIM (LINEAR)",
            DrawingMode::Arc => "ARC (3-POINT)",
            DrawingMode::Polyline => "POLYLINE",
            DrawingMode::Offset => "OFFSET",
            DrawingMode::Trim => "TRIM",
            DrawingMode::Extend => "EXTEND",
            DrawingMode::Mirror => "MIRROR",
            DrawingMode::Rotate => "ROTATE",
            DrawingMode::Scale => "SCALE",
            DrawingMode::Fillet => "FILLET",
            DrawingMode::Chamfer => "CHAMFER",
            DrawingMode::Hatch => "HATCH",
            DrawingMode::Text => "TEXT",
            DrawingMode::Rectangle => "RECTANGLE",
            DrawingMode::Ellipse => "ELLIPSE",
            DrawingMode::Polygon => "POLYGON",
            DrawingMode::PlacePoint => "POINT",
            DrawingMode::Spline => "SPLINE",
            DrawingMode::Break => "BREAK",
            DrawingMode::Stretch => "STRETCH",
            DrawingMode::Distance => "DISTANCE",
            DrawingMode::Area => "AREA",
            DrawingMode::MoveBase => "MOVE",
            DrawingMode::CopyBase => "COPY",
            DrawingMode::BlockBase => "BLOCK",
            DrawingMode::InsertAt => "INSERT",
            DrawingMode::MatchProp => "MATCH",
            DrawingMode::DimRadius => "DIM RADIUS",
            DrawingMode::DimDiameter => "DIM DIAMETER",
            DrawingMode::DimAngular => "DIM ANGULAR",
            DrawingMode::PrintWindow => {
                if imp.zoom_window.get() { "ZOOM WINDOW" } else { "PRINT WINDOW" }
            }
        };

        // ข้อความที่ตั้งไว้ใน offset_msg ถูกยกไปแสดงเป็น toast แทน (ครั้งเดียว)
        let pending_toast = std::mem::take(&mut *imp.offset_msg.borrow_mut());
        if !pending_toast.is_empty() {
            glib::idle_add_local_once(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move || obj.toast(&pending_toast)
            ));
        }

        let offset_hint = if imp.zoom_prompt.get() {
            "  ZOOM: E extents | A all | W window | P previous | Esc cancel  (type: z 2x)".to_string()
        } else if imp.current_mode.get() == DrawingMode::Hatch {
            let msg = imp.offset_msg.borrow();
            if msg.is_empty() {
                "  click inside a closed area".to_string()
            } else {
                format!("  click inside a closed area | {}", msg)
            }
        } else if matches!(imp.current_mode.get(), DrawingMode::Rectangle | DrawingMode::Ellipse) {
            if imp.start_pos.get().is_none() {
                "  click first corner".to_string()
            } else {
                "  click opposite corner".to_string()
            }
        } else if imp.current_mode.get() == DrawingMode::PlacePoint {
            "  click to place a point (Esc to finish)".to_string()
        } else if imp.current_mode.get() == DrawingMode::Spline {
            let msg = imp.offset_msg.borrow();
            let base = if imp.pending_points.borrow().is_empty() {
                "  click the first point".to_string()
            } else if imp.spline_closed.get() {
                "  click the next point, click the first point or press Enter to close".to_string()
            } else {
                "  click the next point, Enter to finish".to_string()
            };
            if msg.is_empty() { base } else { format!("{base} | {msg}") }
        } else if imp.current_mode.get() == DrawingMode::Polygon {
            let (n, circ) = imp.polygon_cfg.get();
            let n = if n < 3 { 6 } else { n };
            let kind = if circ { "circumscribed" } else { "inscribed" };
            if imp.start_pos.get().is_none() {
                format!("  click the centre ({n} sides, {kind}; type: pol N, c or i)")
            } else if circ {
                "  click the middle of one side".to_string()
            } else {
                "  click a corner".to_string()
            }
        } else if imp.current_mode.get() == DrawingMode::Break {
            let step = if imp.corner_first.get().is_none() {
                "click the object at the first break point"
            } else {
                "click the second break point"
            };
            let msg = imp.offset_msg.borrow();
            if msg.is_empty() { format!("  {}", step) } else { format!("  {} | {}", step, msg) }
        } else if imp.current_mode.get() == DrawingMode::Stretch {
            let step = if imp.start_pos.get().is_none() {
                "click base point"
            } else {
                "click new point"
            };
            let msg = imp.offset_msg.borrow();
            if msg.is_empty() { format!("  {}", step) } else { format!("  {} | {}", step, msg) }
        } else if imp.current_mode.get() == DrawingMode::PrintWindow {
            if imp.zoom_window.get() {
                "  drag a window to zoom into | Esc: cancel".to_string()
            } else {
                "  drag a window around the area to print | Esc: cancel".to_string()
            }
        } else if imp.current_mode.get() == DrawingMode::Text {
            "  click where the text goes".to_string()
        } else if imp.current_mode.get() == DrawingMode::Distance {
            if imp.start_pos.get().is_none() {
                "  click first point".to_string()
            } else {
                "  click second point".to_string()
            }
        } else if matches!(imp.current_mode.get(), DrawingMode::DimRadius | DrawingMode::DimDiameter) {
            if imp.dim_round.get().is_none() {
                "  click a circle or an arc".to_string()
            } else {
                "  click where the text goes | Esc: finish".to_string()
            }
        } else if imp.current_mode.get() == DrawingMode::DimAngular {
            match imp.dim_ang.borrow().len() {
                0 => "  click the first line".to_string(),
                1 => "  click the second line".to_string(),
                _ => "  click the arc position | Esc: finish".to_string(),
            }
        } else if imp.current_mode.get() == DrawingMode::MatchProp {
            if imp.match_sample.borrow().is_none() {
                "  click the object to copy properties from".to_string()
            } else {
                "  click objects to change | Esc: finish".to_string()
            }
        } else if imp.current_mode.get() == DrawingMode::BlockBase {
            "  click the base point".to_string()
        } else if imp.current_mode.get() == DrawingMode::InsertAt {
            "  click insertion point | Esc: finish".to_string()
        } else if imp.current_mode.get() == DrawingMode::Area {
            "  click inside a closed object (circle, closed polyline, hatch)".to_string()
        } else if matches!(imp.current_mode.get(), DrawingMode::MoveBase | DrawingMode::CopyBase) {
            if imp.start_pos.get().is_none() {
                "  click base point".to_string()
            } else if imp.current_mode.get() == DrawingMode::CopyBase {
                "  click second point, or type distance / dx,dy + Enter | Esc: finish".to_string()
            } else {
                "  click second point, or type distance / dx,dy + Enter".to_string()
            }
        } else if imp.current_mode.get() == DrawingMode::Mirror {
            if imp.start_pos.get().is_none() {
                "  click first point of mirror line".to_string()
            } else {
                "  click second point | Shift: delete originals".to_string()
            }
        } else if matches!(imp.current_mode.get(), DrawingMode::Fillet | DrawingMode::Chamfer) {
            let ch = imp.current_mode.get() == DrawingMode::Chamfer;
            let val = if ch { imp.chamfer_d.get() } else { imp.fillet_r.get() };
            let step = if imp.corner_first.get().is_none() {
                "click first line"
            } else {
                "click second line"
            };
            let msg = imp.offset_msg.borrow();
            let base = format!(
                "  {} | {} = {} (type a value)",
                step,
                if ch { "distance" } else { "radius" },
                val
            );
            if msg.is_empty() { base } else { format!("{} | {}", base, msg) }
        } else if matches!(imp.current_mode.get(), DrawingMode::Rotate | DrawingMode::Scale) {
            if imp.start_pos.get().is_none() {
                "  click base point".to_string()
            } else if imp.current_mode.get() == DrawingMode::Rotate {
                {
                let (bx, by) = imp.start_pos.get().unwrap_or((0.0, 0.0));
                let deg = (sn_y - by).atan2(sn_x - bx).to_degrees().rem_euclid(360.0);
                format!("  angle {:.1}° | click or type degrees + Enter | Shift: copy", deg)
            }
            } else {
                {
                let (bx, by) = imp.start_pos.get().unwrap_or((0.0, 0.0));
                let k = (sn_x - bx).hypot(sn_y - by) * scale / 100.0;
                format!("  scale x{:.3} | click (100 px = x1) or type factor + Enter | Shift: copy", k)
            }
            }
        } else if imp.current_mode.get() == DrawingMode::Offset {
            let dist = imp.offset_distance.get();
            let msg = imp.offset_msg.borrow();
            let step = if dist <= 0.0 {
                "type distance + Enter".to_string()
            } else if imp.offset_source.get().is_none() {
                format!("d={} | pick object", dist)
            } else {
                format!("d={} | click side", dist)
            };
            if msg.is_empty() { format!("  {}", step) } else { format!("  {} | {}", step, msg) }
        } else if matches!(imp.current_mode.get(), DrawingMode::Trim | DrawingMode::Extend) {
            let msg = imp.offset_msg.borrow();
            let trimming = (imp.current_mode.get() == DrawingMode::Trim) != imp.shift_down.get();
            let step = if trimming {
                "click the part to remove | Shift: extend"
            } else {
                "click near the end to extend | Shift: trim"
            };
            if msg.is_empty() { format!("  {}", step) } else { format!("  {} | {}", step, msg) }
        } else if !imp.offset_msg.borrow().is_empty() {
            format!("  {}", imp.offset_msg.borrow())
        } else {
            String::new()
        };

        let txt = format!(
            "MODE: [{}]  LAYER: {}  X: {:.2} Y: {:.2} {}{}{}",
            mode_text,
            d.layers[d.current_layer].name,
            sn_x,
            sn_y,
            format!(
                "{}{}",
                if imp.snap_enabled.get() { "[SNAP]" } else { "" },
                if imp.ortho.get() { "[ORTHO]" } else { "" }
            ),
            snap_kind.map(|k| format!(" [{}]", k.label())).unwrap_or_default(),
            offset_hint,
        );

        let layout = gtk::pango::Layout::new(&page.child().pango_context());
        layout.set_text(&txt);
        let font_desc = gtk::pango::FontDescription::from_string("Monospace 11");
        layout.set_font_description(Some(&font_desc));

        let padding = 10.0;

        if crate::theme::is_light() {
            cr.set_source_rgb(0.0, 0.25, 0.6);
        } else {
            cr.set_source_rgb(1.0, 1.0, 0.0);
        }
        cr.move_to(250.0 + padding, 15.0 + padding);
        let _ = pangocairo::functions::show_layout(cr, &layout);
    }
}

pub(super) fn scene_margin(w: f64, h: f64) -> (f64, f64) {
    ((w * SCENE_MARGIN).round(), (h * SCENE_MARGIN).round())
}

pub(super) const SCENE_MARGIN: f64 = 0.25;

pub(super) type SceneKey = (i32, i32, u64, u64, u64);

#[derive(Debug)]
pub(super) struct SceneCache {
    key: SceneKey,
    rev: u64,
    world_tl: (f64, f64),
    world_br: (f64, f64),
    cmds: Vec<RenderCommand>,
    surface: gtk::cairo::ImageSurface,
}

#[derive(Debug, Default)]
pub(super) struct SceneState {
    cache: Option<SceneCache>,
    pending: bool,
    last_cost: std::time::Duration,
    want: Option<(SceneKey, std::time::Instant)>,
}

pub(super) struct SceneJob {
    w: f64,
    h: f64,
    sx: f64,
    sy: f64,
    key: SceneKey,
    rev: u64,
    light: bool,
    tl: (f64, f64),
    br: (f64, f64),
    commands: Vec<RenderCommand>,
}

pub(super) struct SceneDone {
    key: SceneKey,
    rev: u64,
    tl: (f64, f64),
    br: (f64, f64),
    commands: Vec<RenderCommand>,
    data: Vec<u8>,
    wpx: i32,
    hpx: i32,
    stride: i32,
    sx: f64,
    sy: f64,
}

pub(super) fn cam_moving(c: &crate::engine::Camera) -> bool {
    (c.scale / c.target_scale).ln().abs() > 0.00001
        || (c.target_offset.0 - c.offset.0).abs() > 0.01
        || (c.target_offset.1 - c.offset.1).abs() > 0.01
}

pub(super) fn render_scene_job(job: SceneJob) -> Option<SceneDone> {
    use gtk::cairo::{Context, Format, ImageSurface};
    let (mx, my) = scene_margin(job.w, job.h);
    let (ew, eh) = (job.w + 2.0 * mx, job.h + 2.0 * my);
    let (wpx, hpx) = ((ew * job.sx).ceil() as i32, (eh * job.sy).ceil() as i32);
    let mut surface = ImageSurface::create(Format::ARgb32, wpx, hpx).ok()?;
    surface.set_device_scale(job.sx, job.sy);
    {
        let sc = Context::new(&surface).ok()?;
        sc.translate(mx, my);
        paint_scene(&sc, job.commands.clone(), job.light);
    }
    surface.flush();
    let stride = surface.stride();
    let data = surface.data().ok()?.to_vec();
    Some(SceneDone {
        key: job.key,
        rev: job.rev,
        tl: job.tl,
        br: job.br,
        commands: job.commands,
        data,
        wpx,
        hpx,
        stride,
        sx: job.sx,
        sy: job.sy,
    })
}

pub(super) fn install_scene(state: &mut SceneState, done: SceneDone) {
    use gtk::cairo::{Format, ImageSurface};
    if let Ok(surface) =
        ImageSurface::create_for_data(done.data, Format::ARgb32, done.wpx, done.hpx, done.stride)
    {
        surface.set_device_scale(done.sx, done.sy);
        state.cache = Some(SceneCache {
            key: done.key,
            rev: done.rev,
            world_tl: done.tl,
            world_br: done.br,
            cmds: done.commands,
            surface,
        });
    }
}

pub(super) fn spawn_scene_build(
    state: &std::rc::Rc<RefCell<SceneState>>,
    area: gtk::Widget,
    job: SceneJob,
) {
    state.borrow_mut().pending = true;
    let state = state.clone();
    glib::spawn_future_local(async move {
        let t0 = std::time::Instant::now();
        let res = gio::spawn_blocking(move || render_scene_job(job)).await;
        {
            let mut st = state.borrow_mut();
            st.pending = false;
            if let Ok(Some(done)) = res {
                install_scene(&mut st, done);
                st.last_cost = t0.elapsed();
            }
        }
        area.queue_draw();
    });
}

pub(super) fn paint_grid(cr: &gtk::cairo::Context, cam: &crate::engine::Camera, w: f64, h: f64) {
    let scale = cam.scale;

    let bg = if crate::theme::is_light() { 0.96 } else { 0.1 };
    cr.set_source_rgb(bg, bg, bg);
    let _ = cr.paint();

    let grid_base = 100.0;
    let lod_raw = scale.log10();
    let lod = lod_raw.floor();
    let fraction = lod_raw - lod;
    let step_major = grid_base / 10.0f64.powf(lod);
    let step_minor = step_major / 10.0;
    let step_giant = step_major * 10.0;

    let draw_grid_line = |s: f64, alpha: f64, lw: f64| {
        if alpha <= 0.02 || s * scale < 8.0 {
            return;
        }
        cr.set_source_rgba(0.5, 0.5, 0.5, alpha);
        cr.set_line_width(lw);

        let (w_min_x, w_max_y) = cam.screen_to_world(0.0, 0.0);
        let (w_max_x, w_min_y) = cam.screen_to_world(w, h);

        let mut x_cursor = (w_min_x / s).floor() * s;
        while x_cursor <= w_max_x {
            let (sx, _) = cam.world_to_screen(x_cursor, 0.0);
            cr.move_to(sx, 0.0);
            cr.line_to(sx, h);
            x_cursor += s;
        }
        let mut y_cursor = (w_min_y / s).floor() * s;
        while y_cursor <= w_max_y {
            let (_, sy) = cam.world_to_screen(0.0, y_cursor);
            cr.move_to(0.0, sy);
            cr.line_to(w, sy);
            y_cursor += s;
        }
        let _ = cr.stroke();
    };

    draw_grid_line(step_giant, (1.0 - fraction) * 0.15, 1.0);
    draw_grid_line(step_major, 0.35, 0.8);
    draw_grid_line(step_minor, fraction * 0.15, 0.75);
}

/// เฉพาะวัตถุ วาดลง surface โปร่งใสที่แคชไว้
pub(super) fn paint_scene(cr: &gtk::cairo::Context, commands: Vec<RenderCommand>, light: bool) {
    cr.set_source_rgb(1.0, 1.0, 1.0);
    cr.set_line_width(2.0);
    CairoRenderer::new(cr).with_light(light).draw_commands(commands);
}

pub(super) fn trace_element(cr: &gtk::cairo::Context, cam: &crate::engine::Camera, data: &ElementData) {
    match data {
        ElementData::Line { start, end } => {
            let (a, b) = (cam.world_to_screen(start.x, start.y), cam.world_to_screen(end.x, end.y));
            cr.move_to(a.0, a.1);
            cr.line_to(b.0, b.1);
        }
        ElementData::Circle { center, radius } => {
            let c = cam.world_to_screen(center.x, center.y);
            cr.arc(c.0, c.1, radius * cam.scale, 0.0, std::f64::consts::TAU);
        }
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            let c = cam.world_to_screen(center.x, center.y);
            cr.arc_negative(c.0, c.1, radius * cam.scale, -start_angle, -end_angle);
        }

        ElementData::Polyline { points, closed } => {
            let mut it = points.iter();
            if let Some(p0) = it.next() {
                let (x, y) = cam.world_to_screen(p0.x, p0.y);
                cr.move_to(x, y);
                for p in it {
                    let (x, y) = cam.world_to_screen(p.x, p.y);
                    cr.line_to(x, y);
                }
                if *closed {
                    cr.close_path();
                }
            }
        }

        ElementData::Spline { fit } => {
            for (i, p) in drafting_core::nurbs::spline_polyline(fit).iter().enumerate() {
                let (x, y) = cam.world_to_screen(p.x, p.y);
                if i == 0 {
                    cr.move_to(x, y);
                } else {
                    cr.line_to(x, y);
                }
            }
        }

        // Dimension รัศมี/เส้นผ่านศูนย์กลาง/มุม: เส้นกับส่วนโค้ง (ข้อความวาดโดย renderer)
        ElementData::Dim2 { kind, p } => {
            for prim in crate::engine::dim2_prims(*kind, p, &crate::engine::DimStyle::default()) {
                match prim {
                    crate::engine::DimPrim::Line(a, b) => {
                        let (sa, sb) = (cam.world_to_screen(a.x, a.y), cam.world_to_screen(b.x, b.y));
                        cr.new_sub_path();
                        cr.move_to(sa.0, sa.1);
                        cr.line_to(sb.0, sb.1);
                    }
                    crate::engine::DimPrim::Arc { center, radius, start, end } => {
                        let c = cam.world_to_screen(center.x, center.y);
                        cr.new_sub_path();
                        cr.arc_negative(c.0, c.1, radius * cam.scale, -start, -end);
                    }
                    crate::engine::DimPrim::Poly { pts, filled } => {
                        cr.new_sub_path();
                        for (i, q) in pts.iter().enumerate() {
                            let (x, y) = cam.world_to_screen(q.x, q.y);
                            if i == 0 {
                                cr.move_to(x, y);
                            } else {
                                cr.line_to(x, y);
                            }
                        }
                        if filled {
                            cr.close_path();
                        }
                    }
                    crate::engine::DimPrim::Text { .. } => {}
                }
            }
        }

        // บล็อก: วาดวัตถุข้างในทีละชิ้น (leaves ไม่มี Insert จึงไม่วนซ้ำ)
        ElementData::Insert { .. } => {
            for leaf in data.leaves() {
                trace_ghost(cr, cam, &leaf);
            }
        }

        _ => {}
    }
}

/// วาดภาพเงา (ทุกชนิดวัตถุ) ลง path ปัจจุบัน
pub(super) fn trace_ghost(cr: &gtk::cairo::Context, cam: &crate::engine::Camera, data: &ElementData) {
    // ไม่ให้ arc()/circle ต่อเส้นจากจุดปลายของวัตถุก่อนหน้า
    cr.new_sub_path();
    match data {
        ElementData::Dimension { start, end, offset } => {
            if let Some(g) = linear_dimension_geometry(*start, *end, *offset) {
                for (a, b) in [(g.start, g.dim_from), (g.end, g.dim_to), (g.dim_from, g.dim_to)] {
                    let (ax, ay) = cam.world_to_screen(a.x, a.y);
                    let (bx, by) = cam.world_to_screen(b.x, b.y);
                    cr.move_to(ax, ay);
                    cr.line_to(bx, by);
                }
            }
        }
        ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } => {
            for l in loops {
                for (i, p) in l.iter().enumerate() {
                    let (x, y) = cam.world_to_screen(p.x, p.y);
                    if i == 0 {
                        cr.move_to(x, y);
                    } else {
                        cr.line_to(x, y);
                    }
                }
                cr.close_path();
            }
        }
        ElementData::Text { pos, .. } | ElementData::Point { pos } => {
            let (x, y) = cam.world_to_screen(pos.x, pos.y);
            cr.move_to(x - 4.0, y);
            cr.line_to(x + 4.0, y);
            cr.move_to(x, y - 4.0);
            cr.line_to(x, y + 4.0);
        }
        other => trace_element(cr, cam, other),
    }
}
