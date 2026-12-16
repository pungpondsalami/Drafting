// blocks.rs - แตกบล็อก (INSERT) และ DIMENSION ให้เป็นวัตถุธรรมดาตอนเปิดไฟล์
//
// การคำนวณ transform (หมุน/สเกล/กระจก/MINSERT/สืบทอด layer และสีของ INSERT)
// ใช้ของ acadrust ส่วนไฟล์นี้ดูแลเรื่องที่มันทำให้ไม่ตรงกับโครงสร้างของเรา

use crate::engine::{ElementData, Point};
use acadrust::entities::{Arc, Circle, Dimension, Ellipse, Insert};
use acadrust::types::{Matrix4, Transform};
use acadrust::{CadDocument, EntityType};
use std::f64::consts::{PI, TAU};

/// บล็อกซ้อนบล็อกลึกสุดกี่ชั้น (กันไฟล์ที่อ้างวนกัน)
pub const MAX_DEPTH: u8 = 8;

/// วัตถุข้างในบล็อกของ INSERT แปลงเป็นพิกัดโลกแล้ว; None = ไม่พบบล็อกชื่อนี้
pub fn explode_insert(doc: &CadDocument, ins: &Insert) -> Option<Vec<EntityType>> {
    let br = doc.block_records.get(&ins.block_name)?;
    let mut ents: Vec<EntityType> = doc
        .entities_in_block(&ins.block_name)
        .cloned()
        .collect();
    // acadrust ไม่คิดจุดฐานของบล็อก (BLOCK 10/20): ย้ายให้จุดฐานอยู่ที่ origin ก่อนแตก
    let b = br.base_point;
    if b.x != 0.0 || b.y != 0.0 || b.z != 0.0 {
        let t = Transform::from_matrix(Matrix4::translation(-b.x, -b.y, -b.z));
        for e in ents.iter_mut() {
            e.as_entity_mut().apply_transform(&t);
        }
    }
    let mut out = ins.explode(&ents);
    // acadrust สืบทอด layer/สี/ความหนาให้แล้ว แต่ linetype ByBlock ยังไม่ทำ
    for e in out.iter_mut() {
        if e.common().linetype.eq_ignore_ascii_case("byblock") {
            e.common_mut().linetype = ins.common.linetype.clone();
        }
    }
    Some(out)
}

/// เส้นมิติ/ลูกศร/ตัวเลขของ DIMENSION อยู่ในบล็อกนิรนาม (*D1, ...) พิกัดโลกอยู่แล้ว
pub fn dimension_entities(doc: &CadDocument, d: &Dimension) -> Option<Vec<EntityType>> {
    let name = &d.base().block_name;
    if name.is_empty() {
        return None;
    }
    doc.block_records.get(name)?;
    Some(
        doc.entities_in_block(name)
            .filter(|e| {
                !matches!(
                    e,
                    EntityType::Block(_)
                        | EntityType::BlockEnd(_)
                        | EntityType::AttributeDefinition(_)
                        | EntityType::Point(_) // จุดนิยามมิติ (DEFPOINTS) ไม่ต้องแสดง
                )
            })
            .cloned()
            .collect(),
    )
}

/// ตัวแตก INSERT เปลี่ยน CIRCLE/ARC สเกลไม่เท่ากันเป็นวงรี; ถ้ายังกลมอยู่ให้คืนเป็น Circle/Arc
pub fn ellipse_round(el: &Ellipse) -> Option<ElementData> {
    if (el.minor_axis_ratio - 1.0).abs() > 1e-9 {
        return None;
    }
    let r = el.major_axis.x.hypot(el.major_axis.y);
    if !(r > 0.0) {
        return None;
    }
    let center = Point { x: el.center.x, y: el.center.y };
    let span = el.end_parameter - el.start_parameter;
    if (span - TAU).abs() < 1e-6 || span.abs() < 1e-12 {
        return Some(ElementData::Circle { center, radius: r });
    }
    let a0 = el.major_axis.y.atan2(el.major_axis.x);
    let start = a0 + el.start_parameter;
    let mut end = a0 + el.end_parameter;
    while end <= start {
        end += TAU;
    }
    Some(ElementData::Arc { center, radius: r, start_angle: start, end_angle: end })
}

