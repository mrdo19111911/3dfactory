//! Kiểu công khai: golden đã nạp, ngưỡng, kết quả so, báo cáo, lỗi, hằng ngưỡng chung.

use std::fmt;
use std::path::PathBuf;

use xuong_npz::kieu::{LoiNpz, MangNd};

/// Ngưỡng dùng chung cho mọi miền — dùng hằng này thay vì tự đặt (khác thì ghi lý do trong test).
pub mod nguong {
    /// Vị trí (mét): đỉnh, khớp, tịnh tiến của ma trận.
    pub const VI_TRI_M: f64 = 2e-5;
    /// Góc (radian): lệch quaternion, xoay.
    pub const GOC_RAD: f64 = 1e-4;
    /// Trọng số da / trọng số thanh.
    pub const TRONG_SO: f64 = 1e-6;
    /// Phép tính f64 thuần, cùng thuật toán với Python.
    pub const F64_CHAT: f64 = 1e-9;
    /// Một phép tính f32 đơn lẻ (vd đổi kiểu f64 → f32 rồi so).
    pub const F32_DON: f64 = 1e-6;
}

/// Một file golden đã nạp hết vào bộ nhớ (mọi khoá được giải mã sẵn).
///
/// Khoá gọi đầy đủ, vd `"vao.diem"`, `"ra.khung.nghi"`. Hàm đọc nằm ở [`crate::doc`];
/// hàm nạp ở [`crate::nap`] (`Vang::tu_bytes`, `Vang::mo`, `nap`, `nap_tu`, `nap_voi`).
#[derive(Debug, Clone)]
pub struct Vang {
    /// `_truc`: `"gltf"` (đã đổi trục sang y lên) hoặc `"py"` (hệ Python, z lên).
    pub(crate) truc: String,
    /// `_mo_ta`: chuỗi JSON thô (lệnh sinh, ngày, file nguồn…).
    pub(crate) mo_ta: String,
    /// (khoá, mảng) theo thứ tự trong zip, gồm cả khoá `_…`.
    pub(crate) mang: Vec<(String, MangNd)>,
}

/// Ngưỡng so số thực: mọi ô `|thực − vàng| ≤ tuyet_doi` và (nếu có) RMS ≤ `rms`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nguong {
    pub tuyet_doi: f64,
    pub rms: Option<f64>,
}

impl Nguong {
    /// Chỉ ngưỡng tuyệt đối.
    pub fn tuyet_doi(t: f64) -> Self {
        Nguong { tuyet_doi: t, rms: None }
    }

    /// Ngưỡng tuyệt đối + ngưỡng RMS.
    pub fn co_rms(t: f64, rms: f64) -> Self {
        Nguong { tuyet_doi: t, rms: Some(rms) }
    }

    /// Ngưỡng tuyệt đối + tương đối (kiểu riêng [`NguongTuongDoi`], dùng với
    /// [`crate::so::so_so_tuong_doi`]/[`crate::so::so_f32_tuong_doi`]): mỗi ô đạt khi
    /// `|thực − vàng| ≤ tuyet_doi + tuong_doi·|vàng|`. Vd golden "≤ 1e-9 tương đối":
    /// `Nguong::tuong_doi(0.0, 1e-9)` (thêm chút tuyệt đối nếu vàng có ô bằng 0).
    pub fn tuong_doi(tuyet_doi: f64, tuong_doi: f64) -> NguongTuongDoi {
        NguongTuongDoi { tuyet_doi, tuong_doi, rms: None }
    }

    /// Chuỗi để in vào bảng, vd `≤2e-5 rms≤1e-5`.
    pub fn chuoi(&self) -> String {
        match self.rms {
            Some(r) => format!("≤{:e} rms≤{:e}", self.tuyet_doi, r),
            None => format!("≤{:e}", self.tuyet_doi),
        }
    }
}

