//! Nhập chuyển động: đọc/ghi BVH, BVH → ChuyenDong, bảng tên xương (Mixamo, CMU, Rigify DEF-, VRoid) → VRM,
//! gán sang khung VRM theo hướng đoạn thế giới, hậu xử lý (bám sàn + kẹp giới hạn). Interface: `xuong_dong_nhap::kieu::*`.

pub mod bvh_doc;
pub mod bvh_ghi;
pub mod bvh_sang_cd;
pub mod gan_vrm;
pub mod gia;
pub mod kieu;
pub mod sau_nhap;
pub mod ten_xuong;
