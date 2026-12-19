//! Gói kiểu tóc `toc/<mã>/goi.toml`: hàm đọc và 5 gói nhúng nằm ở `xuong_toc::goi`; tệp này giữ kho phía app.
//!
//! KHUNG (đợt 2 điền `ap`): đưa danh sách kiểu mới tới kho tóc đang chạy ở luồng thợ, và đánh dấu tầng tóc bẩn khi
//! kiểu đang đội đổi. `goi/mod.rs` chỉ gọi `TrangThai::nhung()` và `nhip(u, mo)`; mọi thứ khác do tệp này tự quyết.
use super::nhip_kho;
use crate::ung_dung::UngDungXuong;
use xuong_goi::Kho;
pub use xuong_toc::goi::{doc, GoiToc, MAC_DINH};

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "toc";

/// Trạng thái gói tóc của app (tệp này tự thêm trường khi cần).
pub struct TrangThai {
    pub kho: Kho<GoiToc>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        TrangThai { kho: Kho::tu_noi_dung(&MAC_DINH, doc) }
    }
}

/// Thứ tự trong danh sách kiểu tóc (cho `Kho::ds_xep`).
pub fn thu_tu(g: &GoiToc) -> Option<i32> {
    g.thu_tu
}

/// Một nhịp của kho tóc (`mo` = mở lại từ đầu); kho đổi thì áp lên app.
pub(super) fn nhip(u: &mut UngDungXuong, mo: bool) {
    let g = &mut u.goi;
    if nhip_kho(&mut g.toc.kho, mo, g.goc.as_deref(), LOAI, &MAC_DINH, doc, &mut u.nhat_ky) {
        ap(u);
    }
}

/// Áp kho tóc lên app sau khi kho đổi. KHUNG: chưa làm gì.
fn ap(_u: &mut UngDungXuong) {}
