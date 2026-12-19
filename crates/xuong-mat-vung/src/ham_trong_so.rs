//! Trọng số theo hàm của từng đỉnh (MAT-5.7). Luật chung theo TÊN nhóm rigify (bảng khối hàm của `arkit.py`,
//! bỏ răng/lưỡi vì hai thứ đó đi cứng theo thành phần):
//! - da: w = min(1, Σ hệ số × trọng số nhóm) trên các nhóm hàm/cằm/môi dưới/má dưới, rồi lấy trung bình với đỉnh
//!   gương (đối xứng trái/phải; đỉnh không có cặp gương giữ nguyên);
//! - da nhân mặt nạ chặn gáy sau tai và gò má trên bản lề (`ham_khop::mat_na`);
//! - trong đĩa quanh hai khoé miệng: nghiệm điều hoà (`ham_khoe`), để độ mở khoé dồn đều qua nhiều vòng cạnh;
//! - răng dưới + lưỡi = 1 (cứng), răng trên = 0, lưới khác (mắt…) = 0.

use crate::ham_kieu::{MatNaHam, RangHam};
use crate::kieu::Vec3;
use crate::ham_rang::trong_so_nhom;
use crate::kieu::VaoVung;
use crate::vung_chung::NenVung;

/// (nhóm, hệ số) của da theo hàm — bảng `HAM` của `cong_thuc` trừ răng và lưỡi.
pub const NHOM_DA_HAM: [(&str, f32); 17] = [
    ("DEF-jaw", 1.0), ("DEF-jaw.L", 1.0), ("DEF-jaw.R", 1.0), ("DEF-jaw.L.001", 1.0), ("DEF-jaw.R.001", 1.0),
    ("DEF-chin", 1.0), ("DEF-chin.001", 1.0), ("DEF-chin.L", 0.8), ("DEF-chin.R", 0.8),
    ("DEF-lip.B.L", 1.0), ("DEF-lip.B.R", 1.0), ("DEF-lip.B.L.001", 1.0), ("DEF-lip.B.R.001", 1.0),
    ("DEF-cheek.B.L", 0.35), ("DEF-cheek.B.R", 0.35), ("DEF-cheek.B.L.001", 0.1), ("DEF-cheek.B.R.001", 0.1),
];

fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Hệ số mặt nạ (0..1) của điểm `p`.
pub fn he_so_mat_na(p: Vec3, m: &MatNaHam) -> f32 {
    em((p.z - m.z_sau) / (m.z_truoc - m.z_sau).max(1e-9)) * em((m.y_tren - p.y) / (m.y_tren - m.y_duoi).max(1e-9))
}

/// Trọng số theo hàm (0..1) của mọi đỉnh; `nen` = lưới da của cùng `vao` (đỉnh da, cặp gương); `mn` = mặt nạ da
/// (None = không nhân).
pub fn trong_so_ham(vao: &VaoVung, nen: &NenVung, rang: &RangHam, mn: Option<&MatNaHam>) -> Vec<f32> {
    let (n, la_da) = (nen.dinh.len(), &nen.la_da);
    let mut w = vec![0.0f32; n];
    for (ten, he_so) in NHOM_DA_HAM {
        trong_so_nhom(vao, ten, n).iter().zip(w.iter_mut()).for_each(|(g, x)| *x += he_so * g);
    }
    for (i, x) in w.iter_mut().enumerate() {
        *x = if la_da[i] { x.clamp(0.0, 1.0) } else { 0.0 };
        if let (Some(m), true) = (mn, *x > 0.0) {
            *x *= he_so_mat_na(nen.dinh[i], m);
        }
    }
    crate::ham_khoe::lam_tron_khoe(vao, nen, &mut w);
    let goc = w.clone();
    for (i, c) in nen.cap.iter().enumerate() {
        if let Some(j) = *c {
            if la_da[i] && la_da[j as usize] {
                w[i] = 0.5 * (goc[i] + goc[j as usize]);
            }
        }
    }
    rang.duoi.iter().chain(&rang.luoi).for_each(|&i| w[i as usize] = 1.0);
    rang.tren.iter().for_each(|&i| w[i as usize] = 0.0);
    w
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn trong_so_dau_gia() {
        let g = crate::ham_gia::dau_gia_ham();
        let vao = g.vao(xuong_mat::kieu::Muc::Phim);
        let rang = crate::ham_rang::phan_rang(&vao);
        let nen = crate::vung_chung::NenVung::moi(&vao).unwrap();
        let w = trong_so_ham(&vao, &nen, &rang, None);
        assert!(w.iter().all(|x| (0.0..=1.0).contains(x)));
        assert!(rang.duoi.iter().chain(&rang.luoi).all(|&i| w[i as usize] == 1.0));
        assert!(rang.tren.iter().all(|&i| w[i as usize] == 0.0));
        assert!((0..w.len()).any(|i| nen.la_da[i] && w[i] == 1.0), "da cằm theo hàm");
        assert!((0..w.len()).filter(|&i| nen.la_da[i] && g.nv.dinh[i].y > 1.6).all(|i| w[i] == 0.0), "nửa trên đứng yên");
    }
}
