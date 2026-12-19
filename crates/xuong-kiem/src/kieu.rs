//! Interface công khai của `xuong-kiem` (KIEM-1.2). So mảng/đáp án KHÔNG ở đây: dùng `xuong_vang`
//! (`Nguong`, `KetQua`, `so::*`). So ảnh: `xuong_anh` (KIEM-1.5).

use std::fmt;
use std::path::PathBuf;

use serde::Serialize;

/// Hằng ngưỡng của bộ kiểm (chép từ bảng 07 mục 5).
pub mod nguong {
    /// KIEM-1.8: quá số dòng này = lỗi (trượt).
    pub const TRAN_DONG: usize = 300;
    /// KIEM-1.8: quá số dòng này = cảnh báo.
    pub const CANH_BAO_DONG: usize = 200;
    /// KIEM-1.8: hàm dài quá số dòng này = lỗi.
    pub const TRAN_HAM: usize = 100;
    /// KIEM-1.7: trượt khi trung vị > TI_LE_MOC × mốc.
    pub const TI_LE_MOC: f64 = 1.2;
    /// KIEN_TRUC #8: kênh lệch > 8/255 mới tính là điểm lệch.
    pub const KENH_LECH: u8 = 8;
    /// KIEN_TRUC #8: ảnh chuẩn đạt khi ≤ 0,5 % điểm lệch …
    pub const TI_LE_DIEM_LECH: f64 = 0.005;
    /// … và PSNR ≥ 35 dB.
    pub const PSNR_DB: f64 = 35.0;
}

/// Một cổng đạt/trượt — một `[[cong]]` trong `xuong/kiem/cong/<mien>.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Cong {
    /// = ID mục checklist, vd `"KIEM-1.9"`.
    pub id: String,
    /// Tên phần của mục (vd `"clippy"`); rỗng = cổng duy nhất của `id`. Khoá duy nhất trong một file là (id, ten).
    pub ten: String,
    pub mo_ta: String,
    /// Chương trình + tham số (không qua shell), vd `["cargo", "test", "-p", "xuong-kiem"]`.
    pub lenh: Vec<String>,
    pub doc: CachDoc,
    /// Hết giờ → `TrangThai::LoiChay`.
    pub qua_gio_giay: u32,
    /// Thư mục chạy, tương đối với gốc `xuong/`; `None` = gốc.
    pub thu_muc: Option<String>,
    /// Biến môi trường thêm cho lệnh (đã sắp theo tên). Giá trị có thể chứa `{goc}` = thư mục gốc dự án (`xuong/`).
    pub env: Vec<(String, String)>,
    /// KIEM-4.2: tầng cổng (mặc định nhanh).
    pub tang: Tang,
}

/// Cách đọc kết quả một cổng. TOML: `doc = "ma_thoat"` hoặc `doc = "DO <ten>"`.
#[derive(Debug, Clone, PartialEq)]
pub enum CachDoc {
    /// Mã thoát 0 = đạt.
    MaThoat,
    /// Lệnh in dòng `DO <ten>=<số>`; đạt khi số nằm trong [toi_thieu, toi_da] (cận thiếu = không chặn).
    DoSo { ten: String, toi_da: Option<f64>, toi_thieu: Option<f64> },
}

/// Trạng thái một cổng sau khi chạy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TrangThai {
    Dat,
    Truot,
    /// Bị lọc bỏ hoặc thiếu điều kiện chạy (vd thiếu exe).
    BoQua,
    /// Không chạy được, hết giờ, hoặc không tìm thấy dòng `DO <ten>=`.
    LoiChay,
}

/// Kết quả một cổng (một dòng bảng / một phần tử JSON).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KetQuaCong {
    pub id: String,
    /// Tên phần của cổng (rỗng = không có).
    pub ten: String,
    pub mien: String,
    pub trang_thai: TrangThai,
    pub do_duoc: Option<f64>,
    /// Ngưỡng dạng chữ, vd `"mã thoát 0"`, `"x ≤ 2"`, `"0.5 ≤ y"`.
    pub nguong: String,
    pub giay: f64,
    pub ghi_chu: String,
    /// Mã thoát của lệnh (`None` = chưa chạy / bị giết).
    pub ma_thoat: Option<i32>,
    /// 30 dòng cuối stderr (cắt ≤ 4 KB), chỉ cho cổng không đạt; rỗng thì không ghi vào JSON.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub stderr_cuoi: String,
    /// 30 dòng cuối stdout (cắt ≤ 4 KB), chỉ cho cổng không đạt (panic của `cargo test` nằm ở stdout); rỗng thì không ghi.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stdout_cuoi: String,
    /// KIEM-4.2: tầng của cổng (nhanh/cham) lấy từ file cổng.
    pub tang: Tang,
}

