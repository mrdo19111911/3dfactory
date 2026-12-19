//! Ước lượng "hộp đầu" của một lưới tóc (đơn vị/vị trí trong tệp không tin được) — phần trong của
//! `nguon_toc`, TOC-3.1.
//!
//! Tóc bọc quanh đầu nên mặt TRONG cùng của tóc ≈ da đầu. Thuật toán (O(vòng · n), tất định, f64):
//! 1. Khởi đầu: đỉnh tóc cao nhất `top`; bề ngang w = khoảng x của lát y ≥ top − ½w (lặp 4 lần từ w = cả
//!    hộp) → tâm (giữa lát theo x, z; top − ½w), bán kính ½w.
//!    Chạy thêm từ nhiều bán kính khởi đầu; chọn kết quả HỢP LỆ (≤ 0,5 % đỉnh lọt < 0,95 r)
//!    có độ đỡ lớn nhất (số ô có điểm mặt trong sát mặt cầu ±5 % r), hoà → r lớn.
//! 2. Lặp `SO_VONG`: chia hướng từ tâm hiện tại thành ô (6 vành vĩ độ từ +10° lên đỉnh × 16 kinh độ); mỗi
//!    ô lấy đỉnh GẦN tâm nhất trong khoảng [0,4r; 1,8r] (mặt trong); bỏ ô có khoảng cách > 1,35 × trung vị
//!    (ô hở, không phủ da đầu); khớp mặt cầu đại số (bình phương tối thiểu tuyến tính 4 ẩn) → tâm, r mới.
//! Giả thiết: tóc phủ kín phần trên da đầu (mũ tóc). Tóc thưa vài chục dải thì mặt trong không phải da đầu
//! → kết quả không cam kết (tóc giả 30 dải có thể lệch vài cm).

use crate::kieu::{LuoiToc, Vec3};
use xuong_kieu::kieu::DVec3;

const SO_VONG: usize = 8;
const VANH: usize = 6;
const KINH: usize = 16;

/// Mặt cầu "da đầu trong" của lưới tóc: (tâm, bán kính). Lưới rỗng → (0, 0).
pub fn cau_trong_toc(t: &LuoiToc) -> (Vec3, f32) {
    let p: Vec<DVec3> = t.dinh.iter().filter(|v| v.is_finite()).map(|v| v.as_dvec3()).collect();
    if p.is_empty() {
        return (Vec3::ZERO, 0.0);
    }
    let top = p.iter().fold(f64::NEG_INFINITY, |m, v| m.max(v.y));
    let khoang = |y0: f64| {
        let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for v in p.iter().filter(|v| v.y >= y0) {
            lo = lo.min(*v);
            hi = hi.max(*v);
        }
        (lo, hi)
    };
    let (mut lo, mut hi) = khoang(f64::NEG_INFINITY);
    for _ in 0..4 {
        (lo, hi) = khoang(top - 0.5 * (hi.x - lo.x));
    }
    // Nhiều điểm khởi đầu (bán kính ×0,5…×2 của lát đỉnh, và của cả hộp): tránh khoá vào chỏm nhỏ.
    let (lo0, hi0) = khoang(f64::NEG_INFINITY);
    let r_lat = 0.5 * (hi.x - lo.x);
    let r_hop = 0.25 * ((hi0.x - lo0.x) + (hi0.z - lo0.z));
    let mut tot: Option<(bool, usize, f64, DVec3)> = None;
    for r0 in [0.5 * r_lat, 0.75 * r_lat, r_lat, 1.5 * r_lat, 2.0 * r_lat, r_hop] {
        let c0 = DVec3::new(0.5 * (lo.x + hi.x), top - r0, 0.5 * (lo.z + hi.z));
        let Some((c, r)) = lap_khop(&p, c0, r0) else { continue };
        // Hợp lệ: ≤ 0,5 % đỉnh lọt sâu (< 0,95 r) vào trong cầu.
        let lot = p.iter().filter(|v| v.distance(c) < 0.95 * r).count();
        let hop_le = lot as f64 <= 0.005 * p.len() as f64;
        // Độ đỡ: số ô hướng có điểm mặt trong nằm sát mặt cầu (|d − r| < 5 % r).
        let do_do = mat_trong(&p, c, r).iter().filter(|v| (v.distance(c) - r).abs() < 0.05 * r).count();
        if tot.is_none_or(|(h, d, rt, _)| (hop_le, do_do, r) > (h, d, rt)) {
            tot = Some((hop_le, do_do, r, c));
        }
    }
    let mac_dinh = (false, 0, r_lat, DVec3::new(0.5 * (lo.x + hi.x), top - r_lat, 0.5 * (lo.z + hi.z)));
    let (_, _, r, c) = tot.unwrap_or(mac_dinh);
    (c.as_vec3(), r as f32)
}

