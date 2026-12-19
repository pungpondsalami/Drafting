//! คำสั่งวาด (RenderCommand) ที่ส่งให้ renderer ของ frontend
use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum RenderCommand {
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        is_selected: bool,
        color: (f64, f64, f64),
    },
    Circle {
        cx: f64,
        cy: f64,
        radius: f64,
        is_selected: bool,
        color: (f64, f64, f64),
    },
    Dimension {
        text_x: f64,
        text_y: f64,
        text: String,
        is_selected: bool,
        // เส้นมิติหลัก (dim line)
        dim_x1: f64, dim_y1: f64,
        dim_x2: f64, dim_y2: f64,
        // extension lines (2 เส้นขั้น)
        ext1_x1: f64, ext1_y1: f64, ext1_x2: f64, ext1_y2: f64,
        ext2_x1: f64, ext2_y1: f64, ext2_x2: f64, ext2_y2: f64,
    },
    Arc {
        cx: f64,
        cy: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        is_selected: bool,
        color: (f64, f64, f64),
    },
    Polyline {
        points: Vec<(f64, f64)>,
        closed: bool,
        is_selected: bool,
        color: (f64, f64, f64),
    },
    Fill {
        loops: Vec<Vec<(f64, f64)>>,
        filled: bool,
        is_selected: bool,
        color: (f64, f64, f64),
    },
    /// ตั้งความหนา (px) และ dash (px, ว่าง = ทึบ) ให้คำสั่งวาดเส้นที่ตามมา
    Style { lw: f64, dash: Vec<f64> },
    /// พิกัดและขนาดเป็นพิกเซลหน้าจอแล้ว; em_px = ขนาด em ของฟอนต์, wrap_px > 0 = ตัดบรรทัด
    Text {
        x: f64,
        y: f64,
        em_px: f64,
        rotation: f64,
        wrap_px: f64,
        text: String,
        halign: HAlign,
        valign: VAlign,
        is_selected: bool,
        color: (f64, f64, f64),
    },
}

#[derive(Debug)]
pub struct ApplyAnimation {
    pub is_playing: bool,
    pub timer: f64,
    pub total_duration: f64, // เวลารวมทั้งหมด
    pub stagger_delay: f64,  // delay ระหว่างแต่ละตัว
    pub elements_to_reveal: Vec<u64>,
}

impl Default for ApplyAnimation {
    fn default() -> Self {
        Self {
            is_playing: false,
            timer: 0.0,
            total_duration: 0.0,
            stagger_delay: 0.03,
            elements_to_reveal: Vec::new(),
        }
    }
}

impl Engine {
    pub fn get_render_commands(&self, screen_w: f64, screen_h: f64) -> Vec<RenderCommand> {
        self.get_render_commands_in(0.0, 0.0, screen_w, screen_h)
    }

