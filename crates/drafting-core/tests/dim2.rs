use drafting_core::dxf_io::engine_to_dxf_bytes;
use drafting_core::engine::*;

fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn label(d: &ElementData) -> String {
    match d {
        ElementData::Dim2 { kind, p } => dim2_label(*kind, p).unwrap(),
        _ => panic!("not a dim"),
    }
}

#[test]
fn radius_diameter_labels() {
    let r = radial_dim(false, p(0.0, 0.0), 5.0, p(8.0, 6.0)).unwrap();
    assert_eq!(label(&r), "R5.00");
    let d = radial_dim(true, p(0.0, 0.0), 5.0, p(8.0, 6.0)).unwrap();
    assert_eq!(label(&d), "\u{2300}10.00");
    assert!(radial_dim(false, p(0.0, 0.0), 0.0, p(1.0, 1.0)).is_none());
}

#[test]
fn angular_right_angle_and_reflex() {
    let l1 = (p(0.0, 0.0), p(10.0, 0.0));
    let l2 = (p(0.0, 0.0), p(0.0, 10.0));
    let a = angular_dim(l1, p(5.0, 0.0), l2, p(0.0, 5.0), p(3.0, 3.0)).unwrap();
    assert_eq!(label(&a), "90.00\u{b0}");
    // ตำแหน่งส่วนโค้งอยู่อีกฝั่ง → มุมกลับ 270°
    let b = angular_dim(l1, p(5.0, 0.0), l2, p(0.0, 5.0), p(-3.0, -3.0)).unwrap();
    assert_eq!(label(&b), "270.00\u{b0}");
    // คลิกฝั่งลบของเส้น → แขนอยู่ฝั่งนั้น มุม 90° เหมือนเดิมแต่คนละช่อง
    let c = angular_dim(l1, p(-5.0, 0.0), l2, p(0.0, 5.0), p(-3.0, 3.0)).unwrap();
    assert_eq!(label(&c), "90.00\u{b0}");
    assert_eq!(
        angular_dim((p(0.0, 0.0), p(1.0, 0.0)), p(1.0, 0.0), (p(0.0, 1.0), p(1.0, 1.0)), p(1.0, 1.0), p(5.0, 5.0)).err(),
        Some("Lines are parallel")
    );
}

#[test]
fn transforms_keep_value() {
    let a = angular_dim(
        (p(0.0, 0.0), p(10.0, 0.0)),
        p(5.0, 0.0),
        (p(0.0, 0.0), p(0.0, 10.0)),
        p(0.0, 5.0),
        p(3.0, 3.0),
    )
    .unwrap();
    let rot = a.rotated(p(1.0, 2.0), 0.7);
    assert_eq!(label(&rot), "90.00\u{b0}");
    let mir = a.mirrored(p(0.0, 0.0), p(1.0, 1.0));
    assert_eq!(label(&mir), "90.00\u{b0}");
    let mut sc = radial_dim(false, p(0.0, 0.0), 5.0, p(8.0, 6.0)).unwrap();
    sc.scale_about(p(0.0, 0.0), 2.0);
    assert_eq!(label(&sc), "R10.00");
}

#[test]
fn engine_hit_bbox_and_dxf() {
    let mut e = Engine::new();
    let data = radial_dim(true, p(0.0, 0.0), 5.0, p(8.0, 6.0)).unwrap();
    let id = e.get_next_id();
    e.add_element(DrawingElement {
        id,
        is_selected: false,
        layer: 0,
        color: None,
        style: Default::default(),
        data: data.clone(),
    });
    // เส้นอยู่บนทิศ (8,6) ผ่านศูนย์กลาง: จุด (4,3) ต้องชนเส้น
    assert!(data.distance_to(p(4.0, 3.0)) < 1e-6);
    let bb = e.history[0].bounding_box();
    assert!(bb.max_x > 7.9 && bb.min_x < -3.9);
    let bytes = engine_to_dxf_bytes(&e).unwrap();
    let txt = String::from_utf8_lossy(&bytes);
    assert!(txt.contains("%%c10.00"), "DXF should carry the diameter text");
}

fn parts(d: &ElementData, st: &DimStyle) -> Vec<ElementData> {
    dim_elements(d, st).expect("dimension")
}

