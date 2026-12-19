//! Kiểu của xuất dòng lệnh (GD-9.1/9.2): dạng xuất, nguồn, lỗi có kiểu, yêu cầu/kết quả. Logic ở `xuat_cli.rs`.
use std::fmt;
use std::path::PathBuf;
use xuong_kieu::kieu::{ChuyenDong, NhanVat};

/// Chờ tối đa bấy nhiêu giây cho thợ nền tính xong mọi tầng.
pub const HAN_TINH_GIAY: u64 = 120;

/// Dạng xuất của dòng lệnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DangCli {
    Glb,
    Vrm,
    Web,
}

impl DangCli {
    pub fn tu_chu(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "glb" => Some(Self::Glb),
            "vrm" => Some(Self::Vrm),
            "web" => Some(Self::Web),
            _ => None,
        }
    }

    /// Tên bộ xuất trong `KhoBoXuat`.
    pub fn ten(self) -> &'static str {
        match self {
            Self::Glb => "glb",
            Self::Vrm => "vrm",
            Self::Web => "web",
        }
    }
}

/// Nguồn nhân vật.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NguonCli {
    /// Người giả (tầng giả).
    Gia,
    /// Tệp npz newcharmorph (NGUON).
    Tep(PathBuf),
}

/// Lỗi có kiểu của xuất dòng lệnh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoiXuatCli {
    /// Đối số sai / đầu vào không hiểu được.
    DauVaoSai(String),
    /// Tệp vào không có.
    KhongThay(String),
    /// Tệp đích đã có (không ghi đè).
    DaCoTep(PathBuf),
    /// Không nạp được nguồn hoặc dự án.
    Nap(String),
    /// Tầng tính lỗi / quá giờ / không có nhân vật.
    Tinh(String),
    /// Bộ xuất báo lỗi.
    Xuat(String),
    /// Không ghi được tệp.
    Ghi(String),
}

impl fmt::Display for LoiXuatCli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DauVaoSai(s) => write!(f, "đầu vào sai: {s}"),
            Self::KhongThay(s) => write!(f, "không thấy: {s}"),
            Self::DaCoTep(p) => write!(f, "tệp đã có, không ghi đè: {}", p.display()),
            Self::Nap(s) => write!(f, "không nạp được: {s}"),
            Self::Tinh(s) => write!(f, "tính lỗi: {s}"),
            Self::Xuat(s) => write!(f, "xuất lỗi: {s}"),
            Self::Ghi(s) => write!(f, "ghi lỗi: {s}"),
        }
    }
}

impl std::error::Error for LoiXuatCli {}

/// Người đã dựng xong (nhân vật + chuyển động clip đang chọn nếu có).
#[derive(Clone, Debug)]
pub struct NguoiDung {
    pub nhan_vat: NhanVat,
    pub chuyen_dong: Option<ChuyenDong>,
    /// Mô tả nguồn ("giả: …" hoặc "NGUON: <tệp>").
    pub nguon: String,
}

/// Một lần xuất từ dòng lệnh.
#[derive(Clone, Debug)]
pub struct YeuCauXuat {
    pub dang: DangCli,
    /// "gia" (không tệp) | tệp `.npz` (nguồn, dự án mặc định) | tệp dự án `.xuong.json`.
    pub vao: String,
    pub ra: PathBuf,
    /// Nguồn npz cho tệp dự án (cờ `--nguon`).
    pub nguon: Option<PathBuf>,
    /// Cho phép nguồn giả khi không có nguồn thật (cờ `--gia`).
    pub gia: bool,
    /// Ghi đè clip của dự án (cờ `--clip`).
    pub clip: Option<String>,
    /// Số xương mỗi đỉnh (cờ `--k`; 0 = mặc định của dạng).
    pub k: u8,
}

/// Kết quả một lần xuất.
#[derive(Clone, Debug)]
pub struct KetQuaXuatCli {
    pub ra: PathBuf,
    pub so_byte: usize,
    pub dang: DangCli,
    pub nguon: String,
    pub canh_bao: Vec<String>,
}