/// Một file cổng đã đọc.
#[derive(Debug, Clone, PartialEq)]
pub struct TepCong {
    /// Tên miền = tên file không đuôi (vd `kiem` cho `kiem.toml`).
    pub mien: String,
    pub cong: Vec<Cong>,
}

/// Bộ lọc khi chạy cổng (`xuong-kiem cong --mien X --muc ID`). `None` = không lọc.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocCong {
    pub mien: Option<String>,
    /// ID đúng (`KIEM-1.9`) hoặc tiền tố kết thúc bằng `.`/`-` (`KIEM-1.`, `KIEM-`).
    pub muc: Option<String>,
}

/// Một bài đo hiệu năng (KIEM-1.7).
#[derive(Debug, Clone, PartialEq)]
pub struct BaiDo {
    pub ten: String,
    pub lenh: Vec<String>,
    /// Số lần chạy làm nóng, không tính.
    pub khoi_dong: u32,
    /// Số lần đo N.
    pub so_lan: u32,
    /// Mốc (giây); `None` = chỉ ghi số, luôn đạt.
    pub moc: Option<f64>,
    pub thu_muc: Option<String>,
}

/// Kết quả một bài đo (giây).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KetQuaDo {
    pub trung_vi: f64,
    pub p90: f64,
    pub so_lan: u32,
    pub moc: Option<f64>,
    /// `trung_vi ≤ TI_LE_MOC × moc` (hoặc không có mốc).
    pub dat: bool,
}

/// Mức của một lỗi cỡ file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MucCo {
    Loi,
    CanhBao,
}

/// Loại vi phạm cỡ file/hàm (KIEM-1.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiCo {
    /// > 300 dòng (Loi).
    QuaDong,
    /// > 200 dòng (CanhBao).
    GanTranDong,
    /// Hàm > 100 dòng (Loi).
    HamDai,
    /// `lib.rs` có gì ngoài `//!`, `pub mod`, `pub use`, thuộc tính, dòng trống, chú thích (Loi).
    LibCoLogic,
    /// Crate thiếu `src/kieu.rs` (CanhBao).
    ThieuKieu,
    /// Crate thiếu `src/gia.rs` (CanhBao).
    ThieuGia,
}

/// Một vi phạm cỡ file/hàm.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LoiCo {
    pub tep: String,
    /// Dòng (đếm từ 1) liên quan; 0 = cả file.
    pub dong: usize,
    pub loai: LoaiCo,
    pub muc: MucCo,
    pub mo_ta: String,
}


pub use crate::kieu_phu::*;

/// Lỗi của bộ kiểm.
#[derive(Debug)]
pub enum LoiKiem {
    /// Mục chưa làm (ID checklist).
    ChuaLam(&'static str),
    /// Lỗi đọc/ghi file.
    Io { duong: PathBuf, loi: std::io::Error },
    /// File sai định dạng (đường dẫn hoặc nguồn, mô tả).
    DinhDang { nguon: String, mo_ta: String },
    /// Không chạy được lệnh.
    ChayLenh(String),
    /// Tham số dòng lệnh sai.
    ThamSo(String),
}

impl fmt::Display for LoiKiem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiKiem::ChuaLam(id) => write!(f, "chưa làm ({id})"),
            LoiKiem::Io { duong, loi } => write!(f, "lỗi đọc/ghi '{}': {loi}", duong.display()),
            LoiKiem::DinhDang { nguon, mo_ta } => write!(f, "sai định dạng '{nguon}': {mo_ta}"),
            LoiKiem::ChayLenh(m) => write!(f, "không chạy được lệnh: {m}"),
            LoiKiem::ThamSo(m) => write!(f, "tham số sai: {m}"),
        }
    }
}

impl std::error::Error for LoiKiem {}
