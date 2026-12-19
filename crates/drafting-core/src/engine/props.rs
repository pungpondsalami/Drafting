//! Properties: อ่าน/แก้ค่าเรขาคณิตของวัตถุหนึ่งชิ้นแบบเป็นช่อง (key → ค่า)
//! ฝั่ง UI วนสร้างแถวจาก `prop_fields()` ได้เลย ไม่ต้องรู้จักชนิดวัตถุ
use super::geometry::loop_area_signed;
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    /// ตัวเลข (หน่วยโลก)
    Num,
    /// มุมเป็นองศา
    Angle,
    Text,
    Bool,
    /// อ่านอย่างเดียว (ข้อความใน `text`)
    Info,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropField {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: PropKind,
    pub num: f64,
    pub text: String,
    pub flag: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PropValue {
    Num(f64),
    Text(String),
    Flag(bool),
}

fn num(key: &'static str, label: &'static str, v: f64) -> PropField {
    PropField { key, label, kind: PropKind::Num, num: v, text: String::new(), flag: false }
}
fn ang(key: &'static str, label: &'static str, rad: f64) -> PropField {
    PropField { key, label, kind: PropKind::Angle, num: rad.to_degrees(), text: String::new(), flag: false }
}
fn info(key: &'static str, label: &'static str, t: String) -> PropField {
    PropField { key, label, kind: PropKind::Info, num: 0.0, text: t, flag: false }
}
fn flag(key: &'static str, label: &'static str, v: bool) -> PropField {
    PropField { key, label, kind: PropKind::Bool, num: 0.0, text: String::new(), flag: v }
}
fn fmt(v: f64) -> String {
    let s = format!("{:.4}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn dist(a: Point, b: Point) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

fn poly_len(points: &[Point], closed: bool) -> f64 {
    let mut s: f64 = points.windows(2).map(|w| dist(w[0], w[1])).sum();
    if closed && points.len() > 2 {
        s += dist(points[points.len() - 1], points[0]);
    }
    s
}

/// ข้อความหลายบรรทัด ↔ บรรทัดเดียว (\n เขียนเป็น "\n")
fn escape_nl(t: &str) -> String {
    t.replace('\\', "\\\\").replace('\n', "\\n")
}
fn unescape_nl(t: &str) -> String {
    let mut out = String::new();
    let mut it = t.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

impl ElementData {
    pub fn type_name(&self) -> &'static str {
        match self {
            ElementData::Line { .. } => "Line",
            ElementData::Circle { .. } => "Circle",
            ElementData::Dimension { .. } => "Dimension",
            ElementData::Dim2 { kind, .. } => match kind {
                DimKind::Radius => "Radius dimension",
                DimKind::Diameter => "Diameter dimension",
                DimKind::Angular => "Angular dimension",
            },
            ElementData::Arc { .. } => "Arc",
            ElementData::Polyline { .. } => "Polyline",
            ElementData::Fill { .. } => "Fill",
            ElementData::Hatch { .. } => "Hatch",
            ElementData::Text { .. } => "Text",
            ElementData::Insert { .. } => "Block",
            ElementData::Point { .. } => "Point",
            ElementData::Spline { .. } => "Spline",
        }
    }

    /// ช่องคุณสมบัติตามลำดับที่แสดง
    pub fn prop_fields(&self) -> Vec<PropField> {
        match self {
            ElementData::Line { start, end } => vec![
                num("x1", "Start X", start.x),
                num("y1", "Start Y", start.y),
                num("x2", "End X", end.x),
                num("y2", "End Y", end.y),
                num("length", "Length", dist(*start, *end)),
                ang("angle", "Angle", (end.y - start.y).atan2(end.x - start.x)),
            ],
            ElementData::Circle { center, radius } => vec![
                num("cx", "Center X", center.x),
                num("cy", "Center Y", center.y),
                num("radius", "Radius", *radius),
                num("diameter", "Diameter", radius * 2.0),
                info("circumference", "Circumference", fmt(TAU * radius)),
                info("area", "Area", fmt(std::f64::consts::PI * radius * radius)),
            ],
            ElementData::Arc { center, radius, start_angle, end_angle } => vec![
                num("cx", "Center X", center.x),
                num("cy", "Center Y", center.y),
                num("radius", "Radius", *radius),
                ang("start", "Start angle", *start_angle),
                ang("end", "End angle", *end_angle),
                info("length", "Length", fmt(radius * (end_angle - start_angle))),
            ],
            ElementData::Polyline { points, closed } => {
                let mut v = vec![
                    info("vertices", "Vertices", points.len().to_string()),
                    flag("closed", "Closed", *closed),
                    info("length", "Length", fmt(poly_len(points, *closed))),
                ];
                if *closed {
                    v.push(info("area", "Area", fmt(loop_area_signed(points).abs())));
                }
                v
            }
            ElementData::Text { pos, height, rotation, text, .. } => vec![
                PropField {
                    key: "text",
                    label: "Content",
                    kind: PropKind::Text,
                    num: 0.0,
                    text: escape_nl(text),
                    flag: false,
                },
                num("x", "Position X", pos.x),
                num("y", "Position Y", pos.y),
                num("height", "Height", *height),
                ang("rotation", "Rotation", *rotation),
            ],
            ElementData::Insert { def, pos, scale, rotation, flip } => vec![
                info("block", "Block", def.name.clone()),
                num("x", "Position X", pos.x),
                num("y", "Position Y", pos.y),
                num("scale", "Scale", *scale),
                ang("rotation", "Rotation", *rotation),
                flag("flip", "Mirrored", *flip),
            ],
            ElementData::Point { pos } => vec![num("x", "Position X", pos.x), num("y", "Position Y", pos.y)],
            ElementData::Dimension { start, end, offset } => vec![
                num("x1", "Start X", start.x),
                num("y1", "Start Y", start.y),
                num("x2", "End X", end.x),
                num("y2", "End Y", end.y),
                num("offset", "Offset", *offset),
                info("length", "Measured", fmt(dist(*start, *end))),
            ],
            ElementData::Dim2 { .. } => Vec::new(),
            ElementData::Spline { fit } => vec![
                info("fit", "Fit points", fit.len().to_string()),
                info("length", "Length", fmt(poly_len(&crate::nurbs::spline_polyline(fit), false))),
            ],
            ElementData::Fill { loops, .. } | ElementData::Hatch { loops, .. } => {
                vec![info("loops", "Loops", loops.len().to_string())]
            }
        }
    }

    /// สำเนาที่ตั้งช่อง `key` เป็นค่าใหม่ (None = ไม่มีช่องนี้ ค่าไม่ถูกต้อง หรือผลเสื่อม)
    pub fn with_prop(&self, key: &str, v: &PropValue) -> Option<ElementData> {
        let n = match v {
            PropValue::Num(x) if x.is_finite() => Some(*x),
            _ => None,
        };
        let mut out = self.clone();
        match &mut out {
            ElementData::Line { start, end } => match key {
                "x1" => start.x = n?,
                "y1" => start.y = n?,
                "x2" => end.x = n?,
                "y2" => end.y = n?,
                "length" => {
                    let l = n?;
                    if l <= 0.0 {
                        return None;
                    }
                    let (dx, dy) = (end.x - start.x, end.y - start.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    let (ux, uy) = if d < 1e-12 { (1.0, 0.0) } else { (dx / d, dy / d) };
                    *end = Point { x: start.x + ux * l, y: start.y + uy * l };
                }
                "angle" => {
                    let a = n?.to_radians();
                    let l = dist(*start, *end);
                    *end = Point { x: start.x + l * a.cos(), y: start.y + l * a.sin() };
                }
                _ => return None,
            },
            ElementData::Circle { center, radius } => match key {
                "cx" => center.x = n?,
                "cy" => center.y = n?,
                "radius" => {
                    if n? <= 0.0 {
                        return None;
                    }
                    *radius = n?;
                }
                "diameter" => {
                    if n? <= 0.0 {
                        return None;
                    }
                    *radius = n? / 2.0;
                }
                _ => return None,
            },
            ElementData::Arc { center, radius, start_angle, end_angle } => match key {
                "cx" => center.x = n?,
                "cy" => center.y = n?,
                "radius" => {
                    if n? <= 0.0 {
                        return None;
                    }
                    *radius = n?;
                }
                "start" | "end" => {
                    let a = n?.to_radians();
                    let (s, e) = if key == "start" {
                        (a.rem_euclid(TAU), end_angle.rem_euclid(TAU))
                    } else {
                        (start_angle.rem_euclid(TAU), a.rem_euclid(TAU))
                    };
                    let span = (e - s).rem_euclid(TAU);
                    if span < 1e-6 {
                        return None;
                    }
                    *start_angle = s;
                    *end_angle = s + span;
                }
                _ => return None,
            },
            ElementData::Polyline { points, closed } => match (key, v) {
                ("closed", PropValue::Flag(f)) => {
                    if *f && points.len() < 3 {
                        return None;
                    }
                    *closed = *f;
                }
                _ => return None,
            },
            ElementData::Text { pos, height, rotation, text, .. } => match (key, v) {
                ("text", PropValue::Text(t)) => {
                    let t = unescape_nl(t);
                    if t.trim().is_empty() {
                        return None;
                    }
                    *text = t;
                }
                ("x", _) => pos.x = n?,
                ("y", _) => pos.y = n?,
                ("height", _) => {
                    if n? <= 0.0 {
                        return None;
                    }
                    *height = n?;
                }
                ("rotation", _) => *rotation = n?.to_radians(),
                _ => return None,
            },
            ElementData::Insert { pos, scale, rotation, flip, .. } => match (key, v) {
                ("x", _) => pos.x = n?,
                ("y", _) => pos.y = n?,
                ("scale", _) => {
                    if n? <= 0.0 {
                        return None;
                    }
                    *scale = n?;
                }
                ("rotation", _) => *rotation = n?.to_radians(),
                ("flip", PropValue::Flag(f)) => *flip = *f,
                _ => return None,
            },
            ElementData::Point { pos } => match key {
                "x" => pos.x = n?,
                "y" => pos.y = n?,
                _ => return None,
            },
            ElementData::Dimension { start, end, offset } => match key {
                "x1" => start.x = n?,
                "y1" => start.y = n?,
                "x2" => end.x = n?,
                "y2" => end.y = n?,
                "offset" => *offset = n?,
                _ => return None,
            },
            ElementData::Spline { .. } | ElementData::Dim2 { .. } | ElementData::Fill { .. } | ElementData::Hatch { .. } => {
                return None;
            }
        }
        Some(out)
    }
}

impl Engine {
    /// วัตถุที่เลือกอยู่ชิ้นเดียว → (id, ชื่อชนิด, ช่อง); เลือกหลายชิ้น/ไม่เลือก = None
    pub fn single_selected_props(&self) -> Option<(u64, &'static str, Vec<PropField>)> {
        let mut it = self.history.iter().filter(|e| e.is_selected);
        let e = it.next()?;
        if it.next().is_some() {
            return None;
        }
        Some((e.id, e.data.type_name(), e.data.prop_fields()))
    }

    /// ตั้งค่าช่องของวัตถุ: Ok(true) = เปลี่ยนแล้ว, Ok(false) = ค่าเดิม
    pub fn set_prop(&mut self, id: u64, key: &str, v: &PropValue) -> Result<bool, &'static str> {
        let i = self.index_of(id).ok_or("No such object")?;
        if self.layers.get(self.history[i].layer).is_some_and(|l| l.locked) {
            return Err("Layer is locked");
        }
        let new = self.history[i].data.with_prop(key, v).ok_or("Invalid value")?;
        if format!("{:?}", new) == format!("{:?}", self.history[i].data) {
            return Ok(false);
        }
        self.checkpoint();
        let i = self.index_of(id).ok_or("No such object")?;
        self.history[i].data = new;
        self.rebuild_index();
        self.sel_rev += 1;
        Ok(true)
    }
}
