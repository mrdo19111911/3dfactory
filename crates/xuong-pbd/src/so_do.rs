//! Số đo vải (VAI-1.7; file kế hoạch gọi `do.rs` — `do` là từ khoá Rust nên đặt `so_do.rs`, test `tests/so_do.rs`): giãn, động năng, thế năng (f64), kiểm NaN. Định nghĩa chính xác ở `kieu::SoDoVai`.
//! Cộng dồn f64 tuần tự theo chỉ số (không song song) để kết quả xác định.
//! Mọi phép tính và mọi trường kết quả đều f64 (không ép về f32) → đúng tới làm tròn f64.
//! `nan` xét cả x, v và w (w = ∞/NaN cũng là hỏng). `bo_qua` để 0 (do `buoc` gán).
//! Ràng buộc có l0 ≤ 0 hoặc chỉ số ngoài phạm vi: giãn tính 0 (vẫn đếm vào trung bình), không có thế năng.

use crate::kieu::{RangBuocKeo, SoDoVai, Vai, Vec3};

/// Vec3 f32 → [f64; 3].
fn d64(p: Vec3) -> [f64; 3] {
    [p.x as f64, p.y as f64, p.z as f64]
}

/// Bình phương độ dài (f64).
fn bp(p: [f64; 3]) -> f64 {
    p[0] * p[0] + p[1] * p[1] + p[2] * p[2]
}

/// Đo trạng thái `v` với ràng buộc kéo `k` (giãn + thế năng đàn hồi) và trọng lực `trong_luc` (thế năng).
pub fn do_vai(v: &Vai, k: &[RangBuocKeo], trong_luc: Vec3) -> SoDoVai {
    let huu_han = |p: &Vec3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite();
    let nan = !v.x.iter().all(huu_han) || !v.v.iter().all(huu_han) || !v.w.iter().all(|w| w.is_finite());
    let g = d64(trong_luc);
    let (mut dong, mut the) = (0.0f64, 0.0f64);
    for i in 0..v.x.len() {
        let w = v.w.get(i).copied().unwrap_or(0.0) as f64;
        if w == 0.0 {
            continue;
        }
        let m = 1.0 / w;
        if let Some(&vi) = v.v.get(i) {
            dong += 0.5 * m * bp(d64(vi));
        }
        let x = d64(v.x[i]);
        the -= m * (g[0] * x[0] + g[1] * x[1] + g[2] * x[2]);
    }
    let (mut gmax, mut gtong) = (0.0f64, 0.0f64);
    for r in k {
        let (a, b) = (r.a as usize, r.b as usize);
        if a >= v.x.len() || b >= v.x.len() {
            continue;
        }
        let (pa, pb) = (d64(v.x[a]), d64(v.x[b]));
        let l = bp([pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2]]).sqrt();
        let l0 = r.l0 as f64;
        if l0 > 0.0 {
            let gian = ((l - l0) / l0).max(0.0);
            gmax = gmax.max(gian);
            gtong += gian;
        }
        if r.mem > 0.0 {
            let c = l - l0;
            the += c * c / (2.0 * r.mem as f64);
        }
    }
    let gtb = if k.is_empty() { 0.0 } else { gtong / k.len() as f64 };
    SoDoVai { gian_max: gmax, gian_tb: gtb, dong_nang: dong, the_nang: the, nan, ..Default::default() }
}

/// Tổng năng lượng = động năng + thế năng (J).
pub fn nang_luong(s: &SoDoVai) -> f64 {
    s.dong_nang + s.the_nang
}
