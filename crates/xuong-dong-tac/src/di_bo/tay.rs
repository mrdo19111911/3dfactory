//! Tay khi đi: hạ dọc thân, xoắn cho mặt phẳng gập khuỷu nhìn ra trước, vung ngược pha chân cùng bên, khuỷu
//! gập tới góc tuyệt đối, nắm hờ nếu có ngón. Port `_tay` của `_dong_di.py`.

use std::f64::consts::PI;

use super::chan::pha_ben;
use crate::ban_le_that::ban_le_that;
use crate::kieu::{
    bat, co_ngon, dat_canh_tay, nam_tay, q_ha_tay, q_truc, q_xoan_ve, theo_ben, xoay_the_gioi, Ben, BoKhung,
    ChuyenDong, LoiDong, TenVrm, TRAI, TRUOC,
};

/// Cánh tay chếch ra ngoài so với phương thẳng đứng (rad).
pub const TAY_NGOAI: f64 = 9.0 * PI / 180.0;
/// Biên độ vung tay (rad).
pub const VUNG_TAY: f64 = 18.0 * PI / 180.0;
/// Góc khuỷu TUYỆT ĐỐI nền và biên độ (rad): 8°…24°.
pub const KHUYU_NEN: f64 = 16.0 * PI / 180.0;
pub const KHUYU_VUNG: f64 = 8.0 * PI / 180.0;

/// Tham số tay (rad): chếch ngoài, biên độ vung, lệch vung (dương = ra trước), khuỷu nền/biên độ, mức nắm nền/biên độ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoTay {
    pub ngoai: f64,
    pub vung: f64,
    pub lech_vung: f64,
    pub khuyu_nen: f64,
    pub khuyu_vung: f64,
    pub nam_nen: f64,
    pub nam_vung: f64,
}

/// Tham số tay của dáng đi (như Python).
pub const TAY_DI: ThamSoTay = ThamSoTay {
    ngoai: TAY_NGOAI,
    vung: VUNG_TAY,
    lech_vung: -3.0 * PI / 180.0,
    khuyu_nen: KHUYU_NEN,
    khuyu_vung: KHUYU_VUNG,
    nam_nen: 0.28,
    nam_vung: 0.06,
};

/// Đặt hai tay theo pha `t[f]` (đã cộng PHA_THAN).
pub fn tay(k: &BoKhung, cd: &mut ChuyenDong, t: &[f64]) -> Result<(), LoiDong> {
    tay_ts(k, cd, t, &TAY_DI)
}

/// Như `tay` với tham số `p` (dùng chung cho chạy).
pub fn tay_ts(k: &BoKhung, cd: &mut ChuyenDong, t: &[f64], p: &ThamSoTay) -> Result<(), LoiDong> {
    if t.len() != cd.so_khung {
        return Err(LoiDong::ThamSoSai(format!("tay: {} pha ≠ {} khung", t.len(), cd.so_khung)));
    }
    let ngon = co_ngon(k);
    for ben in [Ben::Trai, Ben::Phai] {
        let b = |x: TenVrm| bat(k, theo_ben(ben, x));
        let (tren, giua, duoi) = (b(TenVrm::LeftUpperArm)?, b(TenVrm::LeftLowerArm)?, b(TenVrm::LeftHand)?);
        // Bản lề THẬT của khung (khung gần thẳng → trục lý tưởng cũ); khuỷu chỉ quay quanh trục này.
        let bl = ban_le_that(k, tren, giua, duoi, TRUOC)?;
        let q_ha = q_ha_tay(k, ben, p.ngoai)?;
        // Xoắn cánh tay trên cho mặt phẳng gập thật nhìn ra trước (không bẻ ngang khuỷu).
        let q_ha = q_xoan_ve(k, tren, giua, bl.truc_xoan(), q_ha, TRUOC) * q_ha;
        for (f, &t) in t.iter().enumerate() {
            let u = pha_ben(ben, t);
            let vung = p.lech_vung - p.vung * (2.0 * PI * u).cos(); // dương = ra trước
            dat_canh_tay(k, cd, f, ben, q_truc(TRAI, -vung) * q_ha)?;
            let khuyu = p.khuyu_nen - p.khuyu_vung * (2.0 * PI * (u - 0.05)).cos();
            xoay_the_gioi(k, cd, f, giua, bl.q_gap(khuyu));
            if ngon {
                nam_tay(k, cd, f, ben, p.nam_nen + p.nam_vung * (2.0 * PI * u).cos());
            }
        }
    }
    Ok(())
}
