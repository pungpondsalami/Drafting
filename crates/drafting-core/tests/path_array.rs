use drafting_core::engine::*;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn add(e: &mut Engine, data: ElementData, selected: bool) -> u64 {
    let id = e.get_next_id();
    e.add_element(DrawingElement { id, is_selected: selected, layer: 0, color: None, style: Default::default(), data });
    id
}

fn circle_centers(e: &Engine) -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = e
        .history
        .iter()
        .filter_map(|x| match &x.data {
            ElementData::Circle { center, radius } if *radius < 1.0 => Some((center.x, center.y)),
            _ => None,
        })
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

fn base() -> (Engine, u64) {
    let mut e = Engine::new();
    let path = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, false);
    add(&mut e, ElementData::Circle { center: p(0.0, 0.0), radius: 0.5 }, true);
    (e, path)
}

#[test]
fn divide_spreads_evenly_to_the_end() {
    let (mut e, path) = base();
    assert_eq!(e.apply_array_path(path, 5, 0.0, true, false), 4);
    let c = circle_centers(&e);
    for (got, x) in c.iter().zip([0.0, 2.5, 5.0, 7.5, 10.0]) {
        assert!(near(*got, (x, 0.0)), "{got:?} vs {x}");
    }
    // Undo ครั้งเดียวเอาสำเนาออกหมด
    e.undo_last_action();
    assert_eq!(circle_centers(&e).len(), 1);
}

#[test]
fn measure_drops_copies_past_the_end_and_keeps_offset() {
    let mut e = Engine::new();
    let path = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, false);
    // ต้นฉบับห่างจากจุดเริ่มเส้นทาง 2 หน่วยทางแกน y: ระยะนี้ต้องคงไว้
    add(&mut e, ElementData::Circle { center: p(0.0, 2.0), radius: 0.5 }, true);
    assert_eq!(e.apply_array_path(path, 10, 3.0, false, false), 3);
    let c = circle_centers(&e);
    for (got, x) in c.iter().zip([0.0, 3.0, 6.0, 9.0]) {
        assert!(near(*got, (x, 2.0)), "{got:?}");
    }
}

#[test]
fn align_follows_a_corner() {
    let mut e = Engine::new();
    let path = add(
        &mut e,
        ElementData::Polyline { points: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)], closed: false },
        false,
    );
    // ต้นฉบับ: เส้นสั้นชี้ไปทาง +x จากจุดเริ่ม
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(1.0, 0.0) }, true);
    assert_eq!(e.apply_array_path(path, 3, 0.0, true, true), 2);
    let ends: Vec<_> = e
        .history
        .iter()
        .filter_map(|x| match &x.data {
            ElementData::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect();
    assert_eq!(ends.len(), 3);
    // ชิ้นท้ายอยู่ปลายเส้นทาง (10,10) และชี้ขึ้น (+y) ตามทิศช่วงสุดท้าย
    let last = ends.iter().find(|(s, _)| (s.x - 10.0).abs() < 1e-6 && (s.y - 10.0).abs() < 1e-6).unwrap();
    assert!((last.1.x - 10.0).abs() < 1e-6 && (last.1.y - 11.0).abs() < 1e-6, "{last:?}");
}

#[test]
fn closed_path_does_not_repeat_the_start() {
    let mut e = Engine::new();
    let path = add(&mut e, ElementData::Circle { center: p(0.0, 0.0), radius: 10.0 }, false);
    add(&mut e, ElementData::Circle { center: p(10.0, 0.0), radius: 0.5 }, true);
    assert_eq!(e.apply_array_path(path, 4, 0.0, true, false), 3);
    let c = circle_centers(&e);
    for want in [(10.0, 0.0), (0.0, 10.0), (-10.0, 0.0), (0.0, -10.0)] {
        assert!(c.iter().any(|g| (g.0 - want.0).abs() < 0.05 && (g.1 - want.1).abs() < 0.05), "{want:?} in {c:?}");
    }
}

#[test]
fn path_is_not_copied_and_bad_input_is_ignored() {
    let (mut e, path) = base();
    // เส้นทางถูกเลือกด้วย: ไม่ถูกคัดลอก
    e.history.iter_mut().for_each(|x| x.is_selected = true);
    assert_eq!(e.apply_array_path(path, 3, 0.0, true, false), 2);
    assert_eq!(e.history.iter().filter(|x| matches!(x.data, ElementData::Line { .. })).count(), 1);

    let (mut e, path) = base();
    assert_eq!(e.apply_array_path(path, 1, 1.0, false, false), 0); // จำนวน 1 = ไม่มีสำเนา
    assert_eq!(e.apply_array_path(path, 5, 0.0, false, false), 0); // ระยะ 0
    assert_eq!(e.apply_array_path(9999, 5, 1.0, false, false), 0); // ไม่มีเส้นทางนี้
    assert!(e.undo_stack.is_empty());
}

#[test]
fn preview_matches_apply_and_picking() {
    let (e, path) = base();
    let pv = e.path_array_preview(path, 5, 0.0, true, false, 1000);
    assert_eq!(pv.len(), 4);
    assert_eq!(e.pick_path_at(5.0, 0.0), Some(path));
    assert_eq!(e.pick_path_at(5.0, 50.0), None);
}
