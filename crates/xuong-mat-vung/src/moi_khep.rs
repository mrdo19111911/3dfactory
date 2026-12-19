//! Khép hai môi (MAT-5.6) dùng chung cho Press, Shrug và Close:
//! - MouthPress: trường ép (`moi_truong`) + phần bên đó (`ben_khep`) của trường khép khe sẵn có (`go_cai_khep`).
//! - MouthShrug: trường dời + giữ mép (`moi_mep`): hai môi dời cùng nhau ở chỗ chạm, lan điều hoà ra quanh
//!   (`moi_lan`).

use crate::kieu::{LoiMat, Vec3};
use crate::moi_kieu::{em, HinhMoi};
use crate::moi_lan::lan_dieu_hoa;
use crate::moi_mep::khep_mep;
use crate::moi_truong::kiem_hinh;

pub use crate::moi_dong::{sua_dong, truong_ham, truong_ham_that};

/// Bán kính lan của giữ mép = phần này × `dong_lan`.
pub const LAN_EP: f32 = 0.4;

/// Phần khép của Press trái theo u (phải: đổi dấu u): 0 khi u ≤ −0,1, 1 khi u ≥ 0,1; trái + phải = 1 đúng, nên
/// Press L + R khép đúng một lần.
pub fn ben_khep(u: f32) -> f32 {
    em((u + 0.1) / 0.2)
}

/// Kiểm độ dài trường `d0` theo số đỉnh.
fn kiem_dai(dinh: &[Vec3], d0: &[Vec3], vat: &str) -> Result<(), LoiMat> {
    if d0.len() != dinh.len() {
        return Err(LoiMat::KichThuoc { vat: vat.into(), can: dinh.len(), co: d0.len() });
    }
    Ok(())
}

/// Phần khép của một bên (`dau` = +1 trái, −1 phải): `ben_khep(dau·u)` × trường khép `h.khep`.
pub fn khep_ben(h: &HinhMoi, dau: f32) -> Vec<Vec3> {
    h.khep.iter().zip(&h.u).map(|(k, &u)| *k * ben_khep(dau.signum() * u)).collect()
}

/// MouthPress một bên (`dau` = +1 trái, −1 phải): trường ép `d0` + phần khép bên đó. Lỗi khi độ dài lệch.
pub fn ep_khep(h: &HinhMoi, dinh: &[Vec3], d0: &[Vec3], dau: f32) -> Result<Vec<Vec3>, LoiMat> {
    kiem_hinh(h, dinh)?;
    kiem_dai(dinh, d0, "trường ép")?;
    if h.khep.len() != dinh.len() {
        return Err(LoiMat::KichThuoc { vat: "trường khép".into(), can: dinh.len(), co: h.khep.len() });
    }
    Ok(d0.iter().zip(khep_ben(h, dau)).map(|(a, b)| *a + b).collect())
}

/// Giữ mép: trường `d0` (vd Shrug) + sửa để mỗi đỉnh mép giữ đúng độ lệch tới mặt môi kia như ở lưới nghỉ.
pub fn giu_mep(h: &HinhMoi, dinh: &[Vec3], d0: &[Vec3]) -> Result<Vec<Vec3>, LoiMat> {
    kiem_hinh(h, dinh)?;
    kiem_dai(dinh, d0, "trường giữ mép")?;
    if h.mep.dinh.is_empty() {
        return Ok(d0.to_vec());
    }
    let p: Vec<Vec3> = dinh.iter().zip(d0).map(|(a, b)| *a + *b).collect();
    let bien: Vec<(u32, Vec3)> = h.mep.dinh.iter().copied().zip(khep_mep(&h.mep, dinh, &p, 0.5)?).collect();
    let lan = lan_dieu_hoa(h, dinh, &bien, h.ts.dong_lan * LAN_EP)?;
    Ok(d0.iter().zip(&lan).map(|(a, b)| *a + *b).collect())
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia_moi::moi_gia;
    use crate::moi_dung::dung_hinh_moi;
    use crate::moi_do::{khe_cot, vung_do};
    use crate::moi_kieu::ThamSoMoi;

    #[test]
    fn khep_lai_sau_khi_ha_gia() {
        let g = moi_gia();
        let ts = ThamSoMoi::default();
        let h = dung_hinh_moi(&g.dinh, &g.tam, &g.moc, &ts).unwrap();
        // "Hàm" giả: mọi đỉnh môi dưới (nhãn dưới, dưới đường miệng) tụt 10 mm, giảm dần xuống cằm không cần.
        let ham: Vec<Vec3> = (0..g.dinh.len()).map(|i| if !h.tren[i] && h.s[i] < 0.002 { -Vec3::Y * 0.01 } else { Vec3::ZERO }).collect();
        let d = sua_dong(&h, &g.dinh, &ham).unwrap();
        let sau: Vec<Vec3> = (0..g.dinh.len()).map(|i| g.dinh[i] + ham[i] + d[i]).collect();
        let vd = vung_do(&h, &g.tam, 0.75);
        let ha: Vec<Vec3> = g.dinh.iter().zip(&ham).map(|(a, b)| *a + *b).collect();
        assert!(khe_cot(&ha, &h, &vd, -0.7, 0.7, 14) > 0.009);
        let k = khe_cot(&sau, &h, &vd, -0.7, 0.7, 50);
        assert!(k < 5e-4, "khe sau khép {k}");
        assert!(sua_dong(&h, &g.dinh, &ham[1..]).is_err());
        assert!(ep_khep(&h, &g.dinh, &ham[1..], 1.0).is_err());
        assert!(ep_khep(&h, &g.dinh[1..], &ham[1..], 1.0).is_err());
    }
}
