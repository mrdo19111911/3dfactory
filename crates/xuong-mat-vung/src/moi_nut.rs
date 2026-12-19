//! Ghép trường w = 1 của 14 núm môi (trừ MouthClose): trường gốc (`moi_truong`), Press = ép + khép mép (cặp L/R
//! dựng một lần rồi đối xứng hoá với nhau), Shrug = dời + giữ mép (`moi_khep`).

use crate::kieu::{LoiMat, NutArkit, Vec3};
use crate::moi_guong::doi_xung_cap;
use crate::moi_khep::{ep_khep, giu_mep};
use crate::moi_kieu::{em, HinhMoi, NUT_MOI};
use crate::moi_truong::truong;

/// Cặp Press (trái, phải), gương nhau đúng.
fn cap_press(h: &HinhMoi, dinh: &[Vec3]) -> Result<(Vec<Vec3>, Vec<Vec3>), LoiMat> {
    let mut l = ep_khep(h, dinh, &truong(h, dinh, NutArkit::MouthPressLeft)?, 1.0)?;
    let mut r = ep_khep(h, dinh, &truong(h, dinh, NutArkit::MouthPressRight)?, -1.0)?;
    doi_xung_cap(&mut l, &mut r, &h.guong);
    Ok((l, r))
}

/// Funnel: ngoài lỗ phễu (|u| từ `pheu_u` tới 2·`pheu_u`, đường nối mềm) cộng trường khép K — lưới nghỉ đã gỡ cài có khe
/// sẵn nhỏ dọc đường khép (không còn chỗ cài bịt), nên không khép thì lỗ phễu thông ngang ra khe đó (rộng/cao vượt).
fn pheu_khep(h: &HinhMoi, mut d: Vec<Vec3>) -> Vec<Vec3> {
    d.iter_mut().zip(khep_pheu(h)).for_each(|(v, k)| *v += k);
    d
}

/// Phần khép K của Funnel (ngoài lỗ phễu): `h.khep` × em((|u| − `pheu_u`) / `pheu_u`) — để bớt khi Close cũng khép.
pub fn khep_pheu(h: &HinhMoi) -> Vec<Vec3> {
    let pu = h.ts.pheu_u.max(1e-6);
    h.khep.iter().enumerate().map(|(i, k)| *k * em((h.u.get(i).map_or(0.0, |u| u.abs()) - pu) / pu)).collect()
}

/// Trường w = 1 của một núm (không phải MouthClose).
pub fn truong_nut(h: &HinhMoi, dinh: &[Vec3], n: NutArkit) -> Result<Vec<Vec3>, LoiMat> {
    use NutArkit::*;
    match n {
        MouthShrugLower | MouthShrugUpper => giu_mep(h, dinh, &truong(h, dinh, n)?),
        MouthPressLeft => Ok(cap_press(h, dinh)?.0),
        MouthPressRight => Ok(cap_press(h, dinh)?.1),
        MouthFunnel => Ok(pheu_khep(h, truong(h, dinh, n)?)),
        _ => truong(h, dinh, n),
    }
}

/// Trường w = 1 của 14 núm theo thứ tự `NUT_MOI` (bỏ MouthClose); cặp Press chỉ dựng một lần.
pub fn truong_14(h: &HinhMoi, dinh: &[Vec3]) -> Result<Vec<(NutArkit, Vec<Vec3>)>, LoiMat> {
    use NutArkit::*;
    let (mut l, mut r) = cap_press(h, dinh)?;
    let mut ra = Vec::with_capacity(14);
    for n in NUT_MOI.iter().copied().filter(|&n| n != MouthClose) {
        let d = match n {
            MouthPressLeft => std::mem::take(&mut l),
            MouthPressRight => std::mem::take(&mut r),
            _ => truong_nut(h, dinh, n)?,
        };
        ra.push((n, d));
    }
    Ok(ra)
}
