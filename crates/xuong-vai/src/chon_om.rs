//! Chọn theo từng mảnh ôm, từng khung giữa đường bám thường (B) và Poisson (P) (vòng 2).
//! Thiết kế: `_thu/vai/vong_2/thiet_ke.md` §2.
use crate::kieu::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoChon {
    pub bat: bool,
    pub nguong_xet: f32,
    pub pha_giu: f32,
    pub truot_pha: f32,
    pub tre: f32,
}

impl Default for ThamSoChon {
    fn default() -> Self {
        ThamSoChon { bat: false, nguong_xet: 0.05, pha_giu: 0.5, truot_pha: 0.005, tre: 0.01 }
    }
}

/// Điểm vượt nội bộ: max_e |x_a − x_b|·(1 + bien)/tran_e − 1 (`tran` = trần `GioiHanOm::tran`, đã nhân (1 + bien), nên
/// tỉ số này = |cạnh|/(l0·s) − 1, cùng cái thước đo). Không có cạnh: 0.
pub fn diem_vuot(canh: &[[u32; 2]], tran: &[f32], bien: f32, x: &[Vec3]) -> f32 {
    let k = 1.0 + bien;
    let mut m = f32::NEG_INFINITY;
    for ([a, b], &t) in canh.iter().zip(tran) {
        let l = x[*a as usize].distance(x[*b as usize]);
        if l.is_finite() && t > 0.0 {
            m = m.max(l * k / t - 1.0);
        }
    }
    if m.is_finite() { m } else { 0.0 }
}

/// Kẹp đỉnh pha ≥ `pha_giu` không trôi quá `truot` khỏi bản B; trả số đỉnh bị kẹp.
pub fn kep_truot(p: &mut [Vec3], b: &[Vec3], pha: &[f32], pha_giu: f32, truot: f32) -> u32 {
    let mut so = 0;
    for ((pi, bi), &f) in p.iter_mut().zip(b).zip(pha) {
        if f >= pha_giu {
            let d = *pi - *bi;
            let l = d.length();
            if l > truot {
                *pi = *bi + d * (truot / l);
                so += 1;
            }
        }
    }
    so
}

/// Chọn P khi v_P < v_B − trễ (trễ = 0 nếu khung trước đã chọn P).
pub fn chon_p(v_b: f32, v_p: f32, truoc_p: bool, ts: &ThamSoChon) -> bool {
    v_p < v_b - if truoc_p { 0.0 } else { ts.tre }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn diem_vuot_kep_chon() {
        let x = [Vec3::ZERO, Vec3::new(0.012, 0.0, 0.0)];
        // trần 10 mm·1,02: cạnh 12 mm → 12·1,02/10,2 − 1 = 0,2
        assert!((diem_vuot(&[[0, 1]], &[0.0102], 0.02, &x) - 0.2).abs() < 1e-5);
        assert_eq!(diem_vuot(&[], &[], 0.02, &x), 0.0);
        let mut p = [Vec3::new(0.02, 0.0, 0.0), Vec3::new(0.001, 0.0, 0.0), Vec3::new(0.02, 0.0, 0.0)];
        let n = kep_truot(&mut p, &[Vec3::ZERO; 3], &[1.0, 1.0, 0.0], 0.5, 0.005);
        assert_eq!(n, 1);
        assert!((p[0].x - 0.005).abs() < 1e-7 && p[1].x == 0.001 && p[2].x == 0.02);
        let ts = ThamSoChon::default();
        assert!(!chon_p(0.2, 0.195, false, &ts) && chon_p(0.2, 0.195, true, &ts) && chon_p(0.2, 0.1, false, &ts));
    }
}
