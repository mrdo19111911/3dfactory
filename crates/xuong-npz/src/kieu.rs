//! Interface công khai: mảng n chiều đọc từ npy, dữ liệu theo dtype, lỗi.
//!
//! dtype được đọc (byte order `<`, `|` hoặc `=`; `>` chỉ nhận khi phần tử 1 byte):
//! - `b1` → `Bool`; `i1` → `I8`; `i4` → `I32`; `i8` → `I64`; `f4` → `F32`; `f8` → `F64`;
//!   `U n` (UTF-32LE, cắt NUL cuối) và `S n` (byte, cắt NUL cuối, UTF-8 thay ký tự hỏng) → `Chuoi`.
//! - Gộp vào biến thể rộng hơn (không mất giá trị): `u1`, `i2`, `u2` → `I32`; `u4` → `I64`;
//!   `u8` → `I64` (giá trị > i64::MAX → lỗi).
//! - Không hỗ trợ: `f2`, số phức, dtype có cấu trúc, object, datetime.

use std::fmt;

/// Kiểu công khai định nghĩa ở module khác, gom về đây cho đủ interface (KIEN_TRUC §3).
/// Đường dẫn cũ `xuong_npz::npy::HeaderNpy`, `xuong_npz::npz::Npz` vẫn dùng được.
pub use crate::npy::HeaderNpy;
pub use crate::npz::Npz;

/// Dữ liệu phẳng (thứ tự C) của một mảng.
#[derive(Debug, Clone, PartialEq)]
pub enum DuLieu {
    Bool(Vec<bool>),
    I8(Vec<i8>),
    I32(Vec<i32>),
    I64(Vec<i64>),
    F32(Vec<f32>),
    F64(Vec<f64>),
    Chuoi(Vec<String>),
}

/// Mảng n chiều; `hinh` rỗng = mảng 0 chiều (1 phần tử).
#[derive(Debug, Clone, PartialEq)]
pub struct MangNd {
    pub hinh: Vec<usize>,
    pub du_lieu: DuLieu,
}

/// Lỗi đọc npy/npz; thông báo tiếng Việt.
#[derive(Debug)]
pub enum LoiNpz {
    /// Lỗi đọc file (đường dẫn, lỗi hệ thống).
    Io(String, std::io::Error),
    /// Lỗi cấu trúc zip.
    Zip(String),
    /// Không có khoá trong npz (khoá, danh sách khoá có).
    KhongCoKhoa(String, Vec<String>),
    /// Header npy hỏng (mô tả).
    Header(String),
    /// dtype không đọc được (descr, lý do).
    Dtype(String, String),
    /// Mảng lưu theo thứ tự Fortran.
    Fortran,
    /// Số byte dữ liệu không khớp header (cần, có).
    SaiCo(usize, usize),
    /// Ép kiểu không được (kiểu đích, kiểu có).
    SaiKieu(&'static str, &'static str),
    /// Cần đúng 1 phần tử (số phần tử có).
    KhongPhaiMot(usize),
    /// Lỗi khi đọc một khoá cụ thể trong npz.
    TaiKhoa(String, Box<LoiNpz>),
}

impl fmt::Display for LoiNpz {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiNpz::Io(p, e) => write!(f, "không đọc được file '{p}': {e}"),
            LoiNpz::Zip(m) => write!(f, "zip hỏng: {m}"),
            LoiNpz::KhongCoKhoa(k, co) => {
                write!(f, "npz không có khoá '{k}' (có {} khoá: {})", co.len(), co.join(", "))
            }
            LoiNpz::Header(m) => write!(f, "header npy hỏng: {m}"),
            LoiNpz::Dtype(d, m) => write!(f, "dtype '{d}' không hỗ trợ: {m}"),
            LoiNpz::Fortran => write!(f, "mảng lưu theo thứ tự Fortran (fortran_order: True) không hỗ trợ"),
            LoiNpz::SaiCo(can, co) => write!(f, "dữ liệu npy cần {can} byte nhưng có {co} byte"),
            LoiNpz::SaiKieu(dich, co) => write!(f, "không ép được mảng kiểu {co} sang {dich}"),
            LoiNpz::KhongPhaiMot(n) => write!(f, "cần đúng 1 phần tử nhưng mảng có {n}"),
            LoiNpz::TaiKhoa(k, e) => write!(f, "khoá '{k}': {e}"),
        }
    }
}

impl std::error::Error for LoiNpz {}

