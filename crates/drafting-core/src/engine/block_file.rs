//! Block กับไฟล์: Wblock (บันทึกบล็อกเป็นไฟล์ DXF) และ Insert จากไฟล์ (ทั้งไฟล์กลายเป็นบล็อก)
use super::*;
use std::sync::Arc;

impl Engine {
    /// ชื่อบล็อกที่ยังไม่ซ้ำ ขึ้นต้นด้วย `base` (อักขระที่ใช้ไม่ได้ถูกแทนด้วย `_`) เช่น "gate", "gate_2", "gate_3"
    pub fn unique_block_name(&self, base: &str) -> String {
        let mut b: String = base
            .trim()
            .chars()
            .map(|c| if "<>/\\\":;?*|=`".contains(c) || c.is_control() { '_' } else { c })
            .collect();
        if b.is_empty() {
            b = "Block".to_string();
        }
        let mut name = b.clone();
        let mut n = 1;
        while self.block_def(&name).is_some() {
            n += 1;
            name = format!("{b}_{n}");
        }
        name
    }

    /// Wblock: ไฟล์ DXF ที่มีเฉพาะเนื้อของบล็อก โดยย้ายจุดฐานไปอยู่ที่ (0, 0)
    pub fn block_to_dxf_bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        let def = self.block_def(name.trim()).ok_or_else(|| format!("No block named \"{}\"", name.trim()))?;
        let mut out = Engine::new();
        out.dim_style = self.dim_style;
        out.layers = self.layers.clone();
        for it in &def.items {
            let li = out.layer_index_or_add(&it.layer);
            let mut data = it.data.clone();
            data.translate(-def.base.x, -def.base.y);
            out.push_imported(data, li, it.color, it.style.clone());
        }
        crate::dxf_io::engine_to_dxf_bytes(&out)
    }

    /// Insert จากไฟล์: วัตถุทั้งหมดในไฟล์ที่นำเข้ามา (Imported) กลายเป็นนิยามบล็อกชื่อ `name` ฐานอยู่ที่ (0, 0)
    /// ลงไลบรารีของแบบ (ยังไม่วาง) คืนชื่อที่ใช้ — Err ถ้าชื่อไม่ถูกต้อง/ซ้ำ หรือไฟล์ไม่มีวัตถุ
    pub fn add_block_from_import(&mut self, name: &str, imp: crate::dxf_io::Imported) -> Result<String, String> {
        let name = Self::check_block_name(name)?;
        if self.block_name_taken(&name) {
            return Err(format!("Block \"{name}\" already exists"));
        }
        if imp.items.is_empty() {
            return Err("The file has no objects to insert".to_string());
        }
        let fallback = Layer::new("0", (255, 255, 255));
        let items: Vec<ClipItem> = imp
            .items
            .into_iter()
            .map(|(data, li, color, style)| ClipItem {
                layer: imp.layers.get(li).cloned().unwrap_or_else(|| fallback.clone()),
                color,
                style,
                data,
            })
            .collect();
        // บล็อกอื่นที่อยู่ในไฟล์ (ซ้อนอยู่ข้างใน) ลงไลบรารีด้วย
        for b in imp.blocks {
            self.register_block(b);
        }
        self.blocks.retain(|d| !d.name.eq_ignore_ascii_case(&name));
        self.blocks.push(Arc::new(BlockDef::new(&name, Point { x: 0.0, y: 0.0 }, items)));
        Ok(name)
    }
}
