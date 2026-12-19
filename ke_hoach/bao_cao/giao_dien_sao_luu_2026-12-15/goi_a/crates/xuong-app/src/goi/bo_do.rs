//! Gói bộ đồ `do/<mã>/goi.toml` (module tên `bo_do` vì `do` là từ khoá Rust). Mã gói = id bộ đồ.
//!
//! Dạng tệp (khoá lạ là lỗi):
//! ```toml
//! ten = "Đồ chiến"   # tên trong danh sách, 1–40 ký tự
//! thu_tu = 1         # thứ tự trong danh sách (không ghi → xếp sau)
//! ```
//! KHUNG (đợt 2 điền `ap`): đưa danh sách bộ đồ mới tới kho đồ đang chạy ở luồng thợ. `goi/mod.rs` chỉ gọi
//! `TrangThai::nhung()` và `nhip(u, mo)`; mọi thứ khác do tệp này tự quyết.
use super::{doc_toml, kiem_ten, nhip_kho};
use crate::ung_dung::UngDungXuong;
use serde::Deserialize;
use xuong_goi::Kho;

/// Loại gói (tên thư mục con trong thư mục gói).
pub const LOAI: &str = "do";
/// Hai gói nhúng (mã, nội dung), bản gốc ở `goi_mac_dinh/do/`.
pub const MAC_DINH: [(&str, &str); 2] = [
    ("do_chien", include_str!("../../goi_mac_dinh/do/do_chien/goi.toml")),
    ("bo_cong_so", include_str!("../../goi_mac_dinh/do/bo_cong_so/goi.toml")),
];

/// Một gói bộ đồ đã đọc.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoiDo {
    pub ten: String,
    #[serde(default)]
    pub thu_tu: Option<i32>,
}

/// Hàm đọc gói bộ đồ; lỗi là một dòng nêu tên khoá.
pub fn doc(_ma: &str, noi_dung: &str) -> Result<GoiDo, String> {
    let g: GoiDo = doc_toml(noi_dung)?;
    kiem_ten(&g.ten)?;
    Ok(g)
}

/// Thứ tự trong danh sách bộ đồ (cho `Kho::ds_xep`).
pub fn thu_tu(g: &GoiDo) -> Option<i32> {
    g.thu_tu
}

/// Trạng thái gói bộ đồ của app (tệp này tự thêm trường khi cần).
pub struct TrangThai {
    pub kho: Kho<GoiDo>,
}

impl TrangThai {
    /// Chỉ gói nhúng.
    pub fn nhung() -> Self {
        TrangThai { kho: Kho::tu_noi_dung(&MAC_DINH, doc) }
    }
}

/// Một nhịp của kho bộ đồ (`mo` = mở lại từ đầu); kho đổi thì áp lên app.
pub(super) fn nhip(u: &mut UngDungXuong, mo: bool) {
    let g = &mut u.goi;
    if nhip_kho(&mut g.bo_do.kho, mo, g.goc.as_deref(), LOAI, &MAC_DINH, doc, &mut u.nhat_ky) {
        ap(u);
    }
}

/// Áp kho bộ đồ lên app sau khi kho đổi. KHUNG: chưa làm gì.
fn ap(_u: &mut UngDungXuong) {}
