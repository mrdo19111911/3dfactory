//! Hình học một tam giác dùng chung cho `KcLuoi` (TOC-1.4): điểm gần nhất (Ericson), phân loại đặc trưng
//! đỉnh/cạnh/mặt, pháp tuyến mặt, góc trong, khoá cạnh, và gộp dấu theo pseudo-normal.

use crate::kieu::Vec3;

/// Đỉnh k / cạnh k = (k, k+1) / trong mặt.
pub(crate) enum DacTrung {
    Dinh(usize),
    Canh(usize),
    Mat,
}

/// Phân loại theo số toạ độ trọng tâm khác 0 (Ericson trả đúng 0/1 ở vùng đỉnh/cạnh).
pub(crate) fn dac_trung(w: Vec3) -> DacTrung {
    let khac = [w.x != 0.0, w.y != 0.0, w.z != 0.0];
    match khac.iter().filter(|&&b| b).count() {
        0 | 1 => DacTrung::Dinh(khac.iter().position(|&b| b).unwrap_or(0)),
        2 => DacTrung::Canh((khac.iter().position(|&b| !b).unwrap_or(0) + 1) % 3),
        _ => DacTrung::Mat,
    }
}

/// Khoá cạnh vô hướng.
pub(crate) fn khoa_canh(i: u32, j: u32) -> u64 {
    ((i.min(j) as u64) << 32) | i.max(j) as u64
}

/// Pháp tuyến đơn vị (a, b, c) ngược chiều kim đồng hồ; suy biến → 0.
pub(crate) fn phap_tuyen_mat(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let n = (b - a).cross(c - a);
    let l = n.length();
    if l > 0.0 && l.is_finite() { n / l } else { Vec3::ZERO }
}

/// Góc trong tại đỉnh k của tam giác t (atan2 bền; cạnh 0 → 0).
pub(crate) fn goc_tai(dinh: &[Vec3], t: &[u32; 3], k: usize) -> f32 {
    let o = dinh[t[k] as usize];
    let (u, v) = (dinh[t[(k + 1) % 3] as usize] - o, dinh[t[(k + 2) % 3] as usize] - o);
    u.cross(v).length().atan2(u.dot(v))
}

/// Gộp kc có dấu: dấu theo pseudo-normal `pn`; pháp tuyến = ±(p − q)/|p − q| (sát mặt → pn chuẩn hoá).
pub(crate) fn dau_kc(p: Vec3, q: Vec3, pn: Vec3) -> (f32, Vec3) {
    let d = p - q;
    let l = d.length();
    let dau = if d.dot(pn) < 0.0 { -1.0 } else { 1.0 };
    let n = if l > 1e-12 { d * (dau / l) } else { pn.normalize_or(Vec3::Y) };
    (dau * l, n)
}

/// Tỉ số an toàn trong [0, 1] (mẫu ≤ 0 → 0).
fn ti(x: f32, y: f32) -> f32 {
    if y > 0.0 { (x / y).clamp(0.0, 1.0) } else { 0.0 }
}

/// Điểm gần `p` nhất trên tam giác (a, b, c) và toạ độ trọng tâm (u, v, w) của nó (u+v+w = 1, điểm =
/// u·a + v·b + w·c). Tam giác suy biến vẫn trả điểm hợp lệ, không NaN.
pub fn diem_gan_tam_giac(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    // Ericson, Real-Time Collision Detection §5.1.5: thử vùng Voronoi đỉnh → cạnh → mặt.
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, Vec3::X);
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, Vec3::Y);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = ti(d1, d1 - d3);
        return (a + ab * v, Vec3::new(1.0 - v, v, 0.0));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, Vec3::Z);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = ti(d2, d2 - d6);
        return (a + ac * w, Vec3::new(1.0 - w, 0.0, w));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = ti(d4 - d3, (d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, Vec3::new(0.0, 1.0 - w, w));
    }
    let s = va + vb + vc;
    let (v, w) = (vb / s, vc / s);
    if s > 0.0 && v.is_finite() && w.is_finite() && v + w <= 1.0 {
        return (a + ab * v + ac * w, Vec3::new(1.0 - v - w, v, w));
    }
    gan_ba_canh(p, a, b, c)
}

/// Dự phòng cho tam giác suy biến: gần nhất trên ba cạnh.
fn gan_ba_canh(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    let mut tot = (f32::INFINITY, a, Vec3::X);
    for (x, y, k) in [(a, b, 0usize), (b, c, 1), (c, a, 2)] {
        let t = ti((p - x).dot(y - x), (y - x).length_squared());
        let q = x + (y - x) * t;
        let d2 = (p - q).length_squared();
        if d2 < tot.0 {
            let mut w = [0.0f32; 3];
            w[k] = 1.0 - t;
            w[(k + 1) % 3] = t;
            tot = (d2, q, Vec3::from_array(w));
        }
    }
    (tot.1, tot.2)
}
