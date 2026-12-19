//! Bộ xuất "vrm" (VRMC_vrm 1.0 + VRMC_springBone 1.0) — 07 mục XUAT-3.x.
//! Interface công khai: `kieu` (re-export kiểu VRM của `xuong_xuat::kieu` + kiểu riêng); dữ liệu giả: `gia`.
//! Mỗi module dựng một phần JSON của phần mở rộng; `tu_the_t` dựng lại bind chữ T; `bo_vrm` ráp, impl `BoXuat`.

pub mod bieu_cam;
pub mod bieu_cam_arkit;
pub mod bo_vrm;
pub mod cat_xuong;
pub mod gia;
pub mod humanoid;
pub mod kieu;
pub mod lo_xo;
pub mod meta;
pub mod nhin;
pub(crate) mod so_json;
pub mod tu_the_t;
