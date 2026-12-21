//! แผง Properties: ดู/แก้ค่าเรขาคณิตของวัตถุที่เลือกชิ้นเดียว
//! แถวทั้งหมดสร้างจาก `prop_fields()` ของ core จึงไม่ต้องรู้จักชนิดวัตถุที่นี่
use super::*;
use drafting_core::engine::{PropField, PropKind, PropValue};

/// ค่าที่ต่างจากของเดิมไม่เกินนี้ถือว่าไม่ได้แก้ (SpinButton ปัดทศนิยมตอนแสดง
/// ถ้าไม่กันไว้ แค่กด Tab ผ่านช่องก็จะทำให้ค่าเลื่อนเอง)
const NUM_EPS: f64 = 0.5e-4;

fn inside_focus(w: &gtk::Widget) -> bool {
    w.has_focus() || w.focus_child().is_some()
}

impl DraftingWindow {
    pub(super) fn build_props_panel(&self) {
        let imp = self.imp();
        if imp.props_rev.borrow().is_some() {
            return;
        }
        let Some(ov) = imp.right_dock.parent().and_then(|p| p.downcast::<gtk::Overlay>().ok()) else {
            return;
        };
        let title = gtk::Label::new(Some("Properties"));
        let body = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let panel = gtk::Box::new(gtk::Orientation::Vertical, 6);
        panel.set_width_request(270);
        for c in ["osd", "toolbar", "drafting-floating"] {
            panel.add_css_class(c);
        }
        panel.append(&title);
        panel.append(&body);
        let rev = gtk::Revealer::builder()
            .halign(gtk::Align::End)
            .valign(gtk::Align::Center)
            .margin_end(112)
            .transition_type(gtk::RevealerTransitionType::SlideLeft)
            .transition_duration(250)
            .child(&panel)
            .build();
        ov.add_overlay(&rev);

        let btn = gtk::ToggleButton::builder()
            .icon_name("paper-wrench-symbolic")
            .tooltip_text("Properties (type: pr, Ctrl+1)")
            .build();
        if let Some(col) = imp.btn_layers.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) {
            col.insert_child_after(&btn, Some(&imp.btn_layers.get()));
        }
        btn.bind_property("active", &rev, "reveal-child").sync_create().build();

        // แผงนี้กับ Layers อยู่ตำแหน่งเดียวกัน เปิดอันหนึ่งจึงปิดอีกอัน
        let layers = imp.btn_layers.get();
        // Hatch ก็อยู่ตำแหน่งเดียวกัน: อันที่เปิดล่าสุดอยู่ อันก่อนหน้าปิด
        let hatch = imp.revealer_hatch.get();
        btn.connect_toggled(glib::clone!(
            #[weak]
            layers,
            #[weak]
            hatch,
            move |b| {
                if b.is_active() {
                    layers.set_active(false);
                    hatch.set_reveal_child(false);
                }
            }
        ));
        layers.connect_toggled(glib::clone!(
            #[weak]
            btn,
            #[weak]
            hatch,
            move |l| {
                if l.is_active() {
                    btn.set_active(false);
                    hatch.set_reveal_child(false);
                }
            }
        ));

