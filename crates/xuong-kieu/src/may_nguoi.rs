//! Máy hình người nhìn từ phía giao diện/ứng dụng: thanh trượt → lưới → nhân vật có khung + da.
//! GD và ứng dụng chỉ thấy trait này, không phụ thuộc `xuong-nguon`.

use crate::loi::LoiKieu;
use crate::luoi::NhanVat;
use glam::Vec3;

/// Mô tả một thanh trượt thân.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ThanhTruot {
    pub ten: String,
    pub nho_nhat: f32,
    pub lon_nhat: f32,
    pub mac_dinh: f32,
    /// Nhóm hiển thị (Antonia "Breast big left" → "Breast"; "NM <vùng>" → "Nét · <vùng>").
    pub nhom: String,
}

/// Tuỳ chọn dựng nhân vật.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TuyChonDung {
    /// Góc hạ tay từ chữ T (độ; 0 = chữ T, ~45 = chữ A).
    pub ha_tay_do: f32,
    /// Giữ tối đa bấy nhiêu xương mỗi đỉnh; 0 = không cắt.
    pub so_xuong_moi_dinh: u32,
}

impl Default for TuyChonDung {
    fn default() -> Self {
        TuyChonDung { ha_tay_do: 0.0, so_xuong_moi_dinh: 0 }
    }
}

/// Máy hình người. Object-safe: dùng được dưới dạng `Box<dyn MayHinhNguoi>`.
pub trait MayHinhNguoi {
    /// Danh sách thanh trượt (thứ tự cố định; `k` dưới đây là vị trí trong danh sách này).
    fn thanh(&self) -> &[ThanhTruot];
    /// Giá trị hiện tại của thanh `k`.
    fn gia_tri(&self, k: usize) -> f32;
    /// Đặt thanh `k` (kẹp vào [nho_nhat, lon_nhat]); lưới tính lại phần chênh.
    fn dat_thanh(&mut self, k: usize, x: f32);
    /// Thanh `k` có làm khung xương "bẩn" không (true = đổi thanh này phải dựng lại khung/da; false = chỉ lưới
    /// đổi, giữ khung cũ). App dùng để chọn tầng tính lại.
    fn thanh_doi_xuong(&self, k: usize) -> bool;
    /// Tam giác của lưới (không đổi theo thanh trượt).
    fn tam(&self) -> &[[u32; 3]];
    /// Ghi lưới nghỉ hiện tại (hệ glTF, mét) vào `ra` (xoá rồi ghi, giữ dung lượng).
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>);
    /// Dựng nhân vật đầy đủ (khung VRM, da, nút gạt) từ giá trị thanh hiện tại.
    fn dung_nhan_vat(&self, tc: &TuyChonDung) -> Result<NhanVat, LoiKieu>;
}

#[cfg(test)]
mod thu {
    use super::*;

    struct Rong;
    impl MayHinhNguoi for Rong {
        fn thanh(&self) -> &[ThanhTruot] {
            &[]
        }
        fn gia_tri(&self, _k: usize) -> f32 {
            0.0
        }
        fn dat_thanh(&mut self, _k: usize, _x: f32) {}
        fn thanh_doi_xuong(&self, _k: usize) -> bool {
            false
        }
        fn tam(&self) -> &[[u32; 3]] {
            &[]
        }
        fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
            ra.clear();
        }
        fn dung_nhan_vat(&self, _tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
            Ok(NhanVat::default())
        }
    }

    #[test]
    fn object_safe() {
        let mut m: Box<dyn MayHinhNguoi> = Box::new(Rong);
        m.dat_thanh(0, 1.0);
        assert!(m.thanh().is_empty());
        assert!(m.dung_nhan_vat(&TuyChonDung::default()).is_ok());
    }
}
