use drafting_core::engine::*;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn line(e: &mut Engine, y: f64, layer: usize, color: Option<Rgb>) -> u64 {
    let id = e.get_next_id();
    e.add_element(DrawingElement {
        id,
        is_selected: false,
        layer,
        color,
        style: Default::default(),
        data: ElementData::Line { start: p(0.0, y), end: p(10.0, y) },
    });
    id
}

fn find(e: &Engine, id: u64) -> &DrawingElement {
    e.history.iter().find(|x| x.id == id).unwrap()
}

#[test]
fn copies_layer_color_style_and_undoes() {
    let mut e = Engine::new();
    let l1 = e.add_layer();
    let a = line(&mut e, 0.0, l1, Some((255, 0, 0)));
    e.history.iter_mut().find(|x| x.id == a).unwrap().style.weight = Some(0.5);
    let b = line(&mut e, 5.0, 0, None);
    let s = e.sample_props_at(5.0, 0.0).expect("source");
    assert_eq!(e.paste_props_at(5.0, 5.0, &s), Ok(true));
    let eb = find(&e, b);
    assert_eq!(eb.layer, l1);
    assert_eq!(eb.color, Some((255, 0, 0)));
    assert_eq!(eb.style.weight, Some(0.5));
    // ซ้ำ = ไม่เปลี่ยน ไม่เพิ่ม undo
    assert_eq!(e.paste_props_at(5.0, 5.0, &s), Ok(false));
    e.undo_last_action();
    let eb = find(&e, b);
    assert_eq!(eb.layer, 0);
    assert_eq!(eb.color, None);
}

#[test]
fn empty_spot_and_missing_layer() {
    let mut e = Engine::new();
    let l1 = e.add_layer();
    line(&mut e, 0.0, l1, None);
    assert!(e.sample_props_at(100.0, 100.0).is_none());
    let s = e.sample_props_at(5.0, 0.0).unwrap();
    // วางลงแบบอื่นที่ไม่มี layer นี้: ต้องสร้าง layer ให้
    let mut o = Engine::new();
    let b = line(&mut o, 0.0, 0, None);
    assert_eq!(o.paste_props_at(5.0, 0.0, &s), Ok(true));
    let li = find(&o, b).layer;
    assert!(o.layers[li].name.eq_ignore_ascii_case(&s.layer.name));
    assert_eq!(o.paste_props_at(50.0, 50.0, &s), Err("No object there"));
}

#[test]
fn selection_props_color_and_layer() {
    let mut e = Engine::new();
    let l1 = e.add_layer();
    let a = line(&mut e, 0.0, 0, None);
    let b = line(&mut e, 1.0, 0, Some((1, 2, 3)));
    for x in e.history.iter_mut() {
        x.is_selected = true;
    }
    let p = e.selection_props();
    assert_eq!(p.count, 2);
    assert!(p.color_mixed && !p.layer_mixed);
    assert_eq!(e.set_selected_color(Some((9, 9, 9))), 2);
    assert!(!e.selection_props().color_mixed);
    assert_eq!(e.set_selected_color(Some((9, 9, 9))), 0);
    assert_eq!(e.set_selected_layer(l1), 2);
    assert_eq!(e.set_selected_layer(999), 0);
    assert_eq!(find(&e, a).layer, l1);
    assert_eq!(e.set_selected_color(None), 2);
    assert_eq!(find(&e, b).color, None);
    e.undo_last_action();
    assert_eq!(find(&e, b).color, Some((9, 9, 9)));
}
