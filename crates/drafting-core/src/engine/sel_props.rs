//! คุณสมบัติรวมของวัตถุที่เลือก (layer / สี) สำหรับแถบ Selected objects
use super::*;

#[derive(Debug, Clone, Default)]
pub struct SelProps {
    pub count: usize,
    /// layer ของชิ้นแรกที่เลือก
    pub layer: usize,
    pub layer_mixed: bool,
    /// สีที่เห็นจริงของชิ้นแรก (สีวัตถุ หรือสีของ layer ถ้าตาม layer)
    pub color: Rgb,
    /// สีวัตถุของชิ้นแรก (None = ตาม layer)
    pub color_override: Option<Rgb>,
    pub color_mixed: bool,
}

impl Engine {
    pub fn selection_props(&self) -> SelProps {
        let mut s = SelProps::default();
        for e in self.history.iter().filter(|e| e.is_selected) {
            if s.count == 0 {
                s.layer = e.layer;
                s.color_override = e.color;
                s.color = e.color.or_else(|| self.layers.get(e.layer).map(|l| l.color)).unwrap_or((255, 255, 255));
            } else {
                if e.layer != s.layer {
                    s.layer_mixed = true;
                }
                if e.color != s.color_override {
                    s.color_mixed = true;
                }
            }
            s.count += 1;
        }
        s
    }

    /// None = ตาม layer; คืนจำนวนชิ้นที่เปลี่ยน
    pub fn set_selected_color(&mut self, c: Option<Rgb>) -> usize {
        let n = self.history.iter().filter(|e| e.is_selected && e.color != c).count();
        if n == 0 {
            return 0;
        }
        self.checkpoint();
        for e in self.history.iter_mut().filter(|e| e.is_selected) {
            e.color = c;
        }
        self.sel_rev += 1;
        n
    }
}
