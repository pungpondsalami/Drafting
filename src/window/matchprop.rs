//! Match Properties (MA)
use super::*;

impl DraftingWindow {
    /// MA: คลิกต้นแบบ แล้วคลิกวัตถุที่จะเปลี่ยนต่อเนื่องจนกด Esc
    pub(super) fn cmd_match(&self) {
        *self.imp().match_sample.borrow_mut() = None;
        self.set_tool(DrawingMode::MatchProp);
    }
}
