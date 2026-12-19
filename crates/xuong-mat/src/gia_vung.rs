//! Vùng GIẢ cài `VungMat` trên đầu giả: dùng 12 xương giả, lái jawOpen + mouthSmileLeft/Right.
//! Để `tron`/`nuong` và các crate con thử độc lập trước khi có 8 vùng thật (`xuong-mat-vung`).

use crate::gia::DauGia;
use crate::kieu::{BangLai, LoiMat, NutArkit, RaVung, TrongNut, VaoVung, VungMat, VungTen};
use crate::tron::lai_theo_bang;
use xuong_kieu::kieu::{Da, Quat, Trs, Vec3};

/// Vùng giả "môi + hàm".
pub struct VungGia {
    /// Xương giả (lấy từ `DauGia::xuong`).
    pub dau: DauGia,
}

const NUT: [NutArkit; 3] = [NutArkit::JawOpen, NutArkit::MouthSmileLeft, NutArkit::MouthSmileRight];

impl VungMat for VungGia {
    fn ten(&self) -> VungTen {
        VungTen::Moi
    }
    fn nut(&self) -> &'static [NutArkit] {
        &NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        let xuong = self.dau.xuong.clone();
        let dinh = &vao.luoi.dinh;
        let (ham, _) = vao.nhom.nhom("DEF-jaw").ok_or_else(|| LoiMat::ThieuDuLieu("DEF-jaw".into()))?;
        let mut da = Da { con_tro: vec![0], ..Default::default() };
        let khoe = [10usize, 11].map(|b| xuong[b].dau.vi_tri(vao.nen_goc));
        for (i, p) in dinh.iter().enumerate() {
            let i = i as u32;
            let mut hang: Vec<(u32, f32)> = if ham.binary_search(&i).is_ok() {
                vec![(1, 1.0)]
            } else if self.dau.khoang[1].contains(&i) {
                vec![(2, 1.0)]
            } else if self.dau.khoang[2].contains(&i) {
                vec![(3, 1.0)]
            } else {
                vec![(0, 1.0)]
            };
            for (k, c) in khoe.iter().enumerate() {
                let w = (1.0 - p.distance(*c) / 0.015).max(0.0);
                if w > 0.0 && hang[0].0 == 0 {
                    hang = vec![(10 + k as u32, w), (0, 1.0 - w)];
                }
            }
            hang.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (x, w) in hang.into_iter().filter(|h| h.1 > 0.0) {
                da.xuong.push(x);
                da.trong_so.push(w);
            }
            da.con_tro.push(da.xuong.len() as u32);
        }
        let dich = |t: Vec3| Trs { t, ..Trs::DON_VI };
        let bang = BangLai {
            dong: vec![
                (NutArkit::JawOpen, 1, Trs { r: Quat::from_rotation_x(0.3), ..Trs::DON_VI }),
                (NutArkit::MouthSmileLeft, 10, dich(Vec3::new(0.002, 0.004, -0.001))),
                (NutArkit::MouthSmileRight, 11, dich(Vec3::new(-0.002, 0.004, -0.001))),
            ],
        };
        Ok(RaVung { xuong, da, bang, sua: Vec::new() })
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::dau_gia;
    use crate::kieu::Muc;

    #[test]
    fn dung_va_lai() {
        let v = VungGia { dau: dau_gia() };
        let ra = v.dung(&v.dau.vao(Muc::Game)).unwrap();
        assert_eq!(ra.da.so_dinh(), v.dau.nv.dinh.len());
        let mut w = [0.0; 52];
        w[NutArkit::JawOpen.chi_so()] = 1.0;
        let mut tt = vec![Trs::DON_VI; ra.xuong.len()];
        v.lai(&ra, &w, &mut tt);
        assert!(tt[1].r.angle_between(Quat::IDENTITY) > 0.29);
        assert_eq!(tt[0], Trs::DON_VI);
    }
}