impl DuLieu {
    /// Số phần tử.
    pub fn len(&self) -> usize {
        match self {
            DuLieu::Bool(v) => v.len(),
            DuLieu::I8(v) => v.len(),
            DuLieu::I32(v) => v.len(),
            DuLieu::I64(v) => v.len(),
            DuLieu::F32(v) => v.len(),
            DuLieu::F64(v) => v.len(),
            DuLieu::Chuoi(v) => v.len(),
        }
    }

    /// Không có phần tử nào.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Tên kiểu ngắn ("bool", "i8", "i32", "i64", "f32", "f64", "chuoi").
    pub fn ten_kieu(&self) -> &'static str {
        match self {
            DuLieu::Bool(_) => "bool",
            DuLieu::I8(_) => "i8",
            DuLieu::I32(_) => "i32",
            DuLieu::I64(_) => "i64",
            DuLieu::F32(_) => "f32",
            DuLieu::F64(_) => "f64",
            DuLieu::Chuoi(_) => "chuoi",
        }
    }
}

impl MangNd {
    /// Dựng mảng; lỗi nếu số phần tử không khớp `hinh`.
    pub fn moi(hinh: Vec<usize>, du_lieu: DuLieu) -> Result<Self, LoiNpz> {
        let n: usize = hinh.iter().product();
        if n != du_lieu.len() {
            return Err(LoiNpz::SaiCo(n, du_lieu.len()));
        }
        Ok(MangNd { hinh, du_lieu })
    }

    /// Số phần tử = tích `hinh` (mảng 0 chiều: 1).
    pub fn so_phan_tu(&self) -> usize {
        self.hinh.iter().product()
    }

    /// Ép mọi kiểu số (cả bool: 0/1) sang f64.
    pub fn f64(&self) -> Result<Vec<f64>, LoiNpz> {
        Ok(match &self.du_lieu {
            DuLieu::Bool(v) => v.iter().map(|&x| x as u8 as f64).collect(),
            DuLieu::I8(v) => v.iter().map(|&x| x as f64).collect(),
            DuLieu::I32(v) => v.iter().map(|&x| x as f64).collect(),
            DuLieu::I64(v) => v.iter().map(|&x| x as f64).collect(),
            DuLieu::F32(v) => v.iter().map(|&x| x as f64).collect(),
            DuLieu::F64(v) => v.clone(),
            DuLieu::Chuoi(_) => return Err(LoiNpz::SaiKieu("f64", "chuoi")),
        })
    }

    /// Ép mọi kiểu số sang f32 (f64 → f32 có làm tròn).
    pub fn f32(&self) -> Result<Vec<f32>, LoiNpz> {
        match &self.du_lieu {
            DuLieu::F32(v) => Ok(v.clone()),
            _ => Ok(self.f64()?.into_iter().map(|x| x as f32).collect()),
        }
    }

    /// Ép kiểu nguyên (và bool) sang i64; kiểu thực → lỗi.
    pub fn i64(&self) -> Result<Vec<i64>, LoiNpz> {
        Ok(match &self.du_lieu {
            DuLieu::Bool(v) => v.iter().map(|&x| x as i64).collect(),
            DuLieu::I8(v) => v.iter().map(|&x| x as i64).collect(),
            DuLieu::I32(v) => v.iter().map(|&x| x as i64).collect(),
            DuLieu::I64(v) => v.clone(),
            d => return Err(LoiNpz::SaiKieu("i64", d.ten_kieu())),
        })
    }

    /// Mảng chuỗi; kiểu khác → lỗi.
    pub fn chuoi(&self) -> Result<&[String], LoiNpz> {
        match &self.du_lieu {
            DuLieu::Chuoi(v) => Ok(v),
            d => Err(LoiNpz::SaiKieu("chuoi", d.ten_kieu())),
        }
    }

    /// Đúng một số (mảng 0 chiều hoặc 1 phần tử) dạng f64.
    pub fn mot_so(&self) -> Result<f64, LoiNpz> {
        let v = self.f64()?;
        match v.as_slice() {
            [x] => Ok(*x),
            _ => Err(LoiNpz::KhongPhaiMot(v.len())),
        }
    }

    /// Đúng một chuỗi (mảng 0 chiều hoặc 1 phần tử).
    pub fn mot_chuoi(&self) -> Result<String, LoiNpz> {
        match self.chuoi()? {
            [s] => Ok(s.clone()),
            v => Err(LoiNpz::KhongPhaiMot(v.len())),
        }
    }
}
