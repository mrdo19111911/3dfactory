//! Vùng má (MAT-5.5): cheekSquint L/R (má đẩy lên), cheekPuff (phồng theo pháp tuyến, môi mím = mặt nạ né môi
//! nên môi đứng yên), và hai núm khoé mouthDimple L/R (khoé lùi vào má), mouthStretch L/R (khoé ra–xuống).
//! Dimple/Stretch thuộc danh sách núm của `VungMoi` (đủ 52 núm qua 8 vùng) nhưng vùng môi không dựng; ở đây
//! chúng là hình sửa kích bằng chính núm đó (`tron` cộng hình sửa của mọi vùng theo w, không theo `nut()`).
//! Mốc = đuôi khớp rigify `cheek.T.{B}` (má trên), `cheek.B.{B}` (giữa má), `lip.T.{B}.001` (khoé miệng).

use crate::kieu::{LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen};
use crate::vung_chung::{ra_vung, NenVung};
use crate::vung_truong::{DatTruong, KieuDoi};
use xuong_mat::tron::lai_theo_bang;

/// Vùng má (MAT-5.5).
pub struct VungMa;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[CheekPuff, CheekSquintLeft, CheekSquintRight]
};

/// Mốc (tên khớp thay thế, `{B}` = L/R): má trên, giữa má, khoé miệng.
pub const MOC_MA_TREN: &[&str] = &["joint_cheek.T.{B}_tail"];
pub const MOC_MA_GIUA: &[&str] = &["joint_cheek.B.{B}_tail"];
pub const MOC_KHOE: &[&str] = &["joint_lip.T.{B}.001_tail", "joint_lips.{B}_head"];
/// Vòng gờ môi (khoé trái → môi trên → khoé phải → môi dưới), tên thay thế; đường né của phồng má.
const VONG_MOI: [&[&str]; 8] = [
    &["joint_lip.T.L.001_tail", "joint_lips.L_head"], &["joint_lip.T.L_tail"], &["joint_lip.T.L_head", "joint_lip.T_head"], &["joint_lip.T.R_tail"],
    &["joint_lip.T.R.001_tail", "joint_lips.R_head"], &["joint_lip.B.R_tail"], &["joint_lip.B.L_head", "joint_lip.B_head"], &["joint_lip.B.L_tail"],
];
/// Bờ mí dưới (góc trong → góc ngoài); đường né của nheo má.
pub const MOC_MI_DUOI: [&str; 5] = ["joint_lid.T.{B}.003_tail", "joint_lid.B.{B}_tail", "joint_lid.B.{B}.001_tail", "joint_lid.B.{B}.002_tail", "joint_lid.B.{B}.003_tail"];

/// Tham số vùng má (mét). Sàn: cheekSquint ≥ 1,5; cheekPuff ≥ 5; Dimple ≥ 3; Stretch ≥ 4 (`bien_do.rs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMa {
    pub nheo: f32,
    pub sigma_nheo: f32,
    /// Né bờ mí dưới khi nheo: hệ số 0 trong `[0]` m, lên 1 ở `[1]` m.
    pub ne_mi: [f32; 2],
    pub phong: f32,
    pub sigma_phong: f32,
    /// Né gờ môi khi phồng (môi mím).
    pub ne_moi: [f32; 2],
    /// Dimple: lõm ở khoé đúng −pháp tuyến đỉnh thô (`KieuDoi::LomPhap`); `lum` = độ lõm theo pháp tuyến thô, ≥ 3 mm
    /// (MAT-5.5) + dư ≥ 5 %, mà combo phồng + lúm + kéo hai bên không có cặp cắt mới > 0,1 mm (lớn hơn → có).
    pub lum: f32,
    pub sigma_lum: f32,
    /// Dải x (m) tính từ khoé về phía giữa miệng nơi hướng lõm pha từ −pháp tuyến đỉnh thô sang hướng tránh ép môi.
    pub pha_trong: [f32; 2],
    pub keo: f32,
    pub sigma_keo: f32,
    /// Vùng chết theo y quanh khoé cho Dimple/Stretch (hai môi chạm nhau đi cùng nhau, xem `DatTruong::chet_y`).
    pub chet_y: f32,
}

impl Default for ThamSoMa {
    fn default() -> Self {
        ThamSoMa {
            nheo: 0.003, sigma_nheo: 0.010, ne_mi: [0.001, 0.010], phong: 0.007, sigma_phong: 0.013, ne_moi: [0.008, 0.018],
            lum: 0.0041, sigma_lum: 0.008, pha_trong: [-0.004, 0.008], keo: 0.005, sigma_keo: 0.009, chet_y: 0.002,
        }
    }
}

/// Mốc vùng má, mỗi mảng [L, R].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MocMa {
    pub tren: [u32; 2],
    pub giua: [u32; 2],
    pub khoe: [u32; 2],
}

