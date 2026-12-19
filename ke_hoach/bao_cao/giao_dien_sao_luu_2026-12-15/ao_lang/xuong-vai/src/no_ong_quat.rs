//! Lưới hệ số nở (lát dọc trục × quạt góc) của NỞ ỐNG (`no_ong`): bao trên trơn hai chiều + nội suy song tuyến.
//! Lưới hàng-trước: ô (lát k, quạt j) ở chỉ số k·nq + j; chiều quạt vòng tròn. Tất định.

use crate::no_ong_lat::bao_tren_tron;

/// Toạ độ quạt liên tục ∈ [0, nq) của véc-tơ 2D (u, v) quanh tâm.
pub fn goc_quat(u: f32, v: f32, nq: usize) -> f32 {
    ((v.atan2(u) + std::f32::consts::PI) / std::f32::consts::TAU * nq as f32).clamp(0.0, nq as f32 - 1e-4)
}

/// Bao trên trơn của lưới `s` (k lát × nq quạt): theo quạt (vòng) giãn cực đại bán kính `wq + 1` rồi trung bình bán kính
/// `wq`; rồi theo lát `bao_tren_tron(.., w)`. Kết quả ≥ giá trị gốc ở mỗi ô và ở 8 ô kề → nội suy song tuyến tại một
/// điểm không xuống dưới giá trị ô chứa nó.
pub fn bao_tren_luoi(s: &[f32], k: usize, nq: usize, w: usize, wq: usize) -> Vec<f32> {
    let mut ra = vec![0.0f32; k * nq];
    let cua = |j: usize, d: isize| (j as isize + d).rem_euclid(nq as isize) as usize;
    for i in 0..k {
        let h = &s[i * nq..(i + 1) * nq];
        let gian: Vec<f32> = (0..nq).map(|j| (-(wq as isize) - 1..=wq as isize + 1).map(|d| h[cua(j, d)]).fold(f32::MIN, f32::max)).collect();
        for j in 0..nq {
            ra[i * nq + j] = (-(wq as isize)..=wq as isize).map(|d| gian[cua(j, d)]).sum::<f32>() / (2 * wq + 1) as f32;
        }
    }
    for j in 0..nq {
        let cot: Vec<f32> = (0..k).map(|i| ra[i * nq + j]).collect();
        for (i, x) in bao_tren_tron(&cot, w).into_iter().enumerate() {
            ra[i * nq + j] = x;
        }
    }
    ra
}

/// Nội suy song tuyến lưới `s` tại toạ độ lát liên tục `ft` (tâm lát i ở i + 0,5) và quạt liên tục `fq` (vòng).
pub fn noi_suy_luoi(s: &[f32], k: usize, nq: usize, ft: f32, fq: f32) -> f32 {
    let f = (ft - 0.5).clamp(0.0, (k - 1) as f32);
    let i0 = (f.floor() as usize).min(k.saturating_sub(2));
    let i1 = (i0 + 1).min(k - 1);
    let at = (f - i0 as f32).clamp(0.0, 1.0);
    let g = fq - 0.5;
    let j0 = (g.floor() as isize).rem_euclid(nq as isize) as usize;
    let j1 = (j0 + 1) % nq;
    let aq = g - g.floor();
    let hang = |i: usize| s[i * nq + j0] * (1.0 - aq) + s[i * nq + j1] * aq;
    hang(i0) * (1.0 - at) + hang(i1) * at
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn bao_tren_va_noi_suy_khong_duoi_o_goc() {
        let (k, nq) = (12, 12);
        let mut s = vec![1.0f32; k * nq];
        s[3 * nq + 11] = 1.6; // ô sát mép vòng
        let b = bao_tren_luoi(&s, k, nq, 2, 1);
        for &(ft, fq) in &[(3.0f32, 11.0f32), (3.99, 11.99), (3.5, 11.5), (3.01, 11.01)] {
            assert!(noi_suy_luoi(&b, k, nq, ft, fq) >= 1.6 - 1e-5, "({ft}, {fq})");
        }
        assert!(b[3 * nq] >= 1.6 - 1e-5, "vòng tròn: quạt 0 kề quạt 11");
        assert!((b[3 * nq + 5] - 1.0).abs() < 1e-6 && (b[11 * nq + 11] - 1.0).abs() < 1e-6, "xa thì không đổi");
        assert!((goc_quat(-1.0, -1e-7, 4) - 0.0).abs() < 1e-3 && (goc_quat(1.0, 0.0, 4) - 2.0).abs() < 1e-3);
    }
}