/// Ngưỡng tuyệt đối + tương đối: mọi ô `|thực − vàng| ≤ tuyet_doi + tuong_doi·|vàng|`
/// và (nếu có) RMS của `|thực − vàng|` ≤ `rms`. Dựng bằng [`Nguong::tuong_doi`].
/// Tách khỏi [`Nguong`] để không đổi chữ ký kiểu cũ (thay đổi cộng thêm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NguongTuongDoi {
    pub tuyet_doi: f64,
    pub tuong_doi: f64,
    pub rms: Option<f64>,
}

impl NguongTuongDoi {
    /// Thêm ngưỡng RMS (trên `|thực − vàng|`, không chia tỉ lệ).
    pub fn co_rms(self, rms: f64) -> Self {
        NguongTuongDoi { rms: Some(rms), ..self }
    }

    /// Ô `|Δ|` với giá trị vàng `v` có đạt không (NaN → không đạt).
    pub fn dat_o(&self, lech: f64, v: f64) -> bool {
        lech <= self.tuyet_doi + self.tuong_doi * v.abs()
    }

    /// Chuỗi để in vào bảng, vd `≤0e0+1e-9·|v|`, `≤1e-12+1e-9·|v| rms≤1e-10`.
    pub fn chuoi(&self) -> String {
        let s = format!("≤{:e}+{:e}·|v|", self.tuyet_doi, self.tuong_doi);
        match self.rms {
            Some(r) => format!("{s} rms≤{r:e}"),
            None => s,
        }
    }
}

/// Kết quả so một khoá.
#[derive(Debug, Clone, PartialEq)]
pub struct KetQua {
    /// Tên khoá (thường trùng khoá golden, vd `"ra.dinh"`).
    pub khoa: String,
    /// Lệch lớn nhất (đơn vị theo hàm so; ∞ khi khác độ dài hoặc có NaN).
    pub lech_max: f64,
    /// Chỉ số phần tử có lệch lớn nhất (số: ô phẳng; vec3/quat/mat4: chỉ số vector/quat/ma trận).
    pub o_lech_max: usize,
    /// Căn trung bình bình phương lệch (NaN khi không tính được).
    pub rms: f64,
    /// Ngưỡng dạng chuỗi để in.
    pub nguong: String,
    /// Ghi chú: lý do trượt (khác độ dài, NaN…) hoặc chi tiết ô lệch nhất.
    pub ghi_chu: String,
    pub dat: bool,
}

/// Báo cáo một ca: danh sách `KetQua`; hàm ở [`crate::bao_cao`].
#[derive(Debug, Clone, Default)]
pub struct BaoCao {
    pub ca: String,
    pub ket_qua: Vec<KetQua>,
}

/// Lỗi nạp/đọc golden; thông báo tiếng Việt nêu file/khoá/shape.
#[derive(Debug)]
pub enum LoiVang {
    /// Thiếu file khi bắt buộc (`XUONG_VANG_BAT_BUOC=1`).
    ThieuFile(PathBuf),
    /// Lỗi npz (ngữ cảnh: file hoặc khoá).
    Npz(String, LoiNpz),
    /// Không phải định dạng `xuong.vang` v1 (mô tả).
    DinhDang(String),
    /// Không có khoá (khoá, danh sách khoá có).
    KhongCoKhoa(String, Vec<String>),
    /// Shape sai (khoá, shape có, shape cần).
    SaiHinh(String, Vec<usize>, String),
}

impl fmt::Display for LoiVang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiVang::ThieuFile(p) => {
                write!(f, "thiếu golden '{}' (XUONG_VANG_BAT_BUOC=1 nên không được bỏ qua)", p.display())
            }
            LoiVang::Npz(ng, e) => write!(f, "{ng}: {e}"),
            LoiVang::DinhDang(m) => write!(f, "không phải golden xuong.vang v1: {m}"),
            LoiVang::KhongCoKhoa(k, co) => {
                write!(f, "golden không có khoá '{k}' (có {} khoá: {})", co.len(), co.join(", "))
            }
            LoiVang::SaiHinh(k, co, can) => write!(f, "khoá '{k}': shape {co:?}, cần {can}"),
        }
    }
}

impl std::error::Error for LoiVang {}
