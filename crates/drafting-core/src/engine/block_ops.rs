//! Block / Insert: สร้างบล็อกจากวัตถุที่เลือก วางบล็อก (Insert) และชื่อบล็อก
//! Insert อ้างอิงนิยามร่วมกัน (Arc<BlockDef>) — แตกบล็อกอยู่ใน edit.rs (explode_selected)
use super::*;
use std::sync::Arc;

/// ตัวที่ DXF ไม่ให้ใช้ในชื่อบล็อก
const BAD_NAME_CHARS: &str = "<>/\\\":;?*|=`";

impl Engine {
    /// ดัชนี layer ตามชื่อ; ไม่มีก็สร้างตามต้นฉบับ
    pub(super) fn layer_index_or_add(&mut self, l: &Layer) -> usize {
        match self.layers.iter().position(|x| x.name.eq_ignore_ascii_case(&l.name)) {
            Some(i) => i,
            None => {
                self.layers.push(l.clone());
                self.layers.len() - 1
            }
        }
    }

    /// ตรวจและตัดช่องว่างชื่อบล็อก
    pub fn check_block_name(name: &str) -> Result<String, String> {
        let n = name.trim();
        if n.is_empty() {
            return Err("Enter a block name".to_string());
        }
        if n.chars().count() > 255 {
            return Err("Block name is too long".to_string());
        }
        if n.starts_with('*') || n.chars().any(|c| BAD_NAME_CHARS.contains(c) || c.is_control()) {
            return Err("Block name can't contain < > / \\ \" : ; ? * | = ` or start with *".to_string());
        }
        Ok(n.to_string())
    }

    /// นิยามบล็อกตามชื่อ (ไม่สนตัวพิมพ์เล็กใหญ่): ไลบรารี ก่อน แล้วค่อยดูจาก Insert ในแบบ
    pub fn block_def(&self, name: &str) -> Option<Arc<BlockDef>> {
        if let Some(b) = self.blocks.iter().find(|b| b.name.eq_ignore_ascii_case(name)) {
            return Some(b.clone());
        }
        self.history.iter().find_map(|e| match &e.data {
            ElementData::Insert { def, .. } if def.name.eq_ignore_ascii_case(name) => Some(def.clone()),
            _ => None,
        })
    }

    /// ลงทะเบียนนิยามในไลบรารี (ข้ามถ้ามีชื่อนี้อยู่แล้ว) — ใช้ตอนเปิดไฟล์/วางข้ามแท็บ
    pub fn register_block(&mut self, def: Arc<BlockDef>) {
        if self.block_def(&def.name).is_none() {
            self.blocks.push(def);
        }
    }

