//! Kho gói dữ liệu nạp nóng: tìm thư mục, đọc `goi.toml`, dò thay đổi, giữ bản tốt gần nhất, gom lỗi.
//! Kho không biết đèn hay tóc là gì: mỗi loại gói đưa vào một hàm đọc `Doc<T>`. Luật đọc chung của mọi hàm đọc
//! (`doc_toml`, `kiem_ten`) cũng nằm ở đây để mọi loại gói báo lỗi cùng một kiểu.
//!
//! Bố cục đĩa: `<goc>/<loai>/<ma>/goi.toml`. `ma` là TÊN THƯ MỤC, chỉ gồm `a-z`, `0-9`, `_`.
//! Gói nhúng (mã nguồn, `include_str!`) và gói đĩa đi qua CÙNG hàm đọc. Gói đĩa cùng mã THAY gói nhúng.
//!
//! Vòng đời một gói:
//! ```text
//!  (mở app)                      tệp đĩa xuất hiện hoặc đổi
//!  [nhúng] ──► dùng bản nhúng ───────────────────────────► doc(ma, nội dung)
//!                   ▲                                         │ Ok            │ Err
//!                   │ tệp đĩa bị xoá                          ▼               ▼
//!                   └──────────────────────────── dùng bản đĩa        [nghi hỏng] giữ bản đang dùng
//!                                                      ▲                      │ nhịp sau
//!                                                      │                      ├ tệp đã đổi → đọc lại
//!                                                      └────── Ok ────────────┤
//!                                                                             └ tệp vẫn thế → Loi (một lần), giữ bản đang dùng
//! ```
//! Lúc MỞ kho (`Kho::mo`) gói đĩa hỏng báo `Loi` ngay và dùng bản nhúng cùng mã (nếu có).
//! "Tệp đĩa bị xoá" = vắng HAI nhịp liên tiếp (vắng một nhịp giữ nguyên bản đang dùng, không báo gì): trình soạn thảo
//! lưu kiểu "xoá rồi tạo lại" không làm gói biến mất thoáng qua.
//!
//! INTERFACE ĐÃ CHỐT (2026-12-17): các crate khác viết mã theo đúng chữ ký công khai dưới đây. 
mod kho;
mod tham_so;

use std::path::{Path, PathBuf};

/// Tên tệp của một gói trong thư mục gói.
pub const TEN_TEP: &str = "goi.toml";
/// Tệp gói lớn hơn mức này là lỗi (không đọc).
pub const TOI_DA_BYTE: u64 = 1 << 20;

/// Hàm đọc của một loại gói: (mã gói, nội dung `goi.toml`) → dữ liệu, hoặc lý do lỗi (một dòng, tiếng Việt).
/// Mọi phép kiểm của loại gói nằm trong hàm này.
pub type Doc<T> = fn(ma: &str, noi_dung: &str) -> Result<T, String>;

/// Một thay đổi của kho, trả về từ `Kho::mo` (chỉ `Loi`) và `Kho::xem_lai`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThayDoi {
    /// Mã mới xuất hiện (gói chỉ có trên đĩa).
    Them(String),
    /// Mã đã có, dữ liệu đổi: tệp đĩa đổi, gói đĩa bắt đầu thay gói nhúng, hoặc gói đĩa bị xoá nên bản nhúng hiện lại.
    Sua(String),
    /// Mã biến mất hẳn (gói chỉ có trên đĩa bị xoá).
    Mat(String),
    /// Gói không dùng được. `duong` là tệp `goi.toml` (hoặc thư mục gói nếu tên thư mục sai); `noi_dung` là lý do.
    Loi { duong: PathBuf, noi_dung: String },
}

/// Dấu của một tệp trên đĩa: giờ sửa + kích thước. Hai dấu bằng nhau = coi như tệp chưa đổi (không mở, không đọc).
/// Dùng chung cho kho gói và bộ dò tệp `.wgsl` của `xuong-app`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DauTep {
    sua: Option<std::time::SystemTime>,
    co: u64,
}

