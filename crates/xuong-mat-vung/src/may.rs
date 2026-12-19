//! Vùng mày (MAT-5.1): browDown L/R, browInnerUp, browOuterUp L/R.
//! Mốc = đuôi khớp rigify cung mày trên `brow.T.{B}` (ngoài), `.001` (giữa), `.002` (trong). Mỗi núm là một
//! trường uốn không gian trơn (`vung_truong`): Gauss 3D quanh mốc (hạ mày: quanh cả đường mày), né bờ mí trên
//! (`lid.T.{B}`) để mí gần như đứng yên. Trường dựng từ mốc bên trái; bên phải là gương (mốc phải chỉ đặt xương). Lưới chỉ đổi qua hình sửa (`vung_chung::ra_vung`).

use crate::kieu::{LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen};
use crate::vung_chung::{ra_vung, NenVung};
use crate::vung_truong::{DatTruong, KieuDoi};
use xuong_mat::tron::lai_theo_bang;

/// Vùng mày (MAT-5.1).
pub struct VungMay;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[BrowDownLeft, BrowDownRight, BrowInnerUp, BrowOuterUpLeft, BrowOuterUpRight]
};

/// Tên khớp mốc mày (ngoài, giữa, trong); `{B}` = L/R.
pub const MOC_MAY: [&str; 3] = ["joint_brow.T.{B}_tail", "joint_brow.T.{B}.001_tail", "joint_brow.T.{B}.002_tail"];

/// Bờ mí trên (góc ngoài → góc trong) làm đường né.
pub const MOC_MI_TREN: [&str; 5] = ["joint_lid.T.{B}_head", "joint_lid.T.{B}_tail", "joint_lid.T.{B}.001_tail", "joint_lid.T.{B}.002_tail", "joint_lid.T.{B}.003_tail"];

/// Tham số vùng mày. Biên độ (`ha`, `nhuong_*`) = dời ở mốc, viết bằng TỈ LỆ theo bề rộng khe mắt W đo trên lưới
/// nghỉ (góc ngoài → góc trong của chuỗi mí trên), cùng luật sàn MAT-7.2 (mày co giãn theo bề ngang ổ mắt; sàn
/// 0,13 × W = 4 mm / 30 mm của MAT-1.5). Giá trị mặc định = số mm cũ thiết kế cho mắt trung bình W = 30 mm
/// (hạ 5 mm, nâng 6 mm) chia 30, nên mặt trung bình ra đúng như cũ. Kích thước không gian (`sigma`, `ne_mi`) vẫn mét.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMay {
    pub ha: f32,
    pub nhuong_trong: f32,
    pub nhuong_ngoai: f32,
    /// Hạ mày kéo vào giữa: thành phần ngang (tỉ lệ so với thành phần xuống).
    pub ha_vao: f32,
    pub sigma: f32,
    /// Né bờ mí: hệ số 0 trong `[0]` m, lên 1 ở `[1]` m.
    pub ne_mi: [f32; 2],
}

impl Default for ThamSoMay {
    fn default() -> Self {
        ThamSoMay { ha: 5.0 / 30.0, nhuong_trong: 6.0 / 30.0, nhuong_ngoai: 6.0 / 30.0, ha_vao: 0.3, sigma: 0.011, ne_mi: [0.001, 0.012] }
    }
}

