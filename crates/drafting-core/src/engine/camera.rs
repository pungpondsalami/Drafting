//! กล้อง: ซูม/เลื่อน และแปลงพิกัดจอ <-> แบบ
use super::*;

/// ช่วงซูม (พิกเซลต่อ 1 หน่วยของแบบ = mm)
pub const MIN_SCALE: f64 = 0.0002;

pub const MAX_SCALE: f64 = 5000.0;

/// Cairo รับพิกัดหน้าจอได้ราว ±8 ล้านพิกเซล: เผื่อไว้ครึ่งหนึ่งสำหรับปลายเส้นที่อยู่นอกจอ
pub(super) const SAFE_SCREEN_PX: f64 = 4.0e6;

#[derive(Debug)]
pub struct Camera {
    pub scale: f64,
    pub target_scale: f64,
    pub zoom_index: usize,
    pub offset: (f64, f64),
    pub target_offset: (f64, f64),
    /// เพดานซูมเข้าตอนนี้ (Engine ปรับตามขนาดแบบ)
    pub max_scale: f64,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            scale: 1.0,
            target_scale: 1.0,
            zoom_index: 0,
            offset: (0.0, 0.0),
            target_offset: (0.0, 0.0),
            max_scale: 50.0,
        }
    }

    pub fn update(&mut self, dt: f64) -> bool {
        let lerp_factor = (dt * 10.0).min(1.0);
        let mut changed = false;

        // scale กับ offset ต้องเดินพร้อมกันและหยุดพร้อมกันเสมอ
        // (ซูมลึก offset มีค่าเป็นล้านพิกเซล ถ้า scale หยุดก่อน offset จะไถลต่อจนภาพส่าย)
        let scale_ratio = (self.scale / self.target_scale).ln().abs();
        let dx = self.target_offset.0 - self.offset.0;
        let dy = self.target_offset.1 - self.offset.1;

        if scale_ratio > 0.00001 || dx.abs() > 0.01 || dy.abs() > 0.01 {
            self.scale += (self.target_scale - self.scale) * lerp_factor;
            self.offset.0 += dx * lerp_factor;
            self.offset.1 += dy * lerp_factor;
            changed = true;
        } else {
            self.scale = self.target_scale;
            self.offset = self.target_offset;
        }

        changed
    }

    pub fn screen_to_world(&self, x: f64, y: f64) -> (f64, f64) {
        let wx = (x - self.offset.0) / self.scale;
        let wy = -(y - self.offset.1) / self.scale;
        (wx, wy)
    }

    pub fn world_to_screen(&self, x: f64, y: f64) -> (f64, f64) {
        let sx = x * self.scale + self.offset.0;
        let sy = -y * self.scale + self.offset.1;
        (sx, sy)
    }

    fn screen_to_world_target(&self, x: f64, y: f64) -> (f64, f64) {
        let wx = (x - self.target_offset.0) / self.target_scale;
        let wy = -(y - self.target_offset.1) / self.target_scale;
        (wx, wy)
    }

    pub fn focus_on_area(&mut self, min_p: Point, max_p: Point, screen_size: (f64, f64)) {
        let center_world = ((min_p.x + max_p.x) / 2.0, (min_p.y + max_p.y) / 2.0);
        let world_w = (max_p.x - min_p.x).max(1.0); // กันหารศูนย์
        let world_h = (max_p.y - min_p.y).max(1.0);
        let scale_x = (screen_size.0 * 0.9) / world_w;
        let scale_y = (screen_size.1 * 0.9) / world_h;
        self.target_scale = scale_x.min(scale_y);
        self.target_offset.0 = (screen_size.0 / 2.0) - (center_world.0 * self.target_scale);
        self.target_offset.1 = (screen_size.1 / 2.0) + (center_world.1 * self.target_scale);
    }

    pub fn zoom_in_at(&mut self, screen_x: f64, screen_y: f64) {
        let (wx, wy) = self.screen_to_world_target(screen_x, screen_y);
        self.target_scale = (self.target_scale * 1.2).min(self.max_scale);
        self.target_offset.0 = screen_x - (wx * self.target_scale);
        self.target_offset.1 = screen_y - (-wy * self.target_scale);
    }

    pub fn zoom_out_at(&mut self, screen_x: f64, screen_y: f64) {
        let (wx, wy) = self.screen_to_world_target(screen_x, screen_y);
        self.target_scale = (self.target_scale / 1.2).max(MIN_SCALE);
        self.target_offset.0 = screen_x - (wx * self.target_scale);
        self.target_offset.1 = screen_y - (-wy * self.target_scale);
    }

    pub fn zoom_to_point(
        &mut self,
        world_x: f64,
        world_y: f64,
        screen_size: (f64, f64),
        factor: f64,
    ) {
        self.target_scale *= factor;
        self.target_scale = self.target_scale.clamp(MIN_SCALE, self.max_scale);
        let center_x = screen_size.0 / 2.0;
        let center_y = screen_size.1 / 2.0;
        self.target_offset = (
            center_x - (world_x * self.target_scale),
            center_y + (world_y * self.target_scale),
        );
    }
}
