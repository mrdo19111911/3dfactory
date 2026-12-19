//! Ảnh PNG/BMP/PPM đọc–ghi, so hai ảnh, mipmap CPU.
//! Dùng chung cho XEM (kho ảnh, mipmap), XUAT (nhúng PNG vào GLB, thu nhỏ ảnh), KIEM (so ảnh chụp với ảnh chuẩn).
//! Kiểu ảnh là `xuong_kieu::vat_lieu::AnhRgba8` / `Anh`; crate này không định nghĩa lại.

pub mod bmp;
pub mod gia;
pub mod kieu;
pub mod mip;
pub mod png;
pub mod so;
pub mod tep;