/// Dựng vùng mày; trả `RaVung` và mốc [L, R] × (ngoài, giữa, trong).
pub fn dung_may(vao: &VaoVung, ts: &ThamSoMay) -> Result<(RaVung, [[u32; 3]; 2]), LoiMat> {
    let nen = NenVung::moi(vao)?;
    let mut moc = [[0u32; 3]; 2];
    for (k, b) in ["L", "R"].iter().enumerate() {
        moc[k].copy_from_slice(&nen.chuoi_ben(vao.khop, &MOC_MAY, b)?);
    }
    let mi = nen.vi_tri(&nen.chuoi_ben(vao.khop, &MOC_MI_TREN, "L")?);
    let w = rong_khe_mat(&mi);
    let dat = |nguon: &[u32], h: Vec3, bien_do: f32| DatTruong {
        noi: true, ne: vec![mi.clone()], ne_kc: ts.ne_mi, ..DatTruong::moi(nen.vi_tri(nguon), ts.sigma, KieuDoi::Doi(h), bien_do)
    };
    let (dl, dr) = nen.cap_truong(&dat(&moc[0], Vec3::new(-ts.ha_vao, -1.0, 0.0), ts.ha * w));
    let (ol, or) = nen.cap_truong(&dat(&moc[0][..1], Vec3::Y, ts.nhuong_ngoai * w));
    let trong = nen.truong(&dat(&moc[0][2..], Vec3::Y, ts.nhuong_trong * w).hai_ben());
    use NutArkit::*;
    let truong = [(BrowDownLeft, dl), (BrowDownRight, dr), (BrowInnerUp, trong), (BrowOuterUpLeft, ol), (BrowOuterUpRight, or)];
    let ten = ["ngoai", "giua", "trong"];
    let theo: Vec<(String, u32)> = (0..2).flat_map(|k| (0..3).map(move |j| (k, j))).map(|(k, j)| (format!("may.{}.{}", ten[j], ["L", "R"][k]), moc[k][j])).collect();
    Ok((ra_vung("may", &nen.dinh, &theo, &truong), moc))
}

/// W của hai bên [Left, Right] đo trên lưới nghỉ bằng đúng định nghĩa của sàn MAT-7.2.
pub fn rong_khe_hai_ben(vao: &VaoVung) -> Result<[f32; 2], LoiMat> {
    let nen = NenVung::moi(vao)?;
    let mut w = [0.0; 2];
    for (k, b) in ["L", "R"].iter().enumerate() {
        w[k] = rong_khe_mat(&nen.vi_tri(&nen.chuoi_ben(vao.khop, &MOC_MI_TREN, b)?));
    }
    Ok(w)
}

/// Bề rộng khe mắt (m) trên lưới nghỉ: góc ngoài (đầu chuỗi mí trên) → góc trong (cuối chuỗi); định nghĩa chung
/// `xuong_mat::san_do::rong_khe_mat`.
pub fn rong_khe_mat(mi_tren: &[Vec3]) -> f32 {
    match (mi_tren.first(), mi_tren.last()) {
        (Some(a), Some(b)) => xuong_mat::san_do::rong_khe_mat(*a, *b),
        _ => 0.0,
    }
}

impl VungMat for VungMay {
    fn ten(&self) -> VungTen {
        VungTen::May
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_may(vao, &ThamSoMay::default()).map(|r| r.0)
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

    #[test]
    fn chay_tren_dau_gia() {
        kiem_vung_gia(&VungMay, 5);
        assert_eq!(VungMay.ten(), VungTen::May);
    }

    #[test]
    fn may_dung_huong() {
        let g = dau_gia_co_moc();
        let (ra, moc) = dung_may(&g.vao(xuong_mat::kieu::Muc::Phim), &ThamSoMay::default()).unwrap();
        let d = |nut: &str, i: u32| ra.sua.iter().find(|s| s.ten == format!("may.{nut}")).and_then(|s| s.hinh.chi_so.iter().position(|&c| c == i).map(|k| Vec3::from(s.hinh.delta_khung[k])));
        // Biên độ theo tỉ lệ W (đầu giả: W = 24 mm → hạ 4 mm, nâng 4,8 mm).
        let ts = ThamSoMay::default();
        let khop = g.vao(xuong_mat::kieu::Muc::Phim);
        let mi: Vec<Vec3> = MOC_MI_TREN.iter().map(|t| khop.khop.tim(&t.replace("{B}", "L")).unwrap().vi_tri(&g.nv.dinh)).collect();
        let w = rong_khe_mat(&mi);
        assert!(w > 0.024 && w < 0.026, "{w}");
        let ha = d("browDownLeft", moc[0][1]).unwrap();
        assert!(ha.length() > 0.9 * ts.ha * w && ha.y < 0.0, "{ha}");
        assert!(d("browInnerUp", moc[1][2]).unwrap().y > 0.9 * ts.nhuong_trong * w);
        assert!(d("browOuterUpRight", moc[1][0]).unwrap().y > 0.9 * ts.nhuong_ngoai * w);
        assert!(d("browOuterUpRight", moc[0][0]).is_none(), "núm phải không dời mày trái");
    }
}
