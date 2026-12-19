//! Lõi của `xuong`: một app gom nhiều máy 3D dòng lệnh thành MỘT sản phẩm, theo hướng plugin.
//!
//! Mọi thứ làm được việc đều là một [`Plugin`]: mỗi plugin có vài LỆNH, mỗi lệnh nhận file vào (`vao`), tham số chữ
//! (`tham_so`) và trả file ra (`ra`) cùng một đoạn văn bản. Các phần khác của app chỉ nói chuyện qua các kiểu ở đây:
//!
//! - `xuong-tien-trinh`: biến một file `plugin.toml` thành một [`Plugin`] chạy chương trình ngoài (Sculta, Python…).
//! - `xuong-luong`: đọc file luồng (`Luong`) và chạy các bước theo thứ tự phụ thuộc, qua [`KhoPlugin`].
//! - `xuong-cli`: lệnh `xuong` cho người dùng.
//!
//! Dữ liệu giả để thử độc lập: [`gia::PluginGia`].

pub mod gia;
pub mod kieu;
pub mod luong;
pub mod plugin;

pub use kieu::{Cong, KetQua, Loi, MoTaLenh, YeuCau};
pub use luong::{Buoc, Luong};
pub use plugin::{KhoPlugin, Plugin};
