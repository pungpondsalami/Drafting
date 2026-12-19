//! Spline ผ่านจุด fit: B-spline กำลัง 3 แบบ interpolation (centripetal, ปลายเป็น natural)
//! ค่าควบคุม/knot ที่ได้เขียนลง DXF SPLINE ตรง ๆ จึงเปิดในโปรแกรมอื่นได้ผลลัพธ์เดียวกับในแอปนี้
use crate::engine::Point;

/// จำนวนจุด fit สูงสุดของ Spline หนึ่งเส้น (เกินนี้เก็บเป็น polyline)
pub const MAX_FIT: usize = 200;
/// จำนวนจุดตัวอย่างต่อช่วง knot ตอนวาด/ตรวจชน
pub const SAMPLES_PER_SPAN: usize = 16;
const P: usize = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct BSpline {
    pub ctrl: Vec<Point>,
    pub knots: Vec<f64>,
}

/// ตัดจุดซ้ำที่ติดกันออก
pub fn dedup(fit: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(fit.len());
    for q in fit {
        if out.last().map_or(true, |l| (l.x - q.x).hypot(l.y - q.y) > 1e-9) {
            out.push(*q);
        }
    }
    out
}

fn find_span(n: usize, knots: &[f64], u: f64) -> usize {
    // n = จำนวน control points - 1
    if u >= knots[n + 1] {
        return n;
    }
    if u <= knots[P] {
        return P;
    }
    let (mut lo, mut hi) = (P, n + 1);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if u < knots[mid] {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    lo
}

/// ค่าฟังก์ชันฐานและอนุพันธ์ถึงอันดับ nd (NURBS Book A2.3): ders[k][j]
fn ders_basis(span: usize, u: f64, knots: &[f64], nd: usize) -> Vec<[f64; P + 1]> {
    let mut ndu = [[0.0f64; P + 1]; P + 1];
    let mut left = [0.0f64; P + 1];
    let mut right = [0.0f64; P + 1];
    ndu[0][0] = 1.0;
    for j in 1..=P {
        left[j] = u - knots[span + 1 - j];
        right[j] = knots[span + j] - u;
        let mut saved = 0.0;
        for r in 0..j {
            ndu[j][r] = right[r + 1] + left[j - r];
            let temp = if ndu[j][r].abs() < 1e-300 { 0.0 } else { ndu[r][j - 1] / ndu[j][r] };
            ndu[r][j] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        ndu[j][j] = saved;
    }
    let mut ders = vec![[0.0f64; P + 1]; nd + 1];
    for j in 0..=P {
        ders[0][j] = ndu[j][P];
    }
    for r in 0..=P {
        let mut s1 = 0usize;
        let mut s2 = 1usize;
        let mut a = [[0.0f64; P + 1]; 2];
        a[0][0] = 1.0;
        for k in 1..=nd {
            let mut d = 0.0;
            let rk = r as isize - k as isize;
            let pk = P as isize - k as isize;
            if r >= k {
                a[s2][0] = a[s1][0] / ndu[(pk + 1) as usize][rk as usize];
                d = a[s2][0] * ndu[rk as usize][pk as usize];
            }
            let j1 = if rk >= -1 { 1 } else { (-rk) as usize };
            let j2 = if (r as isize - 1) <= pk { k - 1 } else { P - r };
            for j in j1..=j2 {
                a[s2][j] = (a[s1][j] - a[s1][j - 1]) / ndu[(pk + 1) as usize][(rk + j as isize) as usize];
                d += a[s2][j] * ndu[(rk + j as isize) as usize][pk as usize];
            }
            if r as isize <= pk {
                a[s2][k] = -a[s1][k - 1] / ndu[(pk + 1) as usize][r];
                d += a[s2][k] * ndu[r][pk as usize];
            }
            ders[k][r] = d;
            std::mem::swap(&mut s1, &mut s2);
        }
    }
    let mut f = P as f64;
    for k in 1..=nd {
        for j in 0..=P {
            ders[k][j] *= f;
        }
        f *= (P - k) as f64;
    }
    ders
}

/// สร้าง B-spline ผ่านจุด fit (หลังตัดจุดซ้ำ); None ถ้าจุดไม่พอ / เกิน MAX_FIT / แก้สมการไม่ได้
pub fn interpolate(fit: &[Point]) -> Option<BSpline> {
    let q = dedup(fit);
    if q.len() < 2 || q.len() > MAX_FIT {
        return None;
    }
    let m = q.len() - 1;
    // พารามิเตอร์แบบ centripetal
    let mut t = vec![0.0f64; m + 1];
    for k in 1..=m {
        t[k] = t[k - 1] + (q[k].x - q[k - 1].x).hypot(q[k].y - q[k - 1].y).sqrt();
    }
    let total = t[m];
    if !(total > 0.0) {
        return None;
    }
    for v in t.iter_mut() {
        *v /= total;
    }
    t[m] = 1.0;

    let n = m + 3; // จำนวน control points
    let mut knots = vec![0.0; P + 1];
    for j in 1..m {
        knots.push((t[j - 1] + t[j] + t[j + 1]) / 3.0);
    }
    knots.extend([1.0; P + 1]);
    debug_assert_eq!(knots.len(), n + P + 1);

    // แถว 0: C''(0)=0, แถว 1..=m+1: C(t_k)=q_k, แถวสุดท้าย: C''(1)=0
    let mut a = vec![vec![0.0f64; n]; n];
    let mut bx = vec![0.0f64; n];
    let mut by = vec![0.0f64; n];
    let last = n - 1; // index ของ control point สุดท้าย
    {
        let span = find_span(last, &knots, 0.0);
        let d = ders_basis(span, 0.0, &knots, 2);
        for j in 0..=P {
            a[0][span - P + j] = d[2][j];
        }
        let span = find_span(last, &knots, 1.0);
        let d = ders_basis(span, 1.0, &knots, 2);
        for j in 0..=P {
            a[n - 1][span - P + j] = d[2][j];
        }
    }
    for k in 0..=m {
        let span = find_span(last, &knots, t[k]);
        let d = ders_basis(span, t[k], &knots, 0);
        for j in 0..=P {
            a[k + 1][span - P + j] = d[0][j];
        }
        bx[k + 1] = q[k].x;
        by[k + 1] = q[k].y;
    }

    // Gaussian elimination (partial pivoting) เฉพาะแถบที่มีค่า
    const KL: usize = 4;
    const KU: usize = 8;
    for c in 0..n {
        let rmax = (c + KL).min(n - 1);
        let mut piv = c;
        for r in c + 1..=rmax {
            if a[r][c].abs() > a[piv][c].abs() {
                piv = r;
            }
        }
        if a[piv][c].abs() < 1e-14 {
            return None;
        }
        if piv != c {
            a.swap(piv, c);
            bx.swap(piv, c);
            by.swap(piv, c);
        }
        let cmax = (c + KU).min(n - 1);
        for r in c + 1..=rmax {
            let f = a[r][c] / a[c][c];
            if f == 0.0 {
                continue;
            }
            for cc in c..=cmax {
                a[r][cc] -= f * a[c][cc];
            }
            bx[r] -= f * bx[c];
            by[r] -= f * by[c];
        }
    }
    let mut px = vec![0.0f64; n];
    let mut py = vec![0.0f64; n];
    for r in (0..n).rev() {
        let (mut sx, mut sy) = (bx[r], by[r]);
        for cc in r + 1..=(r + KU).min(n - 1) {
            sx -= a[r][cc] * px[cc];
            sy -= a[r][cc] * py[cc];
        }
        px[r] = sx / a[r][r];
        py[r] = sy / a[r][r];
    }
    if px.iter().chain(py.iter()).any(|v| !v.is_finite()) {
        return None;
    }
    Some(BSpline { ctrl: px.into_iter().zip(py).map(|(x, y)| Point { x, y }).collect(), knots })
}

impl BSpline {
    pub fn eval(&self, u: f64) -> Point {
        let n = self.ctrl.len() - 1;
        let span = find_span(n, &self.knots, u);
        let d = ders_basis(span, u, &self.knots, 0);
        let (mut x, mut y) = (0.0, 0.0);
        for j in 0..=P {
            let c = self.ctrl[span - P + j];
            x += d[0][j] * c.x;
            y += d[0][j] * c.y;
        }
        Point { x, y }
    }

    /// จุดตัวอย่างตลอดเส้นโค้ง (SAMPLES_PER_SPAN ต่อช่วง knot ที่ไม่ว่าง รวมปลายสุด)
    pub fn sample(&self) -> Vec<Point> {
        let n = self.ctrl.len() - 1;
        let mut out = Vec::new();
        for k in P..=n {
            let (a, b) = (self.knots[k], self.knots[k + 1]);
            if !(b > a) {
                continue;
            }
            for s in 0..SAMPLES_PER_SPAN {
                out.push(self.eval(a + (b - a) * s as f64 / SAMPLES_PER_SPAN as f64));
            }
        }
        out.push(self.eval(self.knots[n + 1]));
        out
    }
}

/// เส้นโค้งของ Spline ที่มีจุด fit เหล่านี้ (ถ้าสร้างไม่ได้ ใช้เส้นตรงต่อจุด)
pub fn spline_polyline(fit: &[Point]) -> Vec<Point> {
    match interpolate(fit) {
        Some(b) => b.sample(),
        None => dedup(fit),
    }
}
