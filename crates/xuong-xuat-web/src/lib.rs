//! Bộ xuất "web" (07 — XUAT-5.x): bản GLB rút gọn cho trình duyệt — nướng xương mặt thành nút gạt
//! (`nuong_mat`), gỡ xương mặt (`go_xuong_mat`), cắt K = 4/8 xương mỗi đỉnh, rút bớt khoá hoạt ảnh
//! (`rut_khoa`), thu nhỏ ảnh (`anh_nho`); `bo_web` ráp thành `BoXuatWeb` (trait `xuong_xuat::kieu::BoXuat`).
//! Interface riêng của crate: `kieu`; dữ liệu giả (đầu 2 xương thân + 6 xương mặt, 3 biểu cảm): `gia`.

pub mod anh_nho;
pub mod bo_web;
pub mod do_luoi;
pub mod gia;
pub mod go_xuong_mat;
pub mod kieu;
pub mod nuong_mat;
pub mod rut_khoa;
pub mod rut_luoi;
