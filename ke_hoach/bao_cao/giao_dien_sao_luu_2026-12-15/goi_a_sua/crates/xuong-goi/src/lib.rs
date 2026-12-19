//! Kho gói dữ liệu nạp nóng: tìm thư mục, đọc `goi.toml`, dò thay đổi, giữ bản tốt gần nhất, gom lỗi.
//! Kho không biết đèn hay tóc là gì: mỗi loại gói đưa vào một hàm đọc `Doc<T>`. Chỉ dùng thư viện chuẩn.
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
//!
//! INTERFACE ĐÃ CHỐT (2026-12-17): các crate khác viết mã theo đúng chữ ký công khai dưới đây. 
mod kho;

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

/// Thư mục gói trên đĩa. `bien` là giá trị biến môi trường `XUONG_GOI` (nơi gọi đọc, kho không đọc biến môi trường).
/// - `bien` có và là thư mục → dùng nó.
/// - `bien` có nhưng không phải thư mục → không có thư mục gói, kèm MỘT `ThayDoi::Loi` (không rơi xuống `xuong/goi`).
/// - `bien` không có → `<goc_du_an>/xuong/goi` nếu là thư mục; không thì không có thư mục gói, không lỗi.
pub fn tim_goc(bien: Option<&str>, goc_du_an: Option<&Path>) -> (Option<PathBuf>, Option<ThayDoi>) {
    if let Some(b) = bien {
        let duong = PathBuf::from(b);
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
