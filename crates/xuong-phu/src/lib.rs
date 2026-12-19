//! Xương phụ (miền DA): xương xoắn, xương sửa khớp bản lề (khuỷu/gối), khớp cầu (vai/háng), đốt ngón —
//! tự chạy theo xương chính. Interface công khai ở `kieu`; dữ liệu giả ở `gia` (+ `gia_*`).
//! Xoắn, bản lề, khớp cầu, chuỗi + nướng (DA-2.2…DA-2.7) đã chuyển từ `bo_xuong` (vòng 1) và kiểm đạt đợt 3;
//! riêng ngón (`ngon`, DA-2.10) không có bản Python: tuỳ chọn, mặc định tắt.

pub mod ban_le;
pub mod ban_le_tinh;
pub mod can;
pub mod can_lap;
pub mod cau_hinh;
pub mod cau_hinh_15;
pub mod cau_hinh_16;
pub mod cau_hinh_17;
pub mod cau_hinh_18;
pub mod cau_hinh_19;
pub mod cau_hinh_20;
pub mod chuoi;
pub mod co_ngua;
pub mod doi_xung;
pub mod ghi_chu;
pub mod gia;
pub mod gia_khop;
pub mod gia_ong;
pub mod gia_tay;
pub mod gia_toan;
pub mod khop_cau;
pub mod khop_cau_tinh;
pub mod kieu;
pub mod luat;
pub mod ngon;
pub mod ngon_cai;
pub mod trong_so;
pub mod vung_tron;
pub mod xoan;
pub mod xoan_tinh;
