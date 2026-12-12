//! สถานะแอนิเมชันของเครื่องมือ (Mirror, Rotate/Scale, Fillet/Chamfer, Offset)
//! ผลลัพธ์ถูกใส่ลงแบบทันที แอนิเมชันเล่นตามหลังเป็นภาพลวงตา

pub(super) const OFFSET_ANIM_SECS: f64 = 0.12;
pub(super) const MIRROR_ANIM_SECS: f64 = 0.25;

#[derive(Debug, Clone)]
pub struct MirrorAnim {
    pub ids: Vec<u64>,
    pub a: (f64, f64),
    pub b: (f64, f64),
    pub keep: bool,
    pub boxed: bool, // เลือกเยอะ → เล่นแอนิเมชันเฉพาะกรอบ
    pub start_us: Option<i64>,
    pub t: f64, // 0.0 → 1.0
}
pub(super) const XFORM_ANIM_SECS: f64 = 0.3;
pub(super) const CORNER_ANIM_SECS: f64 = 0.12; // fade ของ ghost หลังคลิก
pub(super) const CORNER_PREVIEW_SECS: f64 = 0.15; // มุมยุบตอนพรีวิว

/// แอนิเมชัน Rotate / Scale ตอนยืนยัน (ghost ขยับ แล้วค่อยแปลงจริงเมื่อจบ)
#[derive(Debug, Clone)]
pub struct XformAnim {
    pub rotate: bool, // false = scale
    pub ids: Vec<u64>,
    pub base: (f64, f64),
    pub value: f64, // มุม (เรเดียน) หรือตัวคูณ
    pub keep: bool,
    pub boxed: bool,
    pub start_us: Option<i64>,
    pub t: f64,
}
/// พรีวิว Fillet / Chamfer ตอนเมาส์อยู่บนเส้นที่สอง
#[derive(Debug, Clone)]
pub struct CornerPrev {
    pub info: crate::engine::CornerInfo,
    pub key: (u64, i32, i32), // เส้นที่สอง + ฝั่งที่เก็บ: เปลี่ยนแล้วเล่นแอนิเมชันใหม่
    pub last_us: Option<i64>,
    pub t: f64,   // 0 = มุมเดิม, 1 = ผลลัพธ์เต็ม
    pub dir: f64, // +1 ยุบเข้าหาผลลัพธ์, -1 คลายกลับ (เมาส์ออกจากเส้น)
}
pub(super) const OFFSET_FLIP_SECS: f64 = 0.04;

#[derive(Debug, Clone, Copy)]
pub struct OffsetAnim {
    pub source: u64,
    pub new_id: u64, // วัตถุที่ offset ได้ (ซ่อนไว้ระหว่างแอนิเมชัน)
    pub side: (f64, f64),
    pub dist: f64,
    pub start_us: Option<i64>,
    pub t: f64, // 0.0 → 1.0
}
