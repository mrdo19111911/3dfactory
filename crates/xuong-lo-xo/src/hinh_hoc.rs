//! Hình học f64 trên mặt cầu S (tâm `dau`, bán kính `l0`) cho `tim_ngoai`: lõi gần nhất của collider,
//! khoảng hở f64, chiếu ra khỏi chỏm cầu, hướng Fibonacci. Thuần hàm, không cấp phát.

use crate::kieu::VaChamTheGioi;
use xuong_kieu::kieu::{DVec3, HinhVaCham};

/// Đẩy vượt biên chỏm thêm (m) để điểm sau chiếu nằm hẳn ngoài.
pub(crate) const LE: f64 = 2e-6;

/// Điểm gần `x` nhất trên lõi của hình (tâm cầu / đoạn viên nang) và bán kính hình.
#[inline]
pub(crate) fn loi_gan(x: DVec3, h: &HinhVaCham) -> (DVec3, f64) {
    match h {
        HinhVaCham::Cau(c) => (c.tam.as_dvec3(), c.r as f64),
        HinhVaCham::VienNang(v) => {
            let (a, b) = (v.a.as_dvec3(), v.b.as_dvec3());
            let ab = b - a;
            let l2 = ab.length_squared();
            let t = if l2 > 0.0 { ((x - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
            (a + ab * t, v.r as f64)
        }
    }
}

/// Các hình thuộc các nhóm `nhom`, thứ tự nhóm rồi thứ tự hình (chỉ số ngoài phạm vi bỏ qua).
#[inline]
pub(crate) fn hinh_nhom<'a>(vc: &'a VaChamTheGioi, nhom: &'a [u32]) -> impl Iterator<Item = &'a HinhVaCham> + 'a {
    nhom.iter()
        .filter_map(|&g| vc.nhom.get(g as usize))
        .flat_map(|ds| ds.iter().filter_map(|&i| vc.hinh.get(i as usize)))
}

/// Khoảng hở f64 của cầu bán kính `r_cham` tâm `x`: min(|x − lõi| − R), kèm (lõi gần, R) của hình gây min.
/// Không có hình → (+∞, None).
#[inline]
pub(crate) fn ho_d(x: DVec3, r_cham: f64, vc: &VaChamTheGioi, nhom: &[u32]) -> (f64, Option<(DVec3, f64)>) {
    ho_tren(x, r_cham, hinh_nhom(vc, nhom))
}

/// Như `ho_d` nhưng trên một dãy hình bất kỳ.
#[inline]
pub(crate) fn ho_tren<'a>(
    x: DVec3,
    r_cham: f64,
    hinh: impl Iterator<Item = &'a HinhVaCham>,
) -> (f64, Option<(DVec3, f64)>) {
    let mut tot = (f64::INFINITY, None);
    for h in hinh {
        let (q, r) = loi_gan(x, h);
        let g = (x - q).length() - r - r_cham;
        if g < tot.0 {
            tot = (g, Some((q, r + r_cham)));
        }
    }
    tot
}

/// Hướng `u` (đơn vị) dời dọc đường tròn lớn ra khỏi chỏm của quả cầu (q, rr) trên S. Đã ngoài → giữ.
/// Cả S trong quả cầu → hướng xa nhất `−w`.
#[inline]
pub(crate) fn chieu_khoi(dau: DVec3, l0: f64, u: DVec3, q: DVec3, rr: f64) -> DVec3 {
    let v = q - dau;
    let d = v.length();
    if d < 1e-12 {
        return u;
    }
    let w = v / d;
    let rr = rr + LE;
    let c = (l0 * l0 + d * d - rr * rr) / (2.0 * l0 * d);
    if c <= -1.0 {
        return -w;
    }
    let cu = u.dot(w);
    if c >= 1.0 || cu <= c {
        return u;
    }
    let p = (u - w * cu).try_normalize().unwrap_or_else(|| w.any_orthonormal_vector());
    w * c + p * (1.0 - c * c).sqrt()
}

/// Hướng thứ `i` trong `n` hướng Fibonacci phủ đều mặt cầu đơn vị (tất định).
pub(crate) fn fibonacci(i: usize, n: usize) -> DVec3 {
    let y = 1.0 - (2.0 * i as f64 + 1.0) / n as f64;
    let r = (1.0 - y * y).max(0.0).sqrt();
    let (s, c) = (i as f64 * 2.399_963_229_728_653).sin_cos();
    DVec3::new(r * c, y, r * s)
}
