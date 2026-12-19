//! Interface hình sửa phối hợp (MAT-6.3): đầu vào lưới, tham số sinh hình, số đo một dáng combo.
//! Mọi độ dài của bộ sinh tính theo cạnh trung vị của da (cỡ lưới) — không hằng số mét riêng nhân vật; riêng
//! ngưỡng CHẤM độ sâu cắt (0,1 mm) là số của kế hoạch, do người gọi truyền.

use crate::kieu::Vec3;

/// Đầu vào chung của đo + sinh hình phối hợp. Mảng cùng hệ chỉ số đỉnh của `nen`.
#[derive(Clone, Copy, Debug)]
pub struct VaoPhoiHop<'a> {
    /// Lưới nghỉ (mặt gốc).
    pub nen: &'a [Vec3],
    /// Tam giác da ngoài được chấm.
    pub tam: &'a [[u32; 3]],
    /// `bo_tam[k]` = tam giác `k` bỏ khỏi phép đếm "thêm" (lót khuất: cả 3 đỉnh lún sẵn trong nhãn cầu).
    pub bo_tam: &'a [bool],
    /// `dong[i]` = đỉnh `i` được hình sửa dời (đỉnh da; răng/mắt/lưỡi = false).
    pub dong: &'a [bool],
}

/// Tham số bộ sinh hình sửa phối hợp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoPhoiHop {
    /// Tỉ số giãn cạnh tối đa ca không há hàm (kế hoạch: 2).
    pub gian_toi_da: f32,
    /// Tỉ số giãn cạnh tối đa ca CÓ há hàm (combo có jawOpen > 0; quyết định 2026-12-11: 5) — xem `cho_combo`.
    pub gian_ha_ham: f32,
    /// Đích giãn = `gian_toi_da` × hệ số này (chừa biên).
    pub he_so_dich: f32,
    /// Số vòng ngoài (tính lại hướng cạnh + cặp cắt) và số vòng Gauss–Seidel mỗi vòng ngoài.
    pub so_vong_ngoai: usize,
    pub so_vong_trong: usize,
    /// Số vòng lân cận (theo cạnh) quanh chỗ hỏng được phép dời.
    pub so_vong_lan: usize,
    /// Khe tách cặp cắt, theo cạnh trung vị của da.
    pub tach_ty_le: f32,
    /// Bỏ delta nhỏ hơn tỉ lệ này × cạnh trung vị khỏi hình sửa.
    pub bo_ty_le: f32,
    /// Nặng của đích đẩy tách cặp cắt và của ràng buộc giữ cặp khép (so một cạnh = 1).
    pub nang_day: f32,
    pub nang_giu: f32,
    /// Ngưỡng CHẤM độ sâu cặp cắt thêm (m) — số của kế hoạch (`bien_do::XUYEN_MOI_MM`), dùng cho luật "chỉ nhận hình
    /// sửa khi nó giảm vi phạm".
    pub sau_cham: f32,
}

impl Default for ThamSoPhoiHop {
    fn default() -> Self {
        ThamSoPhoiHop {
            gian_toi_da: xuong_mat::bien_do::CANH_GIAN_TOI_DA,
            gian_ha_ham: xuong_mat::bien_do::CANH_GIAN_HA_HAM,
            he_so_dich: 0.9,
            so_vong_ngoai: 25,
            so_vong_trong: 80,
            so_vong_lan: 6,
            tach_ty_le: 0.05,
            bo_ty_le: 1e-4,
            nang_day: 4.0,
            nang_giu: 4.0,
            sau_cham: xuong_mat::bien_do::XUYEN_MOI_MM * 1e-3,
        }
    }
}

impl ThamSoPhoiHop {
    /// Tham số cho một combo: có jawOpen > 0 thì `gian_toi_da` = `gian_ha_ham` (cùng luật `bien_do::canh_gian_toi_da`).
    pub fn cho_combo(&self, combo: &[(crate::kieu::NutArkit, f32)]) -> ThamSoPhoiHop {
        let ha = combo.iter().any(|&(n, w)| n == crate::kieu::NutArkit::JawOpen && w > 0.0);
        ThamSoPhoiHop { gian_toi_da: if ha { self.gian_ha_ham } else { self.gian_toi_da }, ..*self }
    }
}

/// Số đo một dáng (so lưới nghỉ). Độ sâu mm.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoPhoiHop {
    /// Cặp tam giác da (không chung đỉnh) cắt nhau, đếm tuyệt đối.
    pub cap_tuyet_doi: usize,
    /// Cặp cắt không có ở lưới nghỉ, bỏ tam giác lót khuất; tổng và số cặp sâu > ngưỡng chấm.
    pub cap_them: usize,
    pub cap_them_sau: usize,
    /// Độ sâu lớn nhất (mm): mọi cặp tuyệt đối / cặp thêm.
    pub sau_tuyet_doi_mm: f32,
    pub sau_them_mm: f32,
    /// Tỉ số giãn cạnh: lớn nhất, p99, cạnh lớn nhất (a, b), số cạnh > `gian_toi_da`.
    pub gian_max: f32,
    pub gian_p99: f32,
    pub canh_max: (u32, u32),
    pub so_canh_qua: usize,
    /// Tam giác lật (pháp tuyến ngược hướng so lưới nghỉ).
    pub mat_lat: usize,
}
