use drafting_core::engine::*;
use std::f64::consts::PI;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn add(e: &mut Engine, data: ElementData, sel: bool) -> u64 {
    let id = e.get_next_id();
    e.add_element(DrawingElement { id, is_selected: sel, layer: 0, color: None, style: Default::default(), data });
    id
}

fn data(e: &Engine, id: u64) -> ElementData {
    e.history.iter().find(|x| x.id == id).unwrap().data.clone()
}

#[test]
fn line_grips_and_edit() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, true);
    let g = e.grips();
    assert_eq!(g.len(), 3);
    assert_eq!(g[2].pos, p(5.0, 0.0));
    e.checkpoint();
    assert!(e.drag_grip(id, 1, p(10.0, 4.0)));
    e.finish_move();
    assert_eq!(format!("{:?}", data(&e, id)), format!("{:?}", ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 4.0) }));
    // กลางเส้นย้ายทั้งเส้น
    assert!(e.drag_grip(id, 2, p(5.0, 12.0)));
    e.finish_move();
    assert_eq!(format!("{:?}", data(&e, id)), format!("{:?}", ElementData::Line { start: p(0.0, 10.0), end: p(10.0, 14.0) }));
    // undo กลับค่าเดิมทั้งหมดในครั้งเดียว
    e.undo_last_action();
    assert_eq!(format!("{:?}", data(&e, id)), format!("{:?}", ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }));
}

#[test]
fn drag_is_absolute_not_cumulative() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, true);
    for k in 0..50 {
        e.drag_grip(id, 2, p(5.0 + k as f64 * 0.1, 3.0));
    }
    e.drag_grip(id, 2, p(5.0, 3.0));
    match data(&e, id) {
        ElementData::Line { start, end } => {
            assert!(start.x.abs() < 1e-9 && (start.y - 3.0).abs() < 1e-9);
            assert!((end.x - 10.0).abs() < 1e-9 && (end.y - 3.0).abs() < 1e-9);
        }
        _ => unreachable!(),
    }
}

#[test]
fn circle_arc_grips() {
    let mut e = Engine::new();
    let c = add(&mut e, ElementData::Circle { center: p(0.0, 0.0), radius: 5.0 }, true);
    assert!(e.drag_grip(c, 2, p(0.0, 8.0)));
    assert!(matches!(data(&e, c), ElementData::Circle { radius, .. } if (radius - 8.0).abs() < 1e-9));
    assert!(e.drag_grip(c, 0, p(3.0, 3.0)));
    assert!(matches!(data(&e, c), ElementData::Circle { center, .. } if center == p(3.0, 3.0)));
    // รัศมี 0 ไม่ยอม
    assert!(!e.drag_grip(c, 1, p(3.0, 3.0)));

    let a = add(&mut e, ElementData::Arc { center: p(0.0, 0.0), radius: 4.0, start_angle: 0.0, end_angle: PI / 2.0 }, true);
    let g = e.grips();
    let ag: Vec<_> = g.iter().filter(|x| x.id == a).collect();
    assert_eq!(ag.len(), 4);
    assert!((ag[1].pos.x - 4.0).abs() < 1e-9 && ag[1].pos.y.abs() < 1e-9);
    // ลากปลายสิ้นสุดไป 180°
    assert!(e.drag_grip(a, 2, p(-7.0, 0.0)));
    match data(&e, a) {
        ElementData::Arc { radius, start_angle, end_angle, .. } => {
            assert!((radius - 4.0).abs() < 1e-9);
            assert!(start_angle.abs() < 1e-9);
            assert!((end_angle - PI).abs() < 1e-9);
        }
        _ => unreachable!(),
    }
    // จุดกลางปรับรัศมี
    assert!(e.drag_grip(a, 3, p(0.0, 9.0)));
    assert!(matches!(data(&e, a), ElementData::Arc { radius, .. } if (radius - 9.0).abs() < 1e-9));
    // ปลายทั้งสองทับกัน = เสื่อม ไม่ยอม
    assert!(!e.drag_grip(a, 2, p(9.0, 0.0)));
}

