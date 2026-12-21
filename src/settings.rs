//! ค่าตั้งค่าของผู้ใช้ (หน้า Preferences) เก็บเป็น key-file ที่ `<config>/drafting/settings.ini`
//! ธีมกับเลย์เอาต์ dock มีไฟล์ของตัวเองอยู่แล้ว (theme.rs / dock.rs) จึงไม่ซ้ำที่นี่
use std::cell::RefCell;

use gtk::glib;

const GROUP: &str = "settings";

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub autosave: bool,
    pub autosave_secs: u32,
    pub layout_backdrop: bool,
    /// Snap เริ่มต้นเมื่อเปิดโปรแกรม
    pub snap_on: bool,
    pub snap_endpoint: bool,
    pub snap_midpoint: bool,
    pub snap_center: bool,
    pub snap_quadrant: bool,
    pub snap_intersection: bool,
    pub snap_perp: bool,
    pub snap_tangent: bool,
    pub snap_nearest: bool,
    pub check_updates: bool,
    /// เวลา (unix วินาที) ที่ตรวจอัปเดตอัตโนมัติครั้งล่าสุด
    pub last_update_check: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autosave: true,
            autosave_secs: 120,
            layout_backdrop: true,
            snap_on: true,
            snap_endpoint: true,
            snap_midpoint: true,
            snap_center: true,
            snap_quadrant: true,
            snap_intersection: true,
            snap_perp: true,
            snap_tangent: true,
            snap_nearest: false,
            check_updates: false,
            last_update_check: 0,
        }
    }
}

/// ช่วงเวลา autosave ที่เลือกได้ (วินาที)
pub const AUTOSAVE_CHOICES: [u32; 5] = [15, 30, 60, 120, 300];

fn path() -> std::path::PathBuf {
    glib::user_config_dir().join("drafting").join("settings.ini")
}

fn load() -> Settings {
    let mut s = Settings::default();
    let kf = glib::KeyFile::new();
    if kf.load_from_file(path(), glib::KeyFileFlags::NONE).is_err() {
        return s;
    }
    let b = |k: &str, d: bool| kf.boolean(GROUP, k).unwrap_or(d);
    s.autosave = b("autosave", s.autosave);
    s.layout_backdrop = b("layout_backdrop", s.layout_backdrop);
    s.snap_on = b("snap_on", s.snap_on);
    s.snap_endpoint = b("snap_endpoint", s.snap_endpoint);
    s.snap_midpoint = b("snap_midpoint", s.snap_midpoint);
    s.snap_center = b("snap_center", s.snap_center);
    s.snap_quadrant = b("snap_quadrant", s.snap_quadrant);
    s.snap_intersection = b("snap_intersection", s.snap_intersection);
    s.snap_perp = b("snap_perp", s.snap_perp);
    s.snap_tangent = b("snap_tangent", s.snap_tangent);
    s.snap_nearest = b("snap_nearest", s.snap_nearest);
    s.check_updates = b("check_updates", s.check_updates);
    if let Ok(v) = kf.integer(GROUP, "autosave_secs") {
        // รับเฉพาะค่าที่เลือกได้ในหน้าตั้งค่า กันไฟล์ที่แก้มือใส่ 0 แล้ว autosave รัวทุกวินาที
        if AUTOSAVE_CHOICES.contains(&(v as u32)) {
            s.autosave_secs = v as u32;
        }
    }
    if let Ok(v) = kf.int64(GROUP, "last_update_check") {
        s.last_update_check = v;
    }
    s
}

fn save(s: &Settings) {
    let kf = glib::KeyFile::new();
    let mut b = |k: &str, v: bool| kf.set_boolean(GROUP, k, v);
    b("autosave", s.autosave);
    b("layout_backdrop", s.layout_backdrop);
    b("snap_on", s.snap_on);
    b("snap_endpoint", s.snap_endpoint);
    b("snap_midpoint", s.snap_midpoint);
    b("snap_center", s.snap_center);
    b("snap_quadrant", s.snap_quadrant);
    b("snap_intersection", s.snap_intersection);
    b("snap_perp", s.snap_perp);
    b("snap_tangent", s.snap_tangent);
    b("snap_nearest", s.snap_nearest);
    b("check_updates", s.check_updates);
    kf.set_integer(GROUP, "autosave_secs", s.autosave_secs as i32);
    kf.set_int64(GROUP, "last_update_check", s.last_update_check);
    let p = path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = kf.save_to_file(p);
}

thread_local! {
    static CUR: RefCell<Option<Settings>> = const { RefCell::new(None) };
}

/// ค่าปัจจุบัน (โหลดจากไฟล์ครั้งแรกที่เรียก)
pub fn get() -> Settings {
    CUR.with(|c| c.borrow_mut().get_or_insert_with(load).clone())
}

/// แก้ค่าแล้วบันทึกลงไฟล์ทันที
pub fn update(f: impl FnOnce(&mut Settings)) {
    CUR.with(|c| {
        let mut c = c.borrow_mut();
        let s = c.get_or_insert_with(load);
        f(s);
        save(s);
    });
}
