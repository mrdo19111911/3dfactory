//! Lỗi của miền NGUỒN. Mọi thông báo tiếng Việt, nêu rõ file/khoá/tên sai.

use std::fmt;
use xuong_kieu::kieu::LoiKieu;
use xuong_npz::kieu::LoiNpz;

/// Lỗi đọc nguồn / dựng nhân vật.
#[derive(Debug)]
pub enum LoiNguon {
    /// Lỗi đọc npy/npz.
    Npz(LoiNpz),
    /// Lỗi kiểu lõi (dựng BoKhung, Da, kiểm NhanVat…).
    Kieu(LoiKieu),
    /// Lỗi vào/ra file (đường dẫn, lỗi hệ thống).
    Io(String, std::io::Error),
    /// JSON hỏng (file, mô tả).
    Json(String, String),
    /// File không đúng định dạng (file, định dạng đọc được).
    DinhDang { tep: String, co: String },
    /// Phiên bản không đọc được (file, có, cần).
    PhienBan { tep: String, co: Option<i64>, can: i64 },
    /// Thiếu khoá/trường (file, khoá).
    ThieuKhoa { tep: String, khoa: String },
    /// Mảng sai kích thước.
    SaiCo { vat: String, can: usize, co: usize },
    /// Tên lạ (loại: "thanh" | "meta" | "kiểu thân" | "xương"…, tên).
    TenLa { loai: &'static str, ten: String },
    /// Cây xương có vòng lặp cha–con.
    CayVong,
    /// Nhân vật không có bộ xương (tên nhân vật).
    KhongCoXuong(String),
    /// File đã có và không được ghi đè.
    DaCo(String),
    /// Trường hợp không hỗ trợ (mô tả), ví dụ thanh TO_HOP trong `hinh_tu_thanh`.
    KhongHoTro(String),
    /// Thân hàm chưa viết (tên hàm) — chỉ dùng trong khung giả.
    ChuaLam(&'static str),
}

impl fmt::Display for LoiNguon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoiNguon::Npz(e) => write!(f, "npz: {e}"),
            LoiNguon::Kieu(e) => write!(f, "kiểu lõi: {e}"),
            LoiNguon::Io(p, e) => write!(f, "không đọc/ghi được file '{p}': {e}"),
            LoiNguon::Json(p, m) => write!(f, "JSON hỏng '{p}': {m}"),
            LoiNguon::DinhDang { tep, co } => write!(f, "{tep}: sai định dạng (dinh_dang = '{co}')"),
            LoiNguon::PhienBan { tep, co, can } => match co {
                Some(c) => write!(f, "{tep}: phiên bản {c}, chỉ đọc được {can}"),
                None => write!(f, "{tep}: thiếu phiên bản, chỉ đọc được {can}"),
            },
            LoiNguon::ThieuKhoa { tep, khoa } => write!(f, "{tep}: thiếu khoá '{khoa}'"),
            LoiNguon::SaiCo { vat, can, co } => write!(f, "{vat}: cần {can} phần tử, có {co}"),
            LoiNguon::TenLa { loai, ten } => write!(f, "{loai} lạ: '{ten}'"),
            LoiNguon::CayVong => write!(f, "cây xương có vòng lặp cha–con"),
            LoiNguon::KhongCoXuong(t) => write!(f, "nhân vật '{t}' không có bộ xương"),
            LoiNguon::DaCo(p) => write!(f, "file '{p}' đã có (không ghi đè khi ghi_de = false)"),
            LoiNguon::KhongHoTro(m) => write!(f, "không hỗ trợ: {m}"),
            LoiNguon::ChuaLam(t) => write!(f, "chưa làm: {t}"),
        }
    }
}

impl std::error::Error for LoiNguon {}

impl From<LoiNpz> for LoiNguon {
    fn from(e: LoiNpz) -> Self {
        LoiNguon::Npz(e)
    }
}

impl From<LoiKieu> for LoiNguon {
    fn from(e: LoiKieu) -> Self {
        LoiNguon::Kieu(e)
    }
}

/// Để `MayHinhNguoi::dung_nhan_vat` (trả LoiKieu) gọi được `dung::tu_newcharmorph`.
impl From<LoiNguon> for LoiKieu {
    fn from(e: LoiNguon) -> Self {
        match e {
            LoiNguon::Kieu(k) => k,
            khac => LoiKieu::Khac(khac.to_string()),
        }
    }
}
