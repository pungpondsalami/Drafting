//! Engine: layer และสไตล์เส้น
use super::*;

impl Engine {
    pub(super) fn layer_visible(&self, i: usize) -> bool {
        self.layers[self.history[i].layer].visible
    }

    pub(super) fn pickable(&self, i: usize) -> bool {
        let l = &self.layers[self.history[i].layer];
        l.visible && !l.locked
    }

    pub(super) fn pen_color(&self, el: &DrawingElement) -> (f64, f64, f64) {
        let c = el.color.unwrap_or(self.layers[el.layer].color);
        (c.0 as f64 / 255.0, c.1 as f64 / 255.0, c.2 as f64 / 255.0)
    }

    /// (ความหนา px, dash px) ที่ใช้วาดวัตถุนี้ ณ ระดับซูมปัจจุบัน
    pub(super) fn pen_style(&self, el: &DrawingElement) -> (f64, Vec<f64>) {
        let l = &self.layers[el.layer];
        crate::linestyle::resolve(l.weight, &l.linetype, &el.style, self.camera.scale)
    }

    pub fn set_current_layer(&mut self, i: usize) {
        if i < self.layers.len() {
            self.current_layer = i;
        }
    }

    pub(super) fn drop_selection_on_layer(&mut self, layer: usize) {
        self.sel_rev += 1;
        for e in self.history.iter_mut().filter(|e| e.layer == layer) {
            e.is_selected = false;
        }
        self.hovered_id = None;
    }

    pub fn set_layer_visible(&mut self, i: usize, v: bool) {
        let Some(l) = self.layers.get_mut(i) else { return };
        l.visible = v;
        self.dirty = true;
        if !v {
            self.drop_selection_on_layer(i);
        }
    }

    pub fn set_layer_locked(&mut self, i: usize, v: bool) {
        let Some(l) = self.layers.get_mut(i) else { return };
        l.locked = v;
        self.dirty = true;
        if v {
            self.drop_selection_on_layer(i);
        }
    }

    pub(super) fn find_layer(&self, name: &str) -> Option<usize> {
        self.layers.iter().position(|l| l.name.eq_ignore_ascii_case(name))
    }

    pub fn add_layer(&mut self) -> usize {
        let mut n = self.layers.len();
        let name = loop {
            let c = format!("Layer{}", n);
            if self.find_layer(&c).is_none() { break c; }
            n += 1;
        };
        self.checkpoint();                       // <- เพิ่ม
        self.layers.push(Layer::new(&name, (255, 255, 255)));
        self.layers.len() - 1
    }

