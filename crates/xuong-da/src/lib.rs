//! Gắn da (miền DA): cài trait `xuong_kieu::kieu::GanDa` bằng LBS, DQS và tâm xoay tối ưu (CoR).
//! Interface công khai ở `kieu.rs` (`use xuong_da::kieu::*;`), dữ liệu giả ở `gia.rs`.

mod be_luong;
pub mod cat_k;
pub mod cor;
pub mod cor_nhanh;
pub mod cor_tam;
pub mod dqs;
pub mod gia;
pub mod kieu;
pub mod lbs;
pub mod phap;
pub mod song_song;
