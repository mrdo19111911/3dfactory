//! Khoảng cách điểm → mặt da, tính ĐỘC LẬP với `be_mat` (f64, duyệt mọi tam giác gần qua lưới băm ô vuông
//! chứa hộp bao từng tam giác). Dùng để kiểm "đường nằm trên da".

use std::collections::HashMap;
use xuong_kieu::kieu::{DVec3, Vec3};

pub struct LuoiBam {
    o: f64,
    bang: HashMap<(i64, i64, i64), Vec<u32>>,
    dinh: Vec<DVec3>,
    tam: Vec<[u32; 3]>,
}

impl LuoiBam {
    /// Băm tam giác `tam` của lưới `dinh` theo ô cạnh `o` mét.
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]], o: f64) -> Self {
        let dinh: Vec<DVec3> = dinh.iter().map(|p| p.as_dvec3()).collect();
        let mut bang: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
        let o_cua = |v: f64| (v / o).floor() as i64;
        for (k, t) in tam.iter().enumerate() {
            let p = t.map(|i| dinh[i as usize]);
            let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            for x in o_cua(lo.x)..=o_cua(hi.x) {
                for y in o_cua(lo.y)..=o_cua(hi.y) {
                    for z in o_cua(lo.z)..=o_cua(hi.z) {
                        bang.entry((x, y, z)).or_default().push(k as u32);
                    }
                }
            }
        }
        LuoiBam { o, bang, dinh, tam: tam.to_vec() }
    }

    /// Khoảng cách nhỏ nhất từ `p` tới các tam giác trong ô của p và 26 ô quanh (∞ nếu không có).
    pub fn kc(&self, p: DVec3) -> f64 {
        let c = [p.x, p.y, p.z].map(|v| (v / self.o).floor() as i64);
        let mut tot = f64::INFINITY;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for &k in self.bang.get(&(c[0] + dx, c[1] + dy, c[2] + dz)).map_or(&[][..], |v| v) {
                        let t = self.tam[k as usize].map(|i| self.dinh[i as usize]);
                        tot = tot.min(kc_tam(p, t[0], t[1], t[2]));
                    }
                }
            }
        }
        tot
    }
}

/// Khoảng cách điểm–tam giác (Ericson §5.1.5, f64).
pub fn kc_tam(p: DVec3, a: DVec3, b: DVec3, c: DVec3) -> f64 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return ap.length();
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return bp.length();
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return (a + ab * (d1 / (d1 - d3)) - p).length();
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return cp.length();
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return (a + ac * (d2 / (d2 - d6)) - p).length();
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return (b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))) - p).length();
    }
    let m = va + vb + vc;
    if m.abs() < 1e-300 {
        return ap.length().min(bp.length()).min(cp.length());
    }
    (a + ab * (vb / m) + ac * (vc / m) - p).length()
}
