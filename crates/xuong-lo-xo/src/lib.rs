//! Lò xo xương (spring bone) theo VRMC_springBone 1.0 (công thức three-vrm), thuần toán, dt cố định.
//! Interface công khai ở `kieu`; dữ liệu giả ở `gia`. Hệ glTF (mét, y lên, mặt +z).

pub mod buoc;
pub mod buoc_loc;
pub mod do_dai;
pub mod dong_ho;
pub mod gia;
mod hinh_hoc;
mod phu_cau;
mod simd2;
pub mod kieu;
mod leo_cau;
mod loc_gan;
mod tim_ngoai;
pub mod va_cham_dac_ta;
pub mod va_cham_doan;
mod va_cham_gan;
pub mod va_cham_khop;
pub mod verlet;
pub mod xoay;
