//! Hình sửa theo tư thế (miền DA, DA-4.1/4.2): mỗi khớp lái một nhóm hình (morph) theo GÓC LẮC của khớp
//! (bỏ phần vặn), nội suy RBF Gauss giữa các tư thế mẫu (trọng số áp kẹp [0, 1], chuẩn hoá tổng = 1 kể cả tâm nghỉ,
//! mờ dần ngoài miền mẫu); hình đích chọn theo luật chung bằng thước cổng, qua cổng "không làm xấu" (mọi chỉ số mọi ô
//! không tệ hơn tắt quá 5 %), có kiểm chéo ở góc xen giữa (`giua`). Interface: `kieu.rs`; dữ liệu giả: `gia.rs`.
//! MẶC ĐỊNH TẮT: không crate nào khác gọi crate này.

pub mod ap;
pub mod cham;
pub mod dich;
pub mod gia;
pub mod giua;
pub mod ke;
pub mod guong;
pub mod kich;
pub mod kieu;
pub mod nep;
pub mod nuong;
pub mod phong;
pub mod rbf;
pub mod sinh;
mod thu;
pub mod ung_vien;
pub mod va_cham;

pub use ap::GanHinhSua;
pub use kieu::*;