impl DauTep {
    /// Dấu của tệp `duong`; `None` khi không có tệp (hoặc không hỏi được thông tin tệp).
    pub fn cua(duong: &Path) -> Option<DauTep> {
        let m = std::fs::metadata(duong).ok().filter(|m| m.is_file())?;
        Some(DauTep { sua: m.modified().ok(), co: m.len() })
    }

    /// Kích thước tệp (byte) lúc lấy dấu.
    pub fn co(&self) -> u64 {
        self.co
    }
}

/// Mã gói hợp lệ: không rỗng, chỉ gồm `a-z`, `0-9`, `_`.
pub fn ma_hop_le(ma: &str) -> bool {
    !ma.is_empty() && ma.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}

/// Độ dài tối đa của khoá `ten` (ký tự).
pub const TEN_TOI_DA: usize = 40;

/// Đọc toml thành `T`; lỗi là một dòng `toml dòng N: …`.
pub fn doc_toml<T: serde::de::DeserializeOwned>(noi_dung: &str) -> Result<T, String> {
    toml::from_str(noi_dung).map_err(|e| {
        let dong = e.span().map_or(0, |s| noi_dung[..s.start.min(noi_dung.len())].matches('\n').count() + 1);
        // thông điệp ngắn có thể rỗng (một số lỗi cú pháp): khi đó lấy dòng đầu của bản đầy đủ (dòng, cột)
        let day_du = e.to_string();
        let ly_do = Some(e.message().trim()).filter(|m| !m.is_empty()).or(day_du.lines().next()).unwrap_or("");
        format!("toml dòng {dong}: {}", ly_do.replace(['\n', '\r'], " "))
    })
}

/// Khoá `ten` phải có 1–`TEN_TOI_DA` ký tự (tên toàn dấu cách coi là rỗng), không có ký tự điều khiển.
pub fn kiem_ten(ten: &str) -> Result<(), String> {
    let so_chu = ten.chars().count();
    if ten.trim().is_empty() || so_chu > TEN_TOI_DA {
        return Err(format!("khoá `ten` phải có 1–{TEN_TOI_DA} ký tự (đang {so_chu})"));
    }
    if ten.chars().any(char::is_control) {
        return Err("khoá `ten` có ký tự điều khiển (xuống dòng, tab…)".to_string());
    }
    Ok(())
}

/// Số `x` của khoá `khoa` phải hữu hạn và nằm trong [`tu`, `den`]; lỗi là một dòng nêu tên khoá.
pub fn so_trong_khoang(khoa: &str, x: f32, tu: f32, den: f32) -> Result<f32, String> {
    if !x.is_finite() {
        return Err(format!("khoá `{khoa}` = {x} không phải số hữu hạn"));
    }
    if x < tu || x > den {
        let khoang = if den == f32::MAX { format!("≥ {tu}") } else { format!("trong [{tu}, {den}]") };
        return Err(format!("khoá `{khoa}` = {x} phải {khoang}"));
    }
    Ok(x)
}

/// Thư mục gói trên đĩa. `bien` là giá trị biến môi trường `XUONG_GOI` (nơi gọi đọc, kho không đọc biến môi trường).
/// - `bien` có và là thư mục → dùng nó.
/// - `bien` có nhưng không phải thư mục → không có thư mục gói, kèm MỘT `ThayDoi::Loi` (không rơi xuống `xuong/goi`).
/// - `bien` không có → `<goc_du_an>/xuong/goi` nếu là thư mục; không thì không có thư mục gói, không lỗi.
pub fn tim_goc(bien: Option<&Path>, goc_du_an: Option<&Path>) -> (Option<PathBuf>, Option<ThayDoi>) {
    if let Some(b) = bien {
        let duong = b.to_path_buf();
        if duong.is_dir() {
            return (Some(duong), None);
        }
        let noi_dung = "thư mục gói (XUONG_GOI) không có".to_string();
        return (None, Some(ThayDoi::Loi { duong, noi_dung }));
    }
    let mac_dinh = goc_du_an.map(|g| g.join("xuong").join("goi")).filter(|d| d.is_dir());
    (mac_dinh, None)
}

pub use kho::Kho;
pub use tham_so::{KieuThamSo, ThamSo, THAM_SO_TOI_DA};
