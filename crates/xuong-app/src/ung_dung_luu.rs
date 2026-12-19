//! Ctrl+S khi dự án CHƯA có đường dẫn: lưu vào thư mục dự án mặc định với tên tự sinh (KHÔNG mở hộp thoại hệ
//! thống — app chưa có hộp chọn tệp và không thêm crate). Sau lần đầu, `duong_du_an` trỏ vào tệp vừa tạo nên các
//! lần Ctrl+S sau ghi đè đúng tệp đó.
//!
//! - Thư mục: `UngDungXuong::thu_muc_du_an` nếu đặt (test, `dung_app_tai`), không thì `~/.xuong/du_an/`
//!   (`thu_muc_du_an_mac_dinh`); không biết thư mục nhà → thư mục tạm hệ thống.
//! - Tên: `du_an_<15 chữ số ms unix>_<3 chữ số>.xuong.json`; số thứ tự tăng tới khi tên chưa có → không bao giờ
//!   ghi đè tệp có sẵn (kể cả tệp của phiên khác cùng mili-giây).
use crate::kieu::LoiApp;
use crate::tep;
use crate::ung_dung::UngDungXuong;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tiền tố tên tệp dự án tự sinh.
pub const DAU_TEN_DU_AN: &str = "du_an_";
/// Số thứ tự tối đa trong cùng một mili-giây.
const MAX_SO: u32 = 999;

/// `~/.xuong/du_an/` (cạnh `~/.xuong/tu_luu/`); không biết thư mục nhà → `<tạm>/xuong/du_an`.
pub fn thu_muc_du_an_mac_dinh() -> PathBuf {
    crate::tu_luu::TuLuu::thu_muc_mac_dinh()
        .and_then(|p| p.parent().map(|g| g.join("du_an")))
        .unwrap_or_else(|| std::env::temp_dir().join("xuong").join("du_an"))
}

/// Tên tệp thứ `so` của mốc `ms`.
pub fn ten_du_an(ms: u64, so: u32) -> String {
    format!("{DAU_TEN_DU_AN}{ms:015}_{so:03}{}", tep::DUOI)
}

/// Đường dẫn tự sinh CHƯA tồn tại trong `thu_muc` cho mốc `ms`. None = hết số thứ tự trong mili-giây đó.
pub fn duong_tu_sinh(thu_muc: &Path, ms: u64) -> Option<PathBuf> {
    (1..=MAX_SO).map(|so| thu_muc.join(ten_du_an(ms, so))).find(|p| !p.exists())
}

impl UngDungXuong {
    /// Thư mục Ctrl+S dùng khi dự án chưa có tệp.
    pub fn thu_muc_luu_moi(&self) -> PathBuf {
        self.thu_muc_du_an.clone().unwrap_or_else(thu_muc_du_an_mac_dinh)
    }

    /// Lưu dự án vào tệp MỚI tên tự sinh trong `thu_muc_luu_moi()` (tạo thư mục nếu thiếu). Lỗi → nhật ký + trả lỗi.
    pub fn luu_moi(&mut self) -> Result<PathBuf, LoiApp> {
        let tm = self.thu_muc_luu_moi();
        let loi = |noi_dung: String| LoiApp::Tep { duong: tm.display().to_string(), noi_dung };
        let kq = std::fs::create_dir_all(&tm).map_err(|e| loi(e.to_string())).and_then(|()| {
            let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let ms = u64::try_from(ms).unwrap_or(u64::MAX).min(999_999_999_999_999);
            duong_tu_sinh(&tm, ms).ok_or_else(|| loi("hết tên tự sinh trong cùng mili-giây".into()))
        });
        match kq {
            Ok(p) => self.luu(&p).map(|()| p), // `luu` tự ghi nhật ký khi lỗi
            Err(e) => {
                self.nhat_ky.ghi(&e);
                Err(e)
            }
        }
    }
}
