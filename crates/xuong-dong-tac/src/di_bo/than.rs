//! Cột sống, cổ, đầu bù ngược hông (ngực quay ngược nhẹ, đầu nhìn thẳng). Port `_than` của `_dong_di.py`.

use std::f64::consts::PI;

use crate::kieu::{bat, q_truc, tuy, xoay_the_gioi, BoKhung, ChuyenDong, LoiDong, TenVrm, LEN, TRAI, TRUOC};

/// Thân ngả ra trước khi đi (rad).
pub const NGA_TRUOC: f64 = 2.0 * PI / 180.0;

/// `xoay`, `nghieng`: kết quả của `hong` (rad, mỗi khung). Cổ thiếu → đầu nhận cả phần bù.
pub fn than(k: &BoKhung, cd: &mut ChuyenDong, xoay: &[f64], nghieng: &[f64]) -> Result<(), LoiDong> {
    than_nga(k, cd, xoay, nghieng, NGA_TRUOC)
}

/// Như `than` với góc ngả thân ra trước `nga` (rad; cổ + đầu bù lại để nhìn thẳng) — dùng chung cho chạy.
pub fn than_nga(k: &BoKhung, cd: &mut ChuyenDong, xoay: &[f64], nghieng: &[f64], nga: f64) -> Result<(), LoiDong> {
    if xoay.len() != cd.so_khung || nghieng.len() != cd.so_khung {
        return Err(LoiDong::ThamSoSai(format!("than: số pha ≠ {} khung", cd.so_khung)));
    }
    let (sp, ch) = (bat(k, TenVrm::Spine)?, bat(k, TenVrm::Chest)?);
    let dau: Vec<usize> = [TenVrm::Neck, TenVrm::Head].into_iter().filter_map(|t| tuy(k, t)).collect();
    let n = dau.len().max(1) as f64;
    for f in 0..cd.so_khung {
        let (x, g) = (xoay[f], nghieng[f]);
        xoay_the_gioi(k, cd, f, sp, q_truc(LEN, -0.6 * x) * q_truc(TRUOC, 0.5 * g) * q_truc(TRAI, nga));
        xoay_the_gioi(k, cd, f, ch, q_truc(LEN, -0.7 * x) * q_truc(TRUOC, 0.5 * g));
        // Ngực đang lệch −0,3·xoay → cổ + đầu bù lại +0,3·xoay.
        for &b in &dau {
            xoay_the_gioi(k, cd, f, b, q_truc(LEN, 0.3 * x / n) * q_truc(TRAI, -nga / n));
        }
    }
    Ok(())
}
