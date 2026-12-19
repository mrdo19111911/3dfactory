//! Khối hông / nhấp nhô / kéo chân vung / meta của chạy (tách từ `chay`; doc đầu `chay` mô tả mô hình).

use std::f64::consts::PI;

use super::{DAO_DONG, GOI_DAP, LAC_CHAY, NGHIENG_CHAY, XOAY_CHAY};
use crate::di_bo::chan::pha_ben;
use crate::di_bo::ha_hong::{can_ha_ti_le, DUOI_TOI_DA};
use crate::kieu::{bat, dat_tinh_tien_tg, dau_nghi, q_truc, the_gioi_d, theo_ben, xoay_the_gioi, BanChan, Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, ThamSoBuoc, LEN, TRAI, TRUOC};

/// Hông: xoay quanh trục đứng + nghiêng + lắc ngang (chưa có nhấp nhô). Trả (xoay, nghiêng) cho thân.
pub(super) fn hong_chay(k: &BoKhung, cd: &mut ChuyenDong, t: &[f64]) -> Result<(Vec<f64>, Vec<f64>), LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let mut ra = (Vec::new(), Vec::new());
    for (f, &t) in t.iter().enumerate() {
        let (x, n) = (-XOAY_CHAY * (2.0 * PI * t).cos(), -NGHIENG_CHAY * (2.0 * PI * (t - 0.2)).cos());
        xoay_the_gioi(k, cd, f, h, q_truc(LEN, x) * q_truc(TRUOC, -n));
        dat_tinh_tien_tg(k, cd, f, h, LAC_CHAY * (2.0 * PI * (t - 0.3)).cos() * TRAI);
        ra.0.push(x);
        ra.1.push(n);
    }
    Ok(ra)
}

/// Hai độ dài đoạn chân (đùi, ống) lúc nghỉ.
pub(super) fn dai_chan(k: &BoKhung, ben: Ben) -> Result<(f64, f64), LoiDong> {
    let p = |t: TenVrm| Ok::<_, LoiDong>(dau_nghi(k, bat(k, theo_ben(ben, t))?));
    let (a, b, c) = (p(TenVrm::LeftUpperLeg)?, p(TenVrm::LeftLowerLeg)?, p(TenVrm::LeftFoot)?);
    Ok(((b - a).length(), (c - b).length()))
}

/// Pha `u` (đã cộng lệch bên) có nằm trong pha chạm [1 − đáp gót, 1) ∪ [0, chạm) không.
fn la_cham(u: f64, tb: &ThamSoBuoc) -> bool {
    let u = u.rem_euclid(1.0);
    u >= 1.0 - tb.dap_got - 1e-9 || u < tb.ti_le_cham
}

/// Nhấp nhô hông (xem doc đầu file): A0 nhỏ nhất để trong PHA CHẠM chân không duỗi quá gối `GOI_DAP` (chân vung
/// được kéo về sau, `keo_chan_vung`). Trả A0 (m).
pub(super) fn nhap_nho(k: &BoKhung, cd: &mut ChuyenDong, dich: &[(Ben, BanChan)], t: &[f64], tb: &ThamSoBuoc) -> Result<f64, LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let t_giua = (tb.ti_le_cham - tb.dap_got) / 2.0;
    let song: Vec<f64> = t.iter().map(|&t| DAO_DONG * (4.0 * PI * (t - t_giua)).cos()).collect();
    let mut a0 = f64::NEG_INFINITY;
    for (b, d) in dich {
        let (l1, l2) = dai_chan(k, *b)?;
        let ti_le = (l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * GOI_DAP.cos()).sqrt() / (l1 + l2);
        let can = can_ha_ti_le(k, cd, &[(*b, d.clone())], ti_le)?;
        for (f, (c, s)) in can.iter().zip(&song).enumerate() {
            if la_cham(pha_ben(*b, t[f]), tb) {
                a0 = a0.max(c - s);
            }
        }
    }
    if !a0.is_finite() {
        return Err(LoiDong::ThamSoSai("chay: không tính được độ hạ hông".into()));
    }
    for (f, s) in song.iter().enumerate() {
        dat_tinh_tien_tg(k, cd, f, h, -(a0 + s) * LEN);
    }
    Ok(a0)
}

/// Chân VUNG có đích cổ chân xa hơn tầm với: kéo đích về phía khớp háng bằng hàm bão hoà mềm (C², bắt đầu từ
/// `MEM` × tầm) để không duỗi quá `DUOI_TOI_DA`. Pha chạm giữ nguyên (không đổi điểm tì).
pub(super) fn keo_chan_vung(k: &BoKhung, cd: &ChuyenDong, dich: &mut [(Ben, BanChan)], t: &[f64], tb: &ThamSoBuoc) -> Result<(), LoiDong> {
    const MEM: f64 = 0.9;
    for (b, d) in dich.iter_mut() {
        let (l1, l2) = dai_chan(k, *b)?;
        let (tam, iu) = ((l1 + l2) * DUOI_TOI_DA, bat(k, theo_ben(*b, TenVrm::LeftUpperLeg))?);
        let mem = MEM * tam;
        for f in 0..cd.so_khung {
            if la_cham(pha_ben(*b, t[f]), tb) {
                continue;
            }
            let hong = the_gioi_d(k, cd, f)[iu].w_axis.truncate();
            let v = d.co_chan[f] - hong;
            let x = v.length();
            if x > mem {
                let y = mem + (tam - mem) * ((x - mem) / (tam - mem)).tanh();
                d.co_chan[f] = hong + v * (y / x);
            }
        }
    }
    Ok(())
}

pub(super) fn ghi_meta(cd: &mut ChuyenDong, v: f64, s: f64, bay: f64, tai_cho: bool, a0: f64, tb: &ThamSoBuoc) {
    let so = |x: f64| format!("{x:?}");
    for (k, x) in [
        ("dong_tac", "\"chay\"".to_string()),
        ("toc_do", so(v)),
        ("sai_buoc", so(s)),
        ("ti_le_bay", so(bay)),
        ("tai_cho", tai_cho.to_string()),
        ("ha_hong", so(a0)),
        ("dao_dong_hong", so(DAO_DONG)),
        ("ti_le_cham", so(tb.ti_le_cham)),
        ("ti_le_phang", so(tb.phang)),
        ("ti_le_dap_got", so(tb.dap_got)),
        ("quang_duong_chu_ky", so(2.0 * s)),
        ("pha", "\"t = khung/F; t = 0 bàn chân trái vừa đặt phẳng, chân phải lệch 0,5\"".to_string()),
    ] {
        cd.meta.insert(k.to_string(), x);
    }
}
