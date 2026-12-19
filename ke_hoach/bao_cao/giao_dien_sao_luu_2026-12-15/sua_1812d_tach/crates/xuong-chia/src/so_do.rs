//! Số đo tiêu chí tách của từng tam giác lưới GỐC (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md` mục T-2).
//! KHUNG: agent T1 viết phần thật (chung vị từ gieo với `Chon::danh_dau`).
use crate::kieu::ThamSo;
use glam::Vec3;

/// Số đo tiêu chí tách của từng tam giác, đúng phép đo mà lượt 1 của `lap_bang` dùng để gieo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoDoTach {
    so_tam: usize,
}

/// Nặng (hàn + kề + e): gọi khi lưới / vị trí đổi. Chỉ đọc `ts.goc_cung_do`.
pub fn so_do_tach(_vi_tri: &[Vec3], tam: &[[u32; 3]], _ts: &ThamSo) -> SoDoTach {
    SoDoTach { so_tam: tam.len() }
}

impl SoDoTach {
    /// Nhẹ, O(số tam giác): tam giác t có vượt CẢ HAI ngưỡng không. Chỉ đọc `ts.goc_do`, `ts.canh_nho_nhat`.
    pub fn vuot(&self, _ts: &ThamSo) -> Vec<bool> {
        vec![false; self.so_tam]
    }
}
