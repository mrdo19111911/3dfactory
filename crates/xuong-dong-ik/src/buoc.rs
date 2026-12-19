//! Quỹ đạo bước có đáp gót – lăn – đẩy mũi và bàn chân từ mũi. Port `noi_muot`, `quy_dao_buoc`,
//! `ban_chan_tu_mui` của `bo_xuong/_dong_chan.py` (md5 7b29da87…; hệ "máy chạy bộ": thân đứng yên, đất trôi về sau).
//! Hệ glTF: TRUOC = +z, LEN = +y, sàn y = SAN. Góc chúc mũi dương = mũi chúc xuống (xoay dương quanh TRAI).

use std::f64::consts::PI;

use crate::kieu::{BanChan, Ben, BoKhung, LoiDong, QuyDaoBuoc, TenVrm, ThamSoBuoc, M3, M4, V3};
use xuong_dong::de_chan::{diem_de_thuan, mui_nghi_thuan};
use xuong_dong::huong::{q_truc, SAN, TRAI, TRUOC};
use xuong_dong::tra_xuong::theo_ben;

/// Nội suy v(u) qua các mốc (`khoa_u` tăng dần); giữa hai mốc dùng 3s² − 2s³ (vận tốc 0 tại mốc).
/// Ngoài [khoa_u đầu, khoa_u cuối] giữ giá trị mốc biên (như Python). Ít hơn 2 mốc hoặc hai mảng khác độ dài → NaN
/// (không panic, không bịa số); `u` NaN → NaN.
pub fn noi_muot(u: f64, khoa_u: &[f64], khoa_v: &[f64]) -> f64 {
    let n = khoa_u.len();
    if n < 2 || khoa_v.len() != n {
        return f64::NAN;
    }
    // np.searchsorted(ku, u, "right") − 1 kẹp vào [0, n−2]; NaN xếp cuối mảng như numpy.
    let so_nho_hon = if u.is_nan() { n } else { khoa_u.partition_point(|&k| k <= u) };
    let i = so_nho_hon.saturating_sub(1).min(n - 2);
    let s = ((u - khoa_u[i]) / (khoa_u[i + 1] - khoa_u[i])).clamp(0.0, 1.0);
    khoa_v[i] + (khoa_v[i + 1] - khoa_v[i]) * (3.0 * s * s - 2.0 * s.powi(3))
}

/// Ma trận xoay quanh trục trái–phải của thân góc `goc` (rad); dương = mũi chúc xuống (`_xoay_ngang`).
pub fn xoay_ngang(goc: f64) -> M3 {
    M3::from_quat(q_truc(TRAI, goc))
}

/// Mũi dời ra TRƯỚC bao nhiêu khi bàn chân quay quanh gót góc `goc` (`r` = véc-tơ gót → mũi).
fn lan(goc: f64, r: V3) -> f64 {
    (xoay_ngang(goc) * r - r).dot(TRUOC)
}

/// Quỹ đạo mũi bàn chân tại các pha `u` (lấy modulo 1). `r_got` = véc-tơ nghỉ từ mũi tới điểm tì gót.
/// u ∈ [1 − dap_got, 1): đáp gót rồi lăn quanh gót; [0, phang): bàn phẳng; [phang, ti_le_cham): đẩy mũi;
/// [ti_le_cham, 1 − dap_got): pha vung (Hermite, vào/ra cùng vận tốc đất). NaN vào → NaN ra (`ho` = 0 như Python).
pub fn quy_dao_buoc(u: &[f64], sai_buoc: f64, r_got: V3, ts: &ThamSoBuoc) -> QuyDaoBuoc {
    let (c, g, s_) = (ts.ti_le_cham, 1.0 - ts.dap_got, sai_buoc);
    let ku_goc = [0.0, ts.phang, c + 0.23 * (1.0 - c), g, 1.0];
    let kv_goc = [0.0, 0.0, ts.goc_nhon, -ts.goc_ngua, 0.0];
    let ku_bam = [0.0, c, c + ts.tha_ngon * (g - c), 1.0];
    let kv_bam = [0.0, 0.0, 1.0, 1.0];
    let r = -r_got;
    let dau = ts.truoc * s_;
    let p0 = dau - 2.0 * s_ * c;
    let p1 = dau + 2.0 * s_ * ts.dap_got + lan((-ts.goc_ngua).to_radians(), r);
    let m = -2.0 * s_ * (g - c);
    let mut ra = QuyDaoBuoc {
        tien: Vec::with_capacity(u.len()),
        ho: Vec::with_capacity(u.len()),
        goc: Vec::with_capacity(u.len()),
        bam: Vec::with_capacity(u.len()),
    };
    for &u0 in u {
        let u = u0.rem_euclid(1.0);
        let goc = noi_muot(u, &ku_goc, &kv_goc).to_radians();
        let s = ((u - c) / (g - c)).clamp(0.0, 1.0);
        let (s2, s3) = (s * s, s * s * s);
        let vung = (2.0 * s3 - 3.0 * s2 + 1.0) * p0 + (s3 - 2.0 * s2 + s) * m + (-2.0 * s3 + 3.0 * s2) * p1 + (s3 - s2) * m;
        let tien = if u < c {
            dau - 2.0 * s_ * u
        } else if u < g {
            vung
        } else {
            dau + 2.0 * s_ * (1.0 - u) + lan(goc, r)
        };
        let ho = if u >= c && u < g { ts.nhac * (PI * s.powf(0.75)).sin().powf(2.0 - s) } else { 0.0 };
        ra.tien.push(tien);
        ra.ho.push(ho);
        ra.goc.push(goc);
        ra.bam.push(1.0 - noi_muot(u, &ku_bam, &kv_bam));
    }
    ra
}