    /// ชื่อบล็อกทั้งหมดที่ใช้ได้ (เรียงตามตัวอักษร)
    pub fn block_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.blocks.iter().map(|b| b.name.clone()).collect();
        for e in &self.history {
            if let ElementData::Insert { def, .. } = &e.data {
                if !v.iter().any(|n| n.eq_ignore_ascii_case(&def.name)) {
                    v.push(def.name.clone());
                }
            }
        }
        v.sort_by_key(|n| n.to_lowercase());
        v
    }

    /// มี Insert ในแบบที่ใช้บล็อกชื่อนี้อยู่ไหม (รวมบล็อกซ้อน)
    fn block_in_use(&self, name: &str) -> bool {
        self.history.iter().any(|e| match &e.data {
            ElementData::Insert { def, .. } => def.name.eq_ignore_ascii_case(name) || def.references(name),
            _ => false,
        })
    }

    /// ชื่อนี้ถูกใช้แล้วหรือไม่ (ใช้เช็กก่อนสร้างบล็อก)
    pub fn block_name_taken(&self, name: &str) -> bool {
        self.block_def(name).is_some() && self.block_in_use(name)
    }

    /// สร้างบล็อกจากวัตถุที่เลือก (base = จุดฐาน) แล้วแทนที่ด้วย Insert หนึ่งชิ้นที่จุดฐาน (เลือกไว้)
    /// ชื่อซ้ำ/ไม่ได้เลือกอะไร/จุดไม่ถูกต้อง → Err โดยไม่แก้แบบ
    pub fn make_block(&mut self, name: &str, base: Point) -> Result<u64, String> {
        let name = Self::check_block_name(name)?;
        if !(base.x.is_finite() && base.y.is_finite()) {
            return Err("Invalid base point".to_string());
        }
        // บล็อกที่ไม่มี Insert ใช้อยู่ (เช่น Undo การสร้างแล้ว) ถือว่าว่าง สร้างชื่อเดิมใหม่ได้
        if !self.block_in_use(&name) {
            self.blocks.retain(|d| !d.name.eq_ignore_ascii_case(&name));
        }
        if self.block_def(&name).is_some() {
            return Err(format!("Block \"{name}\" already exists"));
        }
        let items: Vec<ClipItem> = self
            .history
            .iter()
            .filter(|e| e.is_selected)
            .map(|e| ClipItem {
                layer: self.layers.get(e.layer).cloned().unwrap_or_else(|| Layer::new("0", (255, 255, 255))),
                color: e.color,
                style: e.style.clone(),
                data: e.data.clone(),
            })
            .collect();
        if items.is_empty() {
            return Err("Select objects first, then BLOCK (B)".to_string());
        }
        let def = Arc::new(BlockDef::new(&name, base, items));
        self.checkpoint();
        self.blocks.push(def.clone());
        self.history.retain(|e| !e.is_selected);
        let id = self.get_next_id();
        // layer "0": ของข้างในที่อยู่ layer 0 สืบทอดจาก Insert จึงหน้าตาเหมือนเดิม
        self.history.push(DrawingElement {
            id,
            is_selected: true,
            layer: 0,
            color: None,
            style: Default::default(),
            data: ElementData::Insert { def, pos: base, scale: 1.0, rotation: 0.0, flip: false },
        });
        self.hovered_id = None;
        self.sel_rev += 1;
        self.rebuild_index();
        Ok(id)
    }

    /// นิยามบล็อกที่มีอยู่ใหม่จากวัตถุที่เลือก (ชื่อเดิม): ทุก Insert ในแบบ (รวมบล็อกที่ซ้อนมันอยู่) เปลี่ยนตาม
    /// วัตถุที่เลือกถูกแทนที่ด้วย Insert หนึ่งชิ้นที่จุดฐาน (เลือกไว้) เหมือน make_block
    /// Err โดยไม่แก้แบบ: ไม่มีบล็อกชื่อนี้ / ไม่ได้เลือกอะไร / วัตถุที่เลือกมีบล็อกนี้อยู่ข้างใน (จะอ้างวนกัน)
    pub fn redefine_block(&mut self, name: &str, base: Point) -> Result<u64, String> {
        let name = Self::check_block_name(name)?;
        if !(base.x.is_finite() && base.y.is_finite()) {
            return Err("Invalid base point".to_string());
        }
        let old = self.block_def(&name).ok_or_else(|| format!("No block named \"{name}\""))?;
        let items: Vec<ClipItem> = self
            .history
            .iter()
            .filter(|e| e.is_selected)
            .map(|e| ClipItem {
                layer: self.layers.get(e.layer).cloned().unwrap_or_else(|| Layer::new("0", (255, 255, 255))),
                color: e.color,
                style: e.style.clone(),
                data: e.data.clone(),
            })
            .collect();
        if items.is_empty() {
            return Err("Select objects first, then BLOCK (B)".to_string());
        }
        let cyclic = items.iter().any(|it| match &it.data {
            ElementData::Insert { def, .. } => def.name.eq_ignore_ascii_case(&name) || def.references(&name),
            _ => false,
        });
        if cyclic {
            return Err("A block can't contain itself".to_string());
        }
        let new = Arc::new(BlockDef::new(&old.name, base, items));
        self.checkpoint();
        self.history.retain(|e| !e.is_selected);
        for e in &mut self.history {
            if let Some(d) = e.data.with_block_replaced(&name, &new) {
                e.data = d;
            }
        }
        self.blocks = self
            .blocks
            .iter()
            .filter(|b| !b.name.eq_ignore_ascii_case(&name))
            .map(|b| b.with_block_replaced(&name, &new).unwrap_or_else(|| b.clone()))
            .collect();
        self.blocks.push(new.clone());
        let id = self.get_next_id();
        self.history.push(DrawingElement {
            id,
            is_selected: true,
            layer: 0,
            color: None,
            style: Default::default(),
            data: ElementData::Insert { def: new, pos: base, scale: 1.0, rotation: 0.0, flip: false },
        });
        self.hovered_id = None;
        self.sel_rev += 1;
        self.rebuild_index();
        Ok(id)
    }

    /// วางบล็อกชื่อ name ที่ pos (scale > 0, rotation เรเดียน) บน layer ปัจจุบัน แล้วเลือกชิ้นที่วาง
    pub fn insert_block(&mut self, name: &str, pos: Point, scale: f64, rotation: f64) -> Result<u64, String> {
        let def = self.block_def(name.trim()).ok_or_else(|| format!("No block named \"{}\"", name.trim()))?;
        if !(pos.x.is_finite() && pos.y.is_finite()) {
            return Err("Invalid insertion point".to_string());
        }
        if !(scale.is_finite() && scale > 0.0) {
            return Err("Scale must be greater than 0".to_string());
        }
        if !rotation.is_finite() {
            return Err("Invalid rotation".to_string());
        }
        self.checkpoint();
        for el in &mut self.history {
            el.is_selected = false;
        }
        let id = self.get_next_id();
        let layer = self.current_layer;
        self.add_element(DrawingElement {
            id,
            is_selected: true,
            layer,
            color: None,
            style: Default::default(),
            data: ElementData::Insert { def, pos, scale, rotation, flip: false },
        });
        self.sel_rev += 1;
        Ok(id)
    }

    /// ภาพเงาตอนวางบล็อก (วัตถุข้างในในพิกัดโลก); ไม่พบบล็อก → ว่าง
    pub fn insert_preview(&self, name: &str, pos: Point, scale: f64, rotation: f64) -> Vec<ElementData> {
        let Some(def) = self.block_def(name.trim()) else { return Vec::new() };
        if !(scale.is_finite() && scale > 0.0 && rotation.is_finite() && pos.x.is_finite() && pos.y.is_finite()) {
            return Vec::new();
        }
        ElementData::Insert { def, pos, scale, rotation, flip: false }.leaves()
    }
}
