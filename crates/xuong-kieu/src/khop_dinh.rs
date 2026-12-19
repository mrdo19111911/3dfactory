//! Khớp gắn theo đỉnh: vị trí một điểm (đầu/đuôi xương mặt, mốc thân) = Σ trọng số · đỉnh + lệch.
//! Lưới đổi hình (thanh trượt, nút gạt) thì gọi lại `vi_tri` để điểm đi theo. Giống `k_trong_so·đỉnh + k_lech`
//! của khớp newcharmorph.

use crate::loi::LoiKieu;
use glam::Vec3;

/// Một điểm tính từ lưới. Bất biến: `chi_so.len() == trong_so.len()`; trọng số không bắt buộc tổng 1
/// (khớp nguồn có thể là tổ hợp affine); `lech` cộng sau, hệ thế giới (mét).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KhopDinh {
    pub chi_so: Vec<u32>,
    pub trong_so: Vec<f32>,
    pub lech: Vec3,
}

impl KhopDinh {
    /// Điểm cố định không theo đỉnh nào.
    pub fn co_dinh(p: Vec3) -> Self {
        KhopDinh { chi_so: Vec::new(), trong_so: Vec::new(), lech: p }
    }

    /// Kiểm độ dài khớp nhau và mọi chỉ số đỉnh < `n_dinh`.
    pub fn kiem(&self, n_dinh: usize) -> Result<(), LoiKieu> {
        if self.chi_so.len() != self.trong_so.len() {
            return Err(LoiKieu::KichThuoc {
                vat: "KhopDinh.trong_so".into(),
                can: self.chi_so.len(),
                co: self.trong_so.len(),
            });
        }
        if let Some(&d) = self.chi_so.iter().find(|&&d| d as usize >= n_dinh) {
            return Err(LoiKieu::ChiSoNgoai { vat: "KhopDinh.chi_so".into(), chi_so: d as usize, gioi_han: n_dinh });
        }
        Ok(())
    }

    /// Vị trí trên lưới bất kỳ cùng topology (`dinh` phải đủ dài; dùng `kiem` trước nếu không chắc).
    pub fn vi_tri(&self, dinh: &[Vec3]) -> Vec3 {
        self.chi_so.iter().zip(&self.trong_so).fold(self.lech, |s, (&i, &w)| s + dinh[i as usize] * w)
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn vi_tri_trung_binh() {
        let l = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let k = KhopDinh { chi_so: vec![1, 2], trong_so: vec![0.5, 0.5], lech: Vec3::Z };
        assert!(k.kiem(3).is_ok());
        assert!(k.kiem(2).is_err());
        assert!(k.vi_tri(&l).abs_diff_eq(Vec3::new(0.5, 0.5, 1.0), 1e-6));
        assert_eq!(KhopDinh::co_dinh(Vec3::ONE).vi_tri(&l), Vec3::ONE);
    }

    /// LOI-1.8: trên `nhan_vat_gia` — tâm vòng tầng t = trung bình 12 đỉnh (≤ 1e-6), và trên lưới đã gắn da
    /// (LBS khung 5 của `chuyen_dong_gia`) khớp với tổng f64 độc lập ≤ 1e-6.
    #[test]
    fn vi_tri_tren_nguoi_gia() {
        use crate::chuyen_dong::TuThe;
        use crate::gia::{chuyen_dong_gia, nhan_vat_gia, CAO, CUOI};
        let (vong, tang) = (12usize, 25usize);
        let nv = nhan_vat_gia(vong, tang);
        let lech = Vec3::new(0.0, 0.01, -0.02);
        for t in [0usize, 7, 12, 24] {
            let k = KhopDinh {
                chi_so: (0..vong).map(|v| (t * vong + v) as u32).collect(),
                trong_so: vec![1.0 / vong as f32; vong],
                lech,
            };
            k.kiem(nv.dinh.len()).unwrap();
            let can = Vec3::new(CUOI * t as f32 / (tang - 1) as f32, CAO, 0.0) + lech;
            assert!(k.vi_tri(&nv.dinh).abs_diff_eq(can, 1e-6), "tầng {t}: {} ≠ {can}", k.vi_tri(&nv.dinh));
        }
        let cd = chuyen_dong_gia(&nv, 16);
        let (mut tt, mut dinh) = (TuThe::default(), Vec::new());
        crate::dong_hoc::tu_the_khung(&nv, &cd, 5, &mut tt);
        crate::lbs::lbs(&nv, &tt, &mut dinh);
        let k = KhopDinh { chi_so: vec![3, 150, 299, 77], trong_so: vec![0.4, 0.3, 0.2, 0.1], lech };
        let can = k.chi_so.iter().zip(&k.trong_so).fold(lech.as_dvec3(), |s, (&i, &w)| {
            s + dinh[i as usize].as_dvec3() * w as f64
        });
        assert!(k.vi_tri(&dinh).as_dvec3().abs_diff_eq(can, 1e-6));
    }
}
