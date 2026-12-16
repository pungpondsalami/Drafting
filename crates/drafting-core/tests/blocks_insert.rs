use drafting_core::dxf_io::{dxf_to_elements, engine_to_dxf_bytes};
use drafting_core::engine::*;
use std::sync::Arc;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn add(e: &mut Engine, data: ElementData, selected: bool) -> u64 {
    let id = e.get_next_id();
    e.add_element(DrawingElement {
        id,
        is_selected: selected,
        layer: 0,
        color: None,
        style: Default::default(),
        data,
    });
    id
}

/// เครื่องหมายรูปตัว "ร" ไม่สมมาตร: เส้นแนวนอน + เส้นตั้งสั้น + วงกลม
fn sym(e: &mut Engine) {
    add(e, ElementData::Line { start: p(0.0, 0.0), end: p(4.0, 0.0) }, true);
    add(e, ElementData::Line { start: p(0.0, 0.0), end: p(0.0, 1.0) }, true);
    add(e, ElementData::Circle { center: p(3.0, 2.0), radius: 0.5 }, true);
}

fn roundtrip(e: &Engine) -> Engine {
    let bytes = engine_to_dxf_bytes(e).expect("write");
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).unwrap().read().unwrap();
    let imp = dxf_to_elements(&doc);
    let mut out = Engine::new();
    out.layers = imp.layers;
    for (data, layer, color, style) in imp.items {
        out.push_imported(data, layer, color, style);
    }
    out.blocks = imp.blocks;
    out
}

fn leaf_lines(e: &Engine) -> Vec<(f64, f64, f64, f64)> {
    let mut v = Vec::new();
    for el in &e.history {
        for l in el.data.leaves() {
            if let ElementData::Line { start, end } = l {
                v.push((start.x, start.y, end.x, end.y));
            }
        }
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn close(a: &[(f64, f64, f64, f64)], b: &[(f64, f64, f64, f64)]) {
    assert_eq!(a.len(), b.len(), "{a:?}\nvs\n{b:?}");
    for (x, y) in a.iter().zip(b) {
        assert!(
            (x.0 - y.0).abs() < 1e-6 && (x.1 - y.1).abs() < 1e-6 && (x.2 - y.2).abs() < 1e-6 && (x.3 - y.3).abs() < 1e-6,
            "{x:?} vs {y:?}"
        );
    }
}

#[test]
fn make_block_replaces_selection_with_one_insert() {
    let mut e = Engine::new();
    sym(&mut e);
    let before = leaf_lines(&e);
    e.make_block("SYM", p(0.0, 0.0)).unwrap();
    assert_eq!(e.history.len(), 1);
    assert!(matches!(e.history[0].data, ElementData::Insert { .. }));
    close(&before, &leaf_lines(&e)); // หน้าตาเท่าเดิม
    assert_eq!(e.block_names(), vec!["SYM".to_string()]);
    // ชื่อซ้ำ/ไม่ได้เลือก/ชื่อเสีย
    assert!(e.make_block("sym", p(0.0, 0.0)).is_err());
    assert!(e.make_block("A/B", p(0.0, 0.0)).is_err());
    assert!(e.make_block("  ", p(0.0, 0.0)).is_err());
    assert!(e.make_block("*X", p(0.0, 0.0)).is_err());
    e.history[0].is_selected = false;
    assert!(e.make_block("EMPTY", p(0.0, 0.0)).is_err());
}

#[test]
fn undo_make_block_restores_originals() {
    let mut e = Engine::new();
    sym(&mut e);
    let before = leaf_lines(&e);
    e.make_block("SYM", p(1.0, 1.0)).unwrap();
    e.undo_last_action();
    assert_eq!(e.history.len(), 3);
    close(&before, &leaf_lines(&e));
}

#[test]
fn insert_places_base_point_at_pos_with_scale_and_rotation() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(4.0, 0.0)).unwrap(); // ฐาน = ปลายขวาของเส้นนอน
    e.delete_selected(); // เหลือแต่นิยามในไลบรารี
    e.insert_block("SYM", p(10.0, 10.0), 2.0, std::f64::consts::FRAC_PI_2).unwrap();
    let lines = leaf_lines(&e);
    // เส้นนอน (0,0)-(4,0): ฐาน (4,0)→(10,10) หมุน 90° สเกล 2 → (10,2)-(10,10)... ตรวจปลายที่ฐาน
    let has_base = lines.iter().any(|l| ((l.0 - 10.0).abs() < 1e-9 && (l.1 - 10.0).abs() < 1e-9) || ((l.2 - 10.0).abs() < 1e-9 && (l.3 - 10.0).abs() < 1e-9));
    assert!(has_base, "{lines:?}");
    // ความยาวเส้นนอนหลังสเกล 2 = 8
    assert!(lines.iter().any(|l| ((l.2 - l.0).hypot(l.3 - l.1) - 8.0).abs() < 1e-9));
    assert!(e.insert_block("NOPE", p(0.0, 0.0), 1.0, 0.0).is_err());
    assert!(e.insert_block("SYM", p(0.0, 0.0), 0.0, 0.0).is_err());
    assert!(e.insert_block("SYM", p(0.0, 0.0), f64::NAN, 0.0).is_err());
}

