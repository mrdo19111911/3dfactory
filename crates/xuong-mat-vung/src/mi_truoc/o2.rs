//! Lưới ô 2D tăng tốc tia–tam giác cho `mat_truoc` — tách từ `mi_truoc`.

use crate::kieu::Vec3;

/// Ô 2D trên mặt phẳng vuông góc hướng chiếu `toi` (toạ độ x và p · (toi × X)): tia dọc `toi` chỉ có thể trúng tam
/// giác có hình chiếu chứa hình chiếu gốc tia → chỉ thử tam giác cùng ô (hộp bao nới 1 µm cho sai số làm tròn).
pub(super) struct O2 {
    len: Vec3,
    lo: (f32, f32),
    so: (usize, usize),
    dau: Vec<u32>,
    ds: Vec<u32>,
}

/// Cạnh ô (m) và lề hộp bao.
const O2_CANH: f32 = 1e-3;
const O2_LE: f32 = 1e-6;

impl O2 {
    pub(super) fn dung(tg: &[[Vec3; 3]], toi: Vec3) -> O2 {
        let len = toi.cross(Vec3::X);
        let hop: Vec<(f32, f32, f32, f32)> = tg.iter().map(|t| t.iter().fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |h, p| {
            let v = p.dot(len);
            (h.0.min(p.x - O2_LE), h.1.max(p.x + O2_LE), h.2.min(v - O2_LE), h.3.max(v + O2_LE))
        })).collect();
        let lo = hop.iter().fold((f32::MAX, f32::MAX), |a, h| (a.0.min(h.0), a.1.min(h.2)));
        let hi = hop.iter().fold((f32::MIN, f32::MIN), |a, h| (a.0.max(h.1), a.1.max(h.3)));
        let so = if hop.is_empty() { (1, 1) } else { ((((hi.0 - lo.0) / O2_CANH) as usize + 1).min(1024), (((hi.1 - lo.1) / O2_CANH) as usize + 1).min(1024)) };
        let mut o = O2 { len, lo, so, dau: vec![0; so.0 * so.1 + 1], ds: Vec::new() };
        for pha in 0..2 {
            let mut con = o.dau.clone();
            for (k, h) in hop.iter().enumerate() {
                let (a, b) = (o.o(h.0, h.2), o.o(h.1, h.3));
                for x in a.0..=b.0 {
                    for y in a.1..=b.1 {
                        let c = x * o.so.1 + y;
                        if pha == 0 {
                            o.dau[c + 1] += 1;
                        } else {
                            o.ds[con[c] as usize] = k as u32;
                            con[c] += 1;
                        }
                    }
                }
            }
            if pha == 0 {
                (1..o.dau.len()).for_each(|c| o.dau[c] += o.dau[c - 1]);
                o.ds = vec![0; o.dau[o.dau.len() - 1] as usize];
            }
        }
        o
    }

    fn o(&self, u: f32, v: f32) -> (usize, usize) {
        let f = |x: f32, l: f32, n: usize| (((x - l) / O2_CANH).max(0.0) as usize).min(n - 1);
        (f(u, self.lo.0, self.so.0), f(v, self.lo.1, self.so.1))
    }

    /// Tam giác (chỉ số) cùng ô với hình chiếu của `p`.
    pub(super) fn quanh(&self, p: Vec3) -> &[u32] {
        let c = self.o(p.x, p.dot(self.len));
        let c = c.0 * self.so.1 + c.1;
        &self.ds[self.dau[c] as usize..self.dau[c + 1] as usize]
    }
}

/// Tia p + t·d (t > lề nhỏ) trúng tam giác.
pub(super) fn trung(p: Vec3, d: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
    let (e1, e2) = (b - a, c - a);
    let h = d.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-14 {
        return false;
    }
    let s = p - a;
    let (u, q) = (s.dot(h) / det, s.cross(e1));
    let (v, t) = (d.dot(q) / det, e2.dot(q) / det);
    (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && t > 1e-6
}
