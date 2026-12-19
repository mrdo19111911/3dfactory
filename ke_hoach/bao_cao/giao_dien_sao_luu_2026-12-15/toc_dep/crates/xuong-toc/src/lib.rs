//! Tóc: lưới tóc → chuỗi xương tóc có da, collider đầu/cổ/vai, tham số lò xo VRMC_springBone 1.0.
//! Interface công khai ở `kieu`; dữ liệu giả ở `gia`; hàm ghép ở `dung_toc`. Hệ glTF (mét, y lên, mặt +z).

pub mod ban_kinh_luoi;
pub mod can_dau;
pub mod chan_dau;
pub mod chan_toc;
mod cum_kmeans;
pub mod cum_soi;
mod cum_tach;
pub mod da_toc;
pub mod day_dinh;
mod day_mot;
mod day_nghi;
pub mod day_nhanh;
pub mod day_phan;
pub mod do_can;
pub mod dung_chuoi;
pub mod dung_toc;
mod do_sau_soi;
pub mod gia;
pub mod gia_dai;
pub mod hop_dau;
pub mod hop_dau_than;
pub mod kieu;
pub mod kieu_can;
pub mod mo_phong;
pub mod nguon_toc;
pub mod nhuong_tu_the;
pub mod toc_khung;
mod tuong_tu;
pub mod va_cham_toc;
pub mod vung_than;
pub mod xuat_lo_xo;
