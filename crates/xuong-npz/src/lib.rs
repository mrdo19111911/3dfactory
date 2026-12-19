//! Đọc `.npy` / `.npz` của numpy. Chỉ phụ thuộc `zip`.
//!
//! - [`kieu`]: `MangNd`, `DuLieu`, `LoiNpz`, các hàm tiện ép kiểu; `pub use` lại `HeaderNpy`, `Npz`.
//! - [`npy`]: `doc_npy` — đọc header v1/v2/v3 + dữ liệu.
//! - [`npz`]: `Npz` — mở zip (stored, deflate, zip64), liệt kê và đọc khoá.
//! - [`gia`]: ghi npy/npz trong bộ nhớ (dữ liệu giả cho test, crate khác cũng dùng được).

pub mod gia;
mod giai_ma;
pub mod kieu;
pub mod npy;
pub mod npz;
