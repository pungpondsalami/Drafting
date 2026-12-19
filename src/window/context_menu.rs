//! เมนูคลิกขวาบน canvas
//! - โหมด Select: เมนูของวัตถุที่เลือก / ของที่ว่าง (มี Repeat เครื่องมือล่าสุดเป็นรายการแรก)
//! - ระหว่างใช้เครื่องมือ: Enter / Close / Undo last point (polyline, spline) และ Cancel
//! ทุกรายการสั่งผ่านแถบคำสั่งหรือฟังก์ชันเดียวกับคีย์ลัด จึงทำงานเหมือนกด/พิมพ์เอง
use super::*;

/// ชื่อเครื่องมือที่แสดงในเมนู (Debug ของโหมด แยกคำ + ชื่อเรียกที่ต่างจากโหมดภายใน)
fn tool_name(mode: DrawingMode) -> String {
    match mode {
        DrawingMode::MoveBase => return "Move".into(),
        DrawingMode::CopyBase => return "Copy".into(),
        DrawingMode::PlacePoint => return "Point".into(),
        DrawingMode::BlockBase => return "Block".into(),
        DrawingMode::InsertAt => return "Insert".into(),
        DrawingMode::MatchProp => return "Match properties".into(),
        _ => {}
    }
    let mut out = String::new();
    for (i, c) in format!("{:?}", mode).chars().enumerate() {
        if i > 0 && c.is_uppercase() {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// เครื่องมือที่ "ทำซ้ำ" ได้จากเมนู (ข้ามโหมดภายในและโหมดที่ต้องมีบริบท)
fn repeatable(mode: DrawingMode) -> bool {
    !matches!(mode, DrawingMode::Select | DrawingMode::Move | DrawingMode::PrintWindow)
}

impl DraftingWindow {
    /// รันคำสั่งเหมือนพิมพ์ในแถบคำสั่งแล้วกด Enter
    fn run_cmd(&self, cmd: &str) {
        let entry = &self.imp().cmd_entry;
        entry.set_text(cmd);
        entry.emit_by_name::<()>("activate", &[]);
    }

    fn menu_popover(&self, canvas: &gtk::DrawingArea, x: f64, y: f64) -> (gtk::Popover, gtk::Box) {
        let pop = gtk::Popover::new();
        pop.set_parent(canvas);
        pop.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        pop.set_has_arrow(false);
        pop.set_halign(gtk::Align::Start);
        let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
        pop.set_child(Some(&col));
        pop.connect_closed(|p| {
            let p = p.clone();
            glib::idle_add_local_once(move || p.unparent());
        });
        (pop, col)
    }

    fn menu_item(
        &self,
        pop: &gtk::Popover,
        col: &gtk::Box,
        label: &str,
        hint: &str,
        act: impl Fn(&DraftingWindow) + 'static,
    ) {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 24);
        row.append(&gtk::Label::builder().label(label).xalign(0.0).hexpand(true).build());
        if !hint.is_empty() {
            row.append(&gtk::Label::builder().label(hint).css_classes(["dim-label"]).build());
        }
        let b = gtk::Button::builder().css_classes(["flat"]).child(&row).build();
        b.connect_clicked(glib::clone!(
            #[weak(rename_to = win)]
            self,
            #[weak]
            pop,
            move |_| {
                pop.popdown();
                act(&win);
            }
        ));
        col.append(&b);
    }

    fn menu_sep(col: &gtk::Box) {
        col.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }

    fn menu_cmd(&self, pop: &gtk::Popover, col: &gtk::Box, label: &str, hint: &str, cmd: &'static str) {
        self.menu_item(pop, col, label, hint, move |w| w.run_cmd(cmd));
    }

    pub(super) fn show_context_menu(&self, canvas: &gtk::DrawingArea, x: f64, y: f64) {
        let imp = self.imp();
        if self.layout_mode() || imp.space_down.get() {
            return;
        }
        let mode = imp.current_mode.get();
        if mode != DrawingMode::Select {
            self.show_tool_menu(canvas, x, y, mode);
            return;
        }
        // คลิกขวาบนวัตถุที่ยังไม่ได้เลือก = เลือกชิ้นนั้น (แทนที่การเลือกเดิม)
        let Some((on_selected, (count, can_explode))) = self.with_engine(|d| {
            let (wx, wy) = d.camera.screen_to_world(x, y);
            if let Some((_, false)) = d.object_at(wx, wy) {
                d.select_at(wx, wy, false);
            }
            (d.object_at(wx, wy).is_some_and(|h| h.1), d.selection_summary())
        }) else {
            return;
        };

        let (pop, col) = self.menu_popover(canvas, x, y);
        let last = imp.last_tool.get();
        if repeatable(last) {
            self.menu_item(&pop, &col, &format!("Repeat {}", tool_name(last)), "", move |w| w.set_tool(last));
            Self::menu_sep(&col);
        }

        if count > 0 && on_selected {
            self.menu_cmd(&pop, &col, "Move", "M", "m");
            self.menu_cmd(&pop, &col, "Copy", "CO", "co");
            self.menu_cmd(&pop, &col, "Rotate", "RO", "ro");
            self.menu_cmd(&pop, &col, "Scale", "SC", "sc");
            self.menu_cmd(&pop, &col, "Mirror", "MI", "mi");
            Self::menu_sep(&col);
            self.menu_item(&pop, &col, "Properties", "Ctrl+1", |w| w.show_props());
            self.menu_cmd(&pop, &col, "Match properties", "MA", "ma");
            Self::menu_sep(&col);
            if can_explode {
                self.menu_cmd(&pop, &col, "Explode", "XP", "xp");
            }
            self.menu_cmd(&pop, &col, "Make block…", "B", "b");
            Self::menu_sep(&col);
            self.menu_cmd(&pop, &col, "Cut", "Ctrl+X", "cut");
            self.menu_cmd(&pop, &col, "Copy to clipboard", "Ctrl+C", "copy");
            self.menu_cmd(&pop, &col, "Delete", "Del", "del");
        } else {
            self.menu_cmd(&pop, &col, "Paste", "Ctrl+V", "paste");
            self.menu_item(&pop, &col, "Select all", "Ctrl+A", |w| {
                w.with_engine(|d| d.select_all());
            });
            Self::menu_sep(&col);
            self.menu_cmd(&pop, &col, "Undo", "Ctrl+Z", "u");
            self.menu_cmd(&pop, &col, "Redo", "", "r");
            Self::menu_sep(&col);
            self.menu_cmd(&pop, &col, "Zoom to fit", "Ctrl+F", "fit");
            self.menu_item(&pop, &col, "Properties", "Ctrl+1", |w| w.show_props());
        }
        pop.popup();
    }

    /// เมนูระหว่างใช้เครื่องมือ: จบ/ปิด/ย้อนจุดของ polyline กับ spline และยกเลิก
    fn show_tool_menu(&self, canvas: &gtk::DrawingArea, x: f64, y: f64, mode: DrawingMode) {
        let imp = self.imp();
        if matches!(mode, DrawingMode::Move | DrawingMode::PrintWindow) {
            return;
        }
        let (pop, col) = self.menu_popover(canvas, x, y);
        let pending = imp.pending_points.borrow().len();
        let multi = matches!(mode, DrawingMode::Polyline | DrawingMode::Spline);
        if multi && pending > 0 {
            if mode == DrawingMode::Polyline {
                self.menu_item(&pop, &col, "Enter", "Enter", |w| w.finish_polyline());
            } else {
                self.menu_item(&pop, &col, "Enter", "Enter", |w| w.finish_spline());
            }
            if pending >= 3 {
                self.menu_item(&pop, &col, "Close", "", move |w| w.close_pending(mode));
            }
            self.menu_item(&pop, &col, "Undo last point", "", |w| {
                w.imp().pending_points.borrow_mut().pop();
                if let Some(page) = w.imp().tab_view.selected_page() {
                    page.child().queue_draw();
                }
            });
            Self::menu_sep(&col);
        }
        let done = matches!(mode, DrawingMode::InsertAt | DrawingMode::MatchProp);
        self.menu_item(&pop, &col, if done { "Done" } else { "Cancel" }, "Esc", |w| w.cancel_action(true));
        pop.popup();
    }

    /// ปิด polyline/spline ที่กำลังวาดอยู่ (จุด ≥ 3) แล้วจบ
    fn close_pending(&self, mode: DrawingMode) {
        let imp = self.imp();
        match mode {
            DrawingMode::Polyline => {
                let points: Vec<Point> = imp.pending_points.borrow_mut().drain(..).collect();
                if points.len() >= 3 {
                    self.with_engine(|d| {
                        d.checkpoint();
                        d.push_new(ElementData::Polyline { points, closed: true });
                    });
                }
            }
            DrawingMode::Spline => {
                let was = imp.spline_closed.replace(true);
                self.finish_spline();
                imp.spline_closed.set(was);
            }
            _ => {}
        }
    }

    /// เปิดแผง Properties (ไม่สลับปิด)
    fn show_props(&self) {
        if let Some(b) = self.imp().props_btn.borrow().as_ref() {
            b.set_active(true);
        }
    }
}
