//! Thẻ Công cụ (chặng C2): nạp plugin ngoài, chạy một lệnh trên nhân vật đang xem ở luồng nền, nhận kết quả mỗi khung.
//! (Khung — phần chạy do agent A2 điền.)
use crate::ung_dung::UngDungXuong;
use std::path::PathBuf;

/// Các plugin đã nạp + lần chạy đang dở.
#[derive(Default)]
pub struct CongCu {}

impl CongCu {
    /// Nạp plugin; `bien` = giá trị `XUONG_PLUGINS` (chỉ `dung_app` gọi). Không có thư mục ⇒ rỗng, không lỗi.
    pub fn mo(_bien: Option<PathBuf>) -> Self {
        Self::default()
    }
}

impl UngDungXuong {
    /// Bấm "Chạy" (`LenhXem::ChayCongCu`): đang có công cụ chạy thì bỏ qua.
    pub(crate) fn chay_cong_cu(&mut self, _dung: &str, _tham_so: &[(String, String)]) {}

    /// Bấm "Huỷ" (`LenhXem::HuyCongCu`).
    pub(crate) fn huy_cong_cu(&mut self) {}

    /// Mỗi khung: nhận kết quả từ luồng nền (lưới ⇒ thay nhân vật; luôn đổ `xem.cong_cu`).
    pub(crate) fn nhan_cong_cu(&mut self) {}
}
