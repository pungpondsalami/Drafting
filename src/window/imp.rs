//! สถานะของหน้าต่าง (GObject subclass) และการต่อ action/ปุ่มตอนสร้างหน้าต่าง
use super::*;
use gtk::CompositeTemplate;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Debug, CompositeTemplate, Default)]
#[template(resource = "/com/pungpondsalami/drafting/window.ui")]
pub struct DraftingWindow {
    #[template_child]
    pub tab_view: TemplateChild<adw::TabView>,
    pub layout_view: std::cell::OnceCell<adw::TabView>,
    pub mode_stack: std::cell::OnceCell<gtk::Stack>,
    pub mode_strip: std::cell::OnceCell<gtk::Box>,
    #[template_child]
    pub btn_line: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_circle: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_snap: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub cmd_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub btn_new: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_save: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_undo: TemplateChild<gtk::Button>,
    #[template_child]
    pub spin_rows: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub spin_cols: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub spin_spacing_x: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub spin_spacing_y: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub right_dock: TemplateChild<gtk::Stack>,
    #[template_child]
    pub btn_array: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_apply_array: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_array_rect: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub btn_array_polar: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub array_rect_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub array_polar_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub spin_polar_count: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub spin_polar_angle: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub sw_polar_rotate: TemplateChild<gtk::Switch>,
    #[template_child]
    pub lbl_polar_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub btn_array_path: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub array_path_box: TemplateChild<gtk::Box>,
    #[template_child]
    pub spin_path_count: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub spin_path_dist: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub sw_path_divide: TemplateChild<gtk::Switch>,
    #[template_child]
    pub sw_path_align: TemplateChild<gtk::Switch>,
    #[template_child]
    pub lbl_path_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub btn_cancel_array: TemplateChild<gtk::Button>,
    #[template_child]
    pub revealer_array_ui: TemplateChild<gtk::Revealer>,
    #[template_child]
    pub btn_redo: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_shapes: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub btn_shape_polygon: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_shape_point: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_shape_spline: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_dimension: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub btn_dim_linear: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_dim_radius: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_dim_diameter: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_dim_angular: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_dim_style: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_auto_pan: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub btn_open: TemplateChild<gtk::Button>,
    #[template_child]
    pub chk_snap_endpoint: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_midpoint: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_center: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_quadrant: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_intersection: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_perp: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_tangent: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub chk_snap_nearest: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub btn_snap_menu: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub btn_ortho: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub btn_arc: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_polyline: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_layout: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub btn_select: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_offset: TemplateChild<gtk::Button>,
    #[template_child]
    pub spin_offset_dist: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub btn_offset_done: TemplateChild<gtk::Button>,
    #[template_child]
    pub revealer_offset_ui: TemplateChild<gtk::Revealer>,
    #[template_child]
    pub btn_offset_cancel: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_delete: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_trim: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_extend: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_rectangle: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_ellipse: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_break: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_join: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_stretch: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_mirror: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_rotate: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_scale: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_fillet: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_chamfer: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_hatch: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_text: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_move: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_copy: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_blocks: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub btn_b_make: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_b_insert: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_b_wblock: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_b_file: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_query: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub btn_q_dist: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_q_area: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_q_list: TemplateChild<gtk::Button>,
    #[template_child]
    pub revealer_hatch: TemplateChild<gtk::Revealer>,
    #[template_child]
    pub dd_hatch_pattern: TemplateChild<gtk::DropDown>,
    #[template_child]
    pub spin_hatch_angle: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub spin_hatch_spacing: TemplateChild<gtk::SpinButton>,
    #[template_child]
    pub btn_layers: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub layer_list: TemplateChild<gtk::ListBox>,
    pub building_layers: Cell<bool>,
    pub space_down: Cell<bool>,
    pub space_pan: Cell<bool>,
    pub lw_drop: RefCell<Option<gtk::DropDown>>,
    pub lt_drop: RefCell<Option<gtk::DropDown>>,
    pub sel_box: RefCell<Option<gtk::Box>>,
    pub sel_label: RefCell<Option<gtk::Label>>,
    pub sel_lw_drop: RefCell<Option<gtk::DropDown>>,
    pub sel_lt_drop: RefCell<Option<gtk::DropDown>>,
    pub sel_layer_drop: RefCell<Option<gtk::DropDown>>,
    pub sel_color_btn: RefCell<Option<gtk::ColorDialogButton>>,
    pub sel_key: Cell<(usize, u64)>,
    pub props_rev: RefCell<Option<gtk::Revealer>>,
    pub props_btn: RefCell<Option<gtk::ToggleButton>>,
    pub props_title: RefCell<Option<gtk::Label>>,
    pub props_body: RefCell<Option<gtk::Box>>,
    /// (หน้า, id วัตถุ, จำนวนที่เลือก, key ของช่อง) ของแผงที่สร้างอยู่ — เปลี่ยนเมื่อไรก็สร้างแถวใหม่
    pub props_sig: RefCell<(usize, u64, usize, Vec<&'static str>)>,
    pub props_rows: RefCell<Vec<(drafting_core::engine::PropField, gtk::Widget)>>,
    #[template_child]
    pub btn_layer_add: TemplateChild<gtk::Button>,
    #[template_child]
    pub btn_layer_move: TemplateChild<gtk::Button>,

    pub current_mode: Cell<crate::engine::ToolMode>,
    /// เครื่องมือล่าสุดที่ใช้ (ให้เมนูคลิกขวา Repeat)
    pub last_tool: Cell<crate::engine::ToolMode>,
    pub mouse_pos: Cell<(f64, f64)>,
    pub start_pos: Cell<Option<(f64, f64)>>,
    pub snap_enabled: Cell<bool>,
    pub is_dialog_open: Cell<bool>,
    pub pages: RefCell<HashMap<adw::TabPage, RefCell<crate::engine::Engine>>>,
    pub array_base_pos: Cell<Option<(f64, f64)>>,
    /// เส้นทางของ Path Array (id วัตถุ)
    pub array_path: Cell<Option<u64>>,
    /// จุดศูนย์กลาง Polar Array (พิกัดโลก)
    pub array_center: Cell<Option<(f64, f64)>>,
    /// ชื่อบล็อกที่กำลังสร้าง (Block, รอคลิกจุดฐาน)
    pub block_name: RefCell<String>,
    /// true = จุดฐานที่กำลังรอคลิกเป็นของการนิยามบล็อกเดิมใหม่ (Redefine)
    pub block_redefine: Cell<bool>,
    /// Insert: (ชื่อ, สเกล, มุม°) ที่ตั้งจากกล่องโต้ตอบ
    pub insert_params: RefCell<Option<(String, f64, f64)>>,
    /// Match Properties: คุณสมบัติที่จดจากต้นแบบ (None = ยังไม่ได้เลือกต้นแบบ)
    pub match_sample: RefCell<Option<crate::engine::PropSample>>,
    /// Dimension รัศมี/เส้นผ่านศูนย์กลาง: วงกลมที่เลือกแล้ว (cx, cy, r)
    pub dim_round: Cell<Option<(f64, f64, f64)>>,
    /// Polygon: จำนวนด้าน (0 = ยังไม่เคยตั้ง ใช้ 6) และ true = กลางด้านอยู่ที่จุดที่คลิก
    pub polygon_cfg: Cell<(usize, bool)>,
    /// Spline: true = เส้นโค้งปิด
    pub spline_closed: Cell<bool>,
    /// Dimension มุม: เส้นที่คลิกแล้ว (ปลายเส้น 2 จุด, จุดที่คลิก)
    pub dim_ang: RefCell<Vec<((crate::engine::Point, crate::engine::Point), crate::engine::Point)>>,
    pub array_count: Cell<i32>,
    pub is_cancelling_array: Cell<bool>,
    pub drag_start: Cell<Option<(f64, f64)>>,
    /// มุมแรกของกรอบลาก ในพิกัดโลก (ไม่ขยับตามการซูม/pan)
    pub drag_world: Cell<Option<(f64, f64)>>,
    pub is_dragging: Cell<bool>,
    pub is_mouse_pressed: Cell<bool>,
    pub dimension_step: Cell<u8>,
    pub dim_temp_start: Cell<Option<Point>>,
    pub dim_temp_end: Cell<Option<Point>>,
    pub auto_pan_enabled: Cell<bool>,
    pub force_close: Cell<bool>,
    pub snap_settings: Cell<SnapSettings>,
    pub pending_points: RefCell<Vec<Point>>,
    pub synced_mode: Cell<Option<DrawingMode>>,
    pub offset_distance: Cell<f64>,
    pub offset_source: Cell<Option<u64>>,
    pub offset_msg: RefCell<String>,
    pub offset_anim: RefCell<Option<OffsetAnim>>,
    pub offset_fade: Cell<f64>,
    pub last_frame_us: Cell<i64>,
    pub offset_stable: Cell<Option<(f64, f64)>>,
    pub offset_k: Cell<f64>,
    pub offset_phase: Cell<u8>,
    pub shift_down: Cell<bool>,
    pub mirror_anim: RefCell<Option<MirrorAnim>>,
    pub xform_anim: RefCell<Option<XformAnim>>,
    pub corner_first: Cell<Option<(u64, (f64, f64))>>,
    pub corner_prev: RefCell<Option<CornerPrev>>,
    pub corner_hidden: Cell<bool>,
    pub corner_anim: RefCell<Option<(crate::engine::CornerInfo, Option<i64>, f64)>>,
    pub fillet_r: Cell<f64>,
    pub chamfer_d: Cell<f64>,
    pub ortho: Cell<bool>,
    pub cursor_size: Cell<f64>,
    /// เซฟสำรองอัตโนมัติ: id ไฟล์สำรองของแต่ละแท็บ + สถานะที่เซฟล่าสุด
    pub autosave_ids: RefCell<HashMap<adw::TabPage, String>>,
    pub autosave_keys: RefCell<HashMap<adw::TabPage, (usize, usize, u64, u64)>>,
    /// ตัวเลือกกล่องพิมพ์ล่าสุด (กระดาษ, แนว, พื้นที่, สเกล, สี)
    pub print_opts: Cell<(u32, u32, u32, u32, u32)>,
    /// ความสูงตัวอักษรที่ใช้ครั้งล่าสุด (0 = ยังไม่เคย)
    pub text_height: Cell<f64>,
    /// จุดจับ (snap แล้ว) ตอนเริ่มย้าย และระยะที่ย้ายไปแล้ว
    pub move_base: Cell<Option<(f64, f64)>>,
    pub move_applied: Cell<(f64, f64)>,
    /// Grips: จุดจับที่กำลังลาก / ที่เมาส์ชี้อยู่ (id วัตถุ, index) และลากจนวัตถุเปลี่ยนแล้วหรือยัง
    pub grip_drag: Cell<Option<(u64, usize)>>,
    pub grip_hover: Cell<Option<(u64, usize)>>,
    pub grip_moved: Cell<bool>,
    /// คำขอพิมพ์ที่รอลากกรอบ: (กระดาษ, แนวนอน?, สเกล, ขาวดำ?)
    pub print_req: Cell<Option<(usize, bool, usize, bool)>>,
    #[template_child]
    pub toast_revealer: TemplateChild<gtk::Revealer>,
    #[template_child]
    pub toast_label: TemplateChild<gtk::Label>,
    pub toast_seq: Cell<u32>,
    /// Z: รอตัวเลือกซูม (E/A/W/P)
    pub zoom_prompt: Cell<bool>,
    /// PrintWindow ถูกใช้ลากกรอบซูม ไม่ใช่กรอบพิมพ์
    pub zoom_window: Cell<bool>,
    /// มุมมองก่อนซูมแต่ละครั้ง (target_scale, target_offset) สำหรับ Zoom Previous
    pub zoom_prev: RefCell<Vec<(f64, (f64, f64))>>,
}

#[glib::object_subclass]
impl ObjectSubclass for DraftingWindow {
    const NAME: &'static str = "DraftingWindow";
    type Type = super::DraftingWindow;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for DraftingWindow {
    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();
        let checks: [&gtk::CheckButton; 8] = [
            &self.chk_snap_endpoint,
            &self.chk_snap_midpoint,
            &self.chk_snap_center,
            &self.chk_snap_quadrant,
            &self.chk_snap_intersection,
            &self.chk_snap_perp,
            &self.chk_snap_tangent,
            &self.chk_snap_nearest,
        ];
        for chk in checks {
            chk.connect_toggled(glib::clone!(
                #[weak]
                obj,
                move |_| obj.sync_snap_settings()
            ));
        }

        // ตั้งค่าเริ่มต้น
        let st = crate::settings::get();
        self.snap_enabled.set(st.snap_on);
        self.cursor_size.set(5.0);
        self.btn_snap.set_active(st.snap_on);
        self.chk_snap_endpoint.set_active(st.snap_endpoint);
        self.chk_snap_midpoint.set_active(st.snap_midpoint);
        self.chk_snap_center.set_active(st.snap_center);
        self.chk_snap_quadrant.set_active(st.snap_quadrant);
        self.chk_snap_intersection.set_active(st.snap_intersection);
        self.chk_snap_perp.set_active(st.snap_perp);
        self.chk_snap_tangent.set_active(st.snap_tangent);
        self.chk_snap_nearest.set_active(st.snap_nearest);
        obj.sync_snap_settings();
        self.btn_snap_menu.connect_toggled(|b| {
            b.set_icon_name(if b.is_active() { "pan-start-symbolic" } else { "pan-end-symbolic" });
        });
        self.current_mode.set(DrawingMode::Select);
        self.auto_pan_enabled.set(true);
        self.offset_distance.set(self.spin_offset_dist.value());
        self.fillet_r.set(5.0);
        self.chamfer_d.set(5.0);

        // สร้าง Controller สำหรับดักคีย์บอร์ดระดับ Window
        let key_ctrl = gtk::EventControllerKey::new();
        // ตั้งค่า Capture เพื่อให้ Window ดักคีย์ได้ก่อนที่ปุ่มหรือช่องพิมพ์จะแย่งไป
        key_ctrl.set_propagation_phase(gtk::PropagationPhase::Capture);

        key_ctrl.connect_key_pressed(glib::clone!(
            #[weak]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, state| {
                let is_ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
                let is_shift = state.contains(gdk::ModifierType::SHIFT_MASK);
                let typing = obj.is_typing();

                // กล่องโต้ตอบเปิดอยู่ (เช่น กล่องพิมพ์ข้อความ): ปล่อยคีย์ให้กล่องจัดการเอง
                if obj.imp().is_dialog_open.get() || obj.visible_dialog().is_some() {
                    return glib::Propagation::Proceed;
                }

                // Space ค้าง + ลากเมาส์ = เลื่อน canvas
                if key == gdk::Key::space && !typing && !is_ctrl {
                    obj.imp().space_down.set(true);
                    return glib::Propagation::Stop;
                }

                if key == gdk::Key::Shift_L || key == gdk::Key::Shift_R {
                    obj.set_shift(true);
                    return glib::Propagation::Proceed;
                }

                // Z ถามตัวเลือกซูมอยู่: ตอบด้วย E / A / W / P
                if !typing && obj.zoom_key(key) {
                    return glib::Propagation::Stop;
                }

                // Redo: Ctrl+Y หรือ Ctrl+Shift+Z
                if is_ctrl
                    && (key == gdk::Key::y
                        || key == gdk::Key::Y
                        || (is_shift && (key == gdk::Key::z || key == gdk::Key::Z)))
                {
                    obj.redo_action();
                    return glib::Propagation::Stop;
                }

                // Undo: Ctrl+Z
                if is_ctrl && (key == gdk::Key::z || key == gdk::Key::Z) {
                    obj.undo_action();
                    return glib::Propagation::Stop;
                }

                // Ortho: F8
                if key == gdk::Key::F8 {
                    let o = &obj.imp().ortho;
                    o.set(!o.get());
                    if let Some(page) = obj.imp().tab_view.selected_page() {
                        page.child().queue_draw();
                    }
                    return glib::Propagation::Stop;
                }

                // Snap: F9
                if key == gdk::Key::F9 {
                    let btn = &obj.imp().btn_snap;
                    btn.set_active(!btn.is_active());
                    return glib::Propagation::Stop;
                }

                // Enter: จบ polyline
                if (key == gdk::Key::Return || key == gdk::Key::KP_Enter)
                    && !typing
                    && obj.imp().current_mode.get() == DrawingMode::Polyline
                    && !obj.imp().pending_points.borrow().is_empty()
                {
                    obj.finish_polyline();
                    return glib::Propagation::Stop;
                }
                // Enter: จบ spline
                if (key == gdk::Key::Return || key == gdk::Key::KP_Enter)
                    && !typing
                    && obj.imp().current_mode.get() == DrawingMode::Spline
                    && !obj.imp().pending_points.borrow().is_empty()
                {
                    obj.finish_spline();
                    return glib::Propagation::Stop;
                }

                // แท็บ Layout: Delete / Esc จัดการเอง
                if (!typing || key == gdk::Key::Escape) && obj.layout_key(key) {
                    return glib::Propagation::Stop;
                }
                // โหมด Layout: ปุ่มอักษรเดี่ยว (คีย์ลัดเครื่องมือ) ต้องไม่ไปทำงานกับแบบที่ซ่อนอยู่
                if obj.layout_mode() && !typing && !is_ctrl && key.to_unicode().is_some() {
                    return glib::Propagation::Stop;
                }

                // Esc ในช่องของแผง Properties: แค่ออกจากช่อง ไม่เลิกเลือกวัตถุ
                if key == gdk::Key::Escape && obj.props_escape() {
                    return glib::Propagation::Stop;
                }

                // Cancel Action: Esc
                if key == gdk::Key::Escape {
                    obj.cancel_action(true);
                    return glib::Propagation::Stop;
                }

                // Delete
                if (key == gdk::Key::Delete || key == gdk::Key::KP_Delete) && !typing {
                    obj.delete_action();
                    return glib::Propagation::Stop;
                }

                // Zoom to Fit: Ctrl + F
                if is_ctrl && (key == gdk::Key::f || key == gdk::Key::F) {
                    if obj.layout_fit() {
                        return glib::Propagation::Stop;
                    }
                    if let Some(page) = obj.imp().tab_view.selected_page() {
                        let pages = obj.imp().pages.borrow();
                        if let Some(d_ref) = pages.get(&page) {
                            let mut d = d_ref.borrow_mut();
                            let w = page.child().width() as f64;
                            let h = page.child().height() as f64;
                            d.zoom_to_fit(w, h);
                        }
                    }
                    return glib::Propagation::Stop;
                }

                // Z = ZOOM (E / A / W / P) แบบ AutoCAD
                if (key == gdk::Key::z || key == gdk::Key::Z) && !typing && !is_ctrl {
                    obj.begin_zoom_prompt();
                    return glib::Propagation::Stop;
                }

                // คีย์ลัดเลือกเครื่องมือ (ไม่มี Ctrl/Alt และไม่ได้พิมพ์อยู่)
                if !is_ctrl && !typing && !state.contains(gdk::ModifierType::ALT_MASK) {
                    let tool = match key {
                        gdk::Key::l | gdk::Key::L => Some(DrawingMode::Line),
                        gdk::Key::c | gdk::Key::C => Some(DrawingMode::Circle),
                        gdk::Key::a | gdk::Key::A => Some(DrawingMode::Arc),
                        gdk::Key::p | gdk::Key::P => Some(DrawingMode::Polyline),
                        gdk::Key::d | gdk::Key::D => Some(DrawingMode::Dimension),
                        gdk::Key::o | gdk::Key::O => Some(DrawingMode::Offset),
                        gdk::Key::t | gdk::Key::T => Some(DrawingMode::Trim),
                        gdk::Key::e | gdk::Key::E => Some(DrawingMode::Extend),
                        gdk::Key::h | gdk::Key::H => Some(DrawingMode::Hatch),
                        gdk::Key::x | gdk::Key::X => Some(DrawingMode::Text),
                        gdk::Key::r | gdk::Key::R => Some(DrawingMode::Rectangle),
                        gdk::Key::m | gdk::Key::M => Some(DrawingMode::MoveBase),
                        _ => None,
                    };
                    if let Some(mode) = tool {
                        obj.set_tool(mode);
                        return glib::Propagation::Stop;
                    }
                    if key == gdk::Key::s || key == gdk::Key::S {
                        obj.cancel_action(false);
                        return glib::Propagation::Stop;
                    }
                }

                // Ctrl+A = เลือกทั้งหมด
                if is_ctrl && !is_shift && !typing && (key == gdk::Key::a || key == gdk::Key::A) {
                    obj.with_engine(|d| d.select_all());
                    return glib::Propagation::Stop;
                }

                // Ctrl+1 = แผง Properties
                if is_ctrl && !is_shift && key == gdk::Key::_1 {
                    obj.toggle_props();
                    return glib::Propagation::Stop;
                }

                // Save / Save As / Open
                if is_ctrl && (key == gdk::Key::s || key == gdk::Key::S) {
                    if is_shift {
                        obj.save_as_action();
                    } else {
                        obj.save_action();
                    }
                    return glib::Propagation::Stop;
                }
                // Copy / Cut / Paste (Ctrl+Shift+V = วางที่พิกัดเดิม)
                if is_ctrl && !typing {
                    if key == gdk::Key::c || key == gdk::Key::C {
                        obj.copy_action();
                        return glib::Propagation::Stop;
                    }
                    if key == gdk::Key::x || key == gdk::Key::X {
                        obj.cut_action();
                        return glib::Propagation::Stop;
                    }
                    if key == gdk::Key::v || key == gdk::Key::V {
                        obj.paste_action(is_shift);
                        return glib::Propagation::Stop;
                    }
                }
                if is_ctrl && (key == gdk::Key::o || key == gdk::Key::O) {
                    obj.show_open_dialog();
                    return glib::Propagation::Stop;
                }
                if is_ctrl && (key == gdk::Key::p || key == gdk::Key::P) {
                    obj.show_print_dialog();
                    return glib::Propagation::Stop;
                }

                glib::Propagation::Proceed
            }
        ));

