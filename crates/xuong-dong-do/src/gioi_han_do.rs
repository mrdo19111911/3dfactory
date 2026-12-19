//! Đo vượt giới hạn khớp trên cả chuyển động (dùng `xuong_dong::gioi_han::kiem_chuyen_dong`): mỗi (xương, khung) có
//! thành phần (xoắn / gập / dạng) vượt quá bảng hơn `nguong_do` độ. Quaternion không hữu hạn → vượt ∞ (không lọt).

use std::collections::BTreeSet;

use crate::kieu::{kiem_chuyen_dong, BoKhung, ChuyenDong, GioiHanKhop, VuotGioiHan};
use xuong_dong::gioi_han::{kiem_chuyen_dong_voi, TuyChonDo};

/// (số khung có ít nhất một xương vượt quá `nguong_do`, độ vượt lớn nhất trong số đó; không có → 0).
pub fn do_gioi_han(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop], nguong_do: f64) -> (usize, f64) {
    let ds = ds_vuot(k, cd, bang, nguong_do);
    let khung: BTreeSet<usize> = ds.iter().map(|v| v.khung).collect();
    (khung.len(), ds.iter().map(|v| v.do_vuot).fold(0.0, f64::max))
}

/// Danh sách chi tiết (xương, khung, độ) vượt quá `nguong_do`, xếp (khung, xương). `nguong_do` NaN → coi như 0.
pub fn ds_vuot(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop], nguong_do: f64) -> Vec<VuotGioiHan> {
    let n = if nguong_do.is_nan() { 0.0 } else { nguong_do };
    kiem_chuyen_dong(k, cd, bang).into_iter().filter(|v| v.do_vuot > n).collect()
}

/// Như `ds_vuot`, theo tuỳ chọn đo `tc` (DONG-8.1: mặc định = đo bản lề theo hình học nghỉ (duyệt 2026-12-12); `TuyChonDo::CU` = cách cũ).
pub fn ds_vuot_voi(k: &BoKhung, cd: &ChuyenDong, bang: &[GioiHanKhop], nguong_do: f64, tc: TuyChonDo) -> Vec<VuotGioiHan> {
    let n = if nguong_do.is_nan() { 0.0 } else { nguong_do };
    kiem_chuyen_dong_voi(k, cd, bang, tc).into_iter().filter(|v| v.do_vuot > n).collect()
}
