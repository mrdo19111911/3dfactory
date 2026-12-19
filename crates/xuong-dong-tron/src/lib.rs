//! Trộn chuyển động: nội suy + đổi fps, trộn N clip đồng bộ pha, chuyển tiếp (trộn chéo, quán tính),
//! xếp lớp cộng + mặt nạ, dòng thời gian (clip, cắt, lặp, tốc độ, ray, nướng). Interface: `xuong_dong_tron::kieu::*`.

pub mod chuyen_tiep;
pub mod dong_thoi_gian;
pub mod gia;
pub mod kieu;
pub mod lop;
pub mod noi_suy;
pub mod tron;
