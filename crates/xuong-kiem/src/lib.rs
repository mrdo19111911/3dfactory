//! `xuong-kiem`: MỘT lệnh chạy mọi cổng đạt/trượt của mọi miền và in bảng (`kiem/cong/<mien>.toml`),
//! chụp + so ảnh với ảnh chuẩn, đo hiệu năng, kiểm cỡ file/hàm, báo đáp án cũ, biên bản kiểm.
//! So mảng/golden: dùng `xuong_vang` (không định nghĩa lại ở đây).
//!
//! - [`kieu`]: interface (Cong, KetQuaCong, BaiDo, LoiCo, BienBan, LoiKiem…). [`doc_toml`]: TOML → kiểu.
//! - [`gia`]: dữ liệu giả. [`cong`] + [`bang`]: KIEM-1.9. [`co_file`]: KIEM-1.8. [`do_hn`]: KIEM-1.7.
//! - [`chup`]: KIEM-1.6. [`dap_an`]: KIEM-1.4. [`bien_ban`] + [`doi_chieu`] + [`lenh`]: KIEM-1.10.

pub mod bang;
pub mod bien_ban;
pub mod chup;
pub mod co_file;
pub mod cong;
pub mod dap_an;
pub mod do_hn;
pub mod doi_chieu;
pub mod doc_toml;
pub mod gia;
pub mod kieu;
pub mod kieu_phu;
pub mod lenh;
pub mod lenh_bb;
pub mod sha256;
