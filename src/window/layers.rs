//! แผง Layer และสไตล์เส้น (ของ layer และของวัตถุที่เลือก)
use super::*;

impl DraftingWindow {
    pub fn refresh_layers(&self) {
        let imp = self.imp();
        imp.building_layers.set(true);
        imp.sel_key.set((0, 0)); // ให้แถบ Selected objects อ่านรายชื่อ layer ใหม่
        while let Some(row) = imp.layer_list.first_child() {
            imp.layer_list.remove(&row);
        }

        let snapshot = imp.tab_view.selected_page().and_then(|page| {
            let pages = imp.pages.borrow();
            pages.get(&page).map(|d| {
                let d = d.borrow();
                (d.layers.clone(), d.current_layer)
            })
        });
        let Some((layers, current)) = snapshot else {
            imp.building_layers.set(false);
            return;
        };

        let eye_icon = |on: bool| if on { "view-reveal-symbolic" } else { "view-conceal-symbolic" };
        let lock_icon = |on: bool| if on { "changes-prevent-symbolic" } else { "changes-allow-symbolic" };

        for (i, l) in layers.iter().enumerate() {
            let row = gtk::ListBoxRow::new();
            let hb = gtk::Box::builder()
                .spacing(10)
                .margin_start(8)
                .margin_end(8)
                .margin_top(4)
                .margin_bottom(4)
                .build();
            hb.set_opacity(if l.visible { 1.0 } else { 0.45 });

            let color_btn = gtk::ColorDialogButton::new(Some(
                gtk::ColorDialog::builder().with_alpha(false).title("Layer color").build(),
            ));
            color_btn.set_rgba(&gdk::RGBA::new(
                l.color.0 as f32 / 255.0,
                l.color.1 as f32 / 255.0,
                l.color.2 as f32 / 255.0,
                1.0,
            ));
            color_btn.set_valign(gtk::Align::Center);
            color_btn.set_tooltip_text(Some("Layer color"));
            color_btn.connect_rgba_notify(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |b| {
                    if obj.imp().building_layers.get() {
                        return;
                    }
                    let c = b.rgba();
                    let rgb = (
                        (c.red() * 255.0).round() as u8,
                        (c.green() * 255.0).round() as u8,
                        (c.blue() * 255.0).round() as u8,
                    );
                    obj.with_engine(|d| d.set_layer_color(i, rgb));
                }
            ));

            let name = gtk::Label::builder()
                .label(&l.name)
                .xalign(0.0)
                .hexpand(true)
                .width_chars(14)
                .max_width_chars(24)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .tooltip_text(&l.name)
                .build();

            if i != 0 {
                let entry = gtk::Entry::builder().text(&l.name).width_chars(18).build();
                let pop = gtk::Popover::new();
                pop.set_parent(&hb);

                let pbox = gtk::Box::new(gtk::Orientation::Vertical, 6);
                pbox.set_margin_top(6);
                pbox.set_margin_bottom(6);
                pbox.set_margin_start(6);
                pbox.set_margin_end(6);
                pbox.append(&entry);

                let del = gtk::Button::with_label("Delete layer");
                del.add_css_class("destructive-action");
                del.set_tooltip_text(Some("Objects on this layer move to layer 0"));
                pbox.append(&del);
                pop.set_child(Some(&pbox));

                entry.connect_activate(glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    #[weak]
                    pop,
                    move |e| {
                        let text = e.text().to_string();
                        pop.popdown();
                        let _ = obj.with_engine(|d| d.rename_layer(i, &text));
                        glib::idle_add_local_once(glib::clone!(
                            #[weak]
                            obj,
                            move || obj.refresh_layers()
                        ));
                    }
                ));

                del.connect_clicked(glib::clone!(
                    #[weak(rename_to = obj)]
                    self,
                    #[weak]
                    pop,
                    move |_| {
                        pop.popdown();
                        let _ = obj.with_engine(|d| d.delete_layer(i));
                        glib::idle_add_local_once(glib::clone!(
                            #[weak]
                            obj,
                            move || {
                                obj.refresh_layers();
                                if let Some(p) = obj.imp().tab_view.selected_page() {
                                    p.child().queue_draw();
                                }
                            }
                        ));
                    }
                ));

                let right_click = gtk::GestureClick::builder().button(3).build();
                right_click.connect_pressed(glib::clone!(
                    #[weak]
                    pop,
                    #[weak]
                    entry,
                    move |_, _, _, _| {
                        pop.popup();
                        entry.grab_focus();
                        entry.select_region(0, -1);
                    }
                ));
                hb.add_controller(right_click);
                hb.connect_destroy(glib::clone!(
                    #[weak]
                    pop,
                    move |_| pop.unparent()
                ));
            }

