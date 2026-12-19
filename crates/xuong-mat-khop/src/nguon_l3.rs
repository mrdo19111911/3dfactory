//! Nguồn L3 — "vùng thứ 9" của mặt mức phim (MAT-7.1, điều phối chọn đề nghị A): xương phim MAT-4.3 + trọng số
//! MAT-4.4 + tư thế khớp L3 MAT-6.1 + hình sửa phần dư MAT-6.2, CHỈ cho 4 núm chưa vùng nào dựng (mouthSmile L/R,
//! mouthFrown L/R). Mọi núm khác giữ ở 8 vùng đã đạt; dòng khớp / hình sửa của núm khác bị bỏ để không núm nào bị
//! lái hai lần. Hình sửa 6.2 (khung đỉnh của lưới nghỉ) được đổi ra hệ thế giới khi dựng — cùng quy ước `RaVung::sua`.

use crate::kieu::{BangLai, Da, HinhKhung, HinhSua, KhungDinh, LoiMat, NutArkit, RaVung, Trs, TrongNut, VungMat};
use xuong_mat::kieu::{VaoVung, VungTen, XuongMat};
use xuong_mat::tron::lai_theo_bang;

/// Bốn núm nguồn L3 lái ở mặt phim.
pub const NUT_NGUON_L3: [NutArkit; 4] = [NutArkit::MouthSmileLeft, NutArkit::MouthSmileRight, NutArkit::MouthFrownLeft, NutArkit::MouthFrownRight];

/// Vùng nguồn L3: lái bằng bảng (`lai_theo_bang`); không dựng từ `VaoVung` mà bằng `ra_nguon_l3`.
pub struct VungL3;

impl VungMat for VungL3 {
    fn ten(&self) -> VungTen {
        VungTen::Moi
    }
    fn nut(&self) -> &'static [NutArkit] {
        &NUT_NGUON_L3
    }
    fn dung(&self, _vao: &VaoVung) -> Result<RaVung, LoiMat> {
        Err(LoiMat::ThieuDuLieu("nguồn L3: dựng bằng nguon_l3::ra_nguon_l3 (cần khớp MAT-6.1 + hình sửa MAT-6.2)".into()))
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

/// `RaVung` của nguồn L3. `xuong` = danh sách xương đúng chỉ số của `da` (xương thân: khớp cố định, không bao giờ
/// dời); `khop` = (núm, tư thế khớp MAT-6.1 `KhopXuong::xuong`); `sua` = hình sửa MAT-6.2 theo `khung` (khung đỉnh
/// lưới nghỉ, độ dài = số đỉnh). Núm ngoài `NUT_NGUON_L3` bị bỏ (kể cả hình sửa có núm kích ngoài bộ).
/// Lỗi: chỉ số xương / đỉnh vượt, delta lệch độ dài.
pub fn ra_nguon_l3(xuong: Vec<XuongMat>, da: Da, khop: &[(NutArkit, &[(u32, Trs)])], sua: &[HinhSua], khung: &[KhungDinh]) -> Result<RaVung, LoiMat> {
    let (n, so) = (khung.len(), xuong.len());
    da.kiem(n, so)?;
    let thuoc = |k: NutArkit| NUT_NGUON_L3.contains(&k);
    let mut bang = BangLai::default();
    for (nut, ds) in khop.iter().filter(|(k, _)| thuoc(*k)) {
        for &(b, trs) in ds.iter() {
            let b16 = u16::try_from(b).ok().filter(|&x| (x as usize) < so).ok_or_else(|| LoiMat::KichThuoc { vat: "khớp: chỉ số xương".into(), can: so, co: b as usize + 1 })?;
            bang.dong.push((*nut, b16, trs));
        }
    }
    let mut ra_sua = Vec::new();
    for s in sua.iter().filter(|s| !s.kich.is_empty() && s.kich.iter().all(|(k, _)| thuoc(*k))) {
        let h = &s.hinh;
        if h.chi_so.len() != h.delta_khung.len() {
            return Err(LoiMat::KichThuoc { vat: format!("{}.delta_khung", s.ten), can: h.chi_so.len(), co: h.delta_khung.len() });
        }
        let mut hinh = HinhKhung::default();
        for (&i, d) in h.chi_so.iter().zip(&h.delta_khung) {
            let k = khung.get(i as usize).ok_or_else(|| LoiMat::KichThuoc { vat: format!("{}.chi_so", s.ten), can: n, co: i as usize + 1 })?;
            hinh.chi_so.push(i);
            hinh.delta_khung.push(k.vao_the_gioi(*d).to_array());
        }
        ra_sua.push(HinhSua { ten: format!("l3.{}", s.ten), kich: s.kich.clone(), hinh });
    }
    Ok(RaVung { xuong, da, bang, sua: ra_sua })
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::Vec3;
    use xuong_kieu::kieu::{KhopDinh, Quat};
    use xuong_mat::kieu::KHONG_CHA;

    fn mot_xuong() -> (Vec<XuongMat>, Da, Vec<KhungDinh>) {
        let x = XuongMat { ten: "a".into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(Vec3::ZERO), duoi: KhopDinh::co_dinh(Vec3::Y) };
        let da = Da { con_tro: vec![0, 1, 2], xuong: vec![0, 0], trong_so: vec![1.0, 1.0] };
        (vec![x], da, vec![KhungDinh { t: Vec3::Y, b: Vec3::Z, n: Vec3::X }; 2])
    }

    #[test]
    fn chi_giu_4_num_va_doi_khung() {
        let (x, da, khung) = mot_xuong();
        let trs = Trs { r: Quat::from_rotation_z(0.1), ..Trs::DON_VI };
        let khop: [(NutArkit, &[(u32, Trs)]); 2] = [(NutArkit::MouthSmileLeft, &[(0, trs)]), (NutArkit::EyeBlinkLeft, &[(0, trs)])];
        let h = HinhKhung { chi_so: vec![1], delta_khung: vec![[0.0, 0.0, 0.002]] };
        let sua = [
            HinhSua { ten: "s".into(), kich: vec![(NutArkit::MouthSmileLeft, 1.0)], hinh: h.clone() },
            HinhSua { ten: "b".into(), kich: vec![(NutArkit::EyeBlinkLeft, 1.0)], hinh: h },
        ];
        let ra = ra_nguon_l3(x, da, &khop, &sua, &khung).unwrap();
        assert_eq!(ra.bang.dong.len(), 1);
        assert_eq!(ra.bang.dong[0].0, NutArkit::MouthSmileLeft);
        assert_eq!(ra.sua.len(), 1);
        assert_eq!(ra.sua[0].hinh.delta_khung[0], [0.002, 0.0, 0.0], "khung (y, z, x): n·0,002 = x");
    }

    #[test]
    fn loi_chi_so() {
        let (x, da, khung) = mot_xuong();
        let khop: [(NutArkit, &[(u32, Trs)]); 1] = [(NutArkit::MouthFrownLeft, &[(5, Trs::DON_VI)])];
        assert!(ra_nguon_l3(x.clone(), da.clone(), &khop, &[], &khung).is_err());
        let s = HinhSua { ten: "s".into(), kich: vec![(NutArkit::MouthFrownLeft, 1.0)], hinh: HinhKhung { chi_so: vec![9], delta_khung: vec![[0.0; 3]] } };
        assert!(ra_nguon_l3(x, da, &[], &[s], &khung).is_err());
    }
}
