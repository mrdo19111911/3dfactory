//! Dựng một khung ngồi: hông ngả, đáy chậu theo đường đi (tỉ lệ lùi hông `lui` của CHÍNH khung đó → đường hông cong
//! được), đặt chân, chúi thân, cổ + đầu bù, tay đưa trước `tay`. Kèm các phép đo trên khung nháp (trọng tâm, cổ chân).

use xuong_dong::gioi_han::goc_khop;
use xuong_dong::huong::q_sang_d;

use super::{day_chau, dc, s5, HONG_TOI_DA, PHAN_HONG};
use crate::di_bo::tay::{tay_ts, ThamSoTay};
use crate::dung_nghi::TAY_NGHI;
use crate::kieu::{
    bat, dat_chan_khung, dat_tinh_tien_tg, dau_nghi, diem_de, q_truc, the_gioi_d, theo_ben, tra_gioi_han, tuy, xoay_the_gioi, Ben,
    BoKhung, ChuyenDong, DichChan, LoiDong, TenVrm, LEN, M3, TRAI, TRUOC, V3,
};

/// Dữ liệu dựng dùng chung mọi khung.
pub(super) struct Dung {
    pub h: usize,
    pub dc0: V3,
    /// Đáy chậu lúc ngồi khi lùi = 0 (ngay trên cổ chân, cao = mặt ghế); lùi `l` dời ra sau `l`·`dui`.
    pub dc_ghe0: V3,
    pub dui: f64,
    pub than: Vec<(usize, f64)>,
    /// Tổng góc chúi tối đa (rad) = tổng giới hạn gập dương các xương thân có mặt + hông.
    pub lam_max: f64,
    /// Cổ, đầu và trọng số chia phần bù (giới hạn ngửa: cổ 40°, đầu 25°).
    pub dau: Vec<(usize, f64)>,
    /// Khoảng z [gót sau nhất, mũi trước nhất] của các điểm tì hai chân (chân đặt yên chỗ nghỉ).
    pub de: (f64, f64),
    /// Biên gập cổ chân dùng (độ) = biên Foot của bảng − 1° dự phòng; không có bảng → +∞.
    pub bien_co_chan: f64,
}

pub(super) fn chuan_bi(k: &BoKhung, cao: f64) -> Result<Dung, LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let p = |t: TenVrm| Ok::<_, LoiDong>(dau_nghi(k, bat(k, t)?));
    let hang0 = 0.5 * (p(TenVrm::LeftUpperLeg)? + p(TenVrm::RightUpperLeg)?);
    let co = 0.5 * (p(TenVrm::LeftFoot)? + p(TenVrm::RightFoot)?);
    let dui = (p(TenVrm::LeftLowerLeg)? - p(TenVrm::LeftUpperLeg)?).length();
    let (dc0, dc_ghe0) = (hang0 - LEN * dc(k)?, V3::new(hang0.x, cao, co.z));
    // Chia λ theo giới hạn gập dương của bảng (spine 45, chest 35, upperChest 25).
    let than: Vec<(usize, f64)> =
        [(TenVrm::Spine, 45.0), (TenVrm::Chest, 35.0), (TenVrm::UpperChest, 25.0)].into_iter().filter_map(|(t, g)| Some((tuy(k, t)?, g))).collect();
    let tong: f64 = than.iter().map(|x| x.1).sum();
    let lam_max = tong.to_radians() + HONG_TOI_DA;
    let than = than.into_iter().map(|(i, g)| (i, g / tong)).collect();
    let dau = [(TenVrm::Neck, 40.0), (TenVrm::Head, 25.0)].into_iter().filter_map(|(t, g)| Some((tuy(k, t)?, g))).collect();
    let mut de = (f64::MAX, f64::MIN);
    for ben in [Ben::Trai, Ben::Phai] {
        let b = diem_de(k, ben)?;
        for x in [Some(b.got), Some(b.de), b.dau_ngon].into_iter().flatten() {
            de = (de.0.min(x.vi_tri.z), de.1.max(x.vi_tri.z));
        }
    }
    let bien_co_chan = tra_gioi_han(TenVrm::LeftFoot).map_or(f64::INFINITY, |b| b.gap.1 - 1.0);
    Ok(Dung { h, dc0, dc_ghe0, dui, than, lam_max, dau, de, bien_co_chan })
}

/// Chia λ: hông nhận min(PHAN_HONG·λ, HONG_TOI_DA) cộng phần thân không gánh nổi; thân nhận phần còn lại.
fn chia_lambda(d: &Dung, lambda: f64) -> (f64, f64) {
    let than_max = d.lam_max - HONG_TOI_DA;
    let hong = (PHAN_HONG * lambda).min(HONG_TOI_DA).max(lambda - than_max);
    (hong, lambda - hong)
}

