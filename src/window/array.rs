//! Array แบบ Polar: สลับแบบในแผง Array เดิม (Rectangular | Polar)
use super::DraftingWindow;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

const HINT_SET: &str = "Click the drawing to set the center";
const HINT_MOVE: &str = "Center set — click again to move it";
const HINT_PATH: &str = "Click a line, arc, circle or polyline as the path";
const HINT_PATH_SET: &str = "Path set — click another to change it";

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

    pub(super) fn array_is_path(&self) -> bool {
        self.imp().btn_array_path.is_active()
    }

    /// (จำนวนรวม, ระยะห่าง, แบ่งเท่า ๆ กัน, หมุนตามเส้นทาง)
    pub(super) fn array_path_params(&self) -> (i32, f64, bool, bool) {
        let imp = self.imp();
        (
            imp.spin_path_count.value() as i32,
            imp.spin_path_dist.value(),
            imp.sw_path_divide.is_active(),
            imp.sw_path_align.is_active(),
        )
    }

    /// เรียกหลังคลิกเลือกเส้นทางบนแบบ
    pub(super) fn array_path_set(&self) {
        self.imp().lbl_path_hint.set_label(HINT_PATH_SET);
        self.array_sync_apply();
        self.array_redraw();
    }

    /// แสดงกล่องตั้งค่าของแบบที่เลือก (Rectangular | Polar | Path)
    fn array_sync_kind(&self) {
        let imp = self.imp();
        let (polar, path) = (imp.btn_array_polar.is_active(), imp.btn_array_path.is_active());
        imp.array_rect_box.set_visible(!polar && !path);
        imp.array_polar_box.set_visible(polar);
        imp.array_path_box.set_visible(path);
        imp.array_base_pos.set(None);
        self.array_sync_apply();
        if polar {
            self.array_polar_replay();
        }
        self.array_redraw();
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
        let ok = if imp.btn_array_path.is_active() {
            imp.array_path.get().is_some()
        } else {
            !imp.btn_array_polar.is_active() || imp.array_center.get().is_some()
        };
        imp.btn_apply_array.set_sensitive(ok);
    }

    /// ล้างจุดศูนย์กลาง (เปิดแผงใหม่ / Apply / Cancel)
    pub(super) fn array_polar_reset(&self) {
        let imp = self.imp();
        imp.array_center.set(None);
        imp.array_path.set(None);
        imp.lbl_path_hint.set_label(HINT_PATH);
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
        for b in [&imp.btn_array_polar, &imp.btn_array_path] {
            b.connect_toggled(glib::clone!(
                #[weak(rename_to = win)]
                self,
                move |_| win.array_sync_kind()
            ));
        }
        imp.sw_path_divide.connect_active_notify(glib::clone!(
            #[weak(rename_to = win)]
            self,
            move |sw| {
                win.imp().spin_path_dist.set_sensitive(!sw.is_active());
                win.array_redraw();
            }
        ));
        imp.spin_path_count.connect_value_changed(glib::clone!(
            #[weak(rename_to = win)]
            self,
            move |_| win.array_redraw()
        ));
        imp.spin_path_dist.connect_value_changed(glib::clone!(
            #[weak(rename_to = win)]
            self,
            move |_| win.array_redraw()
        ));
        imp.sw_path_align.connect_active_notify(glib::clone!(
            #[weak(rename_to = win)]
            self,
            move |_| win.array_redraw()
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
