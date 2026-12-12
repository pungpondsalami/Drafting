//! ไดอะล็อกข้อความและ hatch, แก้ไขวัตถุด้วยดับเบิลคลิก
use super::*;

impl DraftingWindow {
    /// ค่าจากแผง Hatch: (รูปแบบ, solid?)  ตัวเลือก 0 = Lines, 1 = Cross, 2 = Solid
    pub(super) fn hatch_ui_spec(&self) -> (HatchSpec, bool) {
        let imp = self.imp();
        imp.spin_hatch_angle.update();
        imp.spin_hatch_spacing.update();
        let sel = imp.dd_hatch_pattern.selected();
        let kind = if sel == 1 { HatchKind::Cross } else { HatchKind::Lines };
        let spec = HatchSpec {
            kind,
            angle: imp.spin_hatch_angle.value().to_radians(),
            spacing: imp.spin_hatch_spacing.value(),
        };
        (spec, sel == 2)
    }

    /// กล่องพิมพ์ข้อความ (หลายบรรทัด) + ความสูง + มุมหมุน (องศา); init = (ข้อความ, สูง, มุม°)
    pub(super) fn show_text_dialog(
        &self,
        heading: &str,
        init: (String, f64, f64),
        on_ok: impl Fn(String, f64, f64) + 'static,
    ) {
        let imp = self.imp();
        let dialog = adw::AlertDialog::new(Some(heading), None);
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_OK")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_close_response("cancel");

        let tv = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .accepts_tab(false)
            .left_margin(8)
            .right_margin(8)
            .top_margin(6)
            .bottom_margin(6)
            .build();
        tv.buffer().set_text(&init.0);
        let sw = gtk::ScrolledWindow::builder()
            .min_content_height(110)
            .min_content_width(380)
            .has_frame(true)
            .child(&tv)
            .build();

        let height = gtk::SpinButton::with_range(0.001, 100000.0, 1.0);
        height.set_digits(3);
        height.set_value(init.1);
        let rot = gtk::SpinButton::with_range(-360.0, 360.0, 5.0);
        rot.set_digits(1);
        rot.set_value(init.2);

        let lbl = |s: &str| gtk::Label::builder().label(s).xalign(0.0).build();
        let row = gtk::Box::builder().spacing(10).build();
        row.append(&lbl("Height"));
        row.append(&height);
        row.append(&lbl("Rotation (°)"));
        row.append(&rot);
        let bx = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(10)
            .build();
        bx.append(&sw);
        bx.append(&row);
        dialog.set_extra_child(Some(&bx));

        imp.is_dialog_open.set(true);
        dialog.connect_closed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| {
                obj.imp().is_dialog_open.set(false);
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));
        dialog.connect_response(
            None,
            glib::clone!(
                #[strong]
                tv,
                #[strong]
                height,
                #[strong]
                rot,
                move |_, response| {
                    if response != "ok" {
                        return;
                    }
                    height.update();
                    rot.update();
                    let buf = tv.buffer();
                    let text = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
                    let text = text.trim_end().to_string();
                    if text.trim().is_empty() {
                        return;
                    }
                    on_ok(text, height.value(), rot.value());
                }
            ),
        );
        dialog.present(Some(self));
        glib::idle_add_local_once(move || {
            tv.grab_focus();
        });
    }

    /// กล่องแก้ hatch ที่มีอยู่: รูปแบบ มุม ระยะห่าง
    pub(super) fn show_hatch_dialog(&self, init: HatchSpec, on_ok: impl Fn(HatchSpec) + 'static) {
        let imp = self.imp();
        let dialog = adw::AlertDialog::new(Some("Edit hatch"), None);
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_OK")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("cancel");

        let dd = gtk::DropDown::new(
            Some(gtk::StringList::new(&["Lines", "Cross"])),
            gtk::Expression::NONE,
        );
        dd.set_selected(if init.kind == HatchKind::Cross { 1 } else { 0 });
        let mut deg = init.angle.to_degrees() % 360.0;
        if deg > 180.0 {
            deg -= 360.0;
        }
        if deg <= -180.0 {
            deg += 360.0;
        }
        let ang = gtk::SpinButton::with_range(-360.0, 360.0, 5.0);
        ang.set_digits(1);
        ang.set_value(deg);
        let sp = gtk::SpinButton::with_range(0.001, 100000.0, 1.0);
        sp.set_digits(3);
        sp.set_value(init.spacing);

        let lbl = |s: &str| gtk::Label::builder().label(s).xalign(0.0).build();
        let grid = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(8)
            .halign(gtk::Align::Center)
            .build();
        grid.attach(&lbl("Pattern"), 0, 0, 1, 1);
        grid.attach(&dd, 1, 0, 1, 1);
        grid.attach(&lbl("Angle (°)"), 0, 1, 1, 1);
        grid.attach(&ang, 1, 1, 1, 1);
        grid.attach(&lbl("Spacing"), 0, 2, 1, 1);
        grid.attach(&sp, 1, 2, 1, 1);
        dialog.set_extra_child(Some(&grid));

        imp.is_dialog_open.set(true);
        dialog.connect_closed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| {
                obj.imp().is_dialog_open.set(false);
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));
        dialog.connect_response(
            None,
            glib::clone!(
                #[strong]
                dd,
                #[strong]
                ang,
                #[strong]
                sp,
                move |_, response| {
                    if response != "ok" {
                        return;
                    }
                    ang.update();
                    sp.update();
                    on_ok(HatchSpec {
                        kind: if dd.selected() == 1 { HatchKind::Cross } else { HatchKind::Lines },
                        angle: ang.value().to_radians(),
                        spacing: sp.value(),
                    });
                }
            ),
        );
        dialog.present(Some(self));
    }

    /// คลิกวางข้อความ: เปิดกล่องพิมพ์ แล้วสร้างข้อความที่จุดนั้น
    pub(super) fn prompt_new_text(&self, at: Point, scale: f64) {
        let imp = self.imp();
        let h0 = if imp.text_height.get() > 0.0 {
            imp.text_height.get()
        } else {
            nice_number(16.0 / scale) // ราว 16 px บนจอตอนนี้
        };
        self.show_text_dialog(
            "Add text",
            (String::new(), h0, 0.0),
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |text: String, h: f64, rot: f64| {
                    obj.imp().text_height.set(h);
                    obj.with_engine(|d| d.add_text(at, text, h, rot.to_radians()));
                    obj.cancel_action(false);
                }
            ),
        );
    }

    /// ดับเบิลคลิกที่ Text / Hatch → เปิดกล่องแก้ไข
    pub(super) fn edit_at(&self, page: &adw::TabPage, x: f64, y: f64) {
        let imp = self.imp();
        let mode = imp.current_mode.get();
        if !matches!(mode, DrawingMode::Select | DrawingMode::Move) || imp.is_dialog_open.get() {
            return;
        }
        let target = {
            let pages = imp.pages.borrow();
            let Some(d_ref) = pages.get(page) else { return };
            let mut d = d_ref.borrow_mut();
            let (wx, wy) = d.camera.screen_to_world(x, y);
            let t = d.edit_target(wx, wy);
            // คลิกที่ 2 เริ่มการย้ายไปแล้ว (checkpoint ไว้) แต่ยังไม่ขยับ → ยกเลิกการย้ายนั้น
            if t.is_some() && mode == DrawingMode::Move && imp.move_applied.get() == (0.0, 0.0) {
                d.discard_last_checkpoint();
            }
            t
        };
        let Some((id, data)) = target else { return };
        imp.current_mode.set(DrawingMode::Select);
        imp.move_base.set(None);
        imp.drag_start.set(None);
        imp.is_dragging.set(false);
        match data {
            ElementData::Text { text, height, rotation, .. } => {
                self.show_text_dialog(
                    "Edit text",
                    (text, height, rotation.to_degrees()),
                    glib::clone!(
                        #[weak(rename_to = obj)]
                        self,
                        move |t: String, h: f64, r: f64| {
                            obj.imp().text_height.set(h);
                            obj.with_engine(|d| d.set_text(id, t, h, r.to_radians()));
                        }
                    ),
                );
            }
            ElementData::Hatch { spec, .. } => {
                self.show_hatch_dialog(
                    spec,
                    glib::clone!(
                        #[weak(rename_to = obj)]
                        self,
                        move |s: HatchSpec| {
                            obj.with_engine(|d| d.set_hatch_spec(id, s));
                        }
                    ),
                );
            }
            _ => {}
        }
    }

    // ---------------- Autosave / Recovery ----------------
}
