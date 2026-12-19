//! เมนูคลิกขวาบน canvas (เฉพาะตอนอยู่โหมด Select; ระหว่างใช้เครื่องมืออื่นคลิกขวาไม่ทำอะไร)
//! ทุกรายการสั่งผ่านแถบคำสั่งเดิม จึงทำงานเหมือนพิมพ์คำสั่งเอง
use super::*;

impl DraftingWindow {
    /// รันคำสั่งเหมือนพิมพ์ในแถบคำสั่งแล้วกด Enter
    fn run_cmd(&self, cmd: &str) {
        let entry = &self.imp().cmd_entry;
        entry.set_text(cmd);
        entry.emit_by_name::<()>("activate", &[]);
    }

    pub(super) fn show_context_menu(&self, canvas: &gtk::DrawingArea, x: f64, y: f64) {
        let imp = self.imp();
        if self.layout_mode() || imp.current_mode.get() != DrawingMode::Select || imp.space_down.get() {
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

        let pop = gtk::Popover::new();
        pop.set_parent(canvas);
        pop.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        pop.set_has_arrow(false);
        pop.set_halign(gtk::Align::Start);
        let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
        pop.set_child(Some(&col));

        let item = |label: &str, hint: &str, act: Box<dyn Fn(&DraftingWindow)>| {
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
        };
        let sep = || col.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let cmd = |c: &'static str| -> Box<dyn Fn(&DraftingWindow)> { Box::new(move |w| w.run_cmd(c)) };
        let show_props: Box<dyn Fn(&DraftingWindow)> = Box::new(|w| {
            if let Some(b) = w.imp().props_btn.borrow().as_ref() {
                b.set_active(true);
            }
        });

        if count > 0 && on_selected {
            item("Move", "M", cmd("m"));
            item("Copy", "CO", cmd("co"));
            item("Rotate", "RO", cmd("ro"));
            item("Scale", "SC", cmd("sc"));
            item("Mirror", "MI", cmd("mi"));
            sep();
            item("Properties", "Ctrl+1", show_props);
            item("Match properties", "MA", cmd("ma"));
            sep();
            if can_explode {
                item("Explode", "XP", cmd("xp"));
            }
            item("Make block…", "B", cmd("b"));
            sep();
            item("Cut", "Ctrl+X", cmd("cut"));
            item("Copy to clipboard", "Ctrl+C", cmd("copy"));
            item("Delete", "Del", cmd("del"));
        } else {
            item("Paste", "Ctrl+V", cmd("paste"));
            item(
                "Select all",
                "Ctrl+A",
                Box::new(|w| {
                    w.with_engine(|d| d.select_all());
                }),
            );
            sep();
            item("Undo", "Ctrl+Z", cmd("u"));
            item("Redo", "", cmd("r"));
            sep();
            item("Zoom to fit", "Ctrl+F", cmd("fit"));
            item("Properties", "Ctrl+1", show_props);
        }

        pop.connect_closed(|p| {
            let p = p.clone();
            glib::idle_add_local_once(move || p.unparent());
        });
        pop.popup();
    }
}