        key_ctrl.connect_key_released(glib::clone!(
            #[weak]
            obj,
            move |_, key, _, _| {
                if key == gdk::Key::Shift_L || key == gdk::Key::Shift_R {
                    obj.set_shift(false);
                }
                if key == gdk::Key::space {
                    obj.imp().space_down.set(false);
                }
            }
        ));

        obj.add_controller(key_ctrl);
        // สลับหน้าต่างตอนกด Space ค้าง จะไม่รับ key release → เคลียร์เอง
        obj.connect_is_active_notify(|w| {
            if !w.is_active() {
                w.imp().space_down.set(false);
            }
        });

        // ปิด Revealer เมื่อกดปุ่ม Apply
        self.btn_apply_array.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                let imp = obj.imp();
                let rows = imp.spin_rows.value() as i32;
                let cols = imp.spin_cols.value() as i32;
                let dx = imp.spin_spacing_x.value();
                let dy = imp.spin_spacing_y.value();

                if let Some(page) = imp.tab_view.selected_page() {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        if imp.btn_array_path.is_active() {
                            if let Some(id) = imp.array_path.get() {
                                let (n, dist, divide, align) = obj.array_path_params();
                                d.apply_array_path(id, n, dist, divide, align);
                            }
                        } else if imp.btn_array_polar.is_active() {
                            if let Some((cx, cy)) = imp.array_center.get() {
                                let (n, total, rot) = obj.array_polar_params();
                                d.apply_array_polar(crate::engine::Point { x: cx, y: cy }, n, total, rot);
                            }
                        } else {
                            d.apply_array_grid(rows, cols, dx, dy);
                        }
                        page.child().queue_draw();
                    }
                }

