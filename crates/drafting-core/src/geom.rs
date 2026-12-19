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

/// รูปหลายเหลี่ยมด้านเท่า `sides` ด้าน (3..=1024) รอบจุด `center` เป็น polyline ปิด
/// - `circumscribed = false`: `to` คือมุมหนึ่งของรูป (รูปอยู่ในวงกลมรัศมี |to-center|)
/// - `circumscribed = true`: `to` คือกลางด้านหนึ่ง (รูปอยู่นอกวงกลมรัศมี |to-center|)
/// None ถ้า `to` ทับจุดศูนย์กลาง หรือจำนวนด้านผิด
pub fn polygon(center: Point, to: Point, sides: usize, circumscribed: bool) -> Option<ElementData> {
    if !(3..=1024).contains(&sides) {
        return None;
    }
    let (dx, dy) = (to.x - center.x, to.y - center.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 1e-9 {
        return None;
    }
    let a = dy.atan2(dx);
    let step = std::f64::consts::TAU / sides as f64;
    let (r, a0) = if circumscribed {
        (d / (step / 2.0).cos(), a - step / 2.0)
    } else {
        (d, a)
    };
    let points = (0..sides)
        .map(|i| {
            let t = a0 + step * i as f64;
            Point { x: center.x + r * t.cos(), y: center.y + r * t.sin() }
        })
        .collect();
    Some(ElementData::Polyline { points, closed: true })
}

/// เส้นโค้งเรียบผ่านทุกจุดที่ให้ (centripetal Catmull-Rom) เก็บเป็น polyline ที่แบ่งจุดถี่ ๆ
/// เหมือนวงรี; จุดซ้ำติดกันถูกตัดทิ้ง None ถ้าเหลือจุดน้อยเกินไป (เปิด < 2, ปิด < 3)
pub fn spline_through(fit: &[Point], closed: bool) -> Option<ElementData> {
    const SAMPLES: usize = 16;
    let mut p: Vec<Point> = Vec::with_capacity(fit.len());
    for q in fit {
        if p.last().map_or(true, |l| (l.x - q.x).hypot(l.y - q.y) > 1e-9) {
            p.push(*q);
        }
    }
    if closed && p.len() > 1 && (p[0].x - p[p.len() - 1].x).hypot(p[0].y - p[p.len() - 1].y) <= 1e-9 {
        p.pop();
    }
    let n = p.len();
    if n < if closed { 3 } else { 2 } {
        return None;
    }
    if n == 2 {
        return Some(ElementData::Polyline { points: p, closed: false });
    }
    let at = |i: isize| -> Point {
        if closed {
            p[i.rem_euclid(n as isize) as usize]
        } else if i < 0 {
            Point { x: 2.0 * p[0].x - p[1].x, y: 2.0 * p[0].y - p[1].y }
        } else if i as usize >= n {
            Point { x: 2.0 * p[n - 1].x - p[n - 2].x, y: 2.0 * p[n - 1].y - p[n - 2].y }
        } else {
            p[i as usize]
        }
    };
    let segs = if closed { n } else { n - 1 };
    let mut out: Vec<Point> = Vec::with_capacity(segs * SAMPLES + 1);
    for s in 0..segs as isize {
        let (p0, p1, p2, p3) = (at(s - 1), at(s), at(s + 1), at(s + 2));
        let knot = |a: Point, b: Point| (a.x - b.x).hypot(a.y - b.y).max(1e-12).sqrt();
        let t0 = 0.0;
        let t1 = t0 + knot(p0, p1);
        let t2 = t1 + knot(p1, p2);
        let t3 = t2 + knot(p2, p3);
        let lerp = |a: Point, b: Point, ta: f64, tb: f64, t: f64| -> Point {
            let w = (t - ta) / (tb - ta);
            Point { x: a.x + (b.x - a.x) * w, y: a.y + (b.y - a.y) * w }
        };
        for k in 0..SAMPLES {
            let t = t1 + (t2 - t1) * k as f64 / SAMPLES as f64;
            let a1 = lerp(p0, p1, t0, t1, t);
            let a2 = lerp(p1, p2, t1, t2, t);
            let a3 = lerp(p2, p3, t2, t3, t);
            let b1 = lerp(a1, a2, t0, t2, t);
            let b2 = lerp(a2, a3, t1, t3, t);
            out.push(lerp(b1, b2, t1, t2, t));
        }
    }
    if !closed {
        out.push(p[n - 1]);
    }
    Some(ElementData::Polyline { points: out, closed })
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
