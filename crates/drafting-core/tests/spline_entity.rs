use drafting_core::dxf_io::{dxf_to_elements, engine_to_dxf_bytes};
use drafting_core::engine::*;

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

fn fit() -> Vec<Point> {
    vec![p(0.0, 0.0), p(10.0, 8.0), p(20.0, -4.0), p(35.0, 6.0), p(50.0, 0.0)]
}

#[test]
fn bbox_pick_and_grips() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Spline { fit: fit() }, false);
    let b = e.history[0].bounding_box();
    assert!(b.min_x <= 0.0 && b.max_x >= 50.0 && b.min_y <= -4.0 && b.max_y >= 8.0);
    // คลิกบนจุด fit เลือกได้, ไกลออกไปไม่เลือก
    e.select_at(10.0, 8.0, false);
    assert!(e.history[0].is_selected);
    e.history[0].is_selected = false;
    e.select_at(10.0, 40.0, false);
    assert!(!e.history[0].is_selected);
    // grips = จุด fit; ลากจุดกลางแล้วเส้นโค้งตาม
    e.history[0].is_selected = true;
    let g = e.grips();
    assert_eq!(g.len(), 5);
    e.checkpoint();
    assert!(e.drag_grip(id, 2, p(20.0, 30.0)));
    e.finish_move();
    let ElementData::Spline { fit } = data(&e, id) else { panic!() };
    assert_eq!(fit[2], p(20.0, 30.0));
    assert!(e.history[0].bounding_box().max_y >= 30.0);
}

#[test]
fn transforms_keep_it_a_spline() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Spline { fit: fit() }, true);
    e.move_selected(5.0, 5.0);
    let ElementData::Spline { fit: f } = data(&e, id) else { panic!() };
    assert_eq!(f[0], p(5.0, 5.0));
    let m = data(&e, id).mirrored(p(0.0, 0.0), p(1.0, 0.0));
    assert!(matches!(m, ElementData::Spline { .. }));
    let r = data(&e, id).rotated(p(0.0, 0.0), 1.0);
    assert!(matches!(r, ElementData::Spline { .. }));
}

#[test]
fn offset_errors_and_explode_to_polyline() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Spline { fit: fit() }, true);
    assert_eq!(e.offset_apply(id, p(0.0, 100.0), 2.0), Err("Explode the spline first (XP) to offset it"));
    assert_eq!(e.explode_selected(), 1);
    assert_eq!(e.history.len(), 1);
    match &e.history[0].data {
        ElementData::Polyline { points, closed } => {
            assert!(!closed && points.len() > 5);
            assert_eq!(points[0], p(0.0, 0.0));
        }
        _ => panic!("explode should give a polyline"),
    }
    e.undo_last_action();
    assert!(matches!(e.history[0].data, ElementData::Spline { .. }));
}

#[test]
fn dxf_roundtrip_stays_a_spline() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Spline { fit: fit() }, false);
    let bytes = engine_to_dxf_bytes(&e).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("SPLINE"));
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).unwrap().read().unwrap();
    let imp = dxf_to_elements(&doc);
    assert_eq!(imp.items.len(), 1, "skipped={}", imp.skipped);
    match &imp.items[0].0 {
        ElementData::Spline { fit: f } => {
            assert_eq!(f.len(), 5);
            for (a, b) in f.iter().zip(fit()) {
                assert!((a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6);
            }
        }
        other => panic!("expected spline, got {:?}", other),
    }
}

#[test]
fn snap_endpoint_on_fit_point() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Spline { fit: fit() }, false);
    e.camera.scale = 10.0;
    let (pt, kind) = e.find_object_snap(20.02, -3.98, &SnapSettings::default()).expect("snap");
    assert!((pt.x - 20.0).abs() < 1e-9 && (pt.y + 4.0).abs() < 1e-9);
    assert_eq!(kind, SnapKind::Endpoint);
}
