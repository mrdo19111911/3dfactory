//! Gói bảng màu `mau/<mã>/goi.toml` (8 bảng: da, mat, may, moi, mong, nguc, toc, do_lot).
//!
//! KHUNG (đợt 2 viết lại tệp này): kiểu gói, hàm đọc, 8 gói nhúng ở `goi_mac_dinh/mau/`, và `ap` đưa ô màu lên bảng.
//! `goi/mod.rs` chỉ dùng `LOAI`, `MAC_DINH`, `TrangThai::nhung()` và `nhip(u, mo)`; mọi thứ khác do tệp này tự quyết.
use super::nhip_kho;
use crate::ung_dung::UngDungXuong;
use xuong_goi::Kho;

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "mau";
/// Gói nhúng (mã, nội dung), bản gốc ở `goi_mac_dinh/mau/`. KHUNG: chưa có gói nào.
pub const MAC_DINH: [(&str, &str); 0] = [];

/// Một gói bảng màu đã đọc: các ô (tên, RGB tuyến tính 0..1). KHUNG.
#[derive(Clone, Debug, PartialEq)]
pub struct GoiMau {
    pub o: Vec<(String, [f32; 3])>,
}

/// Hàm đọc gói bảng màu. KHUNG: chưa đọc.
pub fn doc(_ma: &str, _noi_dung: &str) -> Result<GoiMau, String> {
    Err("gói bảng màu chưa được hỗ trợ".into())
}

/// Trạng thái gói bảng màu của app (tệp này tự thêm trường khi cần).
pub struct TrangThai {
    pub kho: Kho<GoiMau>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        TrangThai { kho: Kho::tu_noi_dung(&MAC_DINH, doc) }
    }
}

/// Một nhịp của kho bảng màu (`mo` = mở lại từ đầu); kho đổi thì áp lên app.
pub(super) fn nhip(u: &mut UngDungXuong, mo: bool) {
    let g = &mut u.goi;
    if nhip_kho(&mut g.mau.kho, mo, g.goc.as_deref(), LOAI, &MAC_DINH, doc, &mut u.nhat_ky) {
        ap(u);
    }
}

/// Áp kho bảng màu lên app sau khi kho đổi. KHUNG: chưa làm gì.
fn ap(_u: &mut UngDungXuong) {}
