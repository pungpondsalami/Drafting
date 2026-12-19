use drafting_core::engine::*;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn add(e: &mut Engine, data: ElementData, selected: bool) -> u64 {
    let id = e.get_next_id();
    e.add_element(DrawingElement { id, is_selected: selected, layer: 0, color: None, style: Default::default(), data });
    id
}

fn deselect(e: &mut Engine) {
    for el in &mut e.history {
        el.is_selected = false;
    }
}

fn leaf_kinds(e: &Engine) -> (usize, usize) {
    let (mut lines, mut circles) = (0, 0);
    for el in &e.history {
        for l in el.data.leaves() {
            match l {
                ElementData::Line { .. } => lines += 1,
                ElementData::Circle { .. } => circles += 1,
                _ => {}
            }
        }
    }
    (lines, circles)
}

/// บล็อก A = เส้นหนึ่งเส้น วางสองที่
fn setup() -> Engine {
    let mut e = Engine::new();
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(2.0, 0.0) }, true);
    e.make_block("A", p(0.0, 0.0)).unwrap();
    e.insert_block("A", p(10.0, 0.0), 1.0, 0.0).unwrap();
    deselect(&mut e);
    e
}

#[test]
fn all_inserts_follow_the_new_definition_and_undo_restores() {
    let mut e = setup();
    assert_eq!(leaf_kinds(&e), (2, 0));
    add(&mut e, ElementData::Circle { center: p(0.0, 0.0), radius: 1.0 }, true);
    e.redefine_block("a", p(0.0, 0.0)).unwrap();
    deselect(&mut e);
    // Insert เดิม 2 ชิ้น + ชิ้นที่แทนวัตถุที่เลือก = 3 Insert ล้วนเป็นวงกลม ไม่มีเส้นเหลือ
    assert_eq!(e.history.iter().filter(|x| matches!(x.data, ElementData::Insert { .. })).count(), 3);
    assert_eq!(leaf_kinds(&e), (0, 3));
    assert_eq!(e.block_names(), vec!["A".to_string()]);

    e.undo_last_action();
    assert_eq!(leaf_kinds(&e), (2, 1));
    let def = e.block_def("A").unwrap();
    assert!(matches!(def.items[0].data, ElementData::Line { .. }));
    e.redo_last_action();
    assert_eq!(leaf_kinds(&e), (0, 3));
}

#[test]
fn nested_blocks_update_too() {
    let mut e = setup();
    // B = Insert ของ A
    deselect(&mut e);
    let id = e.history.iter().find(|x| matches!(x.data, ElementData::Insert { .. })).unwrap().id;
    e.history.iter_mut().find(|x| x.id == id).unwrap().is_selected = true;
    e.make_block("B", p(0.0, 0.0)).unwrap();
    deselect(&mut e);
    assert_eq!(leaf_kinds(&e), (2, 0));
    add(&mut e, ElementData::Circle { center: p(0.0, 0.0), radius: 1.0 }, true);
    e.redefine_block("A", p(0.0, 0.0)).unwrap();
    deselect(&mut e);
    // ไม่เหลือเส้นเลย ทั้งที่ A อยู่ข้างใน B
    assert_eq!(leaf_kinds(&e).0, 0);
    assert!(e.block_def("B").unwrap().references("A"));
}

#[test]
fn rejects_missing_empty_and_self_containing() {
    let mut e = setup();
    assert!(e.redefine_block("Nope", p(0.0, 0.0)).is_err());
    assert!(e.redefine_block("A", p(0.0, 0.0)).is_err()); // ไม่ได้เลือกอะไร
    // เลือก Insert ของ A แล้วนิยาม A ใหม่ = อ้างตัวเอง
    let id = e.history.iter().find(|x| matches!(x.data, ElementData::Insert { .. })).unwrap().id;
    e.history.iter_mut().find(|x| x.id == id).unwrap().is_selected = true;
    let n = e.history.len();
    assert!(e.redefine_block("A", p(0.0, 0.0)).unwrap_err().contains("itself"));
    assert_eq!(e.history.len(), n);
    assert_eq!(leaf_kinds(&e), (2, 0));
}

#[test]
fn undo_of_make_still_frees_the_name() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(2.0, 0.0) }, true);
    e.make_block("Z", p(0.0, 0.0)).unwrap();
    e.undo_last_action();
    assert!(!e.block_name_taken("Z"));
    assert!(e.block_def("Z").is_none());
}
