//! Bảng "Công cụ" (chặng C2): liệt kê các lệnh plugin nhận một lưới, ô gõ tham số, nút Chạy / Huỷ, kết quả lần chạy cuối.
//! Bảng chỉ đọc `XemCongCu` và phát `LenhXem::ChayCongCu` / `LenhXem::HuyCongCu`. (Khung — phần vẽ do agent B2 điền.)
use crate::kieu::{Bang, Lenh};

/// Một lệnh công cụ chạy được.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CongCuXem {
    /// "plugin.lenh".
    pub dung: String,
    pub mo_ta: String,
    /// (tên, mặc định); mặc định "" = bắt buộc gõ.
    pub tham_so: Vec<(String, String)>,
    /// Kết quả là lưới (sẽ thay nhân vật đang xem).
    pub ra_luoi: bool,
}

/// Kết quả lần chạy công cụ gần nhất.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaCongCuXem {
    pub dung: String,
    pub loi: Option<String>,
    /// Đường dẫn các tệp ra.
    pub tep: Vec<String>,
    pub van_ban: String,
    pub giay: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XemCongCu {
    pub ds: Vec<CongCuXem>,
    /// `dung` của lệnh đang chạy (`None` = rảnh).
    pub dang_chay: Option<String>,
    pub ket_qua: Option<KetQuaCongCuXem>,
}

#[derive(Clone, Debug, Default)]
pub struct BangCongCu {}

impl Bang for BangCongCu {
    type Xem = XemCongCu;

    fn ten(&self) -> &'static str {
        "Công cụ"
    }

    fn ve(&mut self, _ui: &mut egui::Ui, _xem: &XemCongCu, _ra: &mut Vec<Lenh>) {}
}
