//! Đo cho MAT-8.4 (dùng chung test trong crate và test mặt phim).
//!
//! CÁCH CHẤM DÙNG TẠM cho "âm vị 40 ms vẫn đạt ≥ 70 % đỉnh viseme":
//! - mức đạt viseme v ở một khung = min trên các núm của v (bảng MAT-8.3) của w_khung / w_bảng (sil không chấm);
//! - mức đạt của một âm vị = max mức đạt trên các khung nằm trong [bắt đầu, kết thúc) của nó; không khung nào nằm
//!   trong (âm ngắn hơn một khung, chỉ xảy ra khi fps < 25) → hai khung kẹp hai bên (`dong_phat::cua_so`).
//!
//! In kèm (để chấm cách khác): mức đạt ở khung gần tâm, và "lẫn" = max |w − bảng| trên 52 kênh ở khung tốt nhất.

use crate::am_vi::sang_viseme;
use crate::dong_phat::cua_so;
use crate::kieu::{AmVi, TrongNut, Viseme};
use crate::viseme::nut_viseme;

/// Mức đạt viseme `v` ở trọng số `w` (1 = đủ đỉnh mọi núm của v; sil → 1).
pub fn muc_dat(w: &TrongNut, v: Viseme) -> f32 {
    nut_viseme(v).iter().map(|(n, x)| w[n.chi_so()] / x).fold(1.0, f32::min)
}

/// Kết quả đo một âm vị.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatAmVi {
    pub vis: Viseme,
    /// Mức đạt tốt nhất trong âm vị, và khung đó.
    pub muc: f32,
    pub khung: usize,
    /// Mức đạt ở khung gần tâm âm vị.
    pub muc_tam: f32,
    /// max |w − bảng viseme| trên 52 kênh ở khung tốt nhất.
    pub lan: f32,
}

/// Đo từng âm vị của `am_vi` trên chuỗi khung. O(khung phủ + âm vị).
pub fn dat_dinh(khung: &[TrongNut], am_vi: &[(AmVi, f32, f32)], fps: f32) -> Vec<DatAmVi> {
    let cuoi = khung.len().saturating_sub(1);
    am_vi.iter().map(|&(a, s, e)| {
        let vis = sang_viseme(a);
        let tam = ((0.5 * (s + e) * fps).round().max(0.0) as usize).min(cuoi);
        let (a, b) = cua_so(s, e, fps, khung.len());
        let (mut muc, mut kh) = (muc_dat(&khung[a], vis), a);
        for (f, w) in khung.iter().enumerate().take(b + 1).skip(a + 1) {
            let m = muc_dat(w, vis);
            if m > muc {
                (muc, kh) = (m, f);
            }
        }
        let bang = crate::viseme::trong_nut_viseme(vis);
        let lan = khung[kh].iter().zip(bang).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
        DatAmVi { vis, muc, khung: kh, muc_tam: muc_dat(&khung[tam], vis), lan }
    }).collect()
}

/// max |Δw|·fps (trọng số/giây) và max |Δ²w|·fps² (gia tốc, /s²) trên mọi kênh, mọi khung.
pub fn dao_ham_max(khung: &[TrongNut], fps: f32) -> (f32, f32) {
    let v = khung.windows(2).flat_map(|a| a[0].iter().zip(&a[1]).map(|(x, y)| (y - x).abs())).fold(0.0, f32::max);
    let g = khung.windows(3)
        .flat_map(|a| (0..52).map(move |c| (a[2][c] - 2.0 * a[1][c] + a[0][c]).abs()))
        .fold(0.0, f32::max);
    (v * fps, g * fps * fps)
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::viseme::trong_nut_viseme;

    #[test]
    fn muc_dat_bang() {
        assert_eq!(muc_dat(&trong_nut_viseme(Viseme::Pp), Viseme::Pp), 1.0);
        assert_eq!(muc_dat(&[0.0; 52], Viseme::Aa), 0.0);
        assert_eq!(muc_dat(&[0.0; 52], Viseme::Sil), 1.0);
        let k = vec![[0.0f32; 52], trong_nut_viseme(Viseme::Aa), [0.0; 52]];
        let d = dat_dinh(&k, &[(AmVi::A, 0.03, 0.05)], 30.0);
        assert_eq!((d[0].muc, d[0].khung, d[0].lan), (1.0, 1, 0.0));
        let (v, _) = dao_ham_max(&k, 30.0);
        assert!((v - 18.0).abs() < 1e-4);
    }
}
