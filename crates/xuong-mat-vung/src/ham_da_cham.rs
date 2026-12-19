//! Hình sửa tiếp xúc da–răng trên khi hàm trượt NGANG (MAT-5.7, `ham_xuyen_that` jawLeft/Right). Da lót má cạnh
//! răng nanh/răng hàm trên (trọng số hàm ~0,45) bị kéo theo hàm trượt ngang vào mặt ngoài răng trên. Luật chung:
//! dùng luật trọng số `ham_nhap::da_gan_rang_tren` (da gần răng trên hơn răng dưới, cách < `R_DA_RANG` → trọng số
//! ×em(d / R), trung bình gương) NHƯNG chỉ cho phần TRƯỢT: hình sửa δ_i(w) = −(w_i − w'_i)·(f_w(p_i) − p_i), f_w =
//! biến đổi cứng của xương `ham` ở núm trượt ngang (xoay quanh bản lề + hạ tách B). jawOpen không đổi (giãn, khe
//! mouthClose giữ nguyên). Ghép tuyến tính qua các mốc `MOC_DA` (`ham_luoi_cham::ghep`).

use crate::ham_kieu::{HinhHam, ThamSoHam};
use crate::ham_luoi_cham::ghep;
use crate::kieu::{NutArkit, Vec3};
use crate::vung_chung::NenVung;
use xuong_mat::kieu::{HinhSua, Quat};

fn em(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Các hình sửa da của jawLeft/jawRight. `truc` = đầu xương `ham` (bản lề) trên lưới nghỉ.
pub fn sua_da(nen: &NenVung, h: &HinhHam, ts: &ThamSoHam, truc: Vec3) -> Vec<HinhSua> {
    let mut w2 = h.w.clone();
    crate::ham_nhap::da_gan_rang_tren(nen, &h.rang, &mut w2);
    let giam: Vec<(usize, f32)> = h.w.iter().zip(&w2).enumerate().filter(|(_, (a, b))| *a - *b > 1e-6).map(|(i, (a, b))| (i, a - b)).collect();
    if giam.is_empty() {
        return Vec::new();
    }
    let moc = [ts.ha_tach_den.clamp(0.01, 0.5), 0.5, 1.0];
    let mut ra = Vec::new();
    for (nut, dau) in [(NutArkit::JawLeft, 1.0f32), (NutArkit::JawRight, -1.0)] {
        let d: Vec<Vec<Vec3>> = moc
            .iter()
            .map(|&w| {
                let (q, t) = (Quat::from_rotation_y(dau * ts.goc_ngang * w), Vec3::Y * ts.ha_tach * em(w / ts.ha_tach_den.max(1e-6)));
                let mut v = vec![Vec3::ZERO; nen.dinh.len()];
                for &(i, g) in &giam {
                    let p = nen.dinh[i];
                    v[i] = -(truc + q * (p - truc) - t - p) * g;
                }
                v
            })
            .collect();
        ra.extend(ghep(nut, &moc, &d).into_iter().map(|mut s| {
            s.ten = s.ten.replace("luoi_cham", "da_cham");
            s
        }));
    }
    ra
}
