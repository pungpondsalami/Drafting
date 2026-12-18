//! Match Properties (MA): คัดลอก layer / สี / ความหนา / linetype จากวัตถุหนึ่งไปอีกชิ้น
use super::*;

/// คุณสมบัติที่จดมาจากวัตถุต้นแบบ (เก็บ layer ทั้งก้อน ใช้ข้ามแท็บได้)
#[derive(Debug, Clone)]
pub struct PropSample {
    pub layer: Layer,
    pub color: Option<Rgb>,
    pub style: crate::linestyle::ElementStyle,
}

impl Engine {
    /// จดคุณสมบัติของวัตถุที่จุดนี้ (ไม่พบ → None)
    pub fn sample_props_at(&self, wx: f64, wy: f64) -> Option<PropSample> {
        let i = self.index_of(self.pick_at(wx, wy)?)?;
        let el = &self.history[i];
        Some(PropSample {
            layer: self.layers.get(el.layer)?.clone(),
            color: el.color,
            style: el.style.clone(),
        })
    }

    /// ใส่คุณสมบัติให้วัตถุที่จุดนี้: Ok(true) = เปลี่ยนแล้ว, Ok(false) = เหมือนเดิมอยู่แล้ว
    pub fn paste_props_at(&mut self, wx: f64, wy: f64, s: &PropSample) -> Result<bool, &'static str> {
        let id = self.pick_at(wx, wy).ok_or("No object there")?;
        let i = self.index_of(id).ok_or("No object there")?;
        let same_layer = self
            .layers
            .get(self.history[i].layer)
            .is_some_and(|l| l.name.eq_ignore_ascii_case(&s.layer.name));
        if same_layer && self.history[i].color == s.color && self.history[i].style == s.style {
            return Ok(false);
        }
        self.checkpoint();
        let li = self.layer_index_or_add(&s.layer);
        // checkpoint/เพิ่ม layer ไม่ย้ายลำดับ history แต่หาใหม่ให้ชัวร์
        let i = self.index_of(id).ok_or("No object there")?;
        let el = &mut self.history[i];
        el.layer = li;
        el.color = s.color;
        el.style = s.style.clone();
        Ok(true)
    }
}