        *imp.props_rev.borrow_mut() = Some(rev);
        *imp.props_btn.borrow_mut() = Some(btn);
        *imp.props_title.borrow_mut() = Some(title);
        *imp.props_body.borrow_mut() = Some(body);
    }

    /// Esc ขณะพิมพ์ในช่องของแผง: ทิ้งค่าที่ยังไม่ยืนยัน คืนโฟกัสให้ canvas และไม่เลิกเลือกวัตถุ
    /// คืน true ถ้าจัดการแล้ว
    pub(super) fn props_escape(&self) -> bool {
        let imp = self.imp();
        let Some(rev) = imp.props_rev.borrow().clone() else { return false };
        let inside = gtk::prelude::RootExt::focus(self).is_some_and(|f| f.is_ancestor(&rev));
        if !inside {
            return false;
        }
        imp.props_sig.borrow_mut().0 = 0; // สร้างแถวใหม่ ค่ากลับเป็นของจริง
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().grab_focus();
        }
        true
    }

    pub(super) fn toggle_props(&self) {
        if let Some(b) = self.imp().props_btn.borrow().as_ref() {
            b.set_active(!b.is_active());
        }
    }

    /// ตั้งค่าช่องของวัตถุ; ถ้าค่าไม่ถูกต้องให้แจ้งและสร้างแผงใหม่ให้กลับเป็นค่าจริง
    fn apply_prop(&self, id: u64, key: &'static str, v: PropValue) {
        match self.with_engine(|d| d.set_prop(id, key, &v)) {
            Some(Err(msg)) => {
                self.toast(msg);
                self.imp().props_sig.borrow_mut().0 = 0;
            }
            _ => {}
        }
    }

    fn prop_cur(&self, key: &str) -> Option<PropField> {
        self.imp().props_rows.borrow().iter().find(|(f, _)| f.key == key).map(|(f, _)| f.clone())
    }

    fn make_prop_widget(&self, id: u64, f: &PropField) -> gtk::Widget {
        let key = f.key;
        match f.kind {
            PropKind::Num | PropKind::Angle => {
                let spin = gtk::SpinButton::with_range(-1.0e9, 1.0e9, if f.kind == PropKind::Angle { 1.0 } else { 0.1 });
                spin.set_digits(4);
                spin.set_hexpand(true);
                spin.set_value(f.num);
                spin.connect_value_changed(glib::clone!(
                    #[weak(rename_to = win)]
                    self,
                    move |s| {
                        if win.imp().building_layers.get() {
                            return;
                        }
                        let v = s.value();
                        let cur = win.prop_cur(key).map(|c| c.num);
                        if cur.is_some_and(|c| (v - c).abs() <= NUM_EPS) {
                            return;
                        }
                        win.apply_prop(id, key, PropValue::Num(v));
                    }
                ));
                spin.upcast()
            }
            PropKind::Text => {
                let e = gtk::Entry::new();
                e.set_hexpand(true);
                e.set_text(&f.text);
                e.set_tooltip_text(Some("Enter to apply (use \\n for a new line)"));
                e.connect_activate(glib::clone!(
                    #[weak(rename_to = win)]
                    self,
                    move |e| {
                        if win.imp().building_layers.get() {
                            return;
                        }
                        win.apply_prop(id, key, PropValue::Text(e.text().to_string()));
                    }
                ));
                e.upcast()
            }
            PropKind::Bool => {
                let sw = gtk::Switch::builder().halign(gtk::Align::End).valign(gtk::Align::Center).hexpand(true).build();
                sw.set_active(f.flag);
                sw.connect_active_notify(glib::clone!(
                    #[weak(rename_to = win)]
                    self,
                    move |s| {
                        if win.imp().building_layers.get() {
                            return;
                        }
                        win.apply_prop(id, key, PropValue::Flag(s.is_active()));
                    }
                ));
                sw.upcast()
            }
            PropKind::Info => {
                let l = gtk::Label::builder()
                    .label(&f.text)
                    .halign(gtk::Align::End)
                    .hexpand(true)
                    .selectable(true)
                    .build();
                l.upcast()
            }
        }
    }

    /// เรียกทุกเฟรม: ทำงานเฉพาะตอนแผงเปิดอยู่ แถวสร้างใหม่เมื่อวัตถุที่เลือกเปลี่ยน
    /// นอกนั้นแค่อัปเดตค่า (ข้ามช่องที่กำลังพิมพ์อยู่)
    pub(super) fn sync_props_ui(&self) {
        let imp = self.imp();
        let (Some(rev), Some(title), Some(body)) =
            (imp.props_rev.borrow().clone(), imp.props_title.borrow().clone(), imp.props_body.borrow().clone())
        else {
            return;
        };
        if !rev.reveals_child() {
            return;
        }
        let Some(page) = imp.tab_view.selected_page() else { return };
        let (info, count) = {
            let pages = imp.pages.borrow();
            let Some(d_ref) = pages.get(&page) else { return };
            let d = d_ref.borrow();
            let info = d.single_selected_props();
            let count = if info.is_some() { 1 } else { d.history.iter().filter(|e| e.is_selected).count() };
            (info, count)
        };
        let page_key = glib::prelude::ObjectType::as_ptr(&page) as usize;
        let (id, keys): (u64, Vec<&'static str>) = match &info {
            Some((id, _, fs)) => (*id, fs.iter().map(|f| f.key).collect()),
            None => (0, Vec::new()),
        };
        let sig = (page_key, id, count, keys);
        let changed = *imp.props_sig.borrow() != sig;

        if changed {
            *imp.props_sig.borrow_mut() = sig;
            while let Some(c) = body.first_child() {
                body.remove(&c);
            }
            imp.props_rows.borrow_mut().clear();
            let prev = imp.building_layers.replace(true);
            match &info {
                Some((id, name, fields)) => {
                    title.set_text(name);
                    if fields.is_empty() {
                        body.append(&gtk::Label::new(Some("No editable properties")));
                    }
                    for f in fields {
                        let w = self.make_prop_widget(*id, f);
                        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                        let l = gtk::Label::builder().label(f.label).xalign(0.0).width_request(96).build();
                        row.append(&l);
                        row.append(&w);
                        body.append(&row);
                        imp.props_rows.borrow_mut().push((f.clone(), w));
                    }
                }
                None => {
                    title.set_text("Properties");
                    body.append(&gtk::Label::new(Some(&if count == 0 {
                        "Select an object".to_string()
                    } else {
                        format!("{count} objects selected")
                    })));
                }
            }
            imp.building_layers.set(prev);
            return;
        }

        let Some((_, _, fields)) = info else { return };
        let prev = imp.building_layers.replace(true);
        for ((old, w), new) in imp.props_rows.borrow_mut().iter_mut().zip(fields.iter()) {
            if !inside_focus(w) {
                match new.kind {
                    PropKind::Num | PropKind::Angle => {
                        if let Some(s) = w.downcast_ref::<gtk::SpinButton>() {
                            if (s.value() - new.num).abs() > 1e-9 {
                                s.set_value(new.num);
                            }
                        }
                    }
                    PropKind::Text => {
                        if let Some(e) = w.downcast_ref::<gtk::Entry>() {
                            if e.text().as_str() != new.text {
                                e.set_text(&new.text);
                            }
                        }
                    }
                    PropKind::Bool => {
                        if let Some(s) = w.downcast_ref::<gtk::Switch>() {
                            if s.is_active() != new.flag {
                                s.set_active(new.flag);
                            }
                        }
                    }
                    PropKind::Info => {
                        if let Some(l) = w.downcast_ref::<gtk::Label>() {
                            if l.text().as_str() != new.text {
                                l.set_text(&new.text);
                            }
                        }
                    }
                }
            }
            *old = new.clone();
        }
        imp.building_layers.set(prev);
    }
}
