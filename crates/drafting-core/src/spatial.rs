// spatial.rs - หัวใจของการคำนวณพื้นที่และการจัดการ R-Tree

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl BoundingBox {
    pub fn from_points(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self {
            min_x: x1.min(x2),
            min_y: y1.min(y2),
            max_x: x1.max(x2),
            max_y: y1.max(y2),
        }
    }

    pub fn intersects(&self, other: &BoundingBox) -> bool {
        self.min_x <= other.max_x && self.max_x >= other.min_x &&
        self.min_y <= other.max_y && self.max_y >= other.min_y
    }

    // เพิ่มฟังก์ชัน contains สำหรับเช็คการคลิกเมาส์ (Selection)
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.min_x && x <= self.max_x &&
        y >= self.min_y && y <= self.max_y
    }

    pub fn merge(&self, other: &BoundingBox) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    pub fn area(&self) -> f64 {
        (self.max_x - self.min_x) * (self.max_y - self.min_y)
    }

    /// พื้นที่ที่ต้องขยายเพิ่ม ถ้าจะรวม other เข้ามา
    pub fn enlargement(&self, other: &BoundingBox) -> f64 {
        self.merge(other).area() - self.area()
    }
}

#[derive(Debug, Clone)]
pub enum RTreeNode<T> {
    Leaf { bounds: BoundingBox, data: T },
    Internal { bounds: BoundingBox, children: Vec<RTreeNode<T>> },
}

impl<T> RTreeNode<T> {
    pub fn bounds(&self) -> BoundingBox {
        match self {
            RTreeNode::Leaf { bounds, .. } => *bounds,
            RTreeNode::Internal { bounds, .. } => *bounds,
        }
    }
}

#[derive(Debug)]
pub struct SpatialIndex<T> {
    root: Option<RTreeNode<T>>,
    max_children: usize,
}

impl<T: Clone> SpatialIndex<T> {
    pub fn new(max_children: usize) -> Self {
        Self { root: None, max_children }
    }

    /// สร้างต้นไม้ทีเดียวจากข้อมูลทั้งชุด (Sort-Tile-Recursive) เร็วกว่า insert ทีละตัวมาก
    /// และโครงสร้างแน่นกว่า (query เร็วขึ้น) insert ต่อจากนี้ยังใช้ได้ตามปกติ
    pub fn bulk_load(max_children: usize, items: Vec<(T, BoundingBox)>) -> Self {
        let m = max_children.max(2);
        let mut level: Vec<RTreeNode<T>> = items
            .into_iter()
            .map(|(data, bounds)| RTreeNode::Leaf { bounds, data })
            .collect();
        while level.len() > 1 {
            level = Self::pack_level(level, m);
        }
        Self { root: level.pop(), max_children }
    }

    fn pack_level(mut nodes: Vec<RTreeNode<T>>, m: usize) -> Vec<RTreeNode<T>> {
        let cx = |n: &RTreeNode<T>| {
            let b = n.bounds();
            b.min_x + b.max_x
        };
        let cy = |n: &RTreeNode<T>| {
            let b = n.bounds();
            b.min_y + b.max_y
        };
        let groups = nodes.len().div_ceil(m);
        let slices = (groups as f64).sqrt().ceil() as usize;
        let per_slice = slices * m;
        nodes.sort_by(|a, b| cx(a).total_cmp(&cx(b)));
        let mut out = Vec::with_capacity(groups);
        let mut iter = nodes.into_iter();
        loop {
            let mut slice: Vec<RTreeNode<T>> = iter.by_ref().take(per_slice).collect();
            if slice.is_empty() {
                break;
            }
            slice.sort_by(|a, b| cy(a).total_cmp(&cy(b)));
            let mut it = slice.into_iter();
            loop {
                let children: Vec<RTreeNode<T>> = it.by_ref().take(m).collect();
                if children.is_empty() {
                    break;
                }
                let mut bounds = children[0].bounds();
                for c in &children[1..] {
                    bounds = bounds.merge(&c.bounds());
                }
                out.push(RTreeNode::Internal { bounds, children });
            }
        }
        out
    }

    // --- ระบบ Insert พร้อม Node Splitting ---
    pub fn insert(&mut self, data: T, bounds: BoundingBox) {
        let new_leaf = RTreeNode::Leaf { bounds, data };

        if let Some(root) = self.root.take() {
            let mut new_nodes = self.insert_recursive(root, new_leaf);

            if new_nodes.len() == 1 {
                self.root = Some(new_nodes.remove(0));
            } else {
                // ถ้าแตกออกมาเป็น 2 โหนด ให้สร้าง Root ใหม่ (ต้นไม้สูงขึ้น)
                let combined_bounds = new_nodes[0].bounds().merge(&new_nodes[1].bounds());
                self.root = Some(RTreeNode::Internal {
                    bounds: combined_bounds,
                    children: new_nodes,
                });
            }
        } else {
            self.root = Some(new_leaf);
        }
    }

