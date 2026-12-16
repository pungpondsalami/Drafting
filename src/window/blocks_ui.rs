//! Block (B) / Insert (I): กล่องโต้ตอบเลือกชื่อ/ค่า แล้วไปโหมดคลิกจุด
use super::*;

impl DraftingWindow {
    fn blocks_dialog_closed(&self, dialog: &adw::AlertDialog) {
        self.imp().is_dialog_open.set(true);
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
    }

    /// B: ตั้งชื่อบล็อกจากวัตถุที่เลือก แล้วคลิกจุดฐาน
    pub(super) fn cmd_block(&self) {
        let imp = self.imp();
        if imp.is_dialog_open.get() {
            return;
        }
        let any = self
            .with_engine(|d| d.history.iter().any(|e| e.is_selected))
            .unwrap_or(false);
        if !any {
            self.toast("Select objects first, then BLOCK (B)");
            return;
        }
        let dialog = adw::AlertDialog::new(Some("Create block"), Some("Name the block, then click its base point."));
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_OK")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("cancel");
        let entry = gtk::Entry::builder()
            .placeholder_text("Block name")
            .activates_default(true)
            .width_chars(28)
            .build();
        dialog.set_extra_child(Some(&entry));
        self.blocks_dialog_closed(&dialog);
        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[strong]
                entry,
                move |_, response| {
                    if response != "ok" {
                        return;
                    }
                    let name = match crate::engine::Engine::check_block_name(&entry.text()) {
                        Ok(n) => n,
                        Err(e) => {
                            obj.toast(&e);
                            return;
                        }
                    };
                    if obj.with_engine(|d| d.block_def(&name).is_some()).unwrap_or(false) {
                        obj.toast(&format!("Block \"{}\" already exists", name));
                        return;
                    }
                    *obj.imp().block_name.borrow_mut() = name;
                    obj.set_tool(DrawingMode::BlockBase);
                }
            ),
        );
        dialog.present(Some(self));
        glib::idle_add_local_once(move || {
            entry.grab_focus();
        });
    }

    /// I: เลือกบล็อก สเกล มุม แล้วคลิกวาง (วางซ้ำได้จนกด Esc)
    pub(super) fn cmd_insert(&self) {
        let imp = self.imp();
        if imp.is_dialog_open.get() {
            return;
        }
        let names = self.with_engine(|d| d.block_names()).unwrap_or_default();
        if names.is_empty() {
            self.toast("No blocks yet — select objects and use BLOCK (B)");
            return;
        }
        let last = imp.insert_params.borrow().clone();
        let dialog = adw::AlertDialog::new(Some("Insert block"), None);
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_Insert")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("cancel");

        let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let choice = gtk::DropDown::from_strings(&refs);
        let scale = gtk::SpinButton::with_range(0.001, 1000.0, 0.1);
        scale.set_digits(3);
        scale.set_value(1.0);
        let rot = gtk::SpinButton::with_range(-360.0, 360.0, 15.0);
        rot.set_digits(1);
        rot.set_value(0.0);
        if let Some((n, s, r)) = last {
            if let Some(i) = names.iter().position(|x| *x == n) {
                choice.set_selected(i as u32);
            }
            scale.set_value(s);
            rot.set_value(r);
        }
        // พรีวิวรูปบล็อกที่เลือก (ขนาด 1:1 ที่มุม 0° ย่อให้พอดีกรอบ)
        let previews: std::rc::Rc<Vec<Vec<ElementData>>> = std::rc::Rc::new(
            self.with_engine(|d| {
                names
                    .iter()
                    .map(|n| d.insert_preview(n, Point { x: 0.0, y: 0.0 }, 1.0, 0.0))
                    .collect()
            })
            .unwrap_or_default(),
        );
        let area = gtk::DrawingArea::builder()
            .content_width(300)
            .content_height(170)
            .build();
        area.add_css_class("card");
        area.set_draw_func(glib::clone!(
            #[strong]
            choice,
            #[strong]
            previews,
            move |_, cr, w, h| {
                let Some(shapes) = previews.get(choice.selected() as usize) else {
                    return;
                };
                let (w, h) = (w as f64, h as f64);
                let mut cam = crate::engine::Camera::new();
                cam.scale = 1.0;
                cam.offset = (0.0, 0.0);
                cr.new_path();
                for g in shapes {
                    trace_ghost(cr, &cam, g);
                }
                let Ok((x1, y1, x2, y2)) = cr.path_extents() else {
                    cr.new_path();
                    return;
                };
                cr.new_path();
                let (bw, bh) = ((x2 - x1).max(1e-9), (y2 - y1).max(1e-9));
                let k = ((w - 24.0) / bw).min((h - 24.0) / bh);
                if !k.is_finite() || k <= 0.0 {
                    return;
                }
                cam.scale = k;
                cam.offset = (w / 2.0 - k * (x1 + x2) / 2.0, h / 2.0 - k * (y1 + y2) / 2.0);
                for g in shapes {
                    trace_ghost(cr, &cam, g);
                }
                let ink = crate::theme::ink();
                cr.set_source_rgba(ink, ink, ink, 0.9);
                cr.set_line_width(1.2);
                let _ = cr.stroke();
            }
        ));
        choice.connect_selected_notify(glib::clone!(
            #[weak]
            area,
            move |_| area.queue_draw()
        ));
        let lbl = |s: &str| gtk::Label::builder().label(s).xalign(0.0).build();
        let row = gtk::Box::builder().spacing(10).build();
        row.append(&lbl("Scale"));
        row.append(&scale);
        row.append(&lbl("Rotation (°)"));
        row.append(&rot);
        let bx = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(10)
            .build();
        bx.append(&choice);
        bx.append(&area);
        bx.append(&row);
        dialog.set_extra_child(Some(&bx));
        self.blocks_dialog_closed(&dialog);
        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                #[strong]
                choice,
                #[strong]
                scale,
                #[strong]
                rot,
                move |_, response| {
                    if response != "ok" {
                        return;
                    }
                    scale.update();
                    rot.update();
                    let Some(name) = names.get(choice.selected() as usize).cloned() else {
                        return;
                    };
                    *obj.imp().insert_params.borrow_mut() = Some((name, scale.value(), rot.value()));
                    obj.set_tool(DrawingMode::InsertAt);
                }
            ),
        );
        dialog.present(Some(self));
    }
}
