//! Toán vòng × múi của bản lề (`_phu_vong.py`: trong_so_vong, o_vong, phan_vong, them_vong): dải cos², chia trọng
//! số họ trên/dưới cho các vòng, xương mới đánh số liên tiếp.

use xuong_kieu::kieu::{BoKhung, Vec3};

use super::{doc_truc, KetQuaVong};
use crate::kieu::BoBa;
use crate::trong_so::{self as ts, SO_MUI};

/// Dải ở toạ độ trục `x`, nửa dải `h`: (u = cos²(π/2·|x|/h), doc = (x+h)/2h kẹp); e = u·doc + (1−u)·s. h ≤ 0 → 0.
pub fn u_doc(x: f64, h: f64) -> (f64, f64) {
    if h <= 0.0 {
        return (0.0, 0.0);
    }
    ((0.5 * std::f64::consts::PI * (x.abs() / h).clamp(0.0, 1.0)).cos().powi(2), ((x + h) / (2.0 * h)).clamp(0.0, 1.0))
}

/// (N × (so_vong + 2)) trọng số trên [họ trên, vòng 1..n, họ dưới] (`trong_so_vong`), phẳng theo hàng.
/// `chi_phia_duoi`: chỉ nới dải theo mức đỉnh đã dính `duoi` (u nhân thêm s) — cho khớp cầu.
pub fn trong_so_vong(w_t: &[f64], w_d: &[f64], t: &[f64], h: f64, so_vong: usize, chi_phia_duoi: bool) -> Vec<f64> {
    let mut e = Vec::with_capacity(t.len());
    let mut tong = Vec::with_capacity(t.len());
    for ((&a, &b), &x) in w_t.iter().zip(w_d).zip(t) {
        let tt = a + b;
        let s = b / if tt > 0.0 { tt } else { 1.0 };
        let (mut u, doc) = u_doc(x, h);
        if chi_phia_duoi {
            u *= s;
        }
        e.push(u * doc + (1.0 - u) * s);
        tong.push(tt);
    }
    let mut w = ts::mu(&e, so_vong + 2);
    for (hang, tt) in w.chunks_mut(so_vong + 2).zip(&tong) {
        hang.iter_mut().for_each(|x| *x *= tt);
    }
    w
}

/// Các ô (đỉnh, cột, giá trị) của vòng × múi: vòng k lấy cột 1 + k của `w`, chia cho 4 múi theo `w_mui`;
/// xương mới đánh số từ `dau` (vòng 1: múi 1..4, vòng 2: …) (`o_vong`).
pub fn o_vong(w: &[f64], so_vong: usize, w_mui: &[[f64; 4]], dau: u32) -> BoBa {
    let mut bb = BoBa::default();
    for (v, (hang, wm)) in w.chunks(so_vong + 2).zip(w_mui).enumerate() {
        for k in 0..so_vong {
            for (m, &x) in wm.iter().enumerate() {
                let g = hang[1 + k] * x;
                if g > 1e-12 {
                    bb.hang.push(v as u32);
                    bb.cot.push(dau + (k * SO_MUI + m) as u32);
                    bb.gt.push(g);
                }
            }
        }
    }
    bb
}

/// Phần góc gập của từng xương mới: vòng k → (k+1)/(n+1), lặp 4 múi (`phan_vong`).
pub fn phan_vong(so_vong: usize) -> Vec<f32> {
    (0..so_vong).flat_map(|k| std::iter::repeat_n(((k + 1) as f64 / (so_vong + 1) as f64) as f32, SO_MUI)).collect()
}

/// Chia lại trọng số quanh một khớp (`them_vong`). `ho_t`/`ho_d`: cột họ trên/dưới; `w_t`/`w_d`: tổng của họ.
#[allow(clippy::too_many_arguments)]
pub fn them_vong(khung: &BoKhung, dinh: &[Vec3], bb: &BoBa, i_tren: usize, i_duoi: usize, ho_t: &[u32],
                 ho_d: &[u32], w_t: &[f64], w_d: &[f64], h: f64, so_xuong_dau: usize, so_vong: usize) -> KetQuaVong {
    them_vong_voi(khung, dinh, bb, [i_tren, i_duoi], [ho_t, ho_d], [w_t, w_d], h, so_xuong_dau, so_vong, false)
}

/// `them_vong` có cờ `chi_phia_duoi` (xem `trong_so_vong`); false = `them_vong`.
#[allow(clippy::too_many_arguments)]
pub fn them_vong_voi(khung: &BoKhung, dinh: &[Vec3], bb: &BoBa, [i_tren, i_duoi]: [usize; 2], [ho_t, ho_d]: [&[u32]; 2],
                     [w_t, w_d]: [&[f64]; 2], h: f64, so_xuong_dau: usize, so_vong: usize, chi_phia_duoi: bool)
                     -> KetQuaVong {
    let c = so_vong + 2;
    let t = doc_truc(khung, dinh, i_duoi);
    let w = trong_so_vong(w_t, w_d, &t, h, so_vong, chi_phia_duoi);
    let m = ts::mui(khung, dinh, i_duoi);
    let ti_le = |w_ho: &[f64], cot: usize| -> Vec<f64> {
        w_ho.iter().enumerate().map(|(v, &x)| if x > 0.0 { w[v * c + cot] / x } else { 0.0 }).collect()
    };
    let (ve_t, ve_d) = (ti_le(w_t, 0), ti_le(w_d, c - 1));
    let mut ra = bb.clone();
    for ((&v, &cot), g) in bb.hang.iter().zip(&bb.cot).zip(ra.gt.iter_mut()) {
        if ho_t.contains(&cot) {
            *g *= ve_t[v as usize];
        }
        if ho_d.contains(&cot) {
            *g *= ve_d[v as usize];
        }
    }
    let moi = o_vong(&w, so_vong, &m.w, so_xuong_dau as u32);
    ra.hang.extend(moi.hang);
    ra.cot.extend(moi.cot);
    ra.gt.extend(moi.gt);
    // Họ trống → xương chính của họ (họ trên trước, rồi họ dưới).
    for (w_ho, cot, i) in [(w_t, 0, i_tren), (w_d, c - 1, i_duoi)] {
        for (v, &x) in w_ho.iter().enumerate() {
            let le = if x > 0.0 { 0.0 } else { w[v * c + cot] };
            if le != 0.0 {
                ra.hang.push(v as u32);
                ra.cot.push(i as u32);
                ra.gt.push(le);
            }
        }
    }
    let nghi = (0..so_vong).flat_map(|_| m.nghi.iter().copied()).collect();
    KetQuaVong { bo_ba: ra, nghi, phan: phan_vong(so_vong) }
}
