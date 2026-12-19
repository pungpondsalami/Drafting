//! Path Array: วางสำเนาของวัตถุที่เลือกเรียงไปตามเส้นทาง (เส้น / โพลีไลน์ / ส่วนโค้ง / วงกลม)
//! ต้นฉบับถือว่าอยู่ที่จุดเริ่มของเส้นทาง: สำเนาแต่ละชิ้นเลื่อนตามจุดบนเส้นทาง (ระยะเดิมจากต้นฉบับคงไว้)
//! ถ้า align = หมุนตามทิศสัมผัสเส้นทางด้วย
use super::*;
use std::f64::consts::TAU;

/// เส้นทางแบ่งเป็นช่วงตรงสั้น ๆ พร้อมความยาวสะสม (เส้นปิดมีจุดสุดท้ายซ้ำจุดแรก)
struct PathLine {
    pts: Vec<Point>,
    cum: Vec<f64>,
    closed: bool,
}

fn sample_path(d: &ElementData) -> Option<PathLine> {
    let (raw, closed): (Vec<Point>, bool) = match d {
        ElementData::Line { start, end } => (vec![*start, *end], false),
        ElementData::Polyline { points, closed } if points.len() >= 2 => {
            let mut v = points.clone();
            if *closed {
                v.push(points[0]);
            }
            (v, *closed)
        }
        ElementData::Arc { center, radius, start_angle, end_angle } => {
            let span = end_angle - start_angle;
            let n = ((span.abs() / TAU * 256.0).ceil() as usize).clamp(8, 512);
            let v = (0..=n)
                .map(|i| {
                    let a = start_angle + span * i as f64 / n as f64;
                    Point { x: center.x + radius * a.cos(), y: center.y + radius * a.sin() }
                })
                .collect();
            (v, false)
        }
        ElementData::Circle { center, radius } => {
            let n = 256;
            let v = (0..=n)
                .map(|i| {
                    let a = TAU * i as f64 / n as f64;
                    Point { x: center.x + radius * a.cos(), y: center.y + radius * a.sin() }
                })
                .collect();
            (v, true)
        }
        _ => return None,
    };
    let mut pts: Vec<Point> = Vec::with_capacity(raw.len());
    for p in raw {
        if pts.last().map_or(true, |l| (l.x - p.x).hypot(l.y - p.y) > 1e-12) {
            pts.push(p);
        }
    }
    if pts.len() < 2 {
        return None;
    }
    let mut cum = vec![0.0];
    for w in pts.windows(2) {
        let l = cum[cum.len() - 1] + (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
        cum.push(l);
    }
    Some(PathLine { pts, cum, closed })
}

impl PathLine {
    fn length(&self) -> f64 {
        *self.cum.last().unwrap_or(&0.0)
    }

    /// จุดและทิศสัมผัส (เรเดียน) ที่ระยะ dist จากจุดเริ่ม
    fn at(&self, dist: f64) -> (Point, f64) {
        let d = dist.clamp(0.0, self.length());
        let i = match self.cum.binary_search_by(|c| c.total_cmp(&d)) {
            Ok(i) => i.min(self.pts.len() - 2),
            Err(i) => i.saturating_sub(1).min(self.pts.len() - 2),
        };
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        let seg = (self.cum[i + 1] - self.cum[i]).max(1e-12);
        let t = ((d - self.cum[i]) / seg).clamp(0.0, 1.0);
        (
            Point { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t },
            (b.y - a.y).atan2(b.x - a.x),
        )
    }

    /// ระยะของสำเนาชิ้นที่ 1.. (ไม่รวมต้นฉบับ)
    /// divide = แบ่งความยาวเส้นทางเท่า ๆ กัน (เส้นเปิด: ชิ้นสุดท้ายอยู่ปลายเส้น)
    /// ไม่ใช่ = ทุก `dist` หน่วย ชิ้นที่เลยปลายเส้นถูกตัดทิ้ง
    fn distances(&self, count: i32, dist: f64, divide: bool) -> Vec<f64> {
        let n = count.clamp(1, 10_000) as usize;
        let len = self.length();
        if n < 2 || !(len > 0.0) {
            return Vec::new();
        }
        if divide {
            let step = if self.closed { len / n as f64 } else { len / (n - 1) as f64 };
            return (1..n).map(|k| step * k as f64).collect();
        }
        if !(dist.is_finite() && dist > 0.0) {
            return Vec::new();
        }
        (1..n).map(|k| dist * k as f64).take_while(|d| *d <= len + 1e-9).collect()
    }
}

impl Engine {
    /// วัตถุที่จุดนี้ถ้าใช้เป็นเส้นทางได้ (เส้น / โพลีไลน์ / ส่วนโค้ง / วงกลม)
    pub fn pick_path_at(&self, wx: f64, wy: f64) -> Option<u64> {
        let id = self.pick_at(wx, wy)?;
        let i = self.index_of(id)?;
        sample_path(&self.history[i].data).map(|_| id)
    }

    /// สำเนาที่วางตามเส้นทางของวัตถุ `data` (ต้นฉบับอยู่จุดเริ่ม)
    fn path_copy(path: &PathLine, d: f64, align: bool, data: &ElementData) -> ElementData {
        let (p0, a0) = path.at(0.0);
        let (pk, ak) = path.at(d);
        let mut out = data.clone();
        out.translate(pk.x - p0.x, pk.y - p0.y);
        if align {
            out = out.rotated(pk, ak - a0);
        }
        out
    }

    fn path_for(&self, path_id: u64) -> Option<PathLine> {
        sample_path(&self.history[self.index_of(path_id)?].data)
    }

    /// ภาพเงาของ Path Array (ไม่รวมต้นฉบับ); เกิน limit ชิ้นแสดงเป็นกรอบแทน
    pub fn path_array_preview(
        &self,
        path_id: u64,
        count: i32,
        dist: f64,
        divide: bool,
        align: bool,
        limit: usize,
    ) -> Vec<ElementData> {
        let Some(path) = self.path_for(path_id) else { return Vec::new() };
        let ds = path.distances(count, dist, divide);
        let sel: Vec<&DrawingElement> =
            self.history.iter().filter(|e| e.is_selected && e.id != path_id).take(limit + 1).collect();
        if ds.is_empty() || sel.is_empty() {
            return Vec::new();
        }
        if sel.len().saturating_mul(ds.len()) > limit {
            let mut b = sel[0].bounding_box();
            for e in &sel[1..] {
                let o = e.bounding_box();
                b.min_x = b.min_x.min(o.min_x);
                b.min_y = b.min_y.min(o.min_y);
                b.max_x = b.max_x.max(o.max_x);
                b.max_y = b.max_y.max(o.max_y);
            }
            let boxed = ElementData::Polyline {
                points: vec![
                    Point { x: b.min_x, y: b.min_y },
                    Point { x: b.max_x, y: b.min_y },
                    Point { x: b.max_x, y: b.max_y },
                    Point { x: b.min_x, y: b.max_y },
                ],
                closed: true,
            };
            return ds.iter().map(|&d| Self::path_copy(&path, d, align, &boxed)).collect();
        }
        let mut out = Vec::with_capacity(sel.len() * ds.len());
        for &d in &ds {
            for e in &sel {
                out.push(Self::path_copy(&path, d, align, &e.data));
            }
        }
        out
    }

    /// Path Array ของวัตถุที่เลือก (ไม่รวมเส้นทางเอง): count = จำนวนรวมรวมต้นฉบับ
    /// คืนจำนวนสำเนาที่สร้าง (0 = ไม่ทำอะไร และไม่สร้างจุด Undo)
    pub fn apply_array_path(&mut self, path_id: u64, count: i32, dist: f64, divide: bool, align: bool) -> usize {
        let Some(path) = self.path_for(path_id) else { return 0 };
        let ds = path.distances(count, dist, divide);
        let originals: Vec<DrawingElement> =
            self.history.iter().filter(|e| e.is_selected && e.id != path_id).cloned().collect();
        if ds.is_empty() || originals.is_empty() {
            return 0;
        }
        self.checkpoint();
        let mut new_elements = Vec::with_capacity(originals.len() * ds.len());
        for &d in &ds {
            for el in &originals {
                let mut n = el.clone();
                n.id = self.get_next_id();
                n.is_selected = false;
                n.data = Self::path_copy(&path, d, align, &el.data);
                new_elements.push(n);
            }
        }
        let made = new_elements.len();
        let reveal_order: Vec<u64> = new_elements.iter().map(|e| e.id).collect();
        for el in new_elements {
            self.add_element(el);
        }
        let total_duration = 0.8_f64;
        let stagger_delay = (total_duration / made as f64).min(0.05);
        self.apply_anim = ApplyAnimation {
            is_playing: true,
            timer: 0.0,
            total_duration: total_duration + 0.2,
            stagger_delay,
            elements_to_reveal: reveal_order,
        };
        made
    }
}
