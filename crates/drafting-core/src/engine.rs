//! engine: สถานะของแบบหนึ่งไฟล์ (Engine) และทุกอย่างที่แก้ไขมัน
//!
//! ชนิดข้อมูลแยกอยู่ใน element/tools/camera/render/dimension;
//! เมธอดของ Engine แยกตามหน้าที่ใน selection/edit/transform/...

use crate::spatial::BoundingBox;
use crate::spatial::SpatialIndex;
use std::path::PathBuf;
use std::f64::consts::{FRAC_PI_2, TAU};
use crate::text::{self, HAlign, VAlign};
use crate::hatch::{self, HatchSpec};

mod annotate;
mod block_file;
mod block_ops;
mod camera;
mod dim2;
mod dimension;
mod edit;
mod element;
mod geometry;
mod grips;
mod layers;
mod match_prop;
mod sel_props;
mod modify;
mod path_array;
mod props;
mod query;
mod render;
mod selection;
mod snap;
#[cfg(test)]
mod tests;
mod tools;
mod transform;
mod view;

pub use self::camera::*;
pub use self::dim2::*;
pub use self::dimension::*;
pub use self::element::*;
pub use self::geometry::*;
pub use self::grips::*;
pub use self::match_prop::PropSample;
pub use self::sel_props::SelProps;
pub use self::props::{PropField, PropKind, PropValue};
pub use self::modify::*;
pub use self::render::*;
pub use self::tools::*;

#[derive(Debug)]
pub struct Engine {
    pub spatial_index: SpatialIndex<u64>,
    pub history: Vec<DrawingElement>,
    pub camera: Camera,
    pub active_tool: ToolMode,
    pub last_update_time: Option<u64>,
    pub id_counter: u64,
    pub array_settings: ArraySettings,
    pub show_array_ui: bool,
    pub apply_anim: ApplyAnimation,
    pub hovered_id: Option<u64>,
    pub undo_stack: Vec<Snapshot>,
    pub redo_stack: Vec<Snapshot>,
    pub file_path: Option<PathBuf>,
    pub dirty: bool,
    dirty_before_cp: bool,
    /// สถานะก่อน checkpoint ล่าสุด (คืนให้เมื่อทิ้ง checkpoint ที่ไม่ได้แก้อะไร)
    redo_before_cp: Vec<Snapshot>,
    box_before_cp: Option<(f64, f64, f64, f64)>,
    /// กรอบ crossing ล่าสุดที่ใช้เลือก (min_x, min_y, max_x, max_y) — Stretch ใช้
    pub last_sel_box: Option<(f64, f64, f64, f64)>,
    pub layers: Vec<Layer>,
    pub current_layer: usize,
    pub skipped: usize,
    /// เพิ่มทุกครั้งที่การเลือก/สไตล์ของวัตถุอาจเปลี่ยน (UI ใช้ดูว่าต้องอัปเดตไหม)
    pub sel_rev: u64,
    sel_bbox_cache: std::cell::Cell<(u64, usize, Option<(f64, f64, f64, f64)>)>,
    /// Layout (paper space) ของแบบนี้ เก็บลง DXF; layout_rev เพิ่มทุกครั้งที่แก้ (ให้ autosave รู้)
    pub layouts: Vec<crate::layout::LayoutSpec>,
    pub layout_rev: u64,
    /// กำลังลากย้าย: index ยังเป็นของตำแหน่งเดิม; moving = id ที่ต้องวาดเสมอ
    moving: Vec<u64>,
    /// วัตถุที่ซ่อนชั่วคราวระหว่างแอนิเมชัน (window วาด ghost แทน)
    pub anim_hidden: Vec<u64>,
    index_stale: bool,
    zoom_cap_key: (usize, u64),
    /// จุดอ้างอิงของ Perpendicular / Tangent (window ตั้งทุกครั้งก่อน snap)
    pub snap_from: std::cell::Cell<Option<Point>>,
    /// ไลบรารีบล็อกของแบบนี้ (Insert แต่ละชิ้นถือ Arc ของนิยามเอง; ตัวนี้ไว้ให้เลือกชื่อ/บันทึกลงไฟล์)
    pub blocks: Vec<std::sync::Arc<BlockDef>>,
    /// สไตล์ dimension ของทั้งแบบ (หัวลูกศร ขนาด ตำแหน่งตัวเลข)
    pub dim_style: DimStyle,
}

impl Engine {
    const MAX_UNDO: usize = 100;
    /// ผลรวมจำนวนวัตถุในทุก snapshot ของ Undo
    const MAX_UNDO_ELEMS: usize = 1_000_000;

