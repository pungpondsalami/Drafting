use drafting_core::engine::*;

fn engine_with_line() -> Engine {
    let mut e = Engine::new();
    let id = e.get_next_id();
    e.add_element(DrawingElement {
        id,
        is_selected: true,
        layer: 0,
        color: None,
        style: Default::default(),
        data: ElementData::Line { start: Point { x: 10.0, y: 0.0 }, end: Point { x: 20.0, y: 0.0 } },
    });
    e
}

fn mid(d: &ElementData) -> (f64, f64) {
    match d {
        ElementData::Line { start, end } => ((start.x + end.x) / 2.0, (start.y + end.y) / 2.0),
        _ => panic!("not a line"),
    }
}

#[test]
fn full_circle_count_and_positions() {
    let mut e = engine_with_line();
    let n = e.apply_array_polar(Point { x: 0.0, y: 0.0 }, 4, std::f64::consts::TAU, true);
    assert_eq!(n, 3);
    assert_eq!(e.history.len(), 4);
    // กึ่งกลางเดิม (15,0) → (0,15), (-15,0), (0,-15)
    let mut mids: Vec<(f64, f64)> = e.history.iter().map(|x| mid(&x.data)).collect();
    mids.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let want = [(-15.0, 0.0), (0.0, -15.0), (0.0, 15.0), (15.0, 0.0)];
    for (m, w) in mids.iter().zip(want.iter()) {
        assert!((m.0 - w.0).abs() < 1e-9 && (m.1 - w.1).abs() < 1e-9, "{m:?} vs {w:?}");
    }
}

#[test]
fn partial_arc_last_copy_at_end_angle() {
    let mut e = engine_with_line();
    let n = e.apply_array_polar(Point { x: 0.0, y: 0.0 }, 3, std::f64::consts::FRAC_PI_2, true);
    assert_eq!(n, 2);
    let last = e.history.last().unwrap();
    let m = mid(&last.data);
    assert!(m.0.abs() < 1e-9 && (m.1 - 15.0).abs() < 1e-9, "{m:?}");
}

#[test]
fn no_rotate_keeps_orientation() {
    let mut e = engine_with_line();
    e.apply_array_polar(Point { x: 0.0, y: 0.0 }, 2, std::f64::consts::TAU, false);
    // ชิ้นที่สองอยู่ฝั่งตรงข้าม และยังวางแนวนอน (y เท่ากันทั้งสองปลาย)
    let c = e.history.last().unwrap();
    match &c.data {
        ElementData::Line { start, end } => {
            assert!((start.y - end.y).abs() < 1e-9);
            assert!(((start.x + end.x) / 2.0 + 15.0).abs() < 1e-9);
        }
        _ => unreachable!(),
    }
}

#[test]
fn degenerate_inputs_do_nothing() {
    let mut e = engine_with_line();
    let o = Point { x: 0.0, y: 0.0 };
    assert_eq!(e.apply_array_polar(o, 1, 6.28, true), 0);
    assert_eq!(e.apply_array_polar(o, 0, 6.28, true), 0);
    assert_eq!(e.apply_array_polar(o, 5, f64::NAN, true), 0);
    assert_eq!(e.apply_array_polar(Point { x: f64::NAN, y: 0.0 }, 5, 6.28, true), 0);
    assert_eq!(e.history.len(), 1);
    // ไม่เลือกอะไร
    e.history[0].is_selected = false;
    assert_eq!(e.apply_array_polar(o, 5, 6.28, true), 0);
}

#[test]
fn preview_matches_apply_count_and_falls_back_to_boxes() {
    let e = engine_with_line();
    let o = Point { x: 0.0, y: 0.0 };
    assert_eq!(e.polar_array_preview(o, 6, std::f64::consts::TAU, true, 3000).len(), 5);
    // limit ต่ำกว่าจำนวนชิ้น → กรอบ 1 กรอบต่อสำเนา
    let b = e.polar_array_preview(o, 6, std::f64::consts::TAU, true, 2);
    assert_eq!(b.len(), 5);
    assert!(matches!(b[0], ElementData::Polyline { closed: true, .. }));
}

#[test]
fn sweep_scales_preview_angles() {
    let mut e = engine_with_line();
    let o = Point { x: 0.0, y: 0.0 };
    e.array_settings.polar_t = 0.0;
    // t = 0 → ทุกสำเนาซ้อนต้นฉบับ (กึ่งกลาง 15,0)
    for g in e.polar_array_preview(o, 4, std::f64::consts::TAU, true, 3000) {
        let m = mid(&g);
        assert!((m.0 - 15.0).abs() < 1e-9 && m.1.abs() < 1e-9, "{m:?}");
    }
    // t = 0.5 → สำเนาแรก (90° เต็ม) อยู่ที่ 45°
    e.array_settings.polar_t = 0.5;
    let first = &e.polar_array_preview(o, 4, std::f64::consts::TAU, true, 3000)[0];
    let m = mid(first);
    let r = 15.0_f64;
    assert!((m.0 - r * (std::f64::consts::FRAC_PI_4).cos()).abs() < 1e-9, "{m:?}");
    assert!((m.1 - r * (std::f64::consts::FRAC_PI_4).sin()).abs() < 1e-9, "{m:?}");
}
