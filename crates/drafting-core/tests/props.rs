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

fn field(e: &Engine, id: u64, key: &str) -> PropField {
    data(e, id).prop_fields().into_iter().find(|f| f.key == key).unwrap()
}

#[test]
fn line_length_and_angle_keep_start() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Line { start: p(1.0, 1.0), end: p(4.0, 5.0) }, true);
    assert!((field(&e, id, "length").num - 5.0).abs() < 1e-9);
    assert_eq!(e.set_prop(id, "length", &PropValue::Num(10.0)), Ok(true));
    let ElementData::Line { start, end } = data(&e, id) else { panic!() };
    assert_eq!(start, p(1.0, 1.0));
    assert!((end.x - 7.0).abs() < 1e-9 && (end.y - 9.0).abs() < 1e-9);
    assert_eq!(e.set_prop(id, "angle", &PropValue::Num(90.0)), Ok(true));
    let ElementData::Line { end, .. } = data(&e, id) else { panic!() };
    assert!((end.x - 1.0).abs() < 1e-9 && (end.y - 11.0).abs() < 1e-9);
    // ค่าเดิม = ไม่เปลี่ยน, ค่าเสีย = error
    assert_eq!(e.set_prop(id, "angle", &PropValue::Num(90.0)), Ok(false));
    assert!(e.set_prop(id, "length", &PropValue::Num(-1.0)).is_err());
    assert!(e.set_prop(id, "length", &PropValue::Num(f64::NAN)).is_err());
    assert!(e.set_prop(id, "nope", &PropValue::Num(1.0)).is_err());
}

#[test]
fn undo_is_one_step_per_edit() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Circle { center: p(0.0, 0.0), radius: 2.0 }, true);
    let before = format!("{:?}", data(&e, id));
    e.set_prop(id, "diameter", &PropValue::Num(10.0)).unwrap();
    let ElementData::Circle { radius, .. } = data(&e, id) else { panic!() };
    assert!((radius - 5.0).abs() < 1e-12);
    e.undo_last_action();
    assert_eq!(format!("{:?}", data(&e, id)), before);
}

#[test]
fn arc_angles_and_degenerate() {
    let mut e = Engine::new();
    let id = add(
        &mut e,
        ElementData::Arc { center: p(0.0, 0.0), radius: 3.0, start_angle: 0.0, end_angle: std::f64::consts::FRAC_PI_2 },
        true,
    );
    assert_eq!(e.set_prop(id, "end", &PropValue::Num(180.0)), Ok(true));
    let ElementData::Arc { start_angle, end_angle, .. } = data(&e, id) else { panic!() };
    assert!((end_angle - start_angle - std::f64::consts::PI).abs() < 1e-9);
    // ปลายทับต้น = เสื่อม ปฏิเสธ
    assert!(e.set_prop(id, "start", &PropValue::Num(180.0)).is_err());
    // ตั้ง start ข้ามไปอีกฝั่ง: ส่วนโค้งยังเป็น CCW และ end > start
    assert_eq!(e.set_prop(id, "start", &PropValue::Num(270.0)), Ok(true));
    let ElementData::Arc { start_angle, end_angle, .. } = data(&e, id) else { panic!() };
    assert!(end_angle > start_angle);
}

#[test]
fn text_insert_polyline_fields() {
    let mut e = Engine::new();
    let t = add(
        &mut e,
        ElementData::Text {
            pos: p(0.0, 0.0),
            height: 2.5,
            rotation: 0.0,
            text: "a\nb".into(),
            halign: drafting_core::text::HAlign::Left,
            valign: drafting_core::text::VAlign::Baseline,
            width: 0.0,
        },
        true,
    );
    assert_eq!(field(&e, t, "text").text, "a\\nb");
    e.set_prop(t, "text", &PropValue::Text("x\\ny\\nz".into())).unwrap();
    let ElementData::Text { text, .. } = data(&e, t) else { panic!() };
    assert_eq!(text, "x\ny\nz");
    assert!(e.set_prop(t, "text", &PropValue::Text("  ".into())).is_err());
    assert!(e.set_prop(t, "height", &PropValue::Num(0.0)).is_err());
    e.set_prop(t, "rotation", &PropValue::Num(90.0)).unwrap();
    assert!((field(&e, t, "rotation").num - 90.0).abs() < 1e-9);

    let pl = add(&mut e, ElementData::Polyline { points: vec![p(0.0, 0.0), p(4.0, 0.0), p(4.0, 3.0)], closed: false }, false);
    assert_eq!(field(&e, pl, "length").text, "7");
    e.set_prop(pl, "closed", &PropValue::Flag(true)).unwrap();
    assert_eq!(field(&e, pl, "length").text, "12");
    assert_eq!(field(&e, pl, "area").text, "6");
    // 2 จุดปิดไม่ได้
    let two = add(&mut e, ElementData::Polyline { points: vec![p(0.0, 0.0), p(1.0, 0.0)], closed: false }, false);
    assert!(e.set_prop(two, "closed", &PropValue::Flag(true)).is_err());
}

#[test]
fn single_selection_only_and_locked_layer() {
    let mut e = Engine::new();
    let a = add(&mut e, ElementData::Point { pos: p(1.0, 2.0) }, true);
    assert_eq!(e.single_selected_props().map(|(i, n, _)| (i, n)), Some((a, "Point")));
    add(&mut e, ElementData::Point { pos: p(3.0, 4.0) }, true);
    assert!(e.single_selected_props().is_none());
    e.layers[0].locked = true;
    assert_eq!(e.set_prop(a, "x", &PropValue::Num(9.0)), Err("Layer is locked"));
}

#[test]
fn edit_updates_picking() {
    let mut e = Engine::new();
    let id = add(&mut e, ElementData::Point { pos: p(0.0, 0.0) }, true);
    e.set_prop(id, "x", &PropValue::Num(500.0)).unwrap();
    // spatial index ตามตำแหน่งใหม่: เลือกด้วยการคลิกที่ตำแหน่งใหม่ได้
    e.history[0].is_selected = false;
    e.select_at(500.0, 0.0, false);
    assert!(e.history[0].is_selected);
    e.history[0].is_selected = false;
    e.select_at(0.0, 0.0, false);
    assert!(!e.history[0].is_selected);
}

#[test]
fn select_all_and_context_queries() {
    let mut e = Engine::new();
    let a = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(10.0, 0.0) }, false);
    let b = add(&mut e, ElementData::Polyline { points: vec![p(0.0, 5.0), p(10.0, 5.0), p(10.0, 9.0)], closed: false }, false);
    assert_eq!(e.object_at(5.0, 0.0), Some((a, false)));
    assert_eq!(e.object_at(500.0, 500.0), None);
    assert_eq!(e.selection_summary(), (0, false));
    // ล็อก layer แล้ว select_all ไม่เลือกของที่แก้ไม่ได้
    assert_eq!(e.select_all(), 2);
    assert_eq!(e.selection_summary(), (2, true));
    assert_eq!(e.object_at(5.0, 0.0), Some((a, true)));
    e.deselect_all();
    e.select_at(5.0, 5.0, false);
    assert!(e.history.iter().find(|x| x.id == b).unwrap().is_selected);
    e.layers[0].locked = true;
    assert_eq!(e.select_all(), 0);
    assert_eq!(e.selection_summary(), (0, false));
}
