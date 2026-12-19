//! Hằng bước theo khung của áo (dời nguyên từ `tests/chung_that`): bước cố định, mật độ vải, số khung lắng nghỉ.

/// Bước thời gian một khung (s); trùng `xuong_lo_xo::kieu::DT_CHUAN`.
pub const DT: f32 = 1.0 / 60.0;
/// Mật độ vải (kg/m²) như VAI-3.3.
pub const MAT_DO: f32 = 0.2;
/// Số khung lắng ở dáng nghỉ.
pub const N_LANG_NGHI: usize = 60;