#[test]
fn arrows_follow_style() {
    let lin = ElementData::Dimension { start: p(0.0, 0.0), end: p(100.0, 0.0), offset: 20.0 };
    let count = |v: &[ElementData], f: fn(&ElementData) -> bool| v.iter().filter(|x| f(x)).count();
    let is_fill = |x: &ElementData| matches!(x, ElementData::Fill { .. });
    let is_poly = |x: &ElementData| matches!(x, ElementData::Polyline { .. });
    let is_line = |x: &ElementData| matches!(x, ElementData::Line { .. });
    let is_text = |x: &ElementData| matches!(x, ElementData::Text { .. });
    let mut st = DimStyle::default();
    let v = parts(&lin, &st);
    assert_eq!(count(&v, is_fill), 2, "two filled arrowheads");
    assert_eq!(count(&v, is_text), 1);
    st.arrow = ArrowKind::Open;
    let v = parts(&lin, &st);
    assert_eq!((count(&v, is_poly), count(&v, is_fill)), (2, 0));
    st.arrow = ArrowKind::Tick;
    let lines_tick = count(&parts(&lin, &st), is_line);
    st.arrow = ArrowKind::Dot;
    let v = parts(&lin, &st);
    assert_eq!(count(&v, is_fill), 2);
    // Tick = เส้นเพิ่ม 2 เส้นเทียบกับ Dot (ไม่มี Fill): ext 2 + dim 1 + tick 2 = 5
    assert_eq!(lines_tick, 5);
}

#[test]
fn text_place_breaks_the_line() {
    let lin = ElementData::Dimension { start: p(0.0, 0.0), end: p(100.0, 0.0), offset: 20.0 };
    let n_lines = |st: &DimStyle| parts(&lin, st).iter().filter(|x| matches!(x, ElementData::Line { .. })).count();
    let above = DimStyle { text_place: TextPlace::Above, ..DimStyle::default() };
    let inline = DimStyle { text_place: TextPlace::InLine, ..DimStyle::default() };
    assert_eq!(n_lines(&above), 3); // ext x2 + เส้นมิติเต็ม
    assert_eq!(n_lines(&inline), 4); // เส้นมิติถูกตัดเป็น 2 ท่อน
    // เส้นสั้นกว่าตัวเลข → ไม่ตัด
    let tiny = ElementData::Dimension { start: p(0.0, 0.0), end: p(2.0, 0.0), offset: 5.0 };
    let n = dim_elements(&tiny, &inline).unwrap().iter().filter(|x| matches!(x, ElementData::Line { .. })).count();
    assert_eq!(n, 3);
}

#[test]
fn text_is_readable_and_sized() {
    let st = DimStyle { text_height: 5.0, ..DimStyle::default() };
    for (a, b) in [(p(0.0, 0.0), p(10.0, 0.0)), (p(10.0, 0.0), p(0.0, 0.0)), (p(0.0, 0.0), p(0.0, 10.0)), (p(0.0, 10.0), p(0.0, 0.0))] {
        let d = ElementData::Dimension { start: a, end: b, offset: 3.0 };
        let t = parts(&d, &st).into_iter().find_map(|x| match x {
            ElementData::Text { rotation, height, .. } => Some((rotation, height)),
            _ => None,
        });
        let (rot, h) = t.unwrap();
        assert_eq!(h, 5.0);
        assert!(rot > -std::f64::consts::FRAC_PI_2 - 1e-6 && rot <= std::f64::consts::FRAC_PI_2 + 1e-6, "rotation {rot}");
    }
}

#[test]
fn style_is_undoable_and_saved_in_dxf() {
    let mut e = Engine::new();
    let st = DimStyle { arrow: ArrowKind::Dot, arrow_size: 4.0, text_height: 6.0, text_place: TextPlace::InLine };
    assert!(e.set_dim_style(st));
    assert!(!e.set_dim_style(st));
    e.undo_last_action();
    assert_eq!(e.dim_style, DimStyle::default());
    e.redo_last_action();
    assert_eq!(e.dim_style, st);
    let bytes = engine_to_dxf_bytes(&e).unwrap();
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes)).unwrap().read().unwrap();
    let imp = drafting_core::dxf_io::dxf_to_elements(&doc);
    assert_eq!(imp.dim_style, Some(st));
    // ไฟล์ที่ไม่ได้เขียนโดย Drafting → None
    let plain = acadrust::CadDocument::new();
    assert_eq!(drafting_core::dxf_io::dxf_to_elements(&plain).dim_style, None);
}
