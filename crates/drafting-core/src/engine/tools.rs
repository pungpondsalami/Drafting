//! โหมดเครื่องมือ และค่าตั้ง snap / array
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum ToolMode {
    #[default]
    Select,
    Line,
    Circle,
    Array,
    Move,
    Dimension,
    Arc,
    Polyline,
    Offset,
    Trim,
    Extend,
    Mirror,
    Rotate,
    Scale,
    Fillet,
    Chamfer,
    Hatch,
    Text,
    Rectangle,
    Ellipse,
    Break,
    Stretch,
    /// ลากกรอบเลือกพื้นที่พิมพ์ (กล่องพิมพ์ > Area > Window)
    PrintWindow,
    /// Distance (DI): คลิก 2 จุด
    Distance,
    /// Area (AA): คลิกวัตถุปิด
    Area,
    /// Move (M) ด้วย base point
    MoveBase,
    /// Copy (CO) ด้วย base point
    CopyBase,
    /// Block (B): คลิกจุดฐานของบล็อก
    BlockBase,
    /// Insert (I): คลิกจุดวางบล็อก (วางซ้ำได้จนกด Esc)
    InsertAt,
    /// Match Properties (MA): คลิกต้นแบบ แล้วคลิกวัตถุที่จะเปลี่ยน (ซ้ำได้จนกด Esc)
    MatchProp,
    /// Dimension radius (dr): คลิกวงกลม/ส่วนโค้ง แล้วคลิกตำแหน่งข้อความ
    DimRadius,
    /// Dimension diameter (dd)
    DimDiameter,
    /// Dimension angular (da): คลิกเส้นสองเส้น แล้วคลิกตำแหน่งส่วนโค้ง
    DimAngular,
    /// Polygon (pol): คลิกจุดศูนย์กลาง แล้วคลิกมุม (หรือกลางด้าน) ของรูป
    Polygon,
    /// Point (po): คลิกวางจุด (ซ้ำได้จนกด Esc)
    PlacePoint,
    /// Spline (spl): คลิกจุดที่เส้นโค้งผ่าน แล้วกด Enter
    Spline,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SnapKind {
    Endpoint,
    Midpoint,
    Center,
    Quadrant,
    Intersection,
    Perpendicular,
    Tangent,
    Nearest,
}

impl SnapKind {
    pub fn label(self) -> &'static str {
        match self {
            SnapKind::Endpoint => "ENDPOINT",
            SnapKind::Midpoint => "MIDPOINT",
            SnapKind::Center => "CENTER",
            SnapKind::Quadrant => "QUADRANT",
            SnapKind::Intersection => "INTERSECTION",
            SnapKind::Perpendicular => "PERPENDICULAR",
            SnapKind::Tangent => "TANGENT",
            SnapKind::Nearest => "NEAREST",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SnapSettings {
    pub endpoint: bool,
    pub midpoint: bool,
    pub center: bool,
    pub quadrant: bool,
    pub intersection: bool,
    pub perpendicular: bool,
    pub tangent: bool,
    pub nearest: bool,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            endpoint: true,
            midpoint: true,
            center: true,
            quadrant: true,
            intersection: true,
            perpendicular: true,
            tangent: true,
            nearest: false,
        }
    }
}

impl SnapSettings {
    pub fn allows(&self, kind: SnapKind) -> bool {
        match kind {
            SnapKind::Endpoint => self.endpoint,
            SnapKind::Midpoint => self.midpoint,
            SnapKind::Center => self.center,
            SnapKind::Quadrant => self.quadrant,
            SnapKind::Intersection => self.intersection,
            SnapKind::Perpendicular => self.perpendicular,
            SnapKind::Tangent => self.tangent,
            SnapKind::Nearest => self.nearest,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArraySettings {
    pub rows: i32,
    pub cols: i32,
    pub spacing_x: f64,      // ค่าเป้าหมายจาก UI
    pub spacing_y: f64,      // ค่าเป้าหมายจาก UI
    pub anim_spacing_x: f64, // ค่าที่ใช้ปั่น Animation (ค่อยๆ วิ่งตาม spacing_x)
    pub anim_spacing_y: f64, // ค่าที่ใช้ปั่น Animation (ค่อยๆ วิ่งตาม spacing_y)
    pub anim_scale: f64,
    pub target_anim_scale: f64,
    /// ความคืบหน้าอนิเมชั่นตัวอย่าง Polar (0 = ซ้อนต้นฉบับ → 1 = ตำแหน่งจริง)
    pub polar_t: f64,
}

impl Default for ArraySettings {
    fn default() -> Self {
        Self {
            rows: 2,
            cols: 2,
            spacing_x: 100.0,
            spacing_y: 100.0,
            anim_spacing_x: 0.0,
            anim_spacing_y: 0.0,
            anim_scale: 0.0,
            target_anim_scale: 1.0,
            polar_t: 1.0,
        }
    }
}