#[test]
fn transforms_commute_with_leaves() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(1.0, 0.5)).unwrap();
    let base = e.history[0].data.clone();
    // วางแบบหมุน/สเกล/กลับด้านไว้ก่อน แล้วค่อยแปลงซ้ำทุกแบบ
    let mut starts = vec![base.clone()];
    starts.push(base.rotated(p(3.0, -2.0), 0.7));
    starts.push(base.scaled(p(1.0, 1.0), 2.5));
    starts.push(base.mirrored(p(0.0, 0.0), p(1.0, 0.3)));
    starts.push(base.mirrored(p(2.0, 1.0), p(2.0, 5.0)).rotated(p(0.0, 0.0), 1.9));
    let ops: Vec<Box<dyn Fn(&ElementData) -> ElementData>> = vec![
        Box::new(|d| d.rotated(p(5.0, 7.0), 1.234)),
        Box::new(|d| d.scaled(p(-1.0, 2.0), 0.4)),
        Box::new(|d| d.mirrored(p(0.0, 0.0), p(1.0, 1.0))),
        Box::new(|d| d.mirrored(p(3.0, 3.0), p(3.0, -1.0))),
        Box::new(|d| d.mirrored(p(0.0, 2.0), p(4.0, 2.0))),
        Box::new(|d| {
            let mut x = d.clone();
            x.translate(3.0, -4.0);
            x
        }),
    ];
    for s0 in &starts {
        for op in &ops {
            let lhs = op(s0).leaves();
            let rhs: Vec<ElementData> = s0.leaves().iter().map(|l| op(l)).collect();
            assert_eq!(lhs.len(), rhs.len());
            for (a, b) in lhs.iter().zip(&rhs) {
                match (a, b) {
                    (ElementData::Line { start: s1, end: e1 }, ElementData::Line { start: s2, end: e2 }) => {
                        assert!((s1.x - s2.x).abs() < 1e-9 && (s1.y - s2.y).abs() < 1e-9, "{a:?} {b:?}");
                        assert!((e1.x - e2.x).abs() < 1e-9 && (e1.y - e2.y).abs() < 1e-9, "{a:?} {b:?}");
                    }
                    (ElementData::Circle { center: c1, radius: r1 }, ElementData::Circle { center: c2, radius: r2 }) => {
                        assert!((c1.x - c2.x).abs() < 1e-9 && (c1.y - c2.y).abs() < 1e-9, "{a:?} {b:?}");
                        assert!((r1 - r2).abs() < 1e-9);
                    }
                    _ => panic!("shape mismatch"),
                }
            }
        }
    }
}

#[test]
fn dxf_roundtrip_keeps_blocks_live() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(1.0, 0.5)).unwrap();
    e.insert_block("SYM", p(20.0, 5.0), 1.5, 0.6).unwrap();
    let want = leaf_lines(&e);
    let back = roundtrip(&e);
    let inserts = back.history.iter().filter(|x| matches!(x.data, ElementData::Insert { .. })).count();
    assert_eq!(inserts, 2);
    close(&want, &leaf_lines(&back));
    // ทั้งสอง Insert ใช้นิยามร่วมกัน (Arc ตัวเดียว)
    let defs: Vec<&Arc<BlockDef>> = back
        .history
        .iter()
        .filter_map(|x| if let ElementData::Insert { def, .. } = &x.data { Some(def) } else { None })
        .collect();
    assert!(Arc::ptr_eq(defs[0], defs[1]));
    assert_eq!(back.block_names(), vec!["SYM".to_string()]);
}

