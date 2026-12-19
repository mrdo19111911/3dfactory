//! Số đo tiêu chí tách của từng tam giác lưới GỐC (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md` mục T-2).
//! Dùng chung vị từ gieo `chon::gieo` với `Chon::danh_dau`.
use crate::chon::{gieo, Luot};
use crate::han::han_dinh;
use crate::kieu::ThamSo;
use glam::Vec3;

/// Số đo tiêu chí tách của từng tam giác, đúng phép đo mà lượt 1 của `lap_bang` dùng để gieo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoDoTach {
    e: Vec<f32>,
    canh_dai: Vec<f32>,
    giu: Vec<bool>,
    doi: Vec<bool>,
}

/// Nặng (hàn + kề + e): gọi khi lưới / vị trí đổi. Chỉ đọc `ts.goc_cung_do`.
pub fn so_do_tach(vi_tri: &[Vec3], tam: &[[u32; 3]], ts: &ThamSo) -> SoDoTach {
    if tam.is_empty() {
        return SoDoTach::default();
    }
    let han = han_dinh(vi_tri);
    let (e, canh_dai, giu, doi) = Luot::dung(tam, vi_tri, &han, ts).do_tam();
    SoDoTach { e, canh_dai, giu, doi }
}

impl SoDoTach {
    /// Nhẹ, O(số tam giác): tam giác t có vượt CẢ HAI ngưỡng không. Chỉ đọc `ts.goc_do`, `ts.canh_nho_nhat`.
    pub fn vuot(&self, ts: &ThamSo) -> Vec<bool> {
        let e_nguong = 2.0 - 2.0 * ts.goc_do.to_radians().cos();
        let canh_min = 2.0 * ts.canh_nho_nhat;
        (0..self.e.len())
            .map(|t| gieo(self.e[t], e_nguong, || self.canh_dai[t], canh_min, self.giu[t], || self.doi[t]))
            .collect()
    }
}