#[test]
fn polyline_text_insert_and_limits() {
    let mut e = Engine::new();
    let pl = add(&mut e, ElementData::Polyline { points: vec![p(0.0, 0.0), p(5.0, 0.0), p(5.0, 5.0)], closed: false }, true);
    assert_eq!(e.grips().len(), 3);
    assert!(e.drag_grip(pl, 1, p(6.0, 1.0)));
    assert!(matches!(data(&e, pl), ElementData::Polyline { points, .. } if points[1] == p(6.0, 1.0)));
    assert!(!e.drag_grip(pl, 9, p(0.0, 0.0)));

    // ไม่เลือก = ไม่มีจุดจับ
    let mut e2 = Engine::new();
    add(&mut e2, ElementData::Line { start: p(0.0, 0.0), end: p(1.0, 0.0) }, false);
    assert!(e2.grips().is_empty());

    // เลือกมากเกินไป = ไม่แสดง
    let mut e3 = Engine::new();
    for i in 0..=MAX_GRIP_OBJECTS {
        add(&mut e3, ElementData::Line { start: p(i as f64, 0.0), end: p(i as f64, 1.0) }, true);
    }
    assert!(e3.grips().is_empty());
}

#[test]
fn linear_dimension_offset_grip() {
    let mut e = Engine::new();
    let d = add(&mut e, ElementData::Dimension { start: p(0.0, 0.0), end: p(10.0, 0.0), offset: 3.0 }, true);
    let g = e.grips();
    assert_eq!(g[2].pos, p(5.0, 3.0));
    assert!(e.drag_grip(d, 2, p(7.0, 6.0)));
    assert!(matches!(data(&e, d), ElementData::Dimension { offset, start, end } if (offset - 6.0).abs() < 1e-9 && start == p(0.0, 0.0) && end == p(10.0, 0.0)));
}

#[test]
fn dim2_text_grip_moves_text_only() {
    let mut e = Engine::new();
    let d = add(
        &mut e,
        ElementData::Dim2 { kind: DimKind::Radius, p: [p(0.0, 0.0), p(5.0, 0.0), p(8.0, 4.0), p(0.0, 0.0)] },
        true,
    );
    assert_eq!(e.grips().len(), 3);
    assert!(e.drag_grip(d, 2, p(9.0, -3.0)));
    match data(&e, d) {
        ElementData::Dim2 { p: q, .. } => {
            assert_eq!(q[0], p(0.0, 0.0));
            assert_eq!(q[1], p(5.0, 0.0));
            assert_eq!(q[2], p(9.0, -3.0));
        }
        _ => unreachable!(),
    }
    let a = add(
        &mut e,
        ElementData::Dim2 { kind: DimKind::Angular, p: [p(0.0, 0.0), p(5.0, 0.0), p(0.0, 5.0), p(3.0, 3.0)] },
        true,
    );
    assert_eq!(e.grips().iter().filter(|g| g.id == a).count(), 4);
}

#[test]
fn grip_at_picks_nearest_in_tolerance() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, true);
    assert_eq!(e.grip_at(0.2, 0.1, 0.5).map(|g| g.index), Some(0));
    assert_eq!(e.grip_at(5.0, 0.3, 0.5).map(|g| g.index), Some(2));
    assert!(e.grip_at(3.0, 3.0, 0.5).is_none());
}

#[test]
fn hidden_or_locked_layers_have_no_grips() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, true);
    e.set_layer_locked(0, true);
    assert!(e.grips().is_empty());
}

#[test]
fn cancel_restores_and_leaves_no_redo() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, true);
    let before = e.undo_stack.len();
    e.checkpoint();
    assert!(e.drag_grip(id, 1, p(20.0, 20.0)));
    e.cancel_grip_drag();
    assert_eq!(e.undo_stack.len(), before);
    match data(&e, id) {
        ElementData::Line { end, .. } => assert!((end.x - 10.0).abs() < 1e-9 && end.y.abs() < 1e-9),
        _ => unreachable!(),
    }
    e.redo_last_action();
    assert!(matches!(data(&e, id), ElementData::Line { end, .. } if (end.x - 10.0).abs() < 1e-9));
}
