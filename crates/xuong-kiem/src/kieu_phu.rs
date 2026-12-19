//! Kiểu phụ của `xuong-kiem` (tách khỏi `kieu.rs` cho gọn): biên bản, đáp án cũ, chụp ảnh, so ảnh, đối chiếu checklist.
//! Mọi kiểu ở đây được `kieu.rs` xuất lại (`kieu::BienBan`, `kieu::CaCu`, …) nên đường dẫn cũ vẫn dùng được.

use std::path::PathBuf;

use serde::Serialize;

/// Tầng của một cổng (KIEM-4.2 tách hai tầng). TOML: `tang = "nhanh" | "cham"`; không ghi = nhanh.
/// Tầng chậm CHỈ cho cổng có thời gian đo >= ngưỡng (xem `kiem/TANG_CONG.md`), không dùng để giấu cổng trượt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tang {
    #[default]
    Nhanh,
    Cham,
}

impl Tang {
    /// `"nhanh"` / `"cham"` -> tầng; chuỗi khác -> `None`.
    pub fn tu_chuoi(s: &str) -> Option<Tang> {
        match s.trim() {
            "nhanh" => Some(Tang::Nhanh),
            "cham" => Some(Tang::Cham),
            _ => None,
        }
    }
}

/// Kết luận biên bản kiểm. TOML: `ket_luan = "dat" | "truot" | "khong_dat"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KetLuan {
    Dat,
    Truot,
    /// Không đạt tiêu chuẩn mục nhưng được ghi tồn (khác `truot` = đang sửa); tính như chưa xong.
    KhongDat,
}

/// Biên bản kiểm `xuong/kiem/bien_ban/<ID>.toml` (KIEN_TRUC §7).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BienBan {
    pub id: String,
    pub ket_luan: KetLuan,
    /// Số đo (TOML bất kỳ → chuỗi TOML gọn).
    pub so_do: String,
    /// Lý do (chuỗi hoặc mảng chuỗi → nối bằng "; ").
    pub ly_do: String,
    pub ngay: String,
    pub nguoi_kiem: String,
}

/// Tóm tắt biên bản theo ID (`xuong-kiem bien-ban`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TomTatBienBan {
    /// Có biên bản `dat` → "xong".
    pub xong: Vec<String>,
    /// Có biên bản `truot` → "đang".
    pub dang: Vec<String>,
    /// Có cổng nhưng chưa có biên bản → "chưa".
    pub chua: Vec<String>,
}

/// Một ca golden có file nguồn Python đã đổi (KIEM-1.4).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CaCu {
    pub mien: String,
    pub ca: String,
    /// Đường dẫn file nguồn như ghi trong `_mo_ta.tep_nguon[].duong_dan`.
    pub tep_nguon: String,
    pub bam_cu: String,
    /// `None` = file nguồn không còn.
    pub bam_moi: Option<String>,
}

/// Thống kê lượt quét đáp án cũ (`dap_an::quet`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ThongKeVang {
    /// Số file `.npz` đã mở.
    pub so_ca: usize,
    /// Số ca không có `_mo_ta.tep_nguon` (không so được).
    pub so_khong_mo_ta: usize,
    /// Số file nguồn khác nhau đã băm.
    pub so_tep_bam: usize,
}

/// Góc chụp (`XUONG_XEM_GOC=truoc|ben|sau`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GocChup {
    Truoc,
    Ben,
    Sau,
}

/// Tuỳ chọn chụp ảnh qua `xuong-xem.exe` (KIEM-1.6; biến môi trường KIEN_TRUC §5 #9).
#[derive(Debug, Clone, PartialEq)]
pub struct TuyChonChup {
    pub goc: GocChup,
    pub rong: u32,
    pub cao: u32,
    /// Thời điểm hoạt ảnh (giây) → `XUONG_XEM_GIAY`.
    pub giay: f64,
    /// `XUONG_XEM_AN_BANG=1`.
    pub an_bang: bool,
    /// Đường dẫn exe; `None` = tự tìm (biến `XUONG_XEM_EXE`, rồi `target/release`, `target/debug`).
    pub exe: Option<PathBuf>,
    pub qua_gio_giay: u32,
}

impl Default for TuyChonChup {
    fn default() -> Self {
        TuyChonChup { goc: GocChup::Truoc, rong: 512, cao: 512, giay: 0.0, an_bang: true, exe: None, qua_gio_giay: 10 }
    }
}

/// Kết quả so một ảnh mới với ảnh chuẩn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KetQuaAnh {
    pub ten: String,
    pub ti_le_lech: f64,
    pub psnr_db: f64,
    pub dat: bool,
}

/// Kết quả đọc cả thư mục biên bản: file đọc được và file hỏng (tên file + lý do). File hỏng không dừng lệnh.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DocBienBan {
    pub ds: Vec<BienBan>,
    pub hong: Vec<(String, String)>,
    /// Số file `*.toml` đã xét (= `ds.len() + hong.len()`).
    pub so_tep: usize,
}

/// Kết quả đối chiếu bảng `CHECKLIST.md` với cổng và biên bản (`xuong-kiem doi-chieu`).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DoiChieu {
    /// Số ID cần phủ (mục trạng thái `bỏ` không tính).
    pub so_id: usize,
    /// ID không có cổng nào trong `kiem/cong/*.toml`.
    pub thieu_cong: Vec<String>,
    /// ID không có cổng và cũng không có biên bản (thiếu cả hai).
    pub thieu_ca_hai: Vec<String>,
}
