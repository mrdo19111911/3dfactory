//! Lớp nền gỡ cài của đường L3 (MAT-6.1 × MAT-5.6/5.7, quyết định "cho code tự gỡ"): lưới nghỉ các vùng dùng đã GỠ
//! cặp môi cài sẵn (`xuong_mat_vung::dung_mat::chuan_bi_luoi`), còn khớp L3 + hình sửa 6.2 so golden trên lưới GỐC.
//! Đường L3 vì thế = LBS trên lưới gốc (đầu xương trên gốc) + hình sửa (khung đỉnh của gốc) + delta gỡ cài cộng SAU
//! như lớp nền cố định (không trộn theo trọng số): mọi núm = 0 → đúng lưới đã gỡ; trừ lớp nền → đúng số so golden.
//! `dich_tren_go` đổi dáng ấy thành hình đích trên lưới ĐÃ GỠ để nguồn L3 lái trong bộ trộn chung (cùng lưới nghỉ
//! với 8 vùng) mà vẫn ra đúng dáng của đường L3 ở w = 1.

use crate::gia_luoi::lbs_gia;
use crate::kieu::{Da, Hinh, HinhSua, KhungDinh, LoiMat, Trs, Vec3};

/// Lưới gốc + delta gỡ cài (cùng chỉ số, delta = đã gỡ − gốc).
#[derive(Clone, Copy, Debug)]
pub struct NenGo<'a> {
    pub goc: &'a [Vec3],
    pub delta: &'a [Vec3],
}

impl<'a> NenGo<'a> {
    /// Lỗi: độ dài lệch, toạ độ không hữu hạn.
    pub fn moi(goc: &'a [Vec3], delta: &'a [Vec3]) -> Result<Self, LoiMat> {
        if goc.len() != delta.len() {
            return Err(LoiMat::KichThuoc { vat: "delta gỡ cài".into(), can: goc.len(), co: delta.len() });
        }
        if !goc.iter().chain(delta).all(|p| p.is_finite()) {
            return Err(LoiMat::Khac("lưới gốc / delta gỡ cài không hữu hạn".into()));
        }
        Ok(NenGo { goc, delta })
    }

    /// Lưới nghỉ đã gỡ = gốc + delta.
    pub fn nghi(&self) -> Vec<Vec3> {
        self.goc.iter().zip(self.delta).map(|(p, d)| *p + *d).collect()
    }

    /// Dáng đường L3: LBS trên GỐC với tư thế `xuong` (đầu xương `dau_goc` trên gốc) + các hình sửa `sua` ở w = 1
    /// (khung đỉnh `khung_goc` của gốc) + delta gỡ cài. `xuong` rỗng, `sua` rỗng → đúng lưới đã gỡ.
    /// Lỗi: da / khung lệch độ dài, chỉ số xương hoặc đỉnh vượt.
    pub fn dang(&self, da: &Da, dau_goc: &[Vec3], xuong: &[(u32, Trs)], sua: &[HinhSua], khung_goc: &[KhungDinh]) -> Result<Vec<Vec3>, LoiMat> {
        let n = self.goc.len();
        da.kiem(n, dau_goc.len())?;
        if let Some(&(b, _)) = xuong.iter().find(|(b, _)| *b as usize >= dau_goc.len()) {
            return Err(LoiMat::KichThuoc { vat: "tư thế: chỉ số xương".into(), can: dau_goc.len(), co: b as usize + 1 });
        }
        let mut p = lbs_gia(self.goc, da, dau_goc, xuong);
        for s in sua {
            let h = &s.hinh;
            if h.chi_so.len() != h.delta_khung.len() {
                return Err(LoiMat::KichThuoc { vat: format!("{}.delta_khung", s.ten), can: h.chi_so.len(), co: h.delta_khung.len() });
            }
            for (&i, d) in h.chi_so.iter().zip(&h.delta_khung) {
                let (Some(k), true) = (khung_goc.get(i as usize), (i as usize) < n) else {
                    return Err(LoiMat::KichThuoc { vat: format!("{}.chi_so / khung", s.ten), can: n.min(khung_goc.len()), co: i as usize + 1 });
                };
                p[i as usize] += k.vao_the_gioi(*d);
            }
        }
        p.iter_mut().zip(self.delta).for_each(|(a, d)| *a += *d);
        Ok(p)
    }

