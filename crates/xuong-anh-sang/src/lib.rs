//! Crate ánh sáng thuần CPU (B0): `Den`, đóng gói uniform, gói đèn, đoạn WGSL của đèn.
pub mod den;
pub mod goi;

pub use den::*;

/// Khối kiểu đèn của shader (`DenGpu`, `AnhSang`, binding 1).
pub const WGSL_KIEU: &str = include_str!("den_kieu.wgsl");
/// Khối hàm đèn (`anh_troi`, `so_den`, `tia_den`, `khuech_tan`).
pub const WGSL_HAM: &str = include_str!("den_ham.wgsl");
/// Hàm `den_toc` của shader tóc.
pub const WGSL_TOC: &str = include_str!("den_toc.wgsl");
