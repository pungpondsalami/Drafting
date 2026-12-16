//! Array แบบ Polar: สลับแบบในแผง Array เดิม (Rectangular | Polar)
use super::DraftingWindow;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

const HINT_SET: &str = "Click the drawing to set the center";
const HINT_MOVE: &str = "Center set — click again to move it";

impl DraftingWindow {
    pub(super) fn array_is_polar(&self) -> bool {
        self.imp().btn_array_polar.is_active()
    }

    /// (จำนวนรวม, มุมรวมเป็นเรเดียน, หมุนวัตถุตาม)
    pub(super) fn array_polar_params(&self) -> (i32, f64, bool) {
        let imp = self.imp();
        (
            imp.spin_polar_count.value() as i32,
            imp.spin_polar_angle.value().to_radians(),
            imp.sw_polar_rotate.is_active(),
        )
    }

    fn array_redraw(&self) {
        if let Some(page) = self.imp().tab_view.selected_page() {
            page.child().queue_draw();
        }
    }

    /// เริ่มอนิเมชั่นตัวอย่าง Polar ใหม่ (ห้ามเรียกตอนที่ engine ถูก borrow อยู่)
    fn array_polar_replay(&self) {
        let imp = self.imp();
        if let Some(page) = imp.tab_view.selected_page() {
            let pages = imp.pages.borrow();
            if let Some(d_ref) = pages.get(&page) {
                d_ref.borrow_mut().array_settings.polar_t = 0.0;
            }
            page.child().queue_draw();
        }
    }

    /// Polar ต้องมีจุดศูนย์กลางก่อนถึงกด Apply ได้
    fn array_sync_apply(&self) {
        let imp = self.imp();
        let ok = !imp.btn_array_polar.is_active() || imp.array_center.get().is_some();
        imp.btn_apply_array.set_sensitive(ok);
    }

    /// ล้างจุดศูนย์กลาง (เปิดแผงใหม่ / Apply / Cancel)
    pub(super) fn array_polar_reset(&self) {
        let imp = self.imp();
        imp.array_center.set(None);
        imp.lbl_polar_hint.set_label(HINT_SET);
        self.array_sync_apply();
        self.array_redraw();
    }

    /// เรียกหลังคลิกกำหนดจุดศูนย์กลางบนแบบ
    pub(super) fn array_polar_center_set(&self) {
        self.imp().lbl_polar_hint.set_label(HINT_MOVE);
        self.array_sync_apply();
        self.array_redraw();
    }

    pub(super) fn setup_array_kinds(&self) {
        let imp = self.imp();
        imp.btn_array_polar.connect_toggled(glib::clone!(
            #[weak(rename_to = win)]
            self,
            move |b| {
                let imp = win.imp();
                let polar = b.is_active();
                imp.array_rect_box.set_visible(!polar);
                imp.array_polar_box.set_visible(polar);
                imp.array_base_pos.set(None);
                win.array_sync_apply();
                if polar {
                    win.array_polar_replay();
                }
                win.array_redraw();
            }
        ));
        for spin in [&imp.spin_polar_count, &imp.spin_polar_angle] {
            spin.connect_value_changed(glib::clone!(
                #[weak(rename_to = win)]
                self,
                move |_| win.array_polar_replay()
            ));
        }
        imp.sw_polar_rotate.connect_active_notify(glib::clone!(
            #[weak(rename_to = win)]
            self,
            move |_| win.array_polar_replay()
        ));
    }
}
