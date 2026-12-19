use drafting_core::dxf_io::dxf_to_elements;
use drafting_core::engine::*;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn add(e: &mut Engine, data: ElementData, selected: bool) {
    let id = e.get_next_id();
    e.add_element(DrawingElement { id, is_selected: selected, layer: 0, color: None, style: Default::default(), data });
}

fn import(bytes: Vec<u8>) -> drafting_core::dxf_io::Imported {
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).unwrap().read().unwrap();
    dxf_to_elements(&doc)
}

fn lines_of(e: &Engine, name: &str) -> Vec<(f64, f64, f64, f64)> {
    let def = e.block_def(name).unwrap();
    let mut v: Vec<_> = def
        .items
        .iter()
        .filter_map(|it| match &it.data {
            ElementData::Line { start, end } => Some((start.x, start.y, end.x, end.y)),
            _ => None,
        })
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

#[test]
fn wblock_then_insert_from_file_keeps_shape_relative_to_base() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Line { start: p(5.0, 5.0), end: p(9.0, 5.0) }, true);
    add(&mut e, ElementData::Line { start: p(5.0, 5.0), end: p(5.0, 8.0) }, true);
    e.make_block("Gate", p(5.0, 5.0)).unwrap();
    let bytes = e.block_to_dxf_bytes("gate").unwrap();

    // ไฟล์ใหม่: ฐานอยู่ที่ (0,0) จึงต้องเป็นเส้นสัมพัทธ์กับจุดฐาน
    let imp = import(bytes);
    let mut other = Engine::new();
    other.layers = imp.layers.clone();
    let name = other.add_block_from_import("Gate", imp).unwrap();
    assert_eq!(name, "Gate");
    let got = lines_of(&other, "Gate");
    assert_eq!(got.len(), 2);
    let want = [(0.0, 0.0, 0.0, 3.0), (0.0, 0.0, 4.0, 0.0)];
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0).abs() < 1e-6 && (g.1 - w.1).abs() < 1e-6 && (g.2 - w.2).abs() < 1e-6 && (g.3 - w.3).abs() < 1e-6, "{g:?} vs {w:?}");
    }
    // วางได้ และปลายเส้นมาอยู่ตามจุดที่วาง
    other.insert_block("Gate", p(100.0, 50.0), 1.0, 0.0).unwrap();
    let leaves = other.history[0].data.leaves();
    assert_eq!(leaves.len(), 2);
}

#[test]
fn errors_and_unique_names() {
    let mut e = Engine::new();
    assert!(e.block_to_dxf_bytes("Nope").is_err());
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(1.0, 0.0) }, true);
    e.make_block("Door", p(0.0, 0.0)).unwrap();
    assert_eq!(e.unique_block_name("door"), "door_2");
    assert_eq!(e.unique_block_name("my:plan*"), "my_plan_");
    assert_eq!(e.unique_block_name("***"), "___");
    assert_eq!(e.unique_block_name("   "), "Block");

    let empty = import(Engine::new().block_to_dxf_bytes("x").unwrap_or_else(|_| {
        drafting_core::dxf_io::engine_to_dxf_bytes(&Engine::new()).unwrap()
    }));
    assert!(e.add_block_from_import("Fresh", empty).is_err());

    let imp = import(e.block_to_dxf_bytes("Door").unwrap());
    assert!(e.add_block_from_import("DOOR", imp).unwrap_err().contains("already exists"));
}

#[test]
fn nested_block_in_file_comes_along() {
    let mut e = Engine::new();
    add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(2.0, 0.0) }, true);
    e.make_block("Inner", p(0.0, 0.0)).unwrap();
    e.make_block("Outer", p(0.0, 0.0)).unwrap();
    let bytes = e.block_to_dxf_bytes("Outer").unwrap();
    let imp = import(bytes);
    let mut other = Engine::new();
    other.add_block_from_import("Outer", imp).unwrap();
    let def = other.block_def("Outer").unwrap();
    assert!(def.references("Inner"));
    assert!(other.block_names().iter().any(|n| n == "Inner"));
}
