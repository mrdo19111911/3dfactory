//! Kiểu công khai: báo cáo chép xương và lỗi.

use std::fmt;

/// Báo cáo một lần chép (app tự ghi nhật ký từ đây).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BaoCaoChuyen {
    /// Số đỉnh của lưới mới.
    pub so_dinh: usize,
    /// Khoảng cách (mm) từ đỉnh mới tới điểm bám trên bề mặt cũ ở tư thế nghỉ: phân vị 99 và lớn nhất.
    pub lech_p99_mm: f32,
    pub lech_max_mm: f32,
    /// Số đỉnh không có tam giác cũ cùng phía trong `BAN_KINH_TIM`, phải bám điểm gần nhất bất kỳ.
    pub so_dinh_xa: usize,
    /// Thời gian chạy (ms).
    pub ms: f32,
}

/// Lỗi chép xương: đầu vào không đủ để chép.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiChuyen {
    /// Nhân vật cũ không có xương nào.
    CuKhongXuong,
    /// Nhân vật cũ có xương nhưng không có bảng gắn da.
    CuKhongDa,
    /// Nhân vật cũ không có tam giác nào (không có bề mặt để bám).
    CuKhongMat,
    /// Lưới mới không có đỉnh.
    MoiRong,
    /// Đầu vào hoặc kết quả sai bất biến của `NhanVat::kiem` (kèm mô tả).
    SaiKieu(String),
}

impl fmt::Display for LoiChuyen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiChuyen::CuKhongXuong => write!(f, "nhân vật gốc không có xương để chép"),
            LoiChuyen::CuKhongDa => write!(f, "nhân vật gốc không có bảng gắn da để chép"),
            LoiChuyen::CuKhongMat => write!(f, "nhân vật gốc không có tam giác nào"),
            LoiChuyen::MoiRong => write!(f, "lưới mới không có đỉnh nào"),
            LoiChuyen::SaiKieu(s) => write!(f, "dữ liệu sai: {s}"),
        }
    }
}

impl std::error::Error for LoiChuyen {}
