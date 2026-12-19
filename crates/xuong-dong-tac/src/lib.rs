//! Động tác thủ tục của miền DONG, mỗi động tác một module cài trait `BoSinhDongTac`; `dang_ky::danh_sach()`
//! trả đủ 7 bộ sinh. Interface công khai: `xuong_dong_tac::kieu::*`.

pub mod ban_le_that;
pub mod chay;
pub mod dang_ky;
pub mod di_bo;
pub mod dung_nghi;
pub mod gia;
pub mod kieu;
pub mod ngoi;
pub mod quay_nguoi;
pub mod tho;
pub mod thu_bien_do;