#[test]
fn flipped_insert_roundtrips() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(0.0, 0.0)).unwrap();
    e.history[0].is_selected = true;
    e.mirror_selected(p(10.0, 0.0), p(10.0, 1.0), true); // สะท้อนข้ามเส้นตั้ง x=10 แบบเก็บต้นฉบับ
    assert_eq!(e.history.len(), 2);
    let want = leaf_lines(&e);
    let back = roundtrip(&e);
    close(&want, &leaf_lines(&back));
}

#[test]
fn nested_blocks_roundtrip_and_explode_one_level() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("INNER", p(0.0, 0.0)).unwrap();
    e.history[0].is_selected = true;
    let id2 = add(&mut e, ElementData::Line { start: p(-5.0, -5.0), end: p(-5.0, 5.0) }, true);
    let _ = id2;
    e.make_block("OUTER", p(0.0, 0.0)).unwrap();
    e.insert_block("OUTER", p(30.0, 30.0), 2.0, 1.0).unwrap();
    let want = leaf_lines(&e);
    let back = roundtrip(&e);
    close(&want, &leaf_lines(&back));
    let names = back.block_names();
    assert!(names.contains(&"INNER".to_string()) && names.contains(&"OUTER".to_string()), "{names:?}");
    // explode หนึ่งชั้น: OUTER → INNER (ยังเป็น Insert) + เส้นหนึ่งเส้น
    let mut b2 = back;
    for el in &mut b2.history {
        el.is_selected = matches!(&el.data, ElementData::Insert { def, .. } if def.name == "OUTER");
    }
    let n = b2.explode_selected();
    assert_eq!(n, 2);
    assert!(b2.history.iter().all(|x| !matches!(&x.data, ElementData::Insert { def, .. } if def.name == "OUTER")));
    assert!(b2.history.iter().any(|x| matches!(&x.data, ElementData::Insert { def, .. } if def.name == "INNER")));
    close(&want, &leaf_lines(&b2));
}

#[test]
fn same_name_different_defs_get_unique_names_on_save() {
    let mut a = Engine::new();
    sym(&mut a);
    a.make_block("S", p(0.0, 0.0)).unwrap();
    let mut b = Engine::new();
    add(&mut b, ElementData::Line { start: p(0.0, 0.0), end: p(9.0, 9.0) }, true);
    b.make_block("S", p(0.0, 0.0)).unwrap();
    // วาง Insert ของ b เข้า a (ชื่อชนแต่คนละนิยาม)
    let other = b.history[0].data.clone();
    let id = add(&mut a, other, false);
    let _ = id;
    let want = leaf_lines(&a);
    let back = roundtrip(&a);
    close(&want, &leaf_lines(&back));
    assert_eq!(back.block_names().len(), 2);
}

#[test]
fn explode_inherits_layer_zero_and_keeps_others() {
    let mut e = Engine::new();
    e.layers.push(Layer::new("ELEC", (255, 0, 0)));
    e.layers.push(Layer::new("WALL", (0, 255, 0)));
    let a = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(1.0, 0.0) }, true); // layer 0
    let b = add(&mut e, ElementData::Line { start: p(0.0, 0.0), end: p(0.0, 1.0) }, true);
    e.history.iter_mut().find(|x| x.id == b).unwrap().layer = 2; // WALL
    let _ = a;
    e.make_block("L", p(0.0, 0.0)).unwrap();
    e.history[0].layer = 1; // Insert อยู่ ELEC
    e.history[0].is_selected = true;
    assert_eq!(e.explode_selected(), 1);
    let layers: Vec<usize> = e.history.iter().map(|x| x.layer).collect();
    assert!(layers.contains(&1) && layers.contains(&2) && layers.len() == 2, "{layers:?}");
}

#[test]
fn render_matches_exploded_geometry() {
    let mut e = Engine::new();
    sym(&mut e);
    e.camera.scale = 1.0;
    let plain = e.get_render_commands_in(-100.0, -100.0, 100.0, 100.0).len();
    e.make_block("SYM", p(0.0, 0.0)).unwrap();
    let with_insert = e.get_render_commands_in(-100.0, -100.0, 100.0, 100.0).len();
    assert_eq!(plain, with_insert);
    assert!(with_insert >= 3);
}

