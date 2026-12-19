/* window.rs
 *
 * Copyright 2026 Supakit Suptorranee
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, gio, glib};

use crate::engine::{
    DEFAULT_DIMENSION_OFFSET, ElementData, Point, RenderCommand, SnapKind,
    SnapSettings, ToolMode as DrawingMode, arc_from_three_points, linear_dimension_geometry,
};
use crate::hatch::{HatchKind, HatchSpec};
use crate::renderer::{CairoRenderer, Renderer};
use drafting_core::autosave::{new_autosave_id, read_backup_meta, write_atomic};
use drafting_core::dxf_io::{dxf_to_elements, engine_to_dxf_bytes};
use drafting_core::geom::{ellipse_in_box, nice_number, polygon, spline_through};
use drafting_core::print::{PAPERS, PRINT_MARGIN_MM, PRINT_SCALES, PX_MM, print_prepare};

mod anim;
mod array;
mod blocks_ui;
mod canvas;
mod context_menu;
mod dialogs;
mod dimstyle;
mod dock;
mod draw;
mod edit;
mod file;
mod imp;
mod layers;
mod matchprop;
mod layout_ui;
mod printing;
mod props_ui;
mod tools;
mod zoom;

pub use self::anim::{CornerPrev, MirrorAnim, OffsetAnim, XformAnim};
use self::anim::*;
use self::draw::*;

glib::wrapper! {
    pub struct DraftingWindow(ObjectSubclass<imp::DraftingWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl DraftingWindow {
    pub fn new<P: glib::prelude::IsA<gtk::Application>>(app: &P) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    /// ล้างสถานะเครื่องมือที่ค้างอยู่ (จุดแรก, วัตถุที่เลือกไว้, พรีวิว) — ใช้ตอนสลับไฟล์/เปลี่ยนเครื่องมือด้วยปุ่ม
    fn clear_pending_state(&self) {
        let imp = self.imp();
        imp.start_pos.set(None);
        imp.corner_first.set(None);
        imp.offset_source.set(None);
        imp.pending_points.borrow_mut().clear();
        imp.dimension_step.set(0);
        imp.dim_temp_start.set(None);
        imp.dim_temp_end.set(None);
        *imp.corner_prev.borrow_mut() = None;
        imp.zoom_prev.borrow_mut().clear();
    }

    /// noti ชั่วคราวด้านล่างเหนือ command bar (หายเองใน 2.8 วินาที)
    pub fn toast(&self, msg: &str) {
        let imp = self.imp();
        imp.toast_label.set_label(msg);
        imp.toast_revealer.set_reveal_child(true);
        let id = imp.toast_seq.get().wrapping_add(1);
        imp.toast_seq.set(id);
        let ms = (2800 + msg.chars().count() as u64 * 35).min(9000);
        glib::timeout_add_local_once(
            std::time::Duration::from_millis(ms),
            glib::clone!(
                #[weak(rename_to = obj)]
                self,
                move || {
                    if obj.imp().toast_seq.get() == id {
                        obj.imp().toast_revealer.set_reveal_child(false);
                    }
                }
            ),
        );
    }

    fn with_engine<R>(&self, f: impl FnOnce(&mut crate::engine::Engine) -> R) -> Option<R> {
        if self.layout_mode() {
            return None;
        }
        let imp = self.imp();
        let page = imp.tab_view.selected_page()?;
        let pages = imp.pages.borrow();
        let d_ref = pages.get(&page)?;
        let r = f(&mut d_ref.borrow_mut());
        page.child().queue_draw();
        Some(r)
    }

    fn show_error(&self, heading: &str, body: &str) {
        let dialog = adw::AlertDialog::new(Some(heading), Some(body));
        dialog.add_responses(&[("ok", "_OK")]);
        dialog.set_default_response(Some("ok"));
        dialog.set_close_response("ok");
        dialog.present(Some(self));
    }

}

thread_local! {
    /// Copy/Paste ใช้ร่วมกันทุกแท็บ
    static CLIPBOARD: RefCell<Vec<crate::engine::ClipItem>> = const { RefCell::new(Vec::new()) };
}
