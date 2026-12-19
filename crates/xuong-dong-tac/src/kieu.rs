//! Cửa vào DUY NHẤT của `xuong-dong-tac`: `use xuong_dong_tac::kieu::*;` (gồm `xuong_dong_ik::kieu::*`, tức cả
//! `xuong_dong::kieu::*`). Mỗi động tác: một kiểu đơn vị cài `BoSinhDongTac` + một hàm sinh trực tiếp.

use std::ops::Range;

pub use xuong_dong_ik::kieu::*;

/// Đi bộ có đáp gót (port `_dong_di.py`).
#[derive(Clone, Copy, Debug, Default)]
pub struct DiBo;
/// Thở (port `dong_tac.tho`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Tho;
/// Thử biên độ khớp (port `_dong_thu.py` bản mới nhất).
#[derive(Clone, Copy, Debug, Default)]
pub struct ThuBienDo;
/// Đứng nghỉ dồn trọng một chân (contrapposto).
#[derive(Clone, Copy, Debug, Default)]
pub struct DungNghi;
/// Chạy có pha bay.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chay;
/// Đứng → ngồi ghế cao h → giữ → đứng lên.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ngoi;
/// Quay tại chỗ bằng bước chân.
#[derive(Clone, Copy, Debug, Default)]
pub struct QuayNguoi;

/// Tham số đi bộ (mặc định như Python `di_bo`; `goi_tru = false` = y bản Python).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoDiBo {
    pub toc_do: f64,
    pub sai_buoc: f64,
    pub fps: f64,
    pub tai_cho: bool,
    pub goi_tru: bool,
}

impl Default for ThamSoDiBo {
    fn default() -> Self {
        ThamSoDiBo { toc_do: 1.2, sai_buoc: 0.65, fps: 30.0, tai_cho: true, goi_tru: false }
    }
}

/// Một đoạn của bài thử biên độ (meta `doan` của Python): tên, khung đầu, khung cuối (tính cả), khớp, góc tối đa (độ).
#[derive(Clone, Debug, PartialEq)]
pub struct DoanThu {
    pub ten: &'static str,
    pub khung_dau: usize,
    pub khung_cuoi: usize,
    pub khop: TenVrm,
    pub goc_max: f64,
}

/// Hàm đặt một đoạn thử biên độ trên khoảng khung `sl` với tiến độ `p[i]` ∈ [−1, 1]; trả góc (độ) mỗi khung.
pub type HamDoan = fn(&BoKhung, &mut ChuyenDong, Range<usize>, &[f64]) -> Result<Vec<f64>, LoiDong>;

pub use crate::chay::chay;
pub use crate::dang_ky::danh_sach;
pub use crate::di_bo::di_bo;
pub use crate::dung_nghi::dung_nghi;
pub use crate::ngoi::ngoi;
pub use crate::quay_nguoi::quay_nguoi;
pub use crate::tho::tho;
pub use crate::thu_bien_do::thu_bien_do;
