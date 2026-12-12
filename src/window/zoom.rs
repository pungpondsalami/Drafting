//! คำสั่ง Zoom (Z): extents, all, window, previous, factor
use super::*;

impl DraftingWindow {
    /// Z: ถามตัวเลือกซูมแบบ AutoCAD (E/A = ทั้งหมด, W = กรอบ, P = ก่อนหน้า)
    pub(super) fn begin_zoom_prompt(&self) {
        let imp = self.imp();
        imp.zoom_prompt.set(true);
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().queue_draw();
        }
    }

    /// คืน true ถ้าคีย์นี้เป็นคำตอบของ Z (เรียกเฉพาะตอนไม่ได้พิมพ์ใน command bar)
    pub(super) fn zoom_key(&self, key: gdk::Key) -> bool {
        let imp = self.imp();
        if !imp.zoom_prompt.get() {
            return false;
        }
        if matches!(
            key,
            gdk::Key::Shift_L
                | gdk::Key::Shift_R
                | gdk::Key::Control_L
                | gdk::Key::Control_R
                | gdk::Key::Alt_L
                | gdk::Key::Alt_R
        ) {
            return false;
        }
        imp.zoom_prompt.set(false);
        let handled = match key {
            gdk::Key::e | gdk::Key::E => {
                self.zoom_extents();
                true
            }
            gdk::Key::a | gdk::Key::A => {
                self.zoom_all();
                true
            }
            gdk::Key::w | gdk::Key::W | gdk::Key::Return | gdk::Key::KP_Enter => {
                self.begin_zoom_window();
                true
            }
            gdk::Key::p | gdk::Key::P => {
                self.zoom_previous();
                true
            }
            gdk::Key::Escape => true,
            _ => false,
        };
        if let Some(page) = imp.tab_view.selected_page() {
            page.child().queue_draw();
        }
        handled
    }

    /// จำมุมมองปัจจุบันไว้ให้ Zoom Previous แล้วค่อยทำ f
    pub(super) fn zoom_do(&self, f: impl FnOnce(&mut crate::engine::Engine, f64, f64)) {
        let imp = self.imp();
        let Some(page) = imp.tab_view.selected_page() else { return };
        let (w, h) = (page.child().width() as f64, page.child().height() as f64);
        let pages = imp.pages.borrow();
        if let Some(d_ref) = pages.get(&page) {
            let mut d = d_ref.borrow_mut();
            let prev = (d.camera.target_scale, d.camera.target_offset);
            {
                let mut st = imp.zoom_prev.borrow_mut();
                st.push(prev);
                if st.len() > 30 {
                    st.remove(0);
                }
            }
            f(&mut *d, w, h);
        }
        page.child().queue_draw();
    }

    pub(super) fn zoom_extents(&self) {
        self.zoom_do(|d, w, h| d.zoom_to_extents(w, h));
    }

    pub(super) fn zoom_all(&self) {
        self.zoom_do(|d, w, h| d.zoom_to_fit(w, h));
    }

    /// ซูมเข้า/ออกด้วยตัวคูณ k รอบกึ่งกลางจอ
    pub(super) fn zoom_factor(&self, k: f64) {
        if !(k.is_finite() && k > 0.0) {
            return;
        }
        self.zoom_do(|d, w, h| {
            let (wx, wy) = d.camera.screen_to_world(w / 2.0, h / 2.0);
            d.camera.zoom_to_point(wx, wy, (w, h), k);
        });
    }

    pub(super) fn zoom_previous(&self) {
        let imp = self.imp();
        let prev = imp.zoom_prev.borrow_mut().pop();
        let Some(page) = imp.tab_view.selected_page() else { return };
        match prev {
            Some((sc, off)) => {
                let pages = imp.pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    let mut d = d_ref.borrow_mut();
                    d.camera.target_scale = sc;
                    d.camera.target_offset = off;
                }
            }
            None => {
                *imp.offset_msg.borrow_mut() = "No previous view".into();
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(2500),
                    glib::clone!(
                        #[weak(rename_to = obj)]
                        self,
                        move || obj.imp().offset_msg.borrow_mut().clear()
                    ),
                );
            }
        }
        page.child().queue_draw();
    }

    /// ลากกรอบแล้วซูมเข้าตามกรอบ (ใช้กลไกลากกรอบเดียวกับ Print Window)
    pub(super) fn begin_zoom_window(&self) {
        self.set_tool(DrawingMode::PrintWindow);
        self.imp().zoom_window.set(true);
    }
}