/// Thuần f64 (khung = `nghi`, `dai`, `tra` như `de_chan::diem_de_thuan`): từ mũi thế giới `mui` (F), góc chúc
/// `goc_ban` (F, rad), độ bám `bam` (F) → cổ chân + độ lệch thế giới bàn/ngón. Cả bàn chân được nâng vừa đủ để gót
/// và đầu ngón (nếu có) không thấp hơn khoảng hở đã cho. Độ dài khác nhau / NaN / vô cực → `ThamSoSai`;
/// thiếu Foot → `ThieuXuong`.
pub fn ban_chan_tu_mui_thuan(
    nghi: &[M4],
    dai: &[f64],
    tra: impl Fn(TenVrm) -> Option<usize>,
    ben: Ben,
    mui: &[V3],
    goc_ban: &[f64],
    bam: &[f64],
) -> Result<BanChan, LoiDong> {
    let n = mui.len();
    if goc_ban.len() != n || bam.len() != n {
        return Err(LoiDong::ThamSoSai(format!(
            "ban_chan_tu_mui: mui {n}, goc_ban {}, bam {} khung — phải bằng nhau",
            goc_ban.len(),
            bam.len()
        )));
    }
    if !mui.iter().all(|p| p.is_finite()) || !goc_ban.iter().chain(bam).all(|x| x.is_finite()) {
        return Err(LoiDong::ThamSoSai("ban_chan_tu_mui: đầu vào có NaN/vô cực".into()));
    }
    let i_f = tra(theo_ben(ben, TenVrm::LeftFoot)).ok_or(LoiDong::ThieuXuong(vec![theo_ben(ben, TenVrm::LeftFoot)]))?;
    let de = diem_de_thuan(nghi, dai, &tra, ben)?;
    let mui0 = mui_nghi_thuan(nghi, dai, &tra, ben)?;
    let co0 = nghi[i_f].w_axis.truncate();
    let cao0 = mui0.y - SAN;
    let mut ra = BanChan { co_chan: Vec::with_capacity(n), d_ban: Vec::with_capacity(n), d_ngon: Vec::with_capacity(n) };
    for f in 0..n {
        let d_ban = xoay_ngang(goc_ban[f]);
        let d_ngon = xoay_ngang(goc_ban[f] * (1.0 - bam[f]));
        let mut thap = cao0 + (d_ban * (de.got.vi_tri - mui0)).y; // cao độ gót nếu mũi ở cao độ nghỉ
        if let Some(dn) = de.dau_ngon {
            thap = thap.min(cao0 + (d_ngon * (dn.vi_tri - mui0)).y);
        }
        let mut m = mui[f];
        m.y += (-thap).max(0.0);
        ra.co_chan.push(m - d_ban * (mui0 - co0));
        ra.d_ban.push(d_ban);
        ra.d_ngon.push(d_ngon);
    }
    Ok(ra)
}

/// Từ mũi thế giới `mui` (F), góc chúc `goc_ban` (F), độ bám `bam` (F) → cổ chân + độ lệch bàn/ngón.
/// Khung f32 đổi sang f64 ở biên (như `de_chan::diem_de`). Lỗi như `ban_chan_tu_mui_thuan`.
pub fn ban_chan_tu_mui(k: &BoKhung, ben: Ben, mui: &[V3], goc_ban: &[f64], bam: &[f64]) -> Result<BanChan, LoiDong> {
    let (nghi, dai): (Vec<M4>, Vec<f64>) = k.xuong.iter().map(|x| (x.nghi.as_dmat4(), x.dai as f64)).unzip();
    ban_chan_tu_mui_thuan(&nghi, &dai, |t| k.vrm_xuong(t), ben, mui, goc_ban, bam)
}