                obj.array_polar_reset();
                imp.revealer_array_ui.set_reveal_child(false);
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(300),
                    glib::clone!(
                        #[weak]
                        imp,
                        move || {
                            imp.right_dock.set_visible_child_name("default");
                            imp.current_mode.set(DrawingMode::Select);
                        }
                    ),
                );
            }
        ));

        self.spin_rows.connect_value_changed(glib::clone!(
            #[weak]
            obj,
            move |spin| {
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        d.array_settings.rows = spin.value() as i32;
                        d.array_settings.anim_spacing_x *= 0.0;
                        d.array_settings.anim_spacing_y *= 0.0;
                        d.array_settings.anim_scale = 0.8;
                    }
                    page.child().queue_draw();
                }
            }
        ));

        self.spin_cols.connect_value_changed(glib::clone!(
            #[weak]
            obj,
            move |spin| {
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        d.array_settings.cols = spin.value() as i32;
                        d.array_settings.anim_spacing_x *= 0.0;
                        d.array_settings.anim_spacing_y *= 0.0;
                        d.array_settings.anim_scale = 0.8;
                    }
                    page.child().queue_draw();
                }
            }
        ));

        self.spin_spacing_x.connect_value_changed(glib::clone!(
            #[weak]
            obj,
            move |spin| {
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        // ส่งค่าเป้าหมายใหม่ไปให้ Engine
                        d.array_settings.spacing_x = spin.value();
                    }
                    page.child().queue_draw();
                }
            }
        ));

        self.spin_spacing_y.connect_value_changed(glib::clone!(
            #[weak]
            obj,
            move |spin| {
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    let pages = obj.imp().pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        // ส่งค่าเป้าหมายใหม่ไปให้ Engine
                        d.array_settings.spacing_y = spin.value();
                    }
                    page.child().queue_draw();
                }
            }
        ));

        obj.setup_array_kinds();

        // ปุ่ม Ortho (F8 / คำสั่ง ortho ไปเปลี่ยนค่า แล้ว sync_tool_buttons ตามให้ปุ่ม)
        self.btn_ortho.connect_toggled(glib::clone!(
            #[weak]
            obj,
            move |btn| {
                obj.imp().ortho.set(btn.is_active());
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().queue_draw();
                }
            }
        ));

        // ตรวจสอบความถูกต้องของปุ่ม Snap
        self.btn_snap.connect_toggled(glib::clone!(
            #[weak]
            obj,
            move |btn| {
                obj.imp().snap_enabled.set(btn.is_active());
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().queue_draw();
                }
            }
        ));

        obj.setup_layout_mode();

        // ลบ Tab
        self.tab_view.connect_close_page(glib::clone!(
            #[weak]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_view, page| {
                let dirty = obj
                    .imp()
                    .pages
                    .borrow()
                    .get(page)
                    .map(|d| d.borrow().dirty)
                    .unwrap_or(false);
                if !dirty {
                    obj.imp().pages.borrow_mut().remove(page);
                    return glib::Propagation::Proceed;
                }
                obj.confirm_close_page(page);
                glib::Propagation::Stop
            }
        ));

        obj.connect_close_request(glib::clone!(
            #[weak]
            obj,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_| {
                if obj.imp().force_close.get() {
                    return glib::Propagation::Proceed;
                }
                let any_dirty = obj.imp().pages.borrow().values().any(|d| d.borrow().dirty);
                if !any_dirty {
                    return glib::Propagation::Proceed;
                }
                obj.confirm_quit();
                glib::Propagation::Stop
            }
        ));

        self.btn_open.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.show_open_dialog()
        ));

        // --- UI Actions ---

        // More shapes: Polygon / Point / Spline
        for (btn, mode) in [
            (&self.btn_shape_polygon, DrawingMode::Polygon),
            (&self.btn_shape_point, DrawingMode::PlacePoint),
            (&self.btn_shape_spline, DrawingMode::Spline),
        ] {
            btn.connect_clicked(glib::clone!(
                #[weak]
                obj,
                move |_| {
                    obj.imp().btn_shapes.popdown();
                    obj.set_tool(mode);
                }
            ));
        }

        // dimension
        self.btn_dim_linear.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_dimension.popdown();
                obj.clear_pending_state();
                obj.imp().current_mode.set(DrawingMode::Dimension);
            }
        ));
        self.btn_dim_radius.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_dimension.popdown();
                obj.set_tool(DrawingMode::DimRadius);
            }
        ));
        self.btn_dim_diameter.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_dimension.popdown();
                obj.set_tool(DrawingMode::DimDiameter);
            }
        ));
        self.btn_dim_style.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_dimension.popdown();
                obj.cmd_dimstyle();
            }
        ));
        self.btn_dim_angular.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_dimension.popdown();
                obj.set_tool(DrawingMode::DimAngular);
            }
        ));

        self.btn_auto_pan.connect_toggled(glib::clone!(
            #[weak]
            obj,
            move |btn| {
                obj.imp().auto_pan_enabled.set(btn.is_active());
            }
        ));

        self.btn_new.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.create_new_tab("Untitled");
            }
        ));

        let layout_action = gtk::gio::SimpleAction::new("layout", None);
        layout_action.connect_activate(glib::clone!(
            #[weak]
            obj,
            move |_, _| obj.layout_command()
        ));
        obj.add_action(&layout_action);

        self.btn_line.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().current_mode.set(DrawingMode::Line);
            }
        ));

        self.btn_circle.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().current_mode.set(DrawingMode::Circle);
            }
        ));

        self.btn_undo.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.undo_action()
        ));
        self.btn_redo.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.redo_action()
        ));
        self.btn_save.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.save_action()
        ));

        self.btn_cancel_array.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                let imp = obj.imp();
                if let Some(page) = imp.tab_view.selected_page() {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        d_ref.borrow_mut().cancel_array_preview();
                    }
                }
                imp.revealer_array_ui.set_reveal_child(false);
                imp.is_cancelling_array.set(true);
                obj.array_polar_reset();
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(300),
                    glib::clone!(
                        #[weak]
                        imp,
                        move || {
                            imp.right_dock.set_visible_child_name("default");
                        }
                    ),
                );
            }
        ));

        self.btn_array.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                let imp = obj.imp();

                // reset anim ให้เริ่มจาก 0 ใหม่ทุกครั้งที่เปิด
                if let Some(page) = imp.tab_view.selected_page() {
                    let pages = imp.pages.borrow();
                    if let Some(d_ref) = pages.get(&page) {
                        let mut d = d_ref.borrow_mut();
                        d.array_settings.anim_spacing_x = 0.0;
                        d.array_settings.anim_spacing_y = 0.0;
                        d.array_settings.anim_scale = 0.0;
                        d.array_settings.target_anim_scale = 1.0;
                    }
                }

                obj.array_polar_reset();
                imp.right_dock.set_visible_child_name("array_settings");
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(50),
                    glib::clone!(
                        #[weak]
                        imp,
                        move || {
                            imp.revealer_array_ui.set_reveal_child(true);
                        }
                    ),
                );
                imp.current_mode.set(DrawingMode::Array);
            }
        ));

        self.btn_select.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.cancel_action(false)
        ));

        self.btn_arc.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Arc)
        ));

        self.btn_polyline.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Polyline)
        ));

        self.btn_offset.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.set_tool(DrawingMode::Offset);
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(120),
                    glib::clone!(
                        #[weak]
                        obj,
                        move || {
                            if obj.imp().current_mode.get() == DrawingMode::Offset {
                                obj.imp().spin_offset_dist.grab_focus();
                            }
                        }
                    ),
                );
            }
        ));

        self.btn_offset_cancel.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.cancel_action(true) // ออก + ยกเลิกการเลือก
        ));

        self.spin_offset_dist.connect_value_changed(glib::clone!(
            #[weak]
            obj,
            move |spin| obj.set_offset_distance(spin.value())
        ));

        // Enter ในช่องกรอก → คืนโฟกัสให้ canvas
        self.spin_offset_dist.connect_activate(glib::clone!(
            #[weak]
            obj,
            move |_| {
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));

        self.btn_offset_done.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.cancel_action(false)
        ));

        self.btn_trim.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Trim)
        ));

        self.btn_extend.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Extend)
        ));

        self.btn_rectangle.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Rectangle)
        ));

        self.btn_ellipse.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Ellipse)
        ));

        self.btn_break.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Break)
        ));

        self.btn_join.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                let n = obj.with_engine(|d| d.join_selected()).unwrap_or(0);
                *obj.imp().offset_msg.borrow_mut() = if n == 0 {
                    "Select lines/polylines that touch end to end, then JOIN (J)".to_string()
                } else {
                    format!("Joined {} group(s)", n)
                };
            }
        ));

        self.btn_move.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::MoveBase)
        ));

        self.btn_copy.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::CopyBase)
        ));

        self.btn_b_make.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_blocks.popdown();
                obj.cmd_block();
            }
        ));

        self.btn_b_insert.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_blocks.popdown();
                obj.cmd_insert();
            }
        ));

        self.btn_b_wblock.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_blocks.popdown();
                obj.cmd_wblock();
            }
        ));

        self.btn_b_file.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_blocks.popdown();
                obj.cmd_insert_file();
            }
        ));

        self.btn_q_dist.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_query.popdown();
                obj.set_tool(DrawingMode::Distance)
            }
        ));

        self.btn_q_area.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_query.popdown();
                obj.set_tool(DrawingMode::Area)
            }
        ));

        self.btn_q_list.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.imp().btn_query.popdown();
                let msg = obj.with_engine(|d| d.list_selected()).unwrap_or_default();
                *obj.imp().offset_msg.borrow_mut() = msg;
            }
        ));

        self.btn_stretch.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Stretch)
        ));

        self.btn_mirror.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Mirror)
        ));

        self.btn_rotate.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Rotate)
        ));

        self.btn_scale.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Scale)
        ));

        self.btn_fillet.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Fillet)
        ));

        self.btn_chamfer.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Chamfer)
        ));

        self.btn_hatch.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Hatch)
        ));

        self.btn_text.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| obj.set_tool(DrawingMode::Text)
        ));

        self.btn_delete.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.delete_action();
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));

        self.cmd_entry.connect_activate(glib::clone!(
            #[weak]
            obj,
            move |entry| {
                let text = entry.text().to_string().to_lowercase().trim().to_string();

                // โหมด Layout: ยอมเฉพาะคำสั่งระดับไฟล์/คลิปบอร์ด (ก่อนตัวจัดการคำสั่งเครื่องมือทั้งหมด)
                if obj.layout_mode()
                    && !matches!(
                        text.as_str(),
                        "layout" | "lay" | "print" | "plot" | "save" | "saveas" | "o" | "open"
                            | "copy" | "cut" | "paste"
                    )
                {
                    entry.set_text("");
                    return;
                }

                // offset / of [ระยะ]  หรือพิมพ์ตัวเลขล้วนตอนอยู่ในโหมด Offset
                {
                    let mut parts = text.split_whitespace();
                    let first = parts.next().unwrap_or("");
                    let handled = if first == "cursorsize" {
                        if let Some(v) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            obj.imp().cursor_size.set(v.clamp(1.0, 100.0));
                        }
                        if let Some(page) = obj.imp().tab_view.selected_page() {
                            page.child().queue_draw();
                        }
                        true
                    } else if matches!(first, "f" | "fillet" | "ch" | "chamfer") {
                        let chamfer = first.starts_with("ch");
                        obj.set_tool(if chamfer { DrawingMode::Chamfer } else { DrawingMode::Fillet });
                        if let Some(v) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            obj.set_corner_value(chamfer, v);
                        }
                        true
                    } else if matches!(
                        obj.imp().current_mode.get(),
                        DrawingMode::Fillet | DrawingMode::Chamfer
                    ) && text.parse::<f64>().is_ok()
                    {
                        let chamfer = obj.imp().current_mode.get() == DrawingMode::Chamfer;
                        obj.set_corner_value(chamfer, text.parse::<f64>().unwrap_or(0.0));
                        true
                    } else if first == "z" || first == "zoom" {
                        if !obj.layout_mode() {
                            match parts.next().map(|a| a.to_lowercase()).as_deref() {
                                None => obj.begin_zoom_prompt(),
                                Some("e") | Some("extents") => obj.zoom_extents(),
                                Some("a") | Some("all") => obj.zoom_all(),
                                Some("w") | Some("window") => obj.begin_zoom_window(),
                                Some("p") | Some("previous") => obj.zoom_previous(),
                                Some(a) => {
                                    if let Ok(k) = a.trim_end_matches('x').parse::<f64>() {
                                        obj.zoom_factor(k);
                                    }
                                }
                            }
                        }
                        true
                    } else if first == "spl" || first == "spline" {
                        obj.set_tool(DrawingMode::Spline);
                        match parts.next() {
                            Some("c") => obj.imp().spline_closed.set(true),
                            Some("o") => obj.imp().spline_closed.set(false),
                            _ => {}
                        }
                        true
                    } else if first == "pol" || first == "polygon" {
                        obj.set_tool(DrawingMode::Polygon);
                        let (mut n, mut circ) = obj.imp().polygon_cfg.get();
                        for a in parts.by_ref() {
                            match a {
                                "c" => circ = true,
                                "i" => circ = false,
                                _ => {
                                    if let Ok(v) = a.parse::<usize>() {
                                        n = v.clamp(3, 1024);
                                    }
                                }
                            }
                        }
                        obj.imp().polygon_cfg.set((n, circ));
                        true
                    } else if first == "of" || first == "offset" {
                        obj.set_tool(DrawingMode::Offset);
                        if let Some(v) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            obj.set_offset_distance(v);
                        }
                        true
                    } else if matches!(
                        obj.imp().current_mode.get(),
                        DrawingMode::MoveBase | DrawingMode::CopyBase
                    ) && obj.imp().start_pos.get().is_some()
                        && obj.apply_typed_displacement(&text)
                    {
                        true
                    } else if matches!(
                        obj.imp().current_mode.get(),
                        DrawingMode::Rotate | DrawingMode::Scale
                    ) && obj.imp().start_pos.get().is_some()
                        && text.parse::<f64>().is_ok()
                    {
                        obj.apply_typed_transform(text.parse::<f64>().unwrap_or(0.0));
                        true
                    } else if obj.imp().current_mode.get() == DrawingMode::Offset {
                        match text.parse::<f64>() {
                            Ok(v) => {
                                obj.set_offset_distance(v);
                                true
                            }
                            Err(_) => false,
                        }
                    } else {
                        false
                    };
                    if handled {
                        entry.set_text("");
                        if let Some(page) = obj.imp().tab_view.selected_page() {
                            page.child().grab_focus();
                        }
                        return;
                    }
                }

                if let Some(page) = obj.imp().tab_view.selected_page() {
                    let (w, h) = (page.child().width() as f64, page.child().height() as f64);

                    // โหมด Layout: ยอมเฉพาะคำสั่งระดับไฟล์/คลิปบอร์ด
                    let allowed_in_layout = matches!(
                        text.as_str(),
                        "layout" | "lay" | "print" | "plot" | "save" | "saveas" | "o" | "open"
                            | "copy" | "cut" | "paste"
                    );
                    if obj.layout_mode() && !allowed_in_layout {
                        entry.set_text("");
                        return;
                    }

                    match text.as_str() {
                        "fit" => {
                            let pages = obj.imp().pages.borrow();
                            if let Some(d_ref) = pages.get(&page) {
                                d_ref.borrow_mut().zoom_to_fit(w, h);
                            }
                        }
                        "z" => {
                            let pages = obj.imp().pages.borrow();
                            if let Some(d_ref) = pages.get(&page) {
                                let mut d = d_ref.borrow_mut();
                                let (mx, my) = obj.imp().mouse_pos.get();
                                let (wx, wy) = d.camera.screen_to_world(mx, my);
                                d.camera.zoom_to_point(wx, wy, (w, h), 1.5);
                            }
                        }
                        "ze" | "extents" => {
                            let pages = obj.imp().pages.borrow();
                            if let Some(d_ref) = pages.get(&page) {
                                d_ref.borrow_mut().zoom_to_extents(w, h);
                            }
                        }
                        "s" | "select" => obj.set_tool(DrawingMode::Select),
                        "l" | "line" => obj.set_tool(DrawingMode::Line),
                        "c" | "circle" => obj.set_tool(DrawingMode::Circle),
                        "ortho" | "or" => {
                            let o = &obj.imp().ortho;
                            o.set(!o.get());
                            page.child().queue_draw();
                        }
                        "u" | "undo" => obj.undo_action(),
                        "r" | "redo" => obj.redo_action(),
                        "save" => obj.save_action(),
                        "saveas" => obj.save_as_action(),
                        "o" | "open" => obj.show_open_dialog(),
                        "print" | "plot" => obj.show_print_dialog(),
                        "layout" | "lay" => obj.layout_command(),
                        "copy" => obj.copy_action(),
                        "cut" => obj.cut_action(),
                        "paste" => obj.paste_action(false),
                        "a" | "arc" => obj.set_tool(DrawingMode::Arc),
                        "pl" | "pline" | "polyline" => obj.set_tool(DrawingMode::Polyline),
                        "tr" | "trim" => obj.set_tool(DrawingMode::Trim),
                        "ex" | "extend" => obj.set_tool(DrawingMode::Extend),
                        "mi" | "mirror" => obj.set_tool(DrawingMode::Mirror),
                        "ro" | "rotate" => obj.set_tool(DrawingMode::Rotate),
                        "sc" | "scale" => obj.set_tool(DrawingMode::Scale),
                        "h" | "hatch" => obj.set_tool(DrawingMode::Hatch),
                        "tx" | "text" => obj.set_tool(DrawingMode::Text),
                        "rec" | "rect" | "rectangle" => obj.set_tool(DrawingMode::Rectangle),
                        "el" | "ellipse" => obj.set_tool(DrawingMode::Ellipse),
                        "po" | "point" => obj.set_tool(DrawingMode::PlacePoint),
                        "br" | "break" => obj.set_tool(DrawingMode::Break),
                        "st" | "stretch" => obj.set_tool(DrawingMode::Stretch),
                        "m" | "move" => obj.set_tool(DrawingMode::MoveBase),
                        "co" | "cp" => obj.set_tool(DrawingMode::CopyBase),
                        "b" | "block" => obj.cmd_block(),
                        "i" | "insert" => obj.cmd_insert(),
                        "wb" | "wblock" => obj.cmd_wblock(),
                        "if" | "insertfile" => obj.cmd_insert_file(),
                        "ma" | "match" | "matchprop" => obj.cmd_match(),
                        "di" | "dist" | "distance" => obj.set_tool(DrawingMode::Distance),
                        "dr" | "dimradius" => obj.set_tool(DrawingMode::DimRadius),
                        "dd" | "dimdiameter" => obj.set_tool(DrawingMode::DimDiameter),
                        "da" | "dimangular" => obj.set_tool(DrawingMode::DimAngular),
                        "dimstyle" | "dst" => obj.cmd_dimstyle(),
                        "aa" | "area" => obj.set_tool(DrawingMode::Area),
                        "li" | "list" => {
                            let msg = obj
                                .with_engine(|d| d.list_selected())
                                .unwrap_or_default();
                            *obj.imp().offset_msg.borrow_mut() = msg;
                        }
                        "j" | "join" => {
                            let n = obj.with_engine(|d| d.join_selected()).unwrap_or(0);
                            *obj.imp().offset_msg.borrow_mut() = if n == 0 {
                                "Select lines/polylines that touch end to end, then JOIN (J)".to_string()
                            } else {
                                format!("Joined {} group(s)", n)
                            };
                        }
                        "del" | "delete" | "erase" => obj.delete_action(),
                        "xp" | "explode" => {
                            let n = obj.with_engine(|d| d.explode_selected()).unwrap_or(0);
                            *obj.imp().offset_msg.borrow_mut() = if n == 0 {
                                "Select polylines, splines or blocks first, then EXPLODE (XP)".to_string()
                            } else {
                                format!("Exploded {} object(s)", n)
                            };
                        }
                        "pr" | "prop" | "props" | "properties" => obj.toggle_props(),
                        "la" | "layer" | "layers" => {
                            let b = &obj.imp().btn_layers;
                            b.set_active(!b.is_active());
                        }
                        "ar" | "array" => {
                            let imp = obj.imp();
                            if let Some(page) = imp.tab_view.selected_page() {
                                let pages = imp.pages.borrow();
                                if let Some(d_ref) = pages.get(&page) {
                                    let mut d = d_ref.borrow_mut();
                                    d.array_settings.anim_spacing_x = 0.0;
                                    d.array_settings.anim_spacing_y = 0.0;
                                    d.array_settings.anim_scale = 0.0;
                                    d.array_settings.target_anim_scale = 1.0;
                                }
                            }

                            obj.array_polar_reset();
                imp.right_dock.set_visible_child_name("array_settings");
                            glib::timeout_add_local_once(
                                std::time::Duration::from_millis(50),
                                glib::clone!(
                                    #[weak]
                                    imp,
                                    move || {
                                        imp.revealer_array_ui.set_reveal_child(true);
                                    }
                                ),
                            );
                            imp.current_mode.set(DrawingMode::Array);
                            imp.array_base_pos.set(None);
                            println!("Mode: ARRAY - Click base point");
                        }
                        _ => {
                            println!("Unknown command: {}", text);
                        }
                    }
                }
                entry.set_text("");
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));

        self.tab_view.connect_selected_page_notify(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.clear_pending_state();
                obj.imp().zoom_prev.borrow_mut().clear();
                obj.refresh_layers();
                obj.mode_file_changed();
            }
        ));

        self.layer_list.connect_row_selected(glib::clone!(
            #[weak]
            obj,
            move |_, row| {
                if obj.imp().building_layers.get() {
                    return;
                }
                if let Some(row) = row {
                    let i = row.index() as usize;
                    obj.with_engine(|d| d.set_current_layer(i));
                    obj.sync_line_style_ui();
                }
            }
        ));

        self.btn_layer_add.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.with_engine(|d| {
                    let i = d.add_layer();
                    d.set_current_layer(i);
                });
                obj.refresh_layers();
            }
        ));

        self.btn_layer_move.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.with_engine(|d| d.move_selected_to_layer());
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));

        obj.build_line_style_ui();
        obj.build_selection_style_ui();

        // สร้างหน้าแรกทันที
        obj.create_new_tab("Drawing 1");

        // เซฟสำรองทุก 2 นาที + ถามกู้คืนถ้าครั้งก่อนปิดผิดปกติ
        obj.start_autosave();
        crate::preferences::startup_update_check(obj.upcast_ref());
        glib::timeout_add_local_once(
            std::time::Duration::from_millis(600),
            glib::clone!(
                #[weak]
                obj,
                move || obj.check_recovery()
            ),
        );

        self.btn_line.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.clear_pending_state();
                obj.imp().current_mode.set(DrawingMode::Line);
            }
        ));

        self.btn_circle.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.clear_pending_state();
                obj.imp().current_mode.set(DrawingMode::Circle);
            }
        ));
    }
}

impl WidgetImpl for DraftingWindow {}
impl WindowImpl for DraftingWindow {}
impl ApplicationWindowImpl for DraftingWindow {}
impl AdwApplicationWindowImpl for DraftingWindow {}
