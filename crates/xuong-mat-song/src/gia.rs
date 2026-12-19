//! Dữ liệu giả: hai mắt ở vị trí của đầu giả (`xuong_mat::gia`), nhìn thẳng +z; câu âm vị mẫu.

use crate::kieu::{AmVi, Trs};
use xuong_mat::gia::{TAM_MAT_L, TAM_MAT_R};

/// TRS thế giới của mắt trái, mắt phải ở tư thế nghỉ (nhìn +z).
pub fn hai_mat() -> (Trs, Trs) {
    (Trs { t: TAM_MAT_L, ..Trs::DON_VI }, Trs { t: TAM_MAT_R, ..Trs::DON_VI })
}

/// Hai mắt [L, R] trong hệ đầu nghỉ của đầu giả: tâm quay = tâm mắt giả, trục nghỉ +z (MAT-8.1).
pub fn hai_mat_dau() -> [crate::kieu::MatDau; 2] {
    [TAM_MAT_L, TAM_MAT_R].map(|tam| crate::kieu::MatDau { tam, truc: crate::kieu::Vec3::Z })
}

/// Câu mẫu "ba ma" — (âm vị, bắt đầu s, kết thúc s).
pub fn cau_mau() -> Vec<(AmVi, f32, f32)> {
    vec![(AmVi::B, 0.0, 0.08), (AmVi::A, 0.08, 0.3), (AmVi::M, 0.3, 0.38), (AmVi::A, 0.38, 0.6)]
}

/// Câu thử đồng phát âm: phụ âm 40 ms (P, M, B, F, T…) kẹp giữa nguyên âm dài, có khoảng lặng.
pub fn cau_dong_phat() -> Vec<(AmVi, f32, f32)> {
    use AmVi::*;
    let ds = [(A, 0.15), (P, 0.04), (A, 0.12), (M, 0.04), (O, 0.10), (B, 0.04), (U, 0.10), (F, 0.04), (I, 0.08),
        (T, 0.04), (E, 0.09), (M, 0.04), (P, 0.04), (A, 0.14), (S, 0.04), (O, 0.08), (V, 0.04), (A, 0.10)];
    let mut t = 0.1;
    ds.iter().map(|&(a, d)| { let x = (a, t, t + d); t += d; x }).collect()
}

/// Chuỗi `n` âm vị, MỌI âm vị dài đúng 40 ms (ca khó nhất), chọn giả ngẫu nhiên tất định theo `seed`.
pub fn cau_40ms(n: usize, seed: u64) -> Vec<(AmVi, f32, f32)> {
    (0..n).map(|i| {
        let a = AmVi::TAT_CA[1 + (crate::kieu::bam01(seed, i as i64) * 20.0) as usize % 20];
        (a, 0.04 * i as f32, 0.04 * (i + 1) as f32)
    }).collect()
}

/// Thoại giả `giay` giây: âm vị dài 40–200 ms (1/3 là 40 ms), xen khoảng lặng; tất định theo `seed`.
pub fn thoai(giay: f32, seed: u64) -> Vec<(AmVi, f32, f32)> {
    let (mut ra, mut t, mut i) = (Vec::new(), 0.0f32, 0i64);
    while t < giay {
        let r = crate::kieu::bam01(seed, 3 * i);
        let a = AmVi::TAT_CA[(crate::kieu::bam01(seed, 3 * i + 1) * 21.0) as usize % 21];
        let d = if r < 0.33 { 0.04 } else { 0.04 + 0.16 * crate::kieu::bam01(seed, 3 * i + 2) };
        ra.push((a, t, t + d));
        t += d;
        i += 1;
    }
    ra
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mat_doi_xung() {
        let (l, r) = hai_mat();
        assert!((l.t.x + r.t.x).abs() < 1e-7 && l.t.x > 0.0);
        assert_eq!(cau_mau().len(), 4);
    }
}
