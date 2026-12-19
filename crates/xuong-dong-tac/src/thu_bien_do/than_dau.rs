//! Đoạn thử thân và đầu: `_chia`, `_dau`, `_than` của `_dong_thu.py` (chia góc cho chuỗi xương có mặt).

use std::ops::Range;

use super::ban_le::kiem_doan;
use crate::kieu::{q_truc, tuy, xoay_the_gioi, BoKhung, ChuyenDong, LoiDong, TenVrm, LEN, TRAI, V3};

/// Chia góc `goc[i]` (rad) quanh trục thế giới `truc` đều cho các xương có mặt trong `ds` (không có → bỏ qua).
pub fn chia(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, ds: &[TenVrm], truc: V3, goc: &[f64]) -> Result<(), LoiDong> {
    kiem_doan(cd, &sl, goc)?;
    let co: Vec<usize> = ds.iter().filter_map(|t| tuy(k, *t)).collect();
    for &b in &co {
        for (i, f) in sl.clone().enumerate() {
            xoay_the_gioi(k, cd, f, b, q_truc(truc, goc[i] / co.len() as f64));
        }
    }
    Ok(())
}

/// Cúi (dương) / ngửa đầu ±40° (chia cổ + đầu).
pub fn dau(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    let g: Vec<f64> = p.iter().map(|x| x * 40f64.to_radians()).collect();
    chia(k, cd, sl, &[TenVrm::Neck, TenVrm::Head], TRAI, &g)?;
    Ok(p.iter().map(|x| x * 40.0).collect())
}

/// Vặn thân ±40° (chia spine, chest, upperChest).
pub fn than(k: &BoKhung, cd: &mut ChuyenDong, sl: Range<usize>, p: &[f64]) -> Result<Vec<f64>, LoiDong> {
    let g: Vec<f64> = p.iter().map(|x| x * 40f64.to_radians()).collect();
    chia(k, cd, sl, &[TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest], LEN, &g)?;
    Ok(p.iter().map(|x| x * 40.0).collect())
}
