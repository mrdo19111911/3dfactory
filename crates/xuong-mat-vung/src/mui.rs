//! Vùng mũi (MAT-5.4): noseSneer L/R — nhăn mũi, cánh mũi kéo lên.
//! Mốc = đuôi khớp rigify `nose.{B}` (cánh mũi). Trường uốn không gian trơn (`vung_truong`): dời lên và hơi về
//! sau, Gauss 3D quanh cánh mũi (mặt ngoài và mặt trong lỗ mũi đi cùng nhau); bên phải là gương hàm bên trái.

use crate::kieu::{LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen};
use crate::vung_chung::{ra_vung, NenVung};
use crate::vung_truong::{DatTruong, KieuDoi};
use xuong_mat::tron::lai_theo_bang;

/// Vùng mũi (MAT-5.4).
pub struct VungMui;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[NoseSneerLeft, NoseSneerRight]
};

/// Tên khớp mốc cánh mũi; `{B}` = L/R.
pub const MOC_MUI: &str = "joint_nose.{B}_tail";

/// Tham số vùng mũi (mét). Sàn kế hoạch: cánh mũi lên ≥ 2,5 mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMui {
    /// Dời ở cánh mũi.
    pub bien_do: f32,
    /// Thành phần lùi về sau (−z) so với thành phần lên.
    pub lui: f32,
    pub sigma: f32,
}

impl Default for ThamSoMui {
    fn default() -> Self {
        ThamSoMui { bien_do: 0.004, lui: 0.3, sigma: 0.007 }
    }
}

/// Dựng vùng mũi; trả `RaVung` và mốc cánh mũi [L, R].
pub fn dung_mui(vao: &VaoVung, ts: &ThamSoMui) -> Result<(RaVung, [u32; 2]), LoiMat> {
    let nen = NenVung::moi(vao)?;
    let moc = nen.moc_hai_ben(vao.khop, &[MOC_MUI])?;
    let dat = DatTruong::moi(nen.vi_tri(&moc[..1]), ts.sigma, KieuDoi::Doi(Vec3::new(0.0, 1.0, -ts.lui)), ts.bien_do);
    let (l, r) = nen.cap_truong(&dat);
    let theo = [("mui.L".to_string(), moc[0]), ("mui.R".to_string(), moc[1])];
    Ok((ra_vung("mui", &nen.dinh, &theo, &[(NutArkit::NoseSneerLeft, l), (NutArkit::NoseSneerRight, r)]), moc))
}

impl VungMat for VungMui {
    fn ten(&self) -> VungTen {
        VungTen::Mui
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_mui(vao, &ThamSoMui::default()).map(|r| r.0)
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
    use crate::vung_gia::{dau_gia_co_moc, kiem_vung_gia};
    use xuong_mat::kieu::Muc;

    #[test]
    fn chay_tren_dau_gia() {
        kiem_vung_gia(&VungMui, 2);
        assert_eq!(VungMui.ten(), VungTen::Mui);
    }

    #[test]
    fn canh_mui_len_doi_xung() {
        let g = dau_gia_co_moc();
        let (ra, moc) = dung_mui(&g.vao(Muc::Phim), &ThamSoMui::default()).unwrap();
        let lay = |k: usize, i: u32| {
            let s = &ra.sua[k];
            s.hinh.chi_so.iter().position(|&c| c == i).map(|j| Vec3::from(s.hinh.delta_khung[j]))
        };
        let (l, r) = (lay(0, moc[0]).unwrap(), lay(1, moc[1]).unwrap());
        assert!(l.y > 0.0025 && r.y > 0.0025, "{l} {r}");
        assert!((l.x + r.x).abs() < 1e-5 && (l.y - r.y).abs() < 1e-5, "gương: {l} {r}");
    }

    #[test]
    fn dau_vao_xau_tra_loi() {
        let mut g = dau_gia_co_moc();
        assert!(dung_mui(&xuong_mat::gia::dau_gia().vao(Muc::Phim), &ThamSoMui::default()).is_err(), "thiếu khớp mũi");
        g.nv.dinh[0] = Vec3::NAN;
        assert!(VungMui.dung(&g.vao(Muc::Phim)).is_err());
        g.nv.dinh.clear();
        assert!(VungMui.dung(&g.vao(Muc::Phim)).is_err());
    }
}
