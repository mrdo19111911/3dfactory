//! Interface công khai của crate: kết quả so ảnh, ngưỡng, lỗi.

use std::fmt;
use xuong_kieu::vat_lieu::AnhRgba8;

/// Kết quả so hai ảnh cùng cỡ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoAnh {
    /// Tỉ lệ (0..1) số điểm có ít nhất một kênh RGBA lệch quá ngưỡng `kenh`.
    pub ti_le_lech: f64,
    /// PSNR trên ba kênh RGB (dB); hai ảnh giống hệt → `f64::INFINITY`.
    pub psnr_db: f64,
    /// Số điểm lệch quá ngưỡng.
    pub so_diem_lech: u64,
    /// Độ lệch lớn nhất của một kênh RGBA bất kỳ (0..255).
    pub lech_lon_nhat: u8,
}

/// Ngưỡng chấp nhận khi so ảnh chụp với ảnh chuẩn (KIEN_TRUC §5 dòng 8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NguongAnh {
    /// Kênh lệch > `kenh`/255 mới tính là điểm lệch. Mặc định 8.
    pub kenh: u8,
    /// Tỉ lệ điểm lệch tối đa (0..1). Mặc định 0,005 (0,5 %).
    pub ti_le_toi_da: f64,
    /// PSNR tối thiểu (dB). Mặc định 35.
    pub psnr_toi_thieu: f64,
}

impl Default for NguongAnh {
    fn default() -> Self {
        NguongAnh { kenh: 8, ti_le_toi_da: 0.005, psnr_toi_thieu: 35.0 }
    }
}

impl NguongAnh {
    /// Đạt khi tỉ lệ lệch ≤ ngưỡng và PSNR ≥ ngưỡng. `so` phải được đo với cùng `self.kenh`.
    pub fn dat(&self, so: &SoAnh) -> bool {
        so.ti_le_lech <= self.ti_le_toi_da && so.psnr_db >= self.psnr_toi_thieu
    }
}

/// Định dạng tệp ảnh nhận ra từ đuôi (xem `tep::dinh_dang`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DinhDang {
    Png,
    Bmp,
    Ppm,
}

/// Lỗi của crate ảnh.
#[derive(Clone, Debug, PartialEq)]
pub enum LoiAnh {
    /// Hai ảnh khác cỡ (rộng, cao).
    KhacCo { a: (u32, u32), b: (u32, u32) },
    /// Ảnh vi phạm bất biến `dl.len() == rong·cao·4`.
    SaiBatBien { rong: u32, cao: u32, dai: usize },
    /// Dữ liệu tệp hỏng, cắt cụt hoặc định dạng không hỗ trợ.
    Hong(String),
    /// Lỗi của bộ mã hoá/giải mã PNG.
    Png(String),
    /// Đuôi tệp không phải png/bmp/ppm.
    DuoiLa(String),
    /// Lỗi đọc/ghi tệp.
    Tep(String),
}

impl fmt::Display for LoiAnh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiAnh::KhacCo { a, b } => {
                write!(f, "hai ảnh khác cỡ: {}×{} và {}×{}", a.0, a.1, b.0, b.1)
            }
            LoiAnh::SaiBatBien { rong, cao, dai } => write!(
                f,
                "ảnh {rong}×{cao} cần {} byte nhưng có {dai} byte",
                *rong as u64 * *cao as u64 * 4
            ),
            LoiAnh::Hong(s) => write!(f, "tệp ảnh hỏng: {s}"),
            LoiAnh::Png(s) => write!(f, "lỗi PNG: {s}"),
            LoiAnh::DuoiLa(s) => write!(f, "đuôi tệp không hỗ trợ (cần png/bmp/ppm): {s}"),
            LoiAnh::Tep(s) => write!(f, "lỗi tệp: {s}"),
        }
    }
}

impl std::error::Error for LoiAnh {}

/// Kiểm bất biến của ảnh trước khi ghi/so.
pub fn kiem_bat_bien(a: &AnhRgba8) -> Result<(), LoiAnh> {
    let can = a.rong as u64 * a.cao as u64 * 4;
    if a.dl.len() as u64 != can {
        return Err(LoiAnh::SaiBatBien { rong: a.rong, cao: a.cao, dai: a.dl.len() });
    }
    Ok(())
}
