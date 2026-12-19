//! Plugin chạy CHƯƠNG TRÌNH NGOÀI, khai bằng file `plugin.toml` (xem `plugins/README.md`).
//!
//! - `the`: phân tích chỗ thế `${...}` lúc nạp;
//! - `mo_ta`: đọc và kiểm `plugin.toml`;
//! - `nap`: tìm file trên đĩa;
//! - `thay`: thay chỗ thế lúc chạy;
//! - `tien_trinh`: chạy tiến trình con có giới hạn giờ;
//! - `chay`: ghép các phần trên thành một lần chạy lệnh.

mod chay;
mod mo_ta;
mod nap;
mod thay;
mod the;
mod tien_trinh;

use std::path::Path;

use xuong_loi::{KetQua, Loi, MoTaLenh, Plugin, YeuCau};

/// Một plugin đọc từ `plugin.toml`.
pub struct PluginTienTrinh {
    nd: mo_ta::NoiDung,
}

/// Đọc một file `plugin.toml`.
pub fn nap_plugin(tep: &Path) -> Result<PluginTienTrinh, Loi> {
    nap::nap_plugin(tep).map(|nd| PluginTienTrinh { nd })
}

/// Đọc mọi `<thu_muc>/<tên>/plugin.toml` (xếp theo tên thư mục). Thư mục con không có plugin.toml thì bỏ qua.
pub fn nap_thu_muc(thu_muc: &Path) -> Result<Vec<PluginTienTrinh>, Loi> {
    Ok(nap::nap_thu_muc(thu_muc)?.into_iter().map(|nd| PluginTienTrinh { nd }).collect())
}

impl Plugin for PluginTienTrinh {
    fn ten(&self) -> &str {
        &self.nd.ten
    }
    fn mo_ta(&self) -> &str {
        &self.nd.mo_ta
    }
    fn lenh(&self) -> Vec<MoTaLenh> {
        self.nd.lenh.iter().map(|l| l.mo_ta.clone()).collect()
    }
    fn chay(&self, lenh: &str, yc: &YeuCau) -> Result<KetQua, Loi> {
        chay::chay(&self.nd, lenh, yc)
    }
}