    pub fn delete_layer(&mut self, i: usize) -> Result<usize, &'static str> {
        if i == 0 {
            return Err("Layer 0 can't be deleted");
        }
        if i >= self.layers.len() {
            return Err("Layer no longer exists");
        }
        self.checkpoint();
        let mut moved = 0;
        for e in self.history.iter_mut() {
            if e.layer == i {
                e.layer = 0;
                moved += 1;
            } else if e.layer > i {
                e.layer -= 1;
            }
        }
        self.layers.remove(i);
        self.current_layer = if self.current_layer == i {
            0
        } else if self.current_layer > i {
            self.current_layer - 1
        } else {
            self.current_layer
        };
        self.hovered_id = None;
        Ok(moved)
    }

    pub fn rename_layer(&mut self, i: usize, new: &str) -> Result<(), &'static str> {
        if i == 0 {
            return Err("Layer 0 can't be renamed");
        }
        if i >= self.layers.len() {
            return Err("Layer no longer exists");
        }
        let new = new.trim();
        if new.is_empty() {
            return Err("Name can't be empty");
        }
        if new.chars().any(|c| "<>/\\\":;?*|=`".contains(c)) {
            return Err("Name contains characters DXF doesn't allow");
        }
        match self.find_layer(new) {
            Some(j) if j == i => return Ok(()),
            Some(_) => return Err("A layer with this name already exists"),
            None => {}
        }
        self.checkpoint();
        self.layers[i].name = new.to_string();
        self.dirty = true;
        Ok(())
    }

    pub fn set_layer_color(&mut self, i: usize, c: Rgb) {
        if self.layers.get(i).map_or(true, |l| l.color == c) {
            return;
        }
        self.checkpoint();
        self.layers[i].color = c;
    }

    pub fn set_layer_weight(&mut self, i: usize, mm: f64) {
        if self.layers.get(i).map_or(true, |l| (l.weight - mm).abs() < 1e-9) {
            return;
        }
        self.checkpoint();
        self.layers[i].weight = mm;
    }

    pub fn set_layer_linetype(&mut self, i: usize, lt: Option<crate::linestyle::Lt>) {
        if self.layers.get(i).map_or(true, |l| l.linetype == lt) {
            return;
        }
        self.checkpoint();
        self.layers[i].linetype = lt;
    }

    /// ชนิดเส้นที่เลือกได้ (ไม่รวมเส้นทึบ): ของสำเร็จรูป + ที่มากับไฟล์
    pub fn linetype_choices(&self) -> Vec<crate::linestyle::Lt> {
        let mut out = crate::linestyle::presets();
        let mut seen: std::collections::HashSet<String> =
            out.iter().map(|l| l.name.to_lowercase()).collect();
        let from_layers = self.layers.iter().filter_map(|l| l.linetype.as_ref());
        let from_elems = self.history.iter().filter_map(|e| e.style.linetype.as_ref());
        for lt in from_layers.chain(from_elems) {
            if !lt.pattern.is_empty() && seen.insert(lt.name.to_lowercase()) {
                out.push(lt.clone());
            }
        }
        out
    }

    pub fn selection_style(&self) -> crate::linestyle::SelStyle {
        let mut s = crate::linestyle::SelStyle::default();
        for e in self.history.iter().filter(|e| e.is_selected) {
            if s.count == 0 {
                s.weight = e.style.weight;
                s.linetype = e.style.linetype.clone();
            } else {
                if s.weight != e.style.weight {
                    s.weight_mixed = true;
                }
                if s.linetype != e.style.linetype {
                    s.lt_mixed = true;
                }
            }
            s.count += 1;
        }
        s
    }

    /// None = ตาม layer
    pub fn set_selected_weight(&mut self, w: Option<f64>) {
        if !self.history.iter().any(|e| e.is_selected && e.style.weight != w) {
            return;
        }
        self.checkpoint();
        for e in self.history.iter_mut().filter(|e| e.is_selected) {
            e.style.weight = w;
        }
    }

    /// None = ตาม layer, Some(continuous()) = บังคับเส้นทึบ
    pub fn set_selected_linetype(&mut self, lt: Option<crate::linestyle::Lt>) {
        if !self.history.iter().any(|e| e.is_selected && e.style.linetype != lt) {
            return;
        }
        self.checkpoint();
        for e in self.history.iter_mut().filter(|e| e.is_selected) {
            e.style.linetype = lt.clone();
        }
    }

    pub fn move_selected_to_layer(&mut self) -> usize {
        self.set_selected_layer(self.current_layer)
    }

    /// ย้ายวัตถุที่เลือกไป layer ที่ระบุ; คืนจำนวนชิ้นที่ย้าย
    pub fn set_selected_layer(&mut self, target: usize) -> usize {
        if target >= self.layers.len() {
            return 0;
        }
        let n = self
            .history
            .iter()
            .filter(|e| e.is_selected && e.layer != target)
            .count();
        if n == 0 {
            return 0;
        }
        self.checkpoint();
        for e in self.history.iter_mut().filter(|e| e.is_selected) {
            e.layer = target;
        }
        self.sel_rev += 1;
        let l = &self.layers[target];
        if !l.visible || l.locked {
            self.drop_selection_on_layer(target);
        }
        n
    }
}