    fn insert_recursive(&self, current: RTreeNode<T>, new_node: RTreeNode<T>) -> Vec<RTreeNode<T>> {
        match current {
            RTreeNode::Leaf { .. } => vec![current, new_node],
            RTreeNode::Internal { mut children, .. } => {
                let new_bounds = new_node.bounds();

                // เลือกกิ่งที่ bounds ขยายน้อยที่สุด
                let best = children
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        let ea = a.bounds().enlargement(&new_bounds);
                        let eb = b.bounds().enlargement(&new_bounds);
                        ea.partial_cmp(&eb)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then_with(|| {
                                a.bounds()
                                    .area()
                                    .partial_cmp(&b.bounds().area())
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                    })
                    .map(|(i, _)| i)
                    .unwrap();

                let chosen = children.remove(best);
                let mut result_nodes = self.insert_recursive(chosen, new_node);
                children.append(&mut result_nodes);

                if children.len() > self.max_children {
                    self.split_node(children)
                } else {
                    let bounds = self.calculate_bounds(&children);
                    vec![RTreeNode::Internal { bounds, children }]
                }
            }
        }
    }

    fn split_node(&self, mut children: Vec<RTreeNode<T>>) -> Vec<RTreeNode<T>> {
        let total = self.calculate_bounds(&children);
        let split_on_x = (total.max_x - total.min_x) >= (total.max_y - total.min_y);

        children.sort_by(|a, b| {
            let (ba, bb) = (a.bounds(), b.bounds());
            let (ca, cb) = if split_on_x {
                (ba.min_x + ba.max_x, bb.min_x + bb.max_x)
            } else {
                (ba.min_y + ba.max_y, bb.min_y + bb.max_y)
            };
            ca.partial_cmp(&cb).unwrap_or(std::cmp::Ordering::Equal)
        });

        let mid = children.len() / 2;
        let right_children = children.split_off(mid);
        vec![
            RTreeNode::Internal { bounds: self.calculate_bounds(&children), children },
            RTreeNode::Internal { bounds: self.calculate_bounds(&right_children), children: right_children },
        ]
    }

    fn calculate_bounds(&self, children: &[RTreeNode<T>]) -> BoundingBox {
        let mut b = children[0].bounds();
        for child in &children[1..] {
            b = b.merge(&child.bounds());
        }
        b
    }

    // --- ระบบ Query ---
    pub fn query<'a>(&'a self, area: &BoundingBox, results: &mut Vec<&'a T>) {
        if let Some(ref node) = self.root {
            self.query_recursive(node, area, results);
        }
    }

    fn query_recursive<'a>(&'a self, node: &'a RTreeNode<T>, area: &BoundingBox, results: &mut Vec<&'a T>) {
        if node.bounds().intersects(area) {
            match node {
                RTreeNode::Leaf { data, .. } => results.push(data),
                RTreeNode::Internal { children, .. } => {
                    for child in children {
                        self.query_recursive(child, area, results);
                    }
                }
            }
        }
    }

    /// เหมือน query แต่ข้ามโหนดที่เล็กกว่า min_extent ทั้งสองแกน (เล็กเกินกว่าจะเห็นบนจอ)
    pub fn query_min<'a>(&'a self, area: &BoundingBox, min_extent: f64, results: &mut Vec<&'a T>) {
        if let Some(ref node) = self.root {
            self.query_min_recursive(node, area, min_extent, results);
        }
    }

    fn query_min_recursive<'a>(
        &'a self,
        node: &'a RTreeNode<T>,
        area: &BoundingBox,
        min_extent: f64,
        results: &mut Vec<&'a T>,
    ) {
        let b = node.bounds();
        if !b.intersects(area) {
            return;
        }
        // ลูกทุกตัวอยู่ในกรอบของโหนด ถ้ากรอบเล็กเกินเห็น ลูกก็เล็กเกินเห็นเช่นกัน
        if b.max_x - b.min_x < min_extent && b.max_y - b.min_y < min_extent {
            return;
        }
        match node {
            RTreeNode::Leaf { data, .. } => results.push(data),
            RTreeNode::Internal { children, .. } => {
                for child in children {
                    self.query_min_recursive(child, area, min_extent, results);
                }
            }
        }
    }

    pub fn query_point<'a>(&'a self, x: f64, y: f64, results: &mut Vec<&'a T>) {
        if let Some(ref node) = self.root {
            self.query_point_recursive(node, x, y, results);
        }
    }

    fn query_point_recursive<'a>(&'a self, node: &'a RTreeNode<T>, x: f64, y: f64, results: &mut Vec<&'a T>) {
        if node.bounds().contains(x, y) {
            match node {
                RTreeNode::Leaf { data, .. } => results.push(data),
                RTreeNode::Internal { children, .. } => {
                    for child in children {
                        self.query_point_recursive(child, x, y, results);
                    }
                }
            }
        }
    }

    pub fn get_root_bounds(&self) -> Option<BoundingBox> {
        self.root.as_ref().map(|node| node.bounds())
    }

    pub fn get_all_elements(&self) -> Vec<(&BoundingBox, &T)> {
        let mut results = Vec::new();
        if let Some(ref node) = self.root {
            self.collect_all_recursive(node, &mut results);
        }
        results
    }

    fn collect_all_recursive<'a>(&self, node: &'a RTreeNode<T>, results: &mut Vec<(&'a BoundingBox, &'a T)>) {
        match node {
            RTreeNode::Leaf { bounds, data } => results.push((bounds, data)),
            RTreeNode::Internal { children, .. } => {
                for child in children { self.collect_all_recursive(child, results); }
            }
        }
    }
}
