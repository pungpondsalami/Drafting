use drafting_core::engine::*;
use drafting_core::geom::polygon;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn pts(d: ElementData) -> (Vec<Point>, bool) {
    match d {
        ElementData::Polyline { points, closed } => (points, closed),
        _ => panic!("not a polyline"),
    }
}

fn dist(a: Point, b: Point) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

#[test]
fn inscribed_square_has_corner_at_click() {
    let (v, closed) = pts(polygon(p(0.0, 0.0), p(10.0, 0.0), 4, false).unwrap());
    assert!(closed);
    assert_eq!(v.len(), 4);
    assert!(dist(v[0], p(10.0, 0.0)) < 1e-9);
    assert!(dist(v[1], p(0.0, 10.0)) < 1e-9);
    // ด้านเท่ากันทุกด้าน
    let s = dist(v[0], v[1]);
    for i in 0..4 {
        assert!((dist(v[i], v[(i + 1) % 4]) - s).abs() < 1e-9);
    }
}

#[test]
fn circumscribed_has_side_midpoint_at_click() {
    let (v, _) = pts(polygon(p(0.0, 0.0), p(5.0, 0.0), 6, true).unwrap());
    assert_eq!(v.len(), 6);
    // กลางด้านที่ 0 อยู่ที่จุดคลิก และระยะจากศูนย์กลางถึงทุกด้าน = 5
    let m = p((v[0].x + v[1].x) / 2.0, (v[0].y + v[1].y) / 2.0);
    assert!(dist(m, p(5.0, 0.0)) < 1e-9);
    for i in 0..6 {
        let (a, b) = (v[i], v[(i + 1) % 6]);
        let mid = p((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        assert!((dist(mid, p(0.0, 0.0)) - 5.0).abs() < 1e-9);
    }
}

#[test]
fn rotated_and_offset_center() {
    let (v, _) = pts(polygon(p(3.0, 4.0), p(3.0, 9.0), 5, false).unwrap());
    assert!(dist(v[0], p(3.0, 9.0)) < 1e-9);
    for q in &v {
        assert!((dist(*q, p(3.0, 4.0)) - 5.0).abs() < 1e-9);
    }
}

#[test]
fn rejects_bad_input() {
    assert!(polygon(p(0.0, 0.0), p(0.0, 0.0), 6, false).is_none());
    assert!(polygon(p(0.0, 0.0), p(1.0, 0.0), 2, false).is_none());
    assert!(polygon(p(0.0, 0.0), p(1.0, 0.0), 2000, true).is_none());
}
