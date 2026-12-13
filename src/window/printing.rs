//! พิมพ์: ไดอะล็อก, เลือกกรอบพิมพ์, preview
use super::*;

impl DraftingWindow {
    /// กล่องตั้งค่าพิมพ์: กระดาษ แนวกระดาษ พื้นที่ สเกล สี
    pub(super) fn show_print_dialog(&self) {
        // แท็บ Layout พิมพ์ทั้งแผ่นด้วยการตั้งค่าของมันเอง
        if self.layout_print() {
            return;
        }
        let imp = self.imp();
        if imp.is_dialog_open.get() {
            return;
        }
        let dialog = adw::AlertDialog::new(
            Some("Print"),
            Some("In the next window choose a printer, or “Print to File” to save a PDF."),
        );
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_Print…")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("cancel");

        let o = imp.print_opts.get();
        let mk = |items: &[&str], sel: u32| {
            let d = gtk::DropDown::new(Some(gtk::StringList::new(items)), gtk::Expression::NONE);
            d.set_selected(sel);
            d
        };
        let papers: Vec<&str> = PAPERS.iter().map(|p| p.0).collect();
        let scales: Vec<&str> = PRINT_SCALES.iter().map(|p| p.0).collect();
        let paper = mk(&papers, o.0);
        let orient = mk(&["Landscape", "Portrait"], o.1);
        let area = mk(&["Current view", "Everything", "Window"], o.2);
        let scale = mk(&scales, o.3);
        let color = mk(&["Black", "Colour"], o.4);

        let lbl = |s: &str| gtk::Label::builder().label(s).xalign(0.0).build();
        let grid = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(8)
            .halign(gtk::Align::Center)
            .build();
        for (i, (name, w)) in [
            ("Paper", &paper),
            ("Orientation", &orient),
            ("Area", &area),
            ("Scale", &scale),
            ("Lines", &color),
        ]
        .iter()
        .enumerate()
        {
            grid.attach(&lbl(name), 0, i as i32, 1, 1);
            grid.attach(*w, 1, i as i32, 1, 1);
        }
        dialog.set_extra_child(Some(&grid));

        imp.is_dialog_open.set(true);
        dialog.connect_closed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| {
                obj.imp().is_dialog_open.set(false);
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));
        dialog.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |_, response| {
                    if response != "ok" {
                        return;
                    }
                    let sel = (
                        paper.selected(),
                        orient.selected(),
                        area.selected(),
                        scale.selected(),
                        color.selected(),
                    );
                    obj.imp().print_opts.set(sel);
                    // เปิดหน้าต่างพิมพ์หลังกล่องนี้ปิดสนิท
                    glib::idle_add_local_once(glib::clone!(
                        #[weak]
                        obj,
                        move || {
                            if sel.2 == 2 {
                                obj.begin_print_window(
                                    sel.0 as usize,
                                    sel.1 == 0,
                                    sel.3 as usize,
                                    sel.4 == 0,
                                );
                            } else {
                                obj.run_print(
                                    sel.0 as usize,
                                    sel.1 == 0,
                                    sel.2 == 1,
                                    sel.3 as usize,
                                    sel.4 == 0,
                                    None,
                                );
                            }
                        }
                    ));
                }
            ),
        );
        dialog.present(Some(self));
    }

    /// พิมพ์แบบลากกรอบ: จำค่าที่เลือกไว้ แล้วรอให้ผู้ใช้ลากกรอบบนจอ (Esc ยกเลิก)
    pub(super) fn begin_print_window(&self, paper: usize, landscape: bool, scale: usize, mono: bool) {
        self.imp().print_req.set(Some((paper, landscape, scale, mono)));
        self.set_tool(DrawingMode::PrintWindow);
    }

    /// window = Some(กรอบในพิกัดแบบ) พิมพ์เฉพาะในกรอบนั้น
    pub(super) fn run_print(
        &self,
        paper: usize,
        landscape: bool,
        whole: bool,
        scale: usize,
        mono: bool,
        window: Option<(f64, f64, f64, f64)>,
    ) {
        let imp = self.imp();
        let Some(page) = imp.tab_view.selected_page() else { return };
        let (Some(&(_, pw0, ph0)), Some(&(_, n))) = (PAPERS.get(paper), PRINT_SCALES.get(scale)) else {
            return;
        };
        let (pw, ph) = if landscape { (ph0, pw0) } else { (pw0, ph0) };
        // พื้นที่พิมพ์ในหน่วย "px" (1 px = 0.125 มม. ตามที่ความหนาเส้นใช้: 0.25 มม. = 2 px)
        let (bw, bh) = (
            (pw - 2.0 * PRINT_MARGIN_MM) / PX_MM,
            (ph - 2.0 * PRINT_MARGIN_MM) / PX_MM,
        );
        let (cw, ch) = (page.child().width() as f64, page.child().height() as f64);

        let cmds = self
            .with_engine(|d| {
                let (x0, y0, x1, y1) = if let Some(w) = window {
                    w
                } else if whole {
                    let (a, b) = d.get_elements_bounds()?;
                    (a.x, a.y, b.x, b.y)
                } else {
                    let a = d.camera.screen_to_world(0.0, 0.0);
                    let b = d.camera.screen_to_world(cw, ch);
                    (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
                };
                let (dx, dy) = ((x1 - x0).max(1e-6), (y1 - y0).max(1e-6));
                let s = match n {
                    None => (bw / dx).min(bh / dy) * 0.98,
                    Some(n) => 1.0 / (n * PX_MM), // 1 มม. ในแบบ → 1/n มม. บนกระดาษ
                };
                // สเกลตายตัวแล้วพื้นที่ใหญ่กว่ากระดาษ → ส่วนที่เกินจะถูกตัด
                let overflow = n.is_some() && (dx * s > bw * 1.001 || dy * s > bh * 1.001);
                let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                let saved = (d.camera.scale, d.camera.offset);
                d.camera.scale = s;
                d.camera.offset = (bw / 2.0 - cx * s, bh / 2.0 + cy * s);
                let cmds = d.get_render_commands_in(0.0, 0.0, bw, bh);
                d.camera.scale = saved.0;
                d.camera.offset = saved.1;
                // พิมพ์ตามกรอบ: ตัดส่วนนอกกรอบทิ้ง (พิกัดในพื้นที่พิมพ์ หน่วย px)
                let clip =
                    window.map(|_| ((bw - dx * s) / 2.0, (bh - dy * s) / 2.0, dx * s, dy * s));
                Some((cmds, clip, overflow))
            })
            .flatten();
        let Some((cmds, clip, overflow)) = cmds else {
            self.show_error("Nothing to print", "There are no objects to print.");
            return;
        };
        let cmds = print_prepare(cmds, mono);

        let setup = gtk::PageSetup::new();
        setup.set_paper_size(&gtk::PaperSize::new_custom(
            "drafting",
            "Drafting",
            pw0,
            ph0,
            gtk::Unit::Mm,
        ));
        setup.set_orientation(if landscape {
            gtk::PageOrientation::Landscape
        } else {
            gtk::PageOrientation::Portrait
        });
        setup.set_top_margin(PRINT_MARGIN_MM, gtk::Unit::Mm);
        setup.set_bottom_margin(PRINT_MARGIN_MM, gtk::Unit::Mm);
        setup.set_left_margin(PRINT_MARGIN_MM, gtk::Unit::Mm);
        setup.set_right_margin(PRINT_MARGIN_MM, gtk::Unit::Mm);

        let preview_cmds = if cfg!(target_os = "windows") { cmds.clone() } else { Vec::new() };
        let job = page.title().to_string();
        let obj = self.clone();
        let go = move || {
            let op = gtk::PrintOperation::new();
            op.set_job_name(&job);
            op.set_n_pages(1);
            op.set_unit(gtk::Unit::Mm);
            op.set_default_page_setup(Some(&setup));
            op.connect_draw_page(move |_, ctx, _| {
                let cr = ctx.cairo_context();
                let (aw, ah) = (ctx.width() / PX_MM, ctx.height() / PX_MM);
                cr.scale(PX_MM, PX_MM);
                cr.translate(((aw - bw) / 2.0).max(0.0), ((ah - bh) / 2.0).max(0.0));
                cr.rectangle(0.0, 0.0, bw, bh);
                cr.clip();
                if let Some((cx0, cy0, cw, ch)) = clip {
                    cr.rectangle(cx0, cy0, cw, ch);
                    cr.clip();
                }
                CairoRenderer::new(&cr).draw_commands(cmds.clone());
            });
            if let Err(e) = op.run(gtk::PrintOperationAction::PrintDialog, Some(&obj)) {
                obj.show_error("Can't print", &e.to_string());
            }
        };
        // หน้าต่างพิมพ์ native ของ Windows ไม่มี preview → แสดงของเราเองก่อน
        let obj2 = self.clone();
        let proceed = move || {
            if cfg!(target_os = "windows") {
                obj2.show_print_preview(pw, ph, bw, bh, clip, preview_cmds, go);
            } else {
                go();
            }
        };
        if !overflow {
            proceed();
            return;
        }
        let dialog = adw::AlertDialog::new(
            Some("Drawing doesn't fit the page"),
            Some(
                "At this scale part of the drawing is larger than the paper and will be cut off. \
                 Choose “Fit to page” or a smaller scale to print everything.",
            ),
        );
        dialog.add_responses(&[("cancel", "_Cancel"), ("print", "_Print Anyway")]);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        let proceed = std::cell::RefCell::new(Some(proceed));
        dialog.connect_response(None, move |_, response| {
            if response == "print" {
                if let Some(f) = proceed.borrow_mut().take() {
                    glib::idle_add_local_once(f);
                }
            }
        });
        dialog.present(Some(self));
    }

    /// Preview หน้ากระดาษ (ขนาด/ขอบ/ส่วนที่จะพิมพ์) แล้วกด Print… เพื่อไปหน้าต่างพิมพ์
    #[allow(clippy::too_many_arguments)]
    pub(super) fn show_print_preview(
        &self,
        pw: f64,
        ph: f64,
        bw: f64,
        bh: f64,
        clip: Option<(f64, f64, f64, f64)>,
        cmds: Vec<RenderCommand>,
        go: impl FnOnce() + 'static,
    ) {
        let imp = self.imp();
        let view_w = 460.0_f64;
        let view_h = (view_w * ph / pw).clamp(120.0, 560.0);
        let k = (view_w / pw).min(view_h / ph); // px ต่อ มม.
        let area = gtk::DrawingArea::builder()
            .content_width((pw * k).ceil() as i32)
            .content_height((ph * k).ceil() as i32)
            .halign(gtk::Align::Center)
            .build();
        area.set_draw_func(move |_, cr, _, _| {
            // กระดาษ
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.rectangle(0.0, 0.0, pw * k, ph * k);
            let _ = cr.fill_preserve();
            cr.set_source_rgb(0.55, 0.55, 0.55);
            cr.set_line_width(1.0);
            let _ = cr.stroke();
            // เนื้อหา (เหมือนตอนพิมพ์จริง)
            let _ = cr.save();
            cr.scale(k, k);
            cr.translate(PRINT_MARGIN_MM, PRINT_MARGIN_MM);
            cr.scale(PX_MM, PX_MM);
            cr.rectangle(0.0, 0.0, bw, bh);
            cr.clip();
            if let Some((cx0, cy0, cw, ch)) = clip {
                cr.rectangle(cx0, cy0, cw, ch);
                cr.clip();
            }
            CairoRenderer::new(cr).draw_commands(cmds.clone());
            let _ = cr.restore();
            // เส้นขอบพื้นที่พิมพ์
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.25);
            cr.set_dash(&[3.0, 3.0], 0.0);
            cr.rectangle(
                PRINT_MARGIN_MM * k,
                PRINT_MARGIN_MM * k,
                (pw - 2.0 * PRINT_MARGIN_MM) * k,
                (ph - 2.0 * PRINT_MARGIN_MM) * k,
            );
            let _ = cr.stroke();
        });

        let dialog = adw::AlertDialog::new(Some("Print preview"), None);
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_Print…")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("cancel");
        dialog.set_extra_child(Some(&area));

        imp.is_dialog_open.set(true);
        dialog.connect_closed(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| {
                obj.imp().is_dialog_open.set(false);
                if let Some(page) = obj.imp().tab_view.selected_page() {
                    page.child().grab_focus();
                }
            }
        ));
        let go = std::cell::RefCell::new(Some(go));
        dialog.connect_response(None, move |_, response| {
            if response != "ok" {
                return;
            }
            if let Some(f) = go.borrow_mut().take() {
                // เปิดหน้าต่างพิมพ์หลังกล่องนี้ปิดสนิท
                glib::idle_add_local_once(f);
            }
        });
        dialog.present(Some(self));
    }

    // ---------------- Copy / Cut / Paste ----------------
}