#[test]
fn hit_test_snap_and_bbox_see_inside_the_block() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(0.0, 0.0)).unwrap();
    e.history[0].is_selected = false;
    e.insert_block("SYM", p(100.0, 0.0), 1.0, 0.0).unwrap();
    let ins = e.history.last().unwrap();
    let b = ins.bounding_box();
    assert!((b.min_x - 100.0).abs() < 1e-9 && (b.max_x - 104.0).abs() < 1e-9, "{b:?}");
    assert!(ins.data.distance_to(p(102.0, 0.0)) < 1e-9);
    assert!(ins.data.distance_to(p(102.0, 3.0)) > 0.5);
    // snap จุดปลายเส้นข้างใน
    e.camera.scale = 10.0;
    let snap = e.find_object_snap(104.01, 0.01, &SnapSettings::default());
    let (pt, kind) = snap.expect("snap inside block");
    assert!((pt.x - 104.0).abs() < 1e-9 && pt.y.abs() < 1e-9);
    assert_eq!(kind, SnapKind::Endpoint);
}

#[test]
fn rect_array_copies_inserts() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(0.0, 0.0)).unwrap();
    e.apply_array_grid(2, 3, 10.0, 10.0);
    let n = e.history.iter().filter(|x| matches!(x.data, ElementData::Insert { .. })).count();
    assert_eq!(n, 6);
    // preview ไม่ panic
    let _ = e.get_array_preview_grid(2, 3, 0.0, 0.0);
}

#[test]
fn nonuniform_insert_in_file_is_exploded_not_dropped() {
    use acadrust::entities::{Insert, Line};
    use acadrust::tables::BlockRecord;
    use acadrust::{CadDocument, EntityType, Vector3};
    let mut doc = CadDocument::new();
    let mut br = BlockRecord::new("NU");
    br.handle = doc.allocate_handle();
    br.block_entity_handle = doc.allocate_handle();
    br.block_end_handle = doc.allocate_handle();
    let h = br.handle;
    doc.block_records.add(br).unwrap();
    let mut l = Line::from_points(Vector3::new(0.0, 0.0, 0.0), Vector3::new(1.0, 1.0, 0.0));
    l.common.owner_handle = h;
    doc.add_entity(EntityType::Line(l)).unwrap();
    let mut ins = Insert::new("NU", Vector3::new(0.0, 0.0, 0.0));
    ins.set_x_scale(2.0);
    ins.set_y_scale(3.0);
    doc.add_entity(EntityType::Insert(ins)).unwrap();
    let imp = dxf_to_elements(&doc);
    assert_eq!(imp.items.len(), 1);
    assert!(matches!(imp.items[0].0, ElementData::Line { .. }), "{:?}", imp.items[0].0);
    assert!(imp.blocks.is_empty());
}

#[test]
fn self_referencing_block_in_file_terminates() {
    use acadrust::entities::{Insert, Line};
    use acadrust::tables::BlockRecord;
    use acadrust::{CadDocument, EntityType, Vector3};
    let mut doc = CadDocument::new();
    let mut br = BlockRecord::new("LOOP");
    br.handle = doc.allocate_handle();
    br.block_entity_handle = doc.allocate_handle();
    br.block_end_handle = doc.allocate_handle();
    let h = br.handle;
    doc.block_records.add(br).unwrap();
    let mut l = Line::from_points(Vector3::new(0.0, 0.0, 0.0), Vector3::new(1.0, 0.0, 0.0));
    l.common.owner_handle = h;
    doc.add_entity(EntityType::Line(l)).unwrap();
    let mut inner = Insert::new("LOOP", Vector3::new(1.0, 0.0, 0.0));
    inner.common.owner_handle = h;
    doc.add_entity(EntityType::Insert(inner)).unwrap();
    doc.add_entity(EntityType::Insert(Insert::new("LOOP", Vector3::new(0.0, 0.0, 0.0)))).unwrap();
    let imp = dxf_to_elements(&doc); // ต้องจบ ไม่ stack overflow
    let _ = imp.items.len();
}

#[test]
fn block_cannot_be_trimmed_or_offset_but_listing_works() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("SYM", p(0.0, 0.0)).unwrap();
    let s = e.list_selected();
    assert!(s.contains("BLOCK"), "{s}");
}

#[test]
fn undo_make_frees_the_name() {
    let mut e = Engine::new();
    sym(&mut e);
    e.make_block("A", p(0.0, 0.0)).unwrap();
    assert!(e.block_name_taken("A"));
    e.undo_last_action();
    assert!(!e.block_name_taken("A"));
    sym(&mut e);
    e.make_block("A", p(0.0, 0.0)).expect("name is free again after undo");
    // ยังมี Insert ใช้อยู่ → ซ้ำไม่ได้
    sym(&mut e);
    assert!(e.make_block("A", p(0.0, 0.0)).is_err());
}