    pub fn get_render_commands_in(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<RenderCommand> {
        let p1 = self.camera.screen_to_world(x0, y0);
        let p2 = self.camera.screen_to_world(x1, y1);
        let viewport_bounds = BoundingBox::from_points(p1.0, p1.1, p2.0, p2.1);
        let visible_elements = self.get_visible_elements(viewport_bounds);
        // Insert → วัตถุธรรมดาข้างใน (ใช้ layer/สี/ลายเส้น/สถานะเลือก/id ของ Insert) แล้ววาดต่อเหมือนวัตถุปกติ
        let insert_children: Vec<DrawingElement> = visible_elements
            .iter()
            .filter(|e| matches!(e.data, ElementData::Insert { .. }))
            .flat_map(|e| e.insert_children_in(&self.layers))
            .collect();
        let visible_elements: Vec<&DrawingElement> = visible_elements
            .into_iter()
            .filter(|e| !matches!(e.data, ElementData::Insert { .. }))
            .chain(insert_children.iter())
            .collect();
        let mut commands = Vec::with_capacity(visible_elements.len());
        let mut last_style: (f64, Vec<f64>) = (2.0, Vec::new()); // เท่าค่าเริ่มต้นของตัววาด
        for el in visible_elements {
            let mut draw_scale = 1.0f64;
            if self.apply_anim.is_playing {
                // elements_to_reveal เรียงตาม id จากน้อยไปมากเสมอ (id ใหม่เพิ่มขึ้นเรื่อย ๆ)
                // ใช้ binary search แทนสแกนทั้งลิสต์ต่อวัตถุต่อเฟรม
                if let Ok(idx) = self.apply_anim.elements_to_reveal.binary_search(&el.id) {
                    let start_time = idx as f64 * self.apply_anim.stagger_delay;
                    let progress = ((self.apply_anim.timer - start_time) / 0.2).clamp(0.0, 1.0);

                    if progress <= 0.0 {
                        continue;
                    }

                    draw_scale = if progress < 0.6 {
                        progress / 0.6 * 1.2
                    } else {
                        1.2 - (progress - 0.6) / 0.4 * 0.2
                    };
                }
            }

            let col = self.pen_color(el);
            if !matches!(el.data, ElementData::Text { .. } | ElementData::Dimension { .. } | ElementData::Dim2 { .. }) {
                let st = self.pen_style(el);
                if st != last_style {
                    commands.push(RenderCommand::Style { lw: st.0, dash: st.1.clone() });
                    last_style = st;
                }
            }

            match &el.data {
                ElementData::Insert { .. } => {} // ถูกแตกเป็นวัตถุข้างในไปแล้วด้านบน
                // --- Point: กากบาทขนาดคงที่บนจอ ---
                ElementData::Point { pos } => {
                    let (sx, sy) = self.camera.world_to_screen(pos.x, pos.y);
                    let a = 5.0 * draw_scale;
                    for (x1, y1, x2, y2) in [(sx - a, sy, sx + a, sy), (sx, sy - a, sx, sy + a)] {
                        commands.push(RenderCommand::Line {
                            x1,
                            y1,
                            x2,
                            y2,
                            is_selected: el.is_selected,
                            color: col,
                        });
                    }
                }
                // --- Line ---
                ElementData::Line { start, end } => {
                    let mid_x = (start.x + end.x) / 2.0;
                    let mid_y = (start.y + end.y) / 2.0;
                    let new_start_x = mid_x + (start.x - mid_x) * draw_scale;
                    let new_start_y = mid_y + (start.y - mid_y) * draw_scale;
                    let new_end_x = mid_x + (end.x - mid_x) * draw_scale;
                    let new_end_y = mid_y + (end.y - mid_y) * draw_scale;
                    let s = self.camera.world_to_screen(new_start_x, new_start_y);
                    let e = self.camera.world_to_screen(new_end_x, new_end_y);
                    // ปลายอยู่ไกลเกินที่ Cairo รับได้ (~8 ล้าน px) → ตัดให้เหลือส่วนในกรอบก่อน
                    let (s, e) = if s.0.abs().max(s.1.abs()).max(e.0.abs()).max(e.1.abs()) > 1.0e6 {
                        match clip_line(s, e, (x0, y0, x1, y1)) {
                            Some((a, b)) => (a, b),
                            None => continue,
                        }
                    } else {
                        (s, e)
                    };
                    commands.push(RenderCommand::Line {
                        x1: s.0,
                        y1: s.1,
                        x2: e.0,
                        y2: e.1,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
                // --- Circle ---
                ElementData::Circle { center, radius } => {
                    let c = self.camera.world_to_screen(center.x, center.y);
                    let r = radius * self.camera.scale * draw_scale;
                    commands.push(RenderCommand::Circle {
                        cx: c.0,
                        cy: c.1,
                        radius: r,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
                ElementData::Dimension { .. } | ElementData::Dim2 { .. } => {
                    let prims = match &el.data {
                        ElementData::Dimension { start, end, offset } => {
                            linear_dim_prims(*start, *end, *offset, &self.dim_style)
                        }
                        ElementData::Dim2 { kind, p } => dim2_prims(*kind, p, &self.dim_style),
                        _ => Vec::new(),
                    };
                    let yellow = (0.9, 0.9, 0.0);
                    commands.push(RenderCommand::Style { lw: 1.2, dash: Vec::new() });
                    last_style = (1.2, Vec::new());
                    let w2s = |p: Point| self.camera.world_to_screen(p.x, p.y);
                    for prim in prims {
                        match prim {
                            DimPrim::Line(a, b) => {
                                let (sa, sb) = (w2s(a), w2s(b));
                                commands.push(RenderCommand::Line {
                                    x1: sa.0,
                                    y1: sa.1,
                                    x2: sb.0,
                                    y2: sb.1,
                                    is_selected: el.is_selected,
                                    color: yellow,
                                });
                            }
                            DimPrim::Arc { center, radius, start, end } => {
                                let c = w2s(center);
                                commands.push(RenderCommand::Arc {
                                    cx: c.0,
                                    cy: c.1,
                                    radius: radius * self.camera.scale,
                                    start_angle: start,
                                    end_angle: end,
                                    is_selected: el.is_selected,
                                    color: yellow,
                                });
                            }
                            DimPrim::Poly { pts, filled } => {
                                let sp: Vec<(f64, f64)> = pts.iter().map(|p| w2s(*p)).collect();
                                if filled {
                                    commands.push(RenderCommand::Fill {
                                        loops: vec![sp],
                                        filled: true,
                                        is_selected: el.is_selected,
                                        color: yellow,
                                    });
                                } else {
                                    commands.push(RenderCommand::Polyline {
                                        points: sp,
                                        closed: false,
                                        is_selected: el.is_selected,
                                        color: yellow,
                                    });
                                }
                            }
                            DimPrim::Text { pos, text, height, rotation, valign } => {
                                let em_px = height * text::EM_PER_HEIGHT * self.camera.scale * draw_scale;
                                if em_px < 3.0 {
                                    continue;
                                }
                                let s = w2s(pos);
                                commands.push(RenderCommand::Text {
                                    x: s.0,
                                    y: s.1,
                                    em_px,
                                    rotation,
                                    wrap_px: 0.0,
                                    text,
                                    halign: HAlign::Center,
                                    valign,
                                    is_selected: el.is_selected,
                                    color: yellow,
                                });
                            }
                        }
                    }
                }
                ElementData::Arc { center, radius, start_angle, end_angle } => {
                    let c = self.camera.world_to_screen(center.x, center.y);
                    commands.push(RenderCommand::Arc {
                        cx: c.0,
                        cy: c.1,
                        radius: radius * self.camera.scale * draw_scale,
                        start_angle: *start_angle,
                        end_angle: *end_angle,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
                ElementData::Polyline { points, closed } => {
                    let bb = el.bounding_box();
                    let (mx, my) = ((bb.min_x + bb.max_x) / 2.0, (bb.min_y + bb.max_y) / 2.0);
                    let pts = points
                        .iter()
                        .map(|p| {
                            self.camera.world_to_screen(
                                mx + (p.x - mx) * draw_scale,
                                my + (p.y - my) * draw_scale,
                            )
                        })
                        .collect();
                    commands.push(RenderCommand::Polyline {
                        points: pts,
                        closed: *closed,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
                ElementData::Spline { fit } => {
                    let bb = el.bounding_box();
                    let (mx, my) = ((bb.min_x + bb.max_x) / 2.0, (bb.min_y + bb.max_y) / 2.0);
                    let pts = crate::nurbs::spline_polyline(fit)
                        .iter()
                        .map(|p| {
                            self.camera.world_to_screen(
                                mx + (p.x - mx) * draw_scale,
                                my + (p.y - my) * draw_scale,
                            )
                        })
                        .collect();
                    commands.push(RenderCommand::Polyline {
                        points: pts,
                        closed: false,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
                ElementData::Text { pos, height, rotation, text, halign, valign, width } => {
                    let em_px = height * text::EM_PER_HEIGHT * self.camera.scale * draw_scale;
                    if em_px < 3.0 {
                        continue; // เล็กเกินอ่าน ไม่ต้องวาด
                    }
                    let s = self.camera.world_to_screen(pos.x, pos.y);
                    commands.push(RenderCommand::Text {
                        x: s.0,
                        y: s.1,
                        em_px,
                        rotation: *rotation,
                        wrap_px: width * self.camera.scale,
                        text: text.clone(),
                        halign: *halign,
                        valign: *valign,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
                ElementData::Hatch { loops, spec } => {
                    let bb = el.bounding_box();
                    if (bb.max_x - bb.min_x) * self.camera.scale < 1.0
                        && (bb.max_y - bb.min_y) * self.camera.scale < 1.0
                    {
                        continue;
                    }
                    // เส้นลายถี่กว่า 3 px มองไม่ออก → วาดทึบแทน
                    let lines = if spec.spacing * self.camera.scale >= 3.0 {
                        hatch::pattern_segments(loops, spec, Some(&viewport_bounds))
                    } else {
                        None
                    };
                    match lines {
                        Some(lines) => {
                            let st = ((self.pen_style(el).0 * 0.5).max(1.0), Vec::new());
                            if st != last_style {
                                commands.push(RenderCommand::Style { lw: st.0, dash: st.1.clone() });
                                last_style = st;
                            }
                            for (a, b) in lines {
                                let s = self.camera.world_to_screen(a.x, a.y);
                                let e = self.camera.world_to_screen(b.x, b.y);
                                commands.push(RenderCommand::Line {
                                    x1: s.0,
                                    y1: s.1,
                                    x2: e.0,
                                    y2: e.1,
                                    is_selected: el.is_selected,
                                    color: col,
                                });
                            }
                        }
                        None => {
                            let loops = loops
                                .iter()
                                .map(|l| {
                                    l.iter().map(|p| self.camera.world_to_screen(p.x, p.y)).collect()
                                })
                                .collect();
                            commands.push(RenderCommand::Fill {
                                loops,
                                filled: true,
                                is_selected: el.is_selected,
                                color: col,
                            });
                        }
                    }
                }
                ElementData::Fill { loops, filled } => {
                    let bb = el.bounding_box();
                    if (bb.max_x - bb.min_x) * self.camera.scale < 1.0
                        && (bb.max_y - bb.min_y) * self.camera.scale < 1.0
                    {
                        continue;
                    }
                    let (mx, my) = ((bb.min_x + bb.max_x) / 2.0, (bb.min_y + bb.max_y) / 2.0);
                    let loops = loops
                        .iter()
                        .map(|l| {
                            l.iter()
                                .map(|p| {
                                    self.camera.world_to_screen(
                                        mx + (p.x - mx) * draw_scale,
                                        my + (p.y - my) * draw_scale,
                                    )
                                })
                                .collect()
                        })
                        .collect();
                    commands.push(RenderCommand::Fill {
                        loops,
                        filled: *filled,
                        is_selected: el.is_selected,
                        color: col,
                    });
                }
            }
        }
        commands
    }

    pub fn render_commands_at_target(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<RenderCommand> {
        let saved = (self.camera.scale, self.camera.offset);
        self.camera.scale = self.camera.target_scale;
        self.camera.offset = self.camera.target_offset;
        let r = self.get_render_commands_in(x0, y0, x1, y1);
        self.camera.scale = saved.0;
        self.camera.offset = saved.1;
        r
    }
}
