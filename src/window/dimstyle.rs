//! หน้าตั้งค่าสไตล์ dimension: หัวเส้น ขนาด ขนาดตัวอักษร ตำแหน่งตัวเลข (ใช้กับทั้งแบบ)
use super::*;
use crate::engine::{ArrowKind, DimStyle, ElementData, Point, TextPlace};

const ARROWS: [ArrowKind; 4] = [ArrowKind::Filled, ArrowKind::Open, ArrowKind::Tick, ArrowKind::Dot];
const PLACES: [TextPlace; 2] = [TextPlace::Above, TextPlace::InLine];

/// วาดตัวอย่าง dimension ลงกรอบพรีวิว
fn draw_sample(cr: &gtk::cairo::Context, w: f64, h: f64, st: &DimStyle) {
    let sample = ElementData::Dimension {
        start: Point { x: 0.0, y: 0.0 },
        end: Point { x: 60.0, y: 0.0 },
        offset: 12.0,
    };
    let k = ((w - 40.0) / 60.0).max(0.5);
    let cam = {
        let mut c = crate::engine::Camera::new();
        c.scale = k;
        c.offset = (w / 2.0 - 30.0 * k, h / 2.0 + 6.0 * k);
        c
    };
    let ink = crate::theme::ink();
    cr.set_source_rgba(ink, ink, ink, 0.9);
    cr.set_line_width(1.2);
    for part in crate::engine::dim_elements(&sample, st).unwrap_or_default() {
        match &part {
            ElementData::Fill { loops, .. } => {
                for l in loops {
                    cr.new_sub_path();
                    for (i, p) in l.iter().enumerate() {
                        let (x, y) = cam.world_to_screen(p.x, p.y);
                        if i == 0 {
                            cr.move_to(x, y);
                        } else {
                            cr.line_to(x, y);
                        }
                    }
                    cr.close_path();
                }
                let _ = cr.fill();
            }
            ElementData::Text { pos, height, text, rotation, valign, .. } => {
                let (x, y) = cam.world_to_screen(pos.x, pos.y);
                cr.save().ok();
                cr.translate(x, y);
                cr.rotate(-rotation);
                cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Normal);
                cr.set_font_size((height * k).max(6.0));
                if let Ok(ext) = cr.text_extents(text) {
                    let dy = match valign {
                        crate::text::VAlign::Middle => ext.height() / 2.0,
                        _ => 0.0,
                    };
                    cr.move_to(-ext.width() / 2.0 - ext.x_bearing(), dy);
                    let _ = cr.show_text(text);
                }
                cr.restore().ok();
            }
            other => {
                trace_ghost(cr, &cam, other);
                let _ = cr.stroke();
            }
        }
    }
}

impl DraftingWindow {
    /// หน้าตั้งค่าสไตล์ dimension (คำสั่ง dimstyle / dst หรือเมนู Dimension > Style…)
    pub(super) fn cmd_dimstyle(&self) {
        let imp = self.imp();
        if imp.is_dialog_open.get() {
            return;
        }
        let cur = self.with_engine(|d| d.dim_style).unwrap_or_default();

        let dialog = adw::AlertDialog::new(
            Some("Dimension style"),
            Some("Applies to every dimension in this drawing."),
        );
        dialog.add_responses(&[("cancel", "_Cancel"), ("ok", "_Apply")]);
        dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("cancel");

        let arrow = gtk::DropDown::from_strings(&["Filled arrow", "Open arrow", "Tick (slash)", "Dot"]);
        arrow.set_selected(ARROWS.iter().position(|a| *a == cur.arrow).unwrap_or(0) as u32);
        let place = gtk::DropDown::from_strings(&["Above the line", "In the line"]);
        place.set_selected(PLACES.iter().position(|a| *a == cur.text_place).unwrap_or(0) as u32);
        let size = gtk::SpinButton::with_range(0.01, 10000.0, 0.5);
        size.set_digits(2);
        size.set_value(cur.arrow_size);
        let height = gtk::SpinButton::with_range(0.01, 10000.0, 0.5);
        height.set_digits(2);
        height.set_value(cur.text_height);

        let read = {
            let (arrow, place, size, height) = (arrow.clone(), place.clone(), size.clone(), height.clone());
            move || {
                size.update();
                height.update();
                DimStyle {
                    arrow: ARROWS.get(arrow.selected() as usize).copied().unwrap_or(ArrowKind::Filled),
                    arrow_size: size.value(),
                    text_height: height.value(),
                    text_place: PLACES.get(place.selected() as usize).copied().unwrap_or(TextPlace::Above),
                }
            }
        };

        let area = gtk::DrawingArea::builder().content_width(320).content_height(110).build();
        area.add_css_class("card");
        {
            let read = read.clone();
            area.set_draw_func(move |_, cr, w, h| draw_sample(cr, w as f64, h as f64, &read()));
        }
        for dd in [&arrow, &place] {
            dd.connect_selected_notify(glib::clone!(
                #[weak]
                area,
                move |_| area.queue_draw()
            ));
        }
        for sp in [&size, &height] {
            sp.connect_value_changed(glib::clone!(
                #[weak]
                area,
                move |_| area.queue_draw()
            ));
        }

        let grid = gtk::Grid::builder().row_spacing(8).column_spacing(12).build();
        let lbl = |s: &str| gtk::Label::builder().label(s).xalign(0.0).build();
        grid.attach(&lbl("Arrowhead"), 0, 0, 1, 1);
        grid.attach(&arrow, 1, 0, 1, 1);
        grid.attach(&lbl("Arrow size"), 0, 1, 1, 1);
        grid.attach(&size, 1, 1, 1, 1);
        grid.attach(&lbl("Text position"), 0, 2, 1, 1);
        grid.attach(&place, 1, 2, 1, 1);
        grid.attach(&lbl("Text height"), 0, 3, 1, 1);
        grid.attach(&height, 1, 3, 1, 1);
        arrow.set_hexpand(true);
        let bx = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).build();
        bx.append(&area);
        bx.append(&grid);
        dialog.set_extra_child(Some(&bx));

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
                    let st = read();
                    obj.with_engine(|d| d.set_dim_style(st));
                    if let Some(page) = obj.imp().tab_view.selected_page() {
                        page.child().queue_draw();
                    }
                }
            ),
        );
        dialog.present(Some(self));
    }
}
