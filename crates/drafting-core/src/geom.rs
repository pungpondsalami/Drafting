//! ฟังก์ชันเรขาคณิตเล็ก ๆ ที่เครื่องมือวาดใช้
use crate::engine::{ElementData, Point};

/// วงรีในกรอบสี่เหลี่ยม (กรอบจัตุรัส = วงกลม); วงรีเก็บเป็น polyline ปิด 128 จุด
pub fn ellipse_in_box(x0: f64, y0: f64, x1: f64, y1: f64) -> ElementData {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (rx, ry) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    if (rx - ry).abs() <= 1e-9 * rx.max(ry) {
        return ElementData::Circle { center: Point { x: cx, y: cy }, radius: rx };
    }
    const N: usize = 128;
    let points = (0..N)
        .map(|i| {
            let t = std::f64::consts::TAU * i as f64 / N as f64;
            Point { x: cx + rx * t.cos(), y: cy + ry * t.sin() }
        })
        .collect();
    ElementData::Polyline { points, closed: true }
}

/// ปัดเป็นเลขกลม 1 / 2 / 5 × 10^n ที่ใกล้ที่สุด
pub fn nice_number(x: f64) -> f64 {
    if !(x > 0.0 && x.is_finite()) {
        return 2.5;
    }
    let p = 10f64.powf(x.log10().floor());
    let m = x / p;
    let n = if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    };
    n * p
}
