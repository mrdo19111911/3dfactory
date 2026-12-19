//! Hạ hông một lượng cố định vừa đủ để chân với tới đích mọi khung mà không duỗi quá DUOI_TOI_DA.
//! Port `_ha_hong` của `_dong_di.py`.

use crate::kieu::{bat, dat_tinh_tien_tg, dau_nghi, the_gioi_d, theo_ben, BanChan, Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, LEN};

/// Chân không duỗi quá tỉ lệ này của (đùi + ống chân).
pub const DUOI_TOI_DA: f64 = 0.995;

/// Trả lượng hạ (m). Sải quá dài so với chân (với ngang > 0,95 · dài chân) → `NgoaiTam`.
pub fn ha_hong(k: &BoKhung, cd: &mut ChuyenDong, dich: &[(Ben, BanChan)]) -> Result<f64, LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let ha = can_ha(k, cd, dich)?.into_iter().fold(0.0, f64::max);
    for f in 0..cd.so_khung {
        dat_tinh_tien_tg(k, cd, f, h, -ha * LEN);
    }
    Ok(ha)
}

/// Lượng hông phải hạ ở TỪNG khung (m, có thể âm = còn dư) để mọi chân trong `dich` với tới đích mà không duỗi
/// quá `DUOI_TOI_DA`. Lỗi như `ha_hong`.
pub fn can_ha(k: &BoKhung, cd: &ChuyenDong, dich: &[(Ben, BanChan)]) -> Result<Vec<f64>, LoiDong> {
    can_ha_ti_le(k, cd, dich, DUOI_TOI_DA)
}

/// Như `can_ha` với tỉ lệ duỗi tối đa `ti_le` của (đùi + ống chân) thay cho `DUOI_TOI_DA`.
pub fn can_ha_ti_le(k: &BoKhung, cd: &ChuyenDong, dich: &[(Ben, BanChan)], ti_le: f64) -> Result<Vec<f64>, LoiDong> {
    let w: Vec<Vec<_>> = (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f)).collect();
    let mut ha = vec![f64::NEG_INFINITY; cd.so_khung];
    for (ben, d) in dich {
        let b = |t: TenVrm| bat(k, theo_ben(*ben, t));
        let (iu, il, i_f) = (b(TenVrm::LeftUpperLeg)?, b(TenVrm::LeftLowerLeg)?, b(TenVrm::LeftFoot)?);
        let dai = ((dau_nghi(k, il) - dau_nghi(k, iu)).length() + (dau_nghi(k, i_f) - dau_nghi(k, il)).length()) * ti_le;
        if d.co_chan.len() != cd.so_khung {
            return Err(LoiDong::ThamSoSai(format!("ha_hong: {} đích ≠ {} khung", d.co_chan.len(), cd.so_khung)));
        }
        for (f, co) in d.co_chan.iter().enumerate() {
            let v = w[f][iu].w_axis.truncate() - *co;
            let ngang = v.x.hypot(v.z);
            if !(ngang <= 0.95 * dai) {
                return Err(LoiDong::NgoaiTam(format!(
                    "di_bo: sải bước quá dài so với chân (cần với ngang {ngang:.2} m, chân dài {dai:.2} m)"
                )));
            }
            let can_ha = v.y - (dai * dai - ngang * ngang).sqrt();
            if !can_ha.is_finite() {
                return Err(LoiDong::ThamSoSai("ha_hong: đích/khung có NaN".into()));
            }
            ha[f] = ha[f].max(can_ha);
        }
    }
    Ok(ha)
}
