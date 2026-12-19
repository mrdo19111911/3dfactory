//! Nạp nóng shader cho bản thử: khi có thư mục shader (biến `XUONG_SHADER_DIR`, chỉ `ung_dung_chay::dung_app` đọc),
//! mỗi `CHU_KY` dò 9 tệp `<tên>.wgsl` (`xuong_ve::shader_nong::SHADER_NONG`); có tệp đổi thì gọi
//! `bv.dung_lai_shader(..)`. Shader sai → hình giữ nguyên + một dòng lỗi trong nhật ký. Không có thư mục → không làm gì.
//!
//! KHUNG (đợt 2 điền): `goi/mod.rs` chỉ dùng `DoShader::tat()`; `khung()` gọi `buoc_shader` mỗi khung.
use crate::ung_dung::UngDungXuong;
use std::path::PathBuf;
use std::time::Instant;
use xuong_ve::kieu::BoVe;

/// Trạng thái dò shader (tệp này tự thêm trường khi cần).
pub struct DoShader {
    /// Thư mục chứa các tệp `.wgsl` đang sửa; `None` = tắt nạp nóng.
    pub thu_muc: Option<PathBuf>,
}

impl DoShader {
    /// Tắt nạp nóng (mặc định, bản giao).
    pub fn tat() -> Self {
        DoShader { thu_muc: None }
    }
}

impl UngDungXuong {
    /// Đặt thư mục shader nạp nóng (`None` = tắt).
    pub fn dat_thu_muc_shader(&mut self, thu_muc: Option<PathBuf>) {
        self.goi.shader.thu_muc = thu_muc;
    }

    /// Việc định kỳ trong `khung()`. KHUNG: chưa làm gì.
    pub fn buoc_shader(&mut self, _bay_gio: Instant, _bv: &mut dyn BoVe) {}
}
