//! Dò tệp GLB đổi (theo giờ sửa + cỡ) để nạp lại nóng; tệp hỏng → giữ bản cũ (chuyển từ `xuong-xem/src/ung_dung_nap.rs`).
//! Mục điền: GD-7.2. Hiện là THÂN GIẢ (GD-1.0): không bao giờ báo đổi.
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct NapLai {
    pub duong: PathBuf,
    /// (giờ sửa, cỡ) lần đọc trước.
    dau: Option<(SystemTime, u64)>,
}

impl NapLai {
    pub fn moi(duong: PathBuf) -> Self {
        NapLai { duong, dau: None }
    }

    /// Tệp đã đổi kể từ lần gọi trước (lần đầu: false). THÂN GIẢ: false.
    pub fn doi(&mut self) -> bool {
        let _ = self.dau;
        false
    }
}