/// Dựng khung `f` với tiến độ hông `p`, góc chúi tổng `lambda`, tỉ lệ lùi hông `lui`; cổ + đầu ngửa bù ½λ bớt đi `bot`
/// rad (đầu cúi theo thân thêm `bot`; tay để nguyên).
pub(super) fn dat_khung(k: &BoKhung, cd: &mut ChuyenDong, d: &Dung, f: usize, p: f64, lambda: f64, lui: f64, bot: f64) -> Result<(), LoiDong> {
    let (hong, than) = chia_lambda(d, lambda);
    xoay_the_gioi(k, cd, f, d.h, q_truc(TRAI, hong));
    let o = cd.o(f, d.h);
    cd.tinh_tien[o] = glam::Vec3::ZERO;
    let ghe = d.dc_ghe0 - TRUOC * (lui * d.dui);
    let dich = d.dc0 + (ghe - d.dc0) * s5(p);
    let hien = day_chau(k, cd, f)?;
    dat_tinh_tien_tg(k, cd, f, d.h, dich - hien);
    for ben in [Ben::Trai, Ben::Phai] {
        let co = dau_nghi(k, bat(k, theo_ben(ben, TenVrm::LeftFoot))?);
        dat_chan_khung(k, cd, ben, f, &DichChan { co_chan: co, d_ban: M3::IDENTITY, d_ngon: None, huong_goi: TRUOC })?;
    }
    let tong: f64 = d.than.iter().map(|x| x.1).sum::<f64>().max(1e-12);
    for &(i, w) in &d.than {
        xoay_the_gioi(k, cd, f, i, q_truc(TRAI, w / tong * than));
    }
    let td: f64 = d.dau.iter().map(|x| x.1).sum::<f64>().max(1e-12);
    for &(i, w) in &d.dau {
        xoay_the_gioi(k, cd, f, i, q_truc(TRAI, -((0.5 * lambda).min(0.95 * td.to_radians()) - bot).max(0.0) * w / td));
    }
    Ok(())
}

/// Đặt tay khung `f`: tay nghỉ (`TAY_NGHI`) đưa ra trước `tay` rad so với thân (khuỷu quay theo bản lề thật trong
/// `tay_ts`). Dựng trên clip nháp 1 khung chép từ khung `f` rồi chép lại (tay_ts chỉ nhận cả clip).
pub(super) fn dat_tay(k: &BoKhung, cd: &mut ChuyenDong, f: usize, tay: f64) -> Result<(), LoiDong> {
    let n = k.so_xuong();
    let mut c = ChuyenDong::nghi(k, 1, cd.fps, "ngoi");
    for i in 0..n {
        let (o, oc) = (c.o(0, i), cd.o(f, i));
        c.xoay[o] = cd.xoay[oc];
        c.tinh_tien[o] = cd.tinh_tien[oc];
    }
    tay_ts(k, &mut c, &[0.0], &ThamSoTay { lech_vung: tay, ..TAY_NGHI })?;
    for i in 0..n {
        let o = cd.o(f, i);
        cd.xoay[o] = c.xoay[c.o(0, i)];
    }
    Ok(())
}

/// Khung nháp 1 khung ở (p, λ, lùi, tay).
fn nhap(k: &BoKhung, d: &Dung, p: f64, lambda: f64, lui: f64, tay: Option<f64>, bot: f64) -> Result<ChuyenDong, LoiDong> {
    let mut cd = ChuyenDong::nghi(k, 1, 30.0, "ngoi");
    dat_khung(k, &mut cd, d, 0, p, lambda, lui, bot)?;
    if let Some(t) = tay {
        tay_ts(k, &mut cd, &[0.0], &ThamSoTay { lech_vung: t, ..TAY_NGHI })?;
    }
    Ok(cd)
}

/// z trọng tâm (de Leva, tay nghỉ đưa trước `tay` rad như clip cuối) của tư thế (p, λ, lùi, bù đầu).
pub(super) fn z_trong_tam(k: &BoKhung, d: &Dung, p: f64, lambda: f64, lui: f64, tay: f64, bot: f64) -> Result<f64, LoiDong> {
    let cd = nhap(k, d, p, lambda, lui, Some(tay), bot)?;
    Ok(super::tam::trong_tam_de_leva(k, &the_gioi_d(k, &cd, 0)).z)
}

/// Góc gập cổ chân (độ, lớn nhất hai bên) ở khung `f`.
pub(super) fn gap_co_chan(k: &BoKhung, cd: &ChuyenDong, f: usize) -> Result<f64, LoiDong> {
    let mut goc = f64::MIN;
    for t in [TenVrm::LeftFoot, TenVrm::RightFoot] {
        let (i, Some(gh)) = (bat(k, t)?, tra_gioi_han(t)) else { continue };
        goc = goc.max(goc_khop(k, &gh, i, q_sang_d(cd.xoay[cd.o(f, i)]))[1]);
    }
    Ok(goc)
}

/// Gập cổ chân (độ) của tư thế (p, λ, lùi) — không phụ thuộc tay, đầu.
pub(super) fn co_chan(k: &BoKhung, d: &Dung, p: f64, lambda: f64, lui: f64) -> Result<f64, LoiDong> {
    gap_co_chan(k, &nhap(k, d, p, lambda, lui, None, 0.0)?, 0)
}

/// Mức vượt giới hạn khớp lớn nhất (độ) của hai tay (đòn, cánh tay, cẳng tay, bàn tay) khi đưa trước `tay` rad, so với
/// bảng giới hạn thu hẹp 1° mỗi phía (góc tay đo so với xương cha nên không phụ thuộc λ, p).
pub(super) fn tay_vuot(k: &BoKhung, d: &Dung, tay: f64) -> Result<f64, LoiDong> {
    use TenVrm::*;
    let cd = nhap(k, d, 1.0, 0.0, 0.0, Some(tay), 0.0)?;
    let mut vuot = 0.0f64;
    for t in [LeftShoulder, LeftUpperArm, LeftLowerArm, LeftHand, RightShoulder, RightUpperArm, RightLowerArm, RightHand] {
        let (Some(i), Some(g)) = (tuy(k, t), tra_gioi_han(t)) else { continue };
        let hep = |(a, b): (f64, f64)| (a + 1.0, b - 1.0);
        let g = xuong_dong::kieu::GioiHanKhop { ten: g.ten, xoan: hep(g.xoan), gap: hep(g.gap), dang: hep(g.dang) };
        let goc = goc_khop(k, &g, i, q_sang_d(cd.xoay[cd.o(0, i)]));
        vuot = vuot.max(xuong_dong::gioi_han::vuot_thanh_phan(&g, goc).iter().cloned().fold(0.0, f64::max));
    }
    Ok(vuot)
}