/// Dựng vùng má; trả `RaVung` (7 hình sửa) và mốc.
pub fn dung_ma(vao: &VaoVung, ts: &ThamSoMa) -> Result<(RaVung, MocMa), LoiMat> {
    let nen = NenVung::moi(vao)?;
    let moc = MocMa { tren: nen.moc_hai_ben(vao.khop, MOC_MA_TREN)?, giua: nen.moc_hai_ben(vao.khop, MOC_MA_GIUA)?, khoe: nen.moc_hai_ben(vao.khop, MOC_KHOE)? };
    let vong: Vec<u32> = VONG_MOI.iter().map(|t| nen.moc(vao.khop, t)).collect::<Result<_, _>>()?;
    let mi = nen.vi_tri(&nen.chuoi_ben(vao.khop, &MOC_MI_DUOI, "L")?);
    let p = |i: u32| vec![nen.dinh[i as usize]];
    let nheo = DatTruong { ne: vec![mi], ne_kc: ts.ne_mi, ..DatTruong::moi(p(moc.tren[0]), ts.sigma_nheo, KieuDoi::Doi(Vec3::Y), ts.nheo) };
    let (nl, nr) = nen.cap_truong(&nheo);
    let khoe = |s: f32, k: KieuDoi, b: f32| DatTruong { chet_y: ts.chet_y, ..DatTruong::moi(p(moc.khoe[0]), s, k, b) };
    let (ll, lr) = nen.cap_truong(&khoe(ts.sigma_lum, KieuDoi::LomPhap(nen.phap[moc.khoe[0] as usize], ts.pha_trong), ts.lum));
    let (kl, kr) = nen.cap_truong(&khoe(ts.sigma_keo, KieuDoi::Doi(Vec3::new(1.0, -0.8, 0.0)), ts.keo));
    let phong = DatTruong { ne: vec![nen.vi_tri(&vong)], ne_kin: true, ne_kc: ts.ne_moi, ..DatTruong::moi(nen.vi_tri(&moc.giua), ts.sigma_phong, KieuDoi::Phong, ts.phong) };
    let mut ph = nen.truong(&phong);
    nen.doi_xung_giua(&mut ph);
    use NutArkit::*;
    let truong = [
        (CheekPuff, ph), (CheekSquintLeft, nl), (CheekSquintRight, nr), (MouthDimpleLeft, ll), (MouthDimpleRight, lr),
        (MouthStretchLeft, kl), (MouthStretchRight, kr),
    ];
    let theo: Vec<(String, u32)> = [("ma", moc.tren), ("ma.phong", moc.giua), ("ma.khoe", moc.khoe)]
        .iter()
        .flat_map(|(t, m)| [(format!("{t}.L"), m[0]), (format!("{t}.R"), m[1])])
        .collect();
    Ok((ra_vung("ma", &nen.dinh, &theo, &truong), moc))
}

impl VungMat for VungMa {
    fn ten(&self) -> VungTen {
        VungTen::Ma
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_ma(vao, &ThamSoMa::default()).map(|r| r.0)
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[("ma.L", "moi", 0.3), ("ma.R", "moi", 0.3)]
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::vung_gia::{dau_gia_co_moc, kiem_vung_gia};
    use xuong_mat::kieu::Muc;

    #[test]
    fn chay_tren_dau_gia() {
        kiem_vung_gia(&VungMa, 7);
        assert_eq!(VungMa.ten(), VungTen::Ma);
    }

    #[test]
    fn phong_ra_ngoai_moi_dung_yen() {
        let g = dau_gia_co_moc();
        let (ra, moc) = dung_ma(&g.vao(Muc::Phim), &ThamSoMa::default()).unwrap();
        let s = &ra.sua[0];
        let lay = |i: u32| s.hinh.chi_so.iter().position(|&c| c == i).map(|j| Vec3::from(s.hinh.delta_khung[j]));
        let p = g.nv.dinh[moc.giua[0] as usize];
        let d = lay(moc.giua[0]).unwrap();
        assert!(d.dot((p - xuong_mat::gia::TAM_DAU).normalize()) > 0.005, "phồng ra ngoài ≥ 5 mm: {d}");
        assert!(lay(moc.khoe[0]).is_none() && lay(moc.khoe[1]).is_none(), "khoé đứng yên khi phồng");
    }

    /// Lưới cả người: thêm "thân" da phẳng cách đầu 1 m, nhiều đỉnh gấp 4 lần đầu (tâm da tụt xuống dưới cằm,
    /// như Antonia) — má vẫn phồng RA (theo hướng xa tâm đầu), không hóp.
    #[test]
    fn phong_ra_ngoai_khi_tam_da_o_than() {
        use xuong_kieu::kieu::{LoaiBe, NhomLuoi};
        let mut g = dau_gia_co_moc();
        let (n0, t0) = (g.nv.dinh.len() as u32, g.nv.tam.len() as u32);
        let k = ((4 * n0) as f32).sqrt().ceil() as u32;
        for a in 0..k {
            for b in 0..k {
                let x = (a as f32 / (k - 1) as f32 - 0.5) * 0.4;
                g.nv.dinh.push(Vec3::new(x, xuong_mat::gia::TAM_DAU.y - 1.0, (b as f32 / (k - 1) as f32 - 0.5) * 0.3));
            }
        }
        for a in 0..k - 1 {
            for b in 0..k - 1 {
                let i = n0 + a * k + b;
                g.nv.tam.extend([[i, i + k, i + 1], [i + 1, i + k, i + k + 1]]);
            }
        }
        g.nv.nhom.push(NhomLuoi { tam: t0..g.nv.tam.len() as u32, vat_lieu: 0, loai: LoaiBe::Da });
        let (ra, moc) = dung_ma(&g.vao(Muc::Phim), &ThamSoMa::default()).unwrap();
        let s = &ra.sua[0];
        for b in 0..2 {
            let j = s.hinh.chi_so.iter().position(|&c| c == moc.giua[b]).unwrap();
            let p = g.nv.dinh[moc.giua[b] as usize];
            let d = Vec3::from(s.hinh.delta_khung[j]);
            assert!(d.dot((p - xuong_mat::gia::TAM_DAU).normalize()) > 0.005, "bên {b}: phồng ra ngoài ≥ 5 mm: {d}");
        }
    }
}