            let hb_row = hb.clone();
            let eye = gtk::ToggleButton::builder()
                .icon_name(eye_icon(l.visible))
                .active(l.visible)
                .tooltip_text("Show / hide")
                .css_classes(["flat"])
                .build();
            eye.connect_toggled(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |b| {
                    b.set_icon_name(eye_icon(b.is_active()));
                    hb_row.set_opacity(if b.is_active() { 1.0 } else { 0.45 });
                    obj.with_engine(|d| d.set_layer_visible(i, b.is_active()));
                }
            ));

            let lock = gtk::ToggleButton::builder()
                .icon_name(lock_icon(l.locked))
                .active(l.locked)
                .tooltip_text("Lock / unlock")
                .css_classes(["flat"])
                .build();
            if l.locked {
                lock.add_css_class("layer-locked");
            }
            lock.connect_toggled(glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move |b| {
                    b.set_icon_name(lock_icon(b.is_active()));
                    if b.is_active() {
                        b.add_css_class("layer-locked");
                    } else {
                        b.remove_css_class("layer-locked");
                    }
                    obj.with_engine(|d| d.set_layer_locked(i, b.is_active()));
                }
            ));

            let btns = gtk::Box::builder()
                .css_classes(["linked"])
                .halign(gtk::Align::End)
                .build();
            btns.append(&eye);
            btns.append(&lock);

            hb.append(&color_btn);
            hb.append(&name);
            hb.append(&btns);
            row.set_child(Some(&hb));
            imp.layer_list.append(&row);
            if i == current {
                imp.layer_list.select_row(Some(&row));
            }
        }
        imp.building_layers.set(false);
        self.sync_line_style_ui();
    }

    /// แถบเลือกความหนา/ชนิดเส้นของ layer ปัจจุบัน (ใส่ใต้รายการ layer)
    pub(super) fn build_line_style_ui(&self) {
        let imp = self.imp();
        let Some(add_box) = imp.btn_layer_add.parent() else { return };
        let Some(panel) = add_box.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else {
            return;
        };

        let labels: Vec<String> =
            crate::linestyle::WEIGHTS_MM.iter().map(|w| format!("{:.2} mm", w)).collect();
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let lw = gtk::DropDown::new(Some(gtk::StringList::new(&refs)), gtk::Expression::NONE);
        lw.set_tooltip_text(Some("Line weight of the current layer"));
        let lt = gtk::DropDown::new(
            Some(gtk::StringList::new(&["Continuous"])),
            gtk::Expression::NONE,
        );
        lt.set_tooltip_text(Some("Linetype of the current layer"));
        lt.set_hexpand(true);

        lw.connect_selected_notify(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |d| {
                if obj.imp().building_layers.get() {
                    return;
                }
                if let Some(mm) = crate::linestyle::WEIGHTS_MM.get(d.selected() as usize) {
                    obj.with_engine(|e| {
                        let i = e.current_layer;
                        e.set_layer_weight(i, *mm);
                    });
                }
            }
        ));
        lt.connect_selected_notify(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |d| {
                if obj.imp().building_layers.get() {
                    return;
                }
                let idx = d.selected() as usize;
                obj.with_engine(|e| {
                    let lt = if idx == 0 { None } else { e.linetype_choices().get(idx - 1).cloned() };
                    let i = e.current_layer;
                    e.set_layer_linetype(i, lt);
                });
            }
        ));

        let row = gtk::Box::builder().spacing(6).build();
        row.append(&lw);
        row.append(&lt);
        panel.insert_child_after(&row, add_box.prev_sibling().as_ref());
        *imp.lw_drop.borrow_mut() = Some(lw);
        *imp.lt_drop.borrow_mut() = Some(lt);
    }

    /// แถบแก้ความหนา/ชนิดเส้นของวัตถุที่เลือก (ใต้แถบของ layer)
    pub(super) fn build_selection_style_ui(&self) {
        let imp = self.imp();
        let Some(layer_row) = imp.lw_drop.borrow().as_ref().and_then(|w| w.parent()) else { return };
        let Some(panel) = layer_row.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else {
            return;
        };

        let mut labels: Vec<String> = vec!["ByLayer".to_string()];
        labels.extend(crate::linestyle::WEIGHTS_MM.iter().map(|w| format!("{:.2} mm", w)));
        let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
        let lw = gtk::DropDown::new(Some(gtk::StringList::new(&refs)), gtk::Expression::NONE);
        lw.set_tooltip_text(Some("Line weight of the selected objects"));
        let lt = gtk::DropDown::new(
            Some(gtk::StringList::new(&["ByLayer", "Continuous"])),
            gtk::Expression::NONE,
        );
        lt.set_tooltip_text(Some("Linetype of the selected objects"));
        lt.set_hexpand(true);

        lw.connect_selected_notify(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |d| {
                if obj.imp().building_layers.get() {
                    return;
                }
                let idx = d.selected();
                if idx == gtk::INVALID_LIST_POSITION {
                    return;
                }
                let w = if idx == 0 {
                    None
                } else {
                    crate::linestyle::WEIGHTS_MM.get(idx as usize - 1).copied()
                };
                obj.with_engine(|e| e.set_selected_weight(w));
            }
        ));
        lt.connect_selected_notify(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |d| {
                if obj.imp().building_layers.get() {
                    return;
                }
                let idx = d.selected();
                if idx == gtk::INVALID_LIST_POSITION {
                    return;
                }
                let idx = idx as usize;
                obj.with_engine(|e| {
                    let v = match idx {
                        0 => None,
                        1 => Some(crate::linestyle::continuous()),
                        n => e.linetype_choices().get(n - 2).cloned(),
                    };
                    e.set_selected_linetype(v);
                });
            }
        ));

        let label = gtk::Label::builder().xalign(0.0).css_classes(["caption"]).build();
        let row = gtk::Box::builder().spacing(6).build();
        row.append(&lw);
        row.append(&lt);
        let bx = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build();
        bx.append(&label);
        bx.append(&row);

        // layer / สี ของวัตถุที่เลือก + Match Properties
        let ly = gtk::DropDown::new(Some(gtk::StringList::new(&["0"])), gtk::Expression::NONE);
        ly.set_tooltip_text(Some("Layer of the selected objects"));
        ly.set_hexpand(true);
        let cb = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).title("Object color").build(),
        ));
        cb.set_tooltip_text(Some("Color of the selected objects"));
        let by = gtk::Button::with_label("ByLayer");
        by.set_tooltip_text(Some("Use the layer's color"));
        let mt = gtk::Button::with_label("Match");
        mt.set_hexpand(true);
        mt.set_tooltip_text(Some("Match Properties (MA): copy layer, color and line style to other objects"));

        let redraw = |obj: &DraftingWindow| {
            if let Some(page) = obj.imp().tab_view.selected_page() {
                page.child().queue_draw();
            }
        };
        ly.connect_selected_notify(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |d| {
                if obj.imp().building_layers.get() {
                    return;
                }
                let idx = d.selected();
                if idx == gtk::INVALID_LIST_POSITION {
                    return;
                }
                obj.with_engine(|e| e.set_selected_layer(idx as usize));
                redraw(&obj);
            }
        ));
        cb.connect_rgba_notify(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |b| {
                if obj.imp().building_layers.get() {
                    return;
                }
                let c = b.rgba();
                let rgb = (
                    (c.red() * 255.0).round() as u8,
                    (c.green() * 255.0).round() as u8,
                    (c.blue() * 255.0).round() as u8,
                );
                obj.with_engine(|e| e.set_selected_color(Some(rgb)));
                redraw(&obj);
            }
        ));
        by.connect_clicked(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| {
                obj.with_engine(|e| e.set_selected_color(None));
                redraw(&obj);
            }
        ));
        mt.connect_clicked(glib::clone!(
            #[weak(rename_to = obj)]
            self,
            move |_| obj.cmd_match()
        ));
        let row2 = gtk::Box::builder().spacing(6).build();
        row2.append(&cb);
        row2.append(&by);
        row2.append(&mt);
        bx.append(&ly);
        bx.append(&row2);
        bx.set_sensitive(false);
        panel.insert_child_after(&bx, Some(&layer_row));
        *imp.sel_layer_drop.borrow_mut() = Some(ly);
        *imp.sel_color_btn.borrow_mut() = Some(cb);

        *imp.sel_box.borrow_mut() = Some(bx);
        *imp.sel_label.borrow_mut() = Some(label);
        *imp.sel_lw_drop.borrow_mut() = Some(lw);
        *imp.sel_lt_drop.borrow_mut() = Some(lt);
        self.sync_selection_ui();
    }

    /// อัปเดตแถบวัตถุที่เลือกเมื่อการเลือก/สไตล์เปลี่ยน (เรียกทุกเฟรม แต่ทำงานเฉพาะตอนเปลี่ยน)
    pub(super) fn sync_selection_ui(&self) {
        let imp = self.imp();
        let (Some(bx), Some(label), Some(lw), Some(lt)) = (
            imp.sel_box.borrow().clone(),
            imp.sel_label.borrow().clone(),
            imp.sel_lw_drop.borrow().clone(),
            imp.sel_lt_drop.borrow().clone(),
        ) else {
            return;
        };
        let Some(page) = imp.tab_view.selected_page() else { return };
        let pages = imp.pages.borrow();
        let Some(d_ref) = pages.get(&page) else { return };
        let d = d_ref.borrow();

        let key = (glib::prelude::ObjectType::as_ptr(&page) as usize, d.sel_rev);
        if imp.sel_key.get() == key {
            return;
        }
        imp.sel_key.set(key);

        let s = d.selection_style();
        let prev = imp.building_layers.replace(true); // กันไม่ให้การตั้งค่าตัวเลือกไปแก้วัตถุ
        bx.set_sensitive(s.count > 0);
        label.set_text(&if s.count > 0 {
            format!("Selected objects ({})", s.count)
        } else {
            "Selected objects".to_string()
        });

        if s.count == 0 {
            lw.set_selected(gtk::INVALID_LIST_POSITION);
            lt.set_selected(gtk::INVALID_LIST_POSITION);
        } else {
            let wi = if s.weight_mixed {
                gtk::INVALID_LIST_POSITION
            } else {
                s.weight.map_or(0, |w| crate::linestyle::nearest_weight_index(w) as u32 + 1)
            };
            lw.set_selected(wi);

            let choices = d.linetype_choices();
            let mut names: Vec<&str> = vec!["ByLayer", "Continuous"];
            names.extend(choices.iter().map(|c| c.name.as_str()));
            lt.set_model(Some(&gtk::StringList::new(&names)));
            let li = if s.lt_mixed {
                gtk::INVALID_LIST_POSITION
            } else {
                match &s.linetype {
                    None => 0,
                    Some(l) if l.pattern.is_empty() => 1,
                    Some(l) => choices
                        .iter()
                        .position(|c| c.name.eq_ignore_ascii_case(&l.name))
                        .map_or(gtk::INVALID_LIST_POSITION, |p| p as u32 + 2),
                }
            };
            lt.set_selected(li);
        }

        if let (Some(ly), Some(cb)) = (imp.sel_layer_drop.borrow().clone(), imp.sel_color_btn.borrow().clone()) {
            let p = d.selection_props();
            let names: Vec<&str> = d.layers.iter().map(|l| l.name.as_str()).collect();
            ly.set_model(Some(&gtk::StringList::new(&names)));
            ly.set_selected(if p.count == 0 || p.layer_mixed {
                gtk::INVALID_LIST_POSITION
            } else {
                p.layer as u32
            });
            if p.count > 0 {
                cb.set_rgba(&gdk::RGBA::new(
                    p.color.0 as f32 / 255.0,
                    p.color.1 as f32 / 255.0,
                    p.color.2 as f32 / 255.0,
                    1.0,
                ));
            }
        }
        imp.building_layers.set(prev);
    }

    /// ให้แถบความหนา/ชนิดเส้นตรงกับ layer ปัจจุบันของแท็บที่เปิดอยู่
    pub(super) fn sync_line_style_ui(&self) {
        let imp = self.imp();
        let (Some(lw), Some(lt)) = (imp.lw_drop.borrow().clone(), imp.lt_drop.borrow().clone())
        else {
            return;
        };
        let Some(page) = imp.tab_view.selected_page() else { return };
        let pages = imp.pages.borrow();
        let Some(d_ref) = pages.get(&page) else { return };
        let d = d_ref.borrow();
        let Some(l) = d.layers.get(d.current_layer) else { return };

        let prev = imp.building_layers.replace(true); // กันไม่ให้การตั้งค่าตัวเลือกไปแก้ layer
        lw.set_selected(crate::linestyle::nearest_weight_index(l.weight) as u32);

        let choices = d.linetype_choices();
        let mut names: Vec<&str> = vec!["Continuous"];
        names.extend(choices.iter().map(|c| c.name.as_str()));
        lt.set_model(Some(&gtk::StringList::new(&names)));
        let sel = l
            .linetype
            .as_ref()
            .and_then(|x| choices.iter().position(|c| c.name.eq_ignore_ascii_case(&x.name)))
            .map_or(0, |p| p + 1);
        lt.set_selected(sel as u32);
        imp.building_layers.set(prev);
    }
}
