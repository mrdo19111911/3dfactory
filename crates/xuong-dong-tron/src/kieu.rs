//! Cửa vào DUY NHẤT của `xuong-dong-tron`: `use xuong_dong_tron::kieu::*;` (gồm cả `xuong_dong::kieu::*`).
//! Mặt nạ xương `mat_na`: dài = số xương, giá trị 0..1. Thời gian tính bằng GIÂY.

use serde::{Deserialize, Serialize};

pub use xuong_dong::kieu::*;

/// Kiểu chuyển tiếp giữa hai clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KieuChuyenTiep {
    /// Trộn chéo trọng số mượt trong `dai_giay`.
    TronCheo,
    /// Quán tính (inertialization): phát b ngay, độ lệch a−b tắt dần trong `dai_giay`.
    QuanTinh,
}

/// Một đoạn clip trên ray: lấy [vao, ra] (giây trong clip `nguon`), đặt từ `bat_dau` (giây trên dòng thời gian),
/// tốc độ `toc_do`, lặp `so_lap` lần, trộn vào/ra (giây).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DoanClip {
    pub nguon: usize,
    pub vao: f64,
    pub ra: f64,
    pub bat_dau: f64,
    pub toc_do: f64,
    pub so_lap: u32,
    pub tron_vao: f64,
    pub tron_ra: f64,
}

/// Một ray: các đoạn (không chồng nhau, theo `bat_dau`), mặt nạ xương, `cong` = lớp cộng (additive) hay đè.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ray {
    pub doan: Vec<DoanClip>,
    pub mat_na: Vec<f64>,
    pub cong: bool,
}

/// Dòng thời gian: kho clip + các ray (ray sau đè/cộng lên ray trước). Lưu JSON bằng
/// `luu_json`/`doc_json` (ChuyenDong của lõi chưa có serde nên ghi tay qua serde_json::Value).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DongThoiGian {
    pub clip: Vec<ChuyenDong>,
    pub ray: Vec<Ray>,
}

pub use crate::chuyen_tiep::chuyen_tiep;
pub use crate::lop::{cong_lop, mat_na_nhom};
pub use crate::noi_suy::{doi_fps, lay_mau, nlerp_ban_cau, slerp_ban_cau, thoi_luong};
pub use crate::tron::tron;
