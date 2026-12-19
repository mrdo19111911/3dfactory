//! Hông khi đi: xoay quanh trục đứng, nghiêng, lắc ngang, nhún. Port `_hong` của `_dong_di.py`.

use std::f64::consts::PI;

use crate::kieu::{bat, dat_tinh_tien_tg, q_truc, xoay_the_gioi, BoKhung, ChuyenDong, LoiDong, TenVrm, LEN, TRAI, TRUOC};

/// Biên độ nhún (m) và lắc ngang (m) của hông.
pub const NHUN: f64 = 0.022;
pub const LAC: f64 = 0.018;
/// Biên độ xoay (quanh trục đứng) và nghiêng hông (rad).
pub const XOAY_HONG: f64 = 5.0 * PI / 180.0;
pub const NGHIENG_HONG: f64 = 2.5 * PI / 180.0;

/// Đặt hông theo pha `t[f]` (dài = cd.so_khung), `ti_le` = min(sai_buoc / 0,65, 1,5). Trả (xoay, nghiêng) rad
/// mỗi khung cho `than`. Bên chân bước tới đưa ra trước; bên chân vung hạ xuống.
pub fn hong(k: &BoKhung, cd: &mut ChuyenDong, t: &[f64], ti_le: f64) -> Result<(Vec<f64>, Vec<f64>), LoiDong> {
    if t.len() != cd.so_khung {
        return Err(LoiDong::ThamSoSai(format!("hong: {} pha ≠ {} khung", t.len(), cd.so_khung)));
    }
    let h = bat(k, TenVrm::Hips)?;
    let mut ra = (Vec::with_capacity(t.len()), Vec::with_capacity(t.len()));
    for (f, &t) in t.iter().enumerate() {
        let xoay = -XOAY_HONG * ti_le * (2.0 * PI * t).cos();
        let nghieng = -NGHIENG_HONG * (2.0 * PI * (t - 0.2)).cos();
        xoay_the_gioi(k, cd, f, h, q_truc(LEN, xoay) * q_truc(TRUOC, -nghieng));
        let lech = LAC * (2.0 * PI * (t - 0.3)).cos() * TRAI - NHUN * (4.0 * PI * t).cos() * LEN;
        dat_tinh_tien_tg(k, cd, f, h, lech);
        ra.0.push(xoay);
        ra.1.push(nghieng);
    }
    Ok(ra)
}
