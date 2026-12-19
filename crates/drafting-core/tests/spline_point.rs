use drafting_core::engine::*;
use drafting_core::geom::spline_through;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn pts(d: ElementData) -> (Vec<Point>, bool) {
    match d {
        ElementData::Polyline { points, closed } => (points, closed),
        _ => panic!("not a polyline"),
    }
}

fn passes(v: &[Point], q: Point) -> bool {
    v.iter().any(|a| (a.x - q.x).hypot(a.y - q.y) < 1e-9)
}

#[test]
fn open_spline_passes_through_fit_points() {
    let fit = [p(0.0, 0.0), p(5.0, 4.0), p(10.0, 0.0), p(15.0, 5.0)];
    let (v, closed) = pts(spline_through(&fit, false).unwrap());
    assert!(!closed);
    for q in fit {
        assert!(passes(&v, q), "{:?}", q);
    }
    assert!((v[0].x).abs() < 1e-9 && (v.last().unwrap().x - 15.0).abs() < 1e-9);
    assert_eq!(v.len(), 3 * 16 + 1);
}

#[test]
fn closed_spline_wraps() {
    let fit = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)];
    let (v, closed) = pts(spline_through(&fit, true).unwrap());
    assert!(closed);
    assert_eq!(v.len(), 4 * 16);
    for q in fit {
        assert!(passes(&v, q));
    }
}

#[test]
fn collinear_and_two_points_stay_straight() {
    let (v, _) = pts(spline_through(&[p(0.0, 0.0), p(5.0, 0.0), p(10.0, 0.0)], false).unwrap());
    assert!(v.iter().all(|q| q.y.abs() < 1e-9));
    let (v, _) = pts(spline_through(&[p(0.0, 0.0), p(4.0, 3.0)], false).unwrap());
    assert_eq!(v.len(), 2);
}

#[test]
fn duplicates_and_too_few_points() {
    assert!(spline_through(&[p(1.0, 1.0), p(1.0, 1.0)], false).is_none());
    assert!(spline_through(&[p(0.0, 0.0), p(1.0, 0.0)], true).is_none());
    // จุดสุดท้ายซ้ำจุดแรก (ปิดเอง) ไม่ทำให้เกิดจุดซ้อน
    let (v, closed) =
        pts(spline_through(&[p(0.0, 0.0), p(5.0, 5.0), p(10.0, 0.0), p(0.0, 0.0)], true).unwrap());
    assert!(closed);
    assert_eq!(v.len(), 3 * 16);
}

#[test]
fn point_element_basics() {
    let mut e = Engine::new();
    let id = e.get_next_id();
    e.add_element(DrawingElement {
        id,
        is_selected: true,
        layer: 0,
        color: None,
        style: Default::default(),
        data: ElementData::Point { pos: p(3.0, 4.0) },
    });
    let d = e.history[0].data.clone();
    assert!((d.distance_to(p(6.0, 8.0)) - 5.0).abs() < 1e-9);
    assert_eq!(e.grips().len(), 1);
    assert!(e.drag_grip(id, 0, p(7.0, 7.0)));
    assert!(matches!(e.history[0].data, ElementData::Point { pos } if pos.x == 7.0 && pos.y == 7.0));
    let moved = e.history[0].data.rotated(p(0.0, 0.0), std::f64::consts::PI);
    assert!(matches!(moved, ElementData::Point { pos } if (pos.x + 7.0).abs() < 1e-9 && (pos.y + 7.0).abs() < 1e-9));
}

#[test]
fn point_survives_dxf_roundtrip() {
    let mut e = Engine::new();
    let id = e.get_next_id();
    e.add_element(DrawingElement {
        id,
        is_selected: false,
        layer: 0,
        color: None,
        style: Default::default(),
        data: ElementData::Point { pos: p(12.5, -3.25) },
    });
    let bytes = drafting_core::dxf_io::engine_to_dxf_bytes(&e).unwrap();
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).unwrap().read().unwrap();
    let imp = drafting_core::dxf_io::dxf_to_elements(&doc);
    let n = imp
        .items
        .iter()
        .filter(|i| matches!(&i.0, ElementData::Point { pos } if (pos.x - 12.5).abs() < 1e-9 && (pos.y + 3.25).abs() < 1e-9))
        .count();
    assert_eq!(n, 1);
}