/// Lặp khớp mặt trong từ (c0, r0); suy biến → None.
fn lap_khop(p: &[DVec3], c0: DVec3, r0: f64) -> Option<(DVec3, f64)> {
    let (mut c, mut r) = (c0, r0);
    for _ in 0..SO_VONG {
        match khop_cau(&mat_trong(p, c, r)) {
            Some((c2, r2)) if r2 > 0.0 && r2.is_finite() => (c, r) = (c2, r2),
            _ => return None,
        }
    }
    Some((c, r))
}

/// Điểm mặt trong (lưới ô mặc định `VANH` × `KINH`), xem `chi_so_mat_trong`.
fn mat_trong(p: &[DVec3], c: DVec3, r: f64) -> Vec<DVec3> {
    chi_so_mat_trong(p, c, r, VANH, KINH).into_iter().map(|i| p[i]).collect()
}

/// Chỉ số điểm mặt trong: chia hướng từ `c` thành `vanh` vành vĩ độ (từ +10° lên đỉnh) × `kinh` kinh độ; mỗi
/// ô lấy điểm gần tâm nhất trong [0,4r; 1,8r]; bỏ ô có khoảng cách > 1,35 × trung vị (ô hở). Thứ tự = ô.
pub(crate) fn chi_so_mat_trong(p: &[DVec3], c: DVec3, r: f64, vanh: usize, kinh: usize) -> Vec<usize> {
    let mut o: Vec<Option<(f64, usize)>> = vec![None; vanh * kinh];
    let sin_min = 10f64.to_radians().sin();
    for (j, v) in p.iter().enumerate() {
        let d = *v - c;
        let l = d.length();
        if !(l >= 0.4 * r && l <= 1.8 * r) {
            continue;
        }
        let sv = d.y / l;
        if sv < sin_min {
            continue;
        }
        let vi = (((sv - sin_min) / (1.0 - sin_min)) * vanh as f64).min(vanh as f64 - 1.0) as usize;
        let kd = (d.z.atan2(d.x) + std::f64::consts::PI) / std::f64::consts::TAU;
        let ki = ((kd * kinh as f64) as usize).min(kinh - 1);
        let i = vi * kinh + ki;
        if o[i].is_none_or(|(m, _)| l < m) {
            o[i] = Some((l, j));
        }
    }
    let mut kc: Vec<f64> = o.iter().flatten().map(|x| x.0).collect();
    if kc.is_empty() {
        return Vec::new();
    }
    kc.sort_by(f64::total_cmp);
    let trung_vi = kc[kc.len() / 2];
    o.iter().flatten().filter(|x| x.0 <= 1.35 * trung_vi).map(|x| x.1).collect()
}

/// Khớp mặt cầu đại số: |p|² = 2c·p + k, giải hệ chuẩn 4×4 (khử Gauss chọn trụ). < 4 điểm / suy biến → None.
pub(crate) fn khop_cau(diem: &[DVec3]) -> Option<(DVec3, f64)> {
    if diem.len() < 4 {
        return None;
    }
    let mut a = [[0.0f64; 5]; 4];
    for p in diem {
        let h = [2.0 * p.x, 2.0 * p.y, 2.0 * p.z, 1.0];
        let y = p.length_squared();
        for i in 0..4 {
            for j in 0..4 {
                a[i][j] += h[i] * h[j];
            }
            a[i][4] += h[i] * y;
        }
    }
    for cot in 0..4 {
        let tru = (cot..4).max_by(|&i, &j| a[i][cot].abs().total_cmp(&a[j][cot].abs()))?;
        if !(a[tru][cot].abs() > 1e-18) {
            return None;
        }
        a.swap(cot, tru);
        for i in 0..4 {
            if i != cot {
                let f = a[i][cot] / a[cot][cot];
                for j in cot..5 {
                    a[i][j] -= f * a[cot][j];
                }
            }
        }
    }
    let x: Vec<f64> = (0..4).map(|i| a[i][4] / a[i][i]).collect();
    let c = DVec3::new(x[0], x[1], x[2]);
    let r2 = x[3] + c.length_squared();
    (r2 > 0.0 && c.is_finite()).then(|| (c, r2.sqrt()))
}

/// Hộp bao (min, max) của tập điểm hữu hạn; rỗng → (0, 0).
pub fn hop_bao(dinh: &[Vec3]) -> (Vec3, Vec3) {
    let mut it = dinh.iter().filter(|v| v.is_finite());
    let Some(&dau) = it.next() else { return (Vec3::ZERO, Vec3::ZERO) };
    it.fold((dau, dau), |(lo, hi), &v| (lo.min(v), hi.max(v)))
}
