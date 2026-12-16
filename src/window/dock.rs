//! Dock เครื่องมือขวา: พับเป็นคอลัมน์เดียว (ชุดหลักตำแหน่งตายตัว + 2 ช่อง "ใช้ล่าสุด")
//! กดปุ่มท้ายคอลัมน์เพื่อขยายเป็น 2 คอลัมน์ (คอลัมน์ที่พับอยู่ทางซ้าย ชุดหลักไม่ขยับ)
use super::DraftingWindow;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// จำนวนช่อง "ใช้ล่าสุด" ใต้ชุดหลักตอนพับ
const RECENT_SLOTS: usize = 2;

fn state_path() -> std::path::PathBuf {
    glib::user_config_dir().join("drafting").join("dock")
}

fn load_expanded() -> bool {
    std::fs::read_to_string(state_path()).map(|s| s.trim() == "expanded").unwrap_or(false)
}

fn save_expanded(v: bool) {
    let p = state_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, if v { "expanded" } else { "collapsed" });
}

fn more_look(b: &gtk::ToggleButton, expanded: bool) {
    b.set_icon_name(if expanded { "pan-end-symbolic" } else { "pan-start-symbolic" });
    b.set_tooltip_text(Some(if expanded { "Fewer tools" } else { "More tools" }));
}

impl DraftingWindow {
    pub(super) fn setup_tool_dock(&self) {
        let imp = self.imp();
        let Some(col1) = imp.btn_layers.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else { return };
        let Some(col2) = imp.btn_fillet.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else { return };
        let Some(row) = col1.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else { return };
        if col1 == col2 || col2.parent().as_ref() != Some(row.upcast_ref::<gtk::Widget>()) {
            return;
        }
        let expanded = load_expanded();

        // คอลัมน์ที่ 2 ไปอยู่ใน Revealer ทางซ้ายของคอลัมน์หลัก (dock ชิดขวา ชุดหลักจึงไม่ขยับ)
        row.remove(&col2);
        // spacing ระหว่างคอลัมน์ย้ายเข้าไปอยู่ในคอลัมน์ที่ 2 (ไม่งั้น Revealer ที่พับอยู่ยังเว้นช่องว่างด้านซ้าย)
        row.set_spacing(0);
        col2.set_margin_end(6);
        let rev = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideRight)
            .transition_duration(150)
            .reveal_child(expanded)
            .child(&col2)
            .build();
        row.prepend(&rev);
        // Revealer ที่พับแล้วต้องไม่อยู่ใน layout เลย (ไม่งั้นยังกินช่องว่างฝั่งซ้าย)
        rev.set_visible(expanded);
        rev.connect_child_revealed_notify(|r| {
            if !r.is_child_revealed() && !r.reveals_child() {
                r.set_visible(false);
            }
        });

        // panel ที่ลอยทางซ้ายของ dock (Layers, Hatch): เว้นจากขอบตามความกว้างจริงของ dock
        let delta = col2.preferred_size().1.width() + col2.margin_end();
        let mut panels: Vec<(gtk::Revealer, i32)> = Vec::new();
        if let Some(ov) = imp.right_dock.parent().and_then(|p| p.downcast::<gtk::Overlay>().ok()) {
            let mut c = ov.first_child();
            while let Some(w) = c {
                if let Ok(r) = w.clone().downcast::<gtk::Revealer>() {
                    if r.halign() == gtk::Align::End && r.margin_end() >= 100 {
                        panels.push((r.clone(), r.margin_end()));
                    }
                }
                c = w.next_sibling();
            }
        }
        // ช่องว่างระหว่าง panel กับ dock ตอนพับ (px) — ปรับตรงนี้ถ้ายังชิด/ห่างไป
        const COLLAPSED_GAP: i32 = 6;
        let sync_panels: Rc<dyn Fn(bool)> = Rc::new(move |ex: bool| {
            for (r, base) in &panels {
                r.set_margin_end(if ex { *base } else { *base - delta + COLLAPSED_GAP });
            }
        });
        sync_panels(expanded);

        // ช่อง "ใช้ล่าสุด": ปุ่มตัวแทนสร้างครั้งเดียว สลับแค่การมองเห็น
        let recent_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let sep = gtk::Separator::new(gtk::Orientation::Horizontal);
        sep.set_margin_top(4);
        sep.set_margin_bottom(4);
        recent_box.append(&sep);

        let originals: Vec<gtk::Button> = vec![
            imp.btn_fillet.get(),
            imp.btn_chamfer.get(),
            imp.btn_break.get(),
            imp.btn_join.get(),
            imp.btn_hatch.get(),
            imp.btn_text.get(),
            imp.btn_offset.get(),
            imp.btn_extend.get(),
        ];
        let mut proxies: Vec<gtk::Button> = Vec::new();
        for orig in &originals {
            let p = gtk::Button::builder()
                .icon_name(orig.icon_name().unwrap_or_default())
                .visible(false)
                .build();
            p.set_tooltip_text(orig.tooltip_text().as_deref());
            let classes = orig.css_classes();
            p.set_css_classes(&classes.iter().map(|s| s.as_str()).collect::<Vec<_>>());
            p.set_sensitive(orig.is_sensitive());
            p.connect_clicked(glib::clone!(
                #[weak]
                orig,
                move |_| orig.emit_clicked()
            ));
            // ให้ปุ่มตัวแทนไฮไลต์/เทาตามปุ่มจริง (tool-active ฯลฯ)
            orig.connect_css_classes_notify(glib::clone!(
                #[weak]
                p,
                move |o| {
                    let c = o.css_classes();
                    p.set_css_classes(&c.iter().map(|s| s.as_str()).collect::<Vec<_>>());
                }
            ));
            orig.connect_sensitive_notify(glib::clone!(
                #[weak]
                p,
                move |o| p.set_sensitive(o.is_sensitive())
            ));
            recent_box.append(&p);
            proxies.push(p);
        }

        let mru: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
        let is_expanded = Rc::new(Cell::new(expanded));
        let refresh: Rc<dyn Fn()> = Rc::new({
            let proxies = proxies.clone();
            let recent_box = recent_box.clone();
            let mru = mru.clone();
            let is_expanded = is_expanded.clone();
            move || {
                let ex = is_expanded.get();
                let list = mru.borrow();
                for (i, p) in proxies.iter().enumerate() {
                    p.set_visible(!ex && list.contains(&i));
                }
                recent_box.set_visible(!ex && !list.is_empty());
            }
        });
        for (i, orig) in originals.iter().enumerate() {
            let mru = mru.clone();
            let refresh = refresh.clone();
            orig.connect_clicked(move |_| {
                {
                    let mut m = mru.borrow_mut();
                    m.retain(|x| *x != i);
                    m.insert(0, i);
                    m.truncate(RECENT_SLOTS);
                }
                refresh();
            });
        }

        // ปุ่มพับ/ขยาย ท้ายคอลัมน์หลัก
        let more = gtk::ToggleButton::builder().active(expanded).build();
        more_look(&more, expanded);
        more.connect_toggled({
            let refresh = refresh.clone();
            let is_expanded = is_expanded.clone();
            let sync_panels = sync_panels.clone();
            move |b| {
                let ex = b.is_active();
                if ex {
                    rev.set_visible(true);
                }
                rev.set_reveal_child(ex);
                is_expanded.set(ex);
                more_look(b, ex);
                save_expanded(ex);
                sync_panels(ex);
                refresh();
            }
        });

        recent_box.set_visible(false);
        col1.append(&recent_box);
        col1.append(&more);
        refresh();
    }
}