    /// Hình đích trên lưới đã gỡ: delta = `dang` − (gốc + delta gỡ), chỉ giữ đỉnh khác 0. Lỗi: `dang` lệch độ dài.
    pub fn dich_tren_go(&self, ten: &str, dang: &[Vec3]) -> Result<Hinh, LoiMat> {
        if dang.len() != self.goc.len() {
            return Err(LoiMat::KichThuoc { vat: "dáng đường L3".into(), can: self.goc.len(), co: dang.len() });
        }
        let mut h = Hinh { ten: ten.into(), chi_so: Vec::new(), delta: Vec::new() };
        for (i, ((q, p), d)) in dang.iter().zip(self.goc).zip(self.delta).enumerate() {
            let v = *q - (*p + *d);
            if v != Vec3::ZERO {
                h.chi_so.push(i as u32);
                h.delta.push(v);
            }
        }
        Ok(h)
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::NutArkit;
    use xuong_kieu::kieu::Quat;

    #[test]
    fn nghi_va_dang_khong_num() {
        let goc = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let delta = [Vec3::ZERO, Vec3::new(0.0, 0.0004, 0.0), Vec3::ZERO];
        let ng = NenGo::moi(&goc, &delta).unwrap();
        let da = Da { con_tro: vec![0, 1, 2, 3], xuong: vec![0, 0, 0], trong_so: vec![1.0; 3] };
        let p = ng.dang(&da, &[Vec3::ZERO], &[], &[], &[]).unwrap();
        assert_eq!(p, ng.nghi(), "mọi núm = 0 → lưới đã gỡ");
        assert!(ng.dich_tren_go("x", &p).unwrap().chi_so.is_empty());
        // Xoay quanh gốc trên lưới GỐC rồi cộng nền: nền không bị xoay.
        let trs = Trs { r: Quat::from_rotation_z(0.5), ..Trs::DON_VI };
        let q = ng.dang(&da, &[Vec3::ZERO], &[(0, trs)], &[], &[]).unwrap();
        assert!((q[1] - (trs.r * Vec3::X + delta[1])).length() < 1e-7);
        let khung = [KhungDinh { t: Vec3::Y, b: Vec3::Z, n: Vec3::X }; 3];
        let s = HinhSua { ten: "s".into(), kich: vec![(NutArkit::MouthSmileLeft, 1.0)], hinh: crate::kieu::HinhKhung { chi_so: vec![2], delta_khung: vec![[0.0, 0.0, 0.001]] } };
        let r = ng.dang(&da, &[Vec3::ZERO], &[], &[s], &khung).unwrap();
        assert!((r[2] - (Vec3::Y + Vec3::new(0.001, 0.0, 0.0))).length() < 1e-7);
        let h = ng.dich_tren_go("y", &r).unwrap();
        assert_eq!(h.chi_so, vec![2]);
    }

    #[test]
    fn loi_dau_vao() {
        let goc = [Vec3::ZERO; 2];
        assert!(NenGo::moi(&goc, &[Vec3::ZERO]).is_err());
        assert!(NenGo::moi(&goc, &[Vec3::NAN, Vec3::ZERO]).is_err());
        let ng = NenGo::moi(&goc, &goc).unwrap();
        let da = Da { con_tro: vec![0, 1, 2], xuong: vec![0, 0], trong_so: vec![1.0; 2] };
        assert!(ng.dang(&da, &[Vec3::ZERO], &[(3, Trs::DON_VI)], &[], &[]).is_err());
        assert!(ng.dich_tren_go("z", &[Vec3::ZERO]).is_err());
    }
}
