use drafting_core::engine::Point;
use drafting_core::nurbs::*;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn d(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn wavy(n: usize) -> Vec<Point> {
    (0..n).map(|i| p(i as f64 * 3.0 + (i % 3) as f64, ((i * 7) % 11) as f64 - 5.0)).collect()
}

#[test]
fn passes_through_fit_points() {
    for n in [2usize, 3, 4, 5, 10, 50, 200] {
        let fit = wavy(n);
        let b = interpolate(&fit).unwrap_or_else(|| panic!("n={n}"));
        assert_eq!(b.ctrl.len(), n + 2);
        assert_eq!(b.knots.len(), b.ctrl.len() + 4);
        let poly = b.sample();
        // เส้นโค้งผ่านทุกจุด fit: ตัวอย่างที่ใกล้ที่สุดต้องห่างน้อยมาก (ตรวจที่จุด eval ตรง ๆ)
        let sd: Vec<f64> = fit
            .iter()
            .map(|q| {
                // ค้นหาพารามิเตอร์ใกล้ที่สุดแบบละเอียดบนจุดตัวอย่างแล้ว refine
                let (mut best, mut bu) = (f64::MAX, 0.0);
                for k in 0..=2000 {
                    let u = k as f64 / 2000.0;
                    let dd = d(b.eval(u), *q);
                    if dd < best {
                        best = dd;
                        bu = u;
                    }
                }
                let mut step = 1.0 / 2000.0;
                while step > 1e-12 {
                    for cand in [bu - step, bu + step] {
                        let c = cand.clamp(0.0, 1.0);
                        let dd = d(b.eval(c), *q);
                        if dd < best {
                            best = dd;
                            bu = c;
                        }
                    }
                    step /= 2.0;
                }
                best
            })
            .collect();
        assert!(sd.iter().all(|v| *v < 1e-6), "n={n} max={:?}", sd.iter().cloned().fold(0.0, f64::max));
        assert!(poly.len() > fit.len());
        assert!(d(poly[0], fit[0]) < 1e-9);
        assert!(d(*poly.last().unwrap(), *fit.last().unwrap()) < 1e-9);
    }
}

#[test]
fn natural_ends_have_zero_curvature() {
    let b = interpolate(&wavy(8)).unwrap();
    let h = 1e-3;
    let second = |u: f64| {
        let (c0, c1, c2) = (b.eval(u - h), b.eval(u), b.eval(u + h));
        ((c2.x - 2.0 * c1.x + c0.x) / (h * h)).hypot((c2.y - 2.0 * c1.y + c0.y) / (h * h))
    };
    let mid = second(0.5);
    // ปลายใช้ผลต่างด้านเดียวจึงมีความคลาดเคลื่อนบ้าง: ต้องเล็กกว่าช่วงกลางมาก
    let (c0, c1, c2) = (b.eval(0.0), b.eval(h), b.eval(2.0 * h));
    let start = ((c2.x - 2.0 * c1.x + c0.x) / (h * h)).hypot((c2.y - 2.0 * c1.y + c0.y) / (h * h));
    assert!(start < 0.05 * mid, "start={start} mid={mid}");
}

#[test]
fn degenerate_inputs() {
    assert!(interpolate(&[p(0.0, 0.0)]).is_none());
    assert!(interpolate(&[p(1.0, 1.0), p(1.0, 1.0)]).is_none());
    assert!(interpolate(&wavy(MAX_FIT + 1)).is_none());
    // จุดซ้ำติดกันถูกตัด
    let b = interpolate(&[p(0.0, 0.0), p(0.0, 0.0), p(5.0, 0.0), p(5.0, 5.0)]).unwrap();
    assert_eq!(b.ctrl.len(), 3 + 2);
    // spline_polyline ถอยเป็นเส้นตรงต่อจุดเมื่อสร้างไม่ได้
    assert_eq!(spline_polyline(&wavy(MAX_FIT + 1)).len(), MAX_FIT + 1);
}

#[test]
fn straight_points_stay_straight() {
    let fit: Vec<Point> = (0..6).map(|i| p(i as f64 * 2.0, i as f64 * 2.0)).collect();
    let b = interpolate(&fit).unwrap();
    for q in b.sample() {
        assert!((q.x - q.y).abs() < 1e-9);
    }
}
