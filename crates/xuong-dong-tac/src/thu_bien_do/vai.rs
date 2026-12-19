//! Đoạn thử khớp cầu vai và háng: `goc_dang_nghi`, `_gio_tay`, `_hang` của `_dong_thu.py` (md5 4e5f12b8…).

use std::ops::Range;

use super::ban_le::{doc, kiem_doan};
use crate::kieu::{
    bat, dat_canh_tay, dau_ben, q_truc, theo_ben, truc_gap, xoay_the_gioi, Ben, BoKhung, ChuyenDong, LoiDong, TenVrm,
    TRUOC,
};

/// Góc dạng của cánh tay lúc nghỉ (độ): 0 = buông thẳng, 90 = ngang (dáng T).
pub fn goc_dang_nghi(k: &BoKhung, ben: Ben) -> Result<f64, LoiDong> {
    let d = doc(k, ben, TenVrm::LeftUpperArm, TenVrm::LeftLowerArm)?;
    Ok((dau_ben(ben) * d.x).atan2(-d.y).to_degrees())
}

/// Giơ tay sang ngang lên tới 150° (tính từ buông thẳng; xương đòn nhận phần vượt ngưỡng qua `dat_canh_tay`).
pub fn gio_tay(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    kiem_doan(cd, &sl, p)?;
    for ben in [Ben::Trai, Ben::Phai] {
        let g0 = goc_dang_nghi(k, ben)?;
        for (i, f) in sl.clone().enumerate() {
            dat_canh_tay(k, cd, f, ben, q_truc(dau_ben(ben) * TRUOC, p[i] * (150.0 - g0).to_radians()))?;
        }
    }
    let g0 = goc_dang_nghi(k, Ben::Trai)?;
    Ok(p.iter().map(|x| g0 + x * (150.0 - g0)).collect())
}

/// Gập háng (đùi ra trước) tới 100°.
pub fn hang(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    kiem_doan(cd, &sl, p)?;
    for ben in [Ben::Trai, Ben::Phai] {
        let truc = truc_gap(doc(k, ben, TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg)?, TRUOC)?;
        let u = bat(k, theo_ben(ben, TenVrm::LeftUpperLeg))?;
        for (i, f) in sl.clone().enumerate() {
            xoay_the_gioi(k, cd, f, u, q_truc(truc, p[i] * 100f64.to_radians()));
        }
    }
    Ok(p.iter().map(|x| x * 100.0).collect())
}