    pub fn new() -> Self {
        Self {
            spatial_index: SpatialIndex::new(8),
            history: Vec::new(),
            camera: Camera::new(),
            active_tool: ToolMode::Line,
            last_update_time: None,
            id_counter: 0,
            array_settings: ArraySettings::default(),
            show_array_ui: false,
            apply_anim: ApplyAnimation::default(),
            hovered_id: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            file_path: None,
            dirty: false,
            dirty_before_cp: false,
            redo_before_cp: Vec::new(),
            box_before_cp: None,
            last_sel_box: None,
            layers: vec![Layer::new("0", (255, 255, 255))],
            current_layer: 0,
            skipped: 0,
            sel_rev: 0,
            sel_bbox_cache: std::cell::Cell::new((u64::MAX, 0, None)),
            layouts: Vec::new(),
            layout_rev: 0,
            moving: Vec::new(),
            anim_hidden: Vec::new(),
            index_stale: false,
            zoom_cap_key: (usize::MAX, 0),
            snap_from: std::cell::Cell::new(None),
            blocks: Vec::new(),
            dim_style: DimStyle::default(),
        }
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.history.binary_search_by_key(&id, |e| e.id).ok()
    }

    fn rebuild_index(&mut self) {
        let items: Vec<(u64, BoundingBox)> =
            self.history.iter().map(|el| (el.id, el.bounding_box())).collect();
        self.spatial_index = SpatialIndex::bulk_load(8, items);
        self.index_stale = false;
        self.moving.clear();
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            history: self.history.clone(),
            layers: self.layers.clone(),
            current_layer: self.current_layer,
            dim_style: self.dim_style,
            blocks: self.blocks.clone(),
        }
    }

    fn restore(&mut self, s: Snapshot) {
        self.history = s.history;
        self.layers = s.layers;
        self.current_layer = s.current_layer;
        self.dim_style = s.dim_style;
        self.blocks = s.blocks;
        self.sel_rev += 1;
        self.last_sel_box = None;
        self.hovered_id = None;
        self.rebuild_index();
    }

    pub fn checkpoint(&mut self) {
        self.finish_move();
        self.dirty_before_cp = self.dirty;
        // แบบกำลังจะเปลี่ยน กรอบ crossing เดิมใช้ไม่ได้แล้ว (Stretch ต้องเลือกใหม่)
        self.box_before_cp = self.last_sel_box.take();
        self.dirty = true;
        self.sel_rev += 1;
        let snap = self.snapshot();
        self.undo_stack.push(snap);
        if self.undo_stack.len() > Self::MAX_UNDO {
            self.undo_stack.remove(0);
        }
        let mut total: usize = self.undo_stack.iter().map(|s| s.history.len()).sum();
        while self.undo_stack.len() > 1 && total > Self::MAX_UNDO_ELEMS {
            total -= self.undo_stack[0].history.len();
            self.undo_stack.remove(0);
        }
        self.redo_before_cp = std::mem::take(&mut self.redo_stack);
    }

    pub fn undo_last_action(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.dirty = true;
            let cur = self.snapshot();
            self.redo_stack.push(cur);
            self.restore(prev);
        }
    }

    pub fn redo_last_action(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.dirty = true;
            let cur = self.snapshot();
            self.undo_stack.push(cur);
            self.restore(next);
        }
    }

    pub fn get_next_id(&mut self) -> u64 {
        self.id_counter += 1;
        self.id_counter
    }

    pub fn add_element(&mut self, element: DrawingElement) {
        let bounds = element.bounding_box();
        self.spatial_index.insert(element.id, bounds);
        self.history.push(element);
    }

    pub fn push_new(&mut self, data: ElementData) -> u64 {
        let id = self.get_next_id();
        let layer = self.current_layer;
        self.add_element(DrawingElement {
            id,
            is_selected: false,
            layer,
            color: None,
            style: Default::default(),
            data,
        });
        id
    }

    // ---------------- Hatch / Text ----------------

    /// ทิ้ง checkpoint ล่าสุด (ใช้เมื่อขึ้นต้นการย้ายไปแล้วแต่ไม่ได้ขยับ)
    pub fn discard_last_checkpoint(&mut self) {
        if self.undo_stack.pop().is_some() {
            self.dirty = self.dirty_before_cp;
            self.redo_stack = std::mem::take(&mut self.redo_before_cp);
            self.last_sel_box = self.box_before_cp.take();
        }
    }

    pub fn push_imported(
        &mut self,
        data: ElementData,
        layer: usize,
        color: Option<Rgb>,
        style: crate::linestyle::ElementStyle,
    ) {
        let id = self.get_next_id();
        self.add_element(DrawingElement { id, is_selected: false, layer, color, style, data });
    }
}
