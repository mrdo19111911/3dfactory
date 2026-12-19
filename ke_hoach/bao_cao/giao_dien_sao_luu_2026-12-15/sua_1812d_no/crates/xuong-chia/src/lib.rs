//! Chia nhỏ tam giác thích nghi theo độ lệch pháp tuyến. Hợp đồng: `ke_hoach/bao_cao/chia_nho/GIAO_DIEN.md` mục 1.
mod chon;
mod dat;
mod han;
mod kieu;
mod lap;
pub mod lech;
mod luot;
mod so_do;

pub use kieu::{BangChia, ThamSo};
pub use lap::lap_bang;
pub use so_do::{so_do_tach, SoDoTach};