/// ARC → ElementData; normal ที่ชี้ลง (-Z) กลับแกน X ของพิกัด OCS (เกิดตอนบล็อกถูกกระจก)
pub fn arc_element(a: &Arc) -> ElementData {
    let (mut s, mut e, mut cx) = (a.start_angle, a.end_angle, a.center.x);
    if a.normal.z < 0.0 {
        cx = -cx;
        (s, e) = (PI - e, PI - s);
    }
    while e <= s {
        e += TAU;
    }
    ElementData::Arc {
        center: Point { x: cx, y: a.center.y },
        radius: a.radius,
        start_angle: s,
        end_angle: e,
    }
}

pub fn circle_element(c: &Circle) -> ElementData {
    let cx = if c.normal.z < 0.0 { -c.center.x } else { c.center.x };
    ElementData::Circle { center: Point { x: cx, y: c.center.y }, radius: c.radius }
}

/// พื้นที่โมเดลทั้งหมดหลังแตก INSERT (ซ้อนได้) และ DIMENSION แล้ว
pub fn flatten_model_space(doc: &CadDocument) -> Vec<EntityType> {
    flatten_model_space_keeping(doc, &|_| false)
}

/// เหมือน flatten_model_space แต่ INSERT ที่ keep(ins) = true ไม่ถูกแตก (เก็บเป็นบล็อกอ้างอิง)
pub fn flatten_model_space_keeping(doc: &CadDocument, keep: &dyn Fn(&Insert) -> bool) -> Vec<EntityType> {
    let mut out = Vec::new();
    for e in doc.model_space_entities() {
        flatten_into(doc, e, 0, keep, &mut out);
    }
    out
}

/// แตก INSERT/DIMENSION ของเอนทิตีเดียว (ใช้กับของข้างในนิยามบล็อก)
pub fn flatten_entity_keeping(doc: &CadDocument, e: &EntityType, keep: &dyn Fn(&Insert) -> bool, out: &mut Vec<EntityType>) {
    flatten_into(doc, e, 0, keep, out);
}

fn flatten_into(doc: &CadDocument, e: &EntityType, depth: u8, keep: &dyn Fn(&Insert) -> bool, out: &mut Vec<EntityType>) {
    if let EntityType::Insert(ins) = e {
        if keep(ins) {
            out.push(e.clone());
            return;
        }
    }
    let children = match e {
        EntityType::Insert(ins) if depth < MAX_DEPTH => explode_insert(doc, ins),
        EntityType::Dimension(d) if depth < MAX_DEPTH => dimension_entities(doc, d),
        _ => None,
    };
    match children {
        Some(list) => {
            for c in &list {
                flatten_into(doc, c, depth + 1, keep, out);
            }
        }
        // ธรรมดา หรือแตกไม่ได้ (ไม่มีบล็อก/ลึกเกิน): ส่งต่อตามเดิม
        // INSERT/DIMENSION ที่ค้างอยู่จะไปตกที่ `_ => skipped += 1` ให้นับเป็นวัตถุที่ข้าม
        None => out.push(e.clone()),
    }
}

/// INSERT ที่ทำเป็นบล็อกอ้างอิง (ElementData::Insert) ได้: Some((สเกล, กลับด้านซ้าย-ขวา))
/// เงื่อนไข: ชื่อปกติ (ไม่ใช่ *D/*U) มีนิยามอยู่ ไม่ใช่ MINSERT สเกลเท่ากันทั้ง X/Y (X ติดลบ = กลับด้าน) และไม่มี normal กลับด้าน
/// ที่เหลือยังแตกเป็นวัตถุธรรมดาเหมือนเดิม
pub fn block_insert_params(doc: &CadDocument, ins: &Insert) -> Option<(f64, bool)> {
    let name = ins.block_name.as_str();
    if name.is_empty() || name.starts_with('*') || doc.block_records.get(name).is_none() {
        return None;
    }
    if ins.column_count > 1 || ins.row_count > 1 {
        return None;
    }
    let (sx, sy) = (ins.x_scale(), ins.y_scale());
    if !(sx.is_finite() && sy.is_finite() && sy > 1e-9) || (sx.abs() - sy).abs() > 1e-9 * sy.max(1.0) {
        return None;
    }
    if (ins.normal.z - 1.0).abs() > 1e-9 || ins.normal.x.abs() > 1e-9 || ins.normal.y.abs() > 1e-9 {
        return None;
    }
    if !ins.insert_point.x.is_finite() || !ins.insert_point.y.is_finite() || !ins.rotation.is_finite() {
        return None;
    }
    Some((sy, sx < 0.0))
}
