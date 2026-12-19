//! Miền MẶT (MAT): interface chung (`kieu`), bảng 52 núm ARKit, công thức lái ngay, trộn, nướng,
//! bảng preset VRM. Hệ glTF (mét, y lên, mặt +z, Left = +x). Dữ liệu giả: `gia` (đầu cầu), `gia_vung`,
//! `gia_tron` (rig tổng hợp đo tốc độ trộn). Trộn: `tron` (bản tham chiếu), `tron_bo` (bộ trộn MAT-7.1).

pub mod ap;
pub mod bang_arkit;
pub mod bien_do;
pub mod bien_do_combo;
pub mod cong_mat;
pub mod cong_mat_chay;
pub mod cong_mat_do;
pub mod cong_mat_test;
pub mod cong_thuc;
pub mod doi_xung;
pub mod gia;
pub mod gia_tron;
pub mod gia_vung;
pub mod kha_nang;
pub mod kieu;
pub mod nuong;
pub mod nuong_game;
pub mod nut;
pub mod san_do;
pub mod san_mat;
pub mod san_mieng;
pub mod tam;
pub mod tron;
pub mod tron_bo;
pub mod tron_doi;
pub mod vrm_preset;

pub use nuong_game::MatGame;
pub use tron_bo::{BoTron, HeSua};
pub use tron_doi::DoiBien;
