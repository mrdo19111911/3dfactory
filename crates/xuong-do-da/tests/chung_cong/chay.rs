//! Hàm chạy cổng dùng chung cho các test đo bật/tắt một tuỳ chọn xương phụ (`vung_tron_cong.rs`, `ngon_cong.rs`):
//! nhân vật + xương phụ cấu hình V1 (`them_chuoi`, 174 xương — các tuỳ chọn DA-2.8/DA-2.10 đo trên nền này), LBS,
//! cắt k mặc định, cổng `CauHinhCong::v1()` (nền N v4). DA-5.2 đổi mặc định sang #14 nhưng giữ V1 ở đây để tái lập số cũ.

use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;

/// Chạy cổng `cap` trên `nv` (đã có xương phụ) với bộ tính xương phụ `mac_dinh()`, LBS, `CauHinhCong::v1()`.
pub fn chay_phu(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &super::lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong::v1())
}

/// `nv` + xương phụ cấu hình V1 (`chuoi::them_chuoi`).
pub fn co_phu(nv: &NhanVat) -> NhanVat {
    xuong_phu::chuoi::them_chuoi(nv, &xuong_phu::chuoi::mac_dinh()).unwrap()
}

/// Số ô đạt (không trượt chỉ số nào); `tu_the` = Some(t) → chỉ đếm ô của tư thế `t`.
pub fn so_o_dat(kq: &KetQuaCong, tu_the: Option<&str>) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty() && tu_the.is_none_or(|t| o.tu_the == t)).count()
}
