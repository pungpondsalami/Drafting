//! ขนาดกระดาษ สเกลพิมพ์ และการเตรียมคำสั่งวาดสำหรับพิมพ์
use crate::engine::RenderCommand;

/// กระดาษ (ชื่อ, กว้าง, ยาว) มม. แนวตั้ง
pub const PAPERS: [(&str, f64, f64); 6] = [
    ("A4", 210.0, 297.0),
    ("A3", 297.0, 420.0),
    ("A2", 420.0, 594.0),
    ("A1", 594.0, 841.0),
    ("A0", 841.0, 1189.0),
    ("Letter", 215.9, 279.4),
];

/// สเกลพิมพ์ 1:n (None = พอดีหน้ากระดาษ)
pub const PRINT_SCALES: [(&str, Option<f64>); 10] = [
    ("Fit to page", None),
    ("1:1", Some(1.0)),
    ("1:2", Some(2.0)),
    ("1:5", Some(5.0)),
    ("1:10", Some(10.0)),
    ("1:20", Some(20.0)),
    ("1:50", Some(50.0)),
    ("1:100", Some(100.0)),
    ("1:200", Some(200.0)),
    ("1:500", Some(500.0)),
];
pub const PRINT_MARGIN_MM: f64 = 10.0;
/// หน่วยที่ตัววาดใช้: 1 px = 0.125 มม. บนกระดาษ
pub const PX_MM: f64 = 0.125;

/// เตรียมคำสั่งวาดสำหรับพิมพ์: ไม่มีสีเลือก, เส้นสีดำ (หรือสีจริงแต่ขาว→ดำ), มิติเป็นสีดำ
pub fn print_prepare(cmds: Vec<RenderCommand>, mono: bool) -> Vec<RenderCommand> {
    let fix = |c: (f64, f64, f64)| {
        if mono || (c.0 > 0.9 && c.1 > 0.9 && c.2 > 0.9) { (0.0, 0.0, 0.0) } else { c }
    };
    let black = (0.0, 0.0, 0.0);
    let mut cur: (f64, Vec<f64>) = (2.0, Vec::new());
    let mut out = Vec::with_capacity(cmds.len());
    for c in cmds {
        match c {
            RenderCommand::Line { x1, y1, x2, y2, color, .. } => {
                out.push(RenderCommand::Line { x1, y1, x2, y2, is_selected: false, color: fix(color) })
            }
            RenderCommand::Circle { cx, cy, radius, color, .. } => {
                out.push(RenderCommand::Circle { cx, cy, radius, is_selected: false, color: fix(color) })
            }
            RenderCommand::Arc { cx, cy, radius, start_angle, end_angle, color, .. } => {
                out.push(RenderCommand::Arc {
                    cx,
                    cy,
                    radius,
                    start_angle,
                    end_angle,
                    is_selected: false,
                    color: fix(color),
                })
            }
            RenderCommand::Polyline { points, closed, color, .. } => out.push(RenderCommand::Polyline {
                points,
                closed,
                is_selected: false,
                color: fix(color),
            }),
            RenderCommand::Fill { loops, filled, color, .. } => out.push(RenderCommand::Fill {
                loops,
                filled,
                is_selected: false,
                color: fix(color),
            }),
            RenderCommand::Style { lw, dash } => {
                cur = (lw, dash.clone());
                out.push(RenderCommand::Style { lw, dash });
            }
            RenderCommand::Text { x, y, em_px, rotation, wrap_px, text, halign, valign, color, .. } => {
                out.push(RenderCommand::Text {
                    x,
                    y,
                    em_px,
                    rotation,
                    wrap_px,
                    text,
                    halign,
                    valign,
                    is_selected: false,
                    color: fix(color),
                })
            }
            RenderCommand::Dimension {
                text_x, text_y, text,
                dim_x1, dim_y1, dim_x2, dim_y2,
                ext1_x1, ext1_y1, ext1_x2, ext1_y2,
                ext2_x1, ext2_y1, ext2_x2, ext2_y2,
                ..
            } => {
                // ตัววาดมิติใช้สีเหลืองบนจอ → บนกระดาษแตกเป็นเส้นดำ + ตัวเลขดำ
                out.push(RenderCommand::Style { lw: 1.5, dash: Vec::new() });
                for (a, b, c, d) in [
                    (ext1_x1, ext1_y1, ext1_x2, ext1_y2),
                    (ext2_x1, ext2_y1, ext2_x2, ext2_y2),
                    (dim_x1, dim_y1, dim_x2, dim_y2),
                ] {
                    out.push(RenderCommand::Line {
                        x1: a,
                        y1: b,
                        x2: c,
                        y2: d,
                        is_selected: false,
                        color: black,
                    });
                }
                out.push(RenderCommand::Text {
                    x: text_x,
                    y: text_y - 6.0,
                    em_px: 24.0,
                    rotation: 0.0,
                    wrap_px: 0.0,
                    text,
                    halign: crate::text::HAlign::Center,
                    valign: crate::text::VAlign::Bottom,
                    is_selected: false,
                    color: black,
                });
                out.push(RenderCommand::Style { lw: cur.0, dash: cur.1.clone() });
            }
        }
    }
    out
}
