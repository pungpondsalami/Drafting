//! Copy/Cut/Paste/Delete และ Undo/Redo
use super::*;

impl DraftingWindow {
    pub fn copy_action(&self) {
        if self.layout_clip(layout_ui::ClipOp::Copy) {
            return;
        }
        let items = self.with_engine(|d| d.copy_selected()).unwrap_or_default();
        if !items.is_empty() {
            layout_ui::clear_vp_clip();
            CLIPBOARD.with(|c| *c.borrow_mut() = items);
        }
    }

    pub fn cut_action(&self) {
        if self.layout_clip(layout_ui::ClipOp::Cut) {
            return;
        }
        self.copy_action();
        self.delete_action();
    }

    /// in_place = วางที่พิกัดเดิม; ไม่งั้นวางโดยให้กึ่งกลางของที่ copy อยู่ที่เมาส์
    pub fn paste_action(&self, in_place: bool) {
        let op = if in_place { layout_ui::ClipOp::PasteInPlace } else { layout_ui::ClipOp::Paste };
        if self.layout_clip(op) {
            return;
        }
        let items = CLIPBOARD.with(|c| c.borrow().clone());
        if items.is_empty() {
            return;
        }
        let (mx, my) = self.imp().mouse_pos.get();
        self.with_engine(|d| {
            let (dx, dy) = if in_place {
                (0.0, 0.0)
            } else {
                match crate::engine::clip_bounds(&items) {
                    Some((x0, y0, x1, y1)) => {
                        let (wx, wy) = d.camera.screen_to_world(mx, my);
                        (wx - (x0 + x1) / 2.0, wy - (y0 + y1) / 2.0)
                    }
                    None => (0.0, 0.0),
                }
            };
            d.paste_items(&items, dx, dy);
        });
    }

    pub fn delete_action(&self) {
        if let Some(page) = self.imp().tab_view.selected_page() {
            let pages = self.imp().pages.borrow();
            if let Some(d_ref) = pages.get(&page) {
                d_ref.borrow_mut().delete_selected();
                page.child().queue_draw();
            }
        }
    }

    pub fn undo_action(&self) {
        if self.layout_mode() {
            return;
        }
        if let Some(page) = self.imp().tab_view.selected_page() {
            {
                let pages = self.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    d_ref.borrow_mut().undo_last_action();
                }
            }
            page.child().queue_draw();
            self.refresh_layers();
        }
    }

    pub fn redo_action(&self) {
        if self.layout_mode() {
            return;
        }
        if let Some(page) = self.imp().tab_view.selected_page() {
            {
                let pages = self.imp().pages.borrow();
                if let Some(d_ref) = pages.get(&page) {
                    d_ref.borrow_mut().redo_last_action();
                }
            }
            page.child().queue_draw();
            self.refresh_layers();
        }
    }
}
