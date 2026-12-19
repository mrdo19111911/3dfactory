//! Hạ hông THEO KHUNG cho `quay_nguoi`: chỉ hạ phần chân thật sự cần (so với lúc nghỉ), rồi làm trơn mà không bao giờ
//! thấp hơn mức cần — khung đầu/cuối (chân ở chỗ nghỉ, hông chưa dời) có lượng hạ 0 ⇒ đúng tư thế đứng nghỉ.
//!
//! Cần(f) = `can_ha` (di_bo, chân duỗi ≤ `DUOI_TOI_DA`) − cần lúc nghỉ, kẹp ≥ 0. Làm trơn: giãn (max trượt) bán kính r
//! rồi nhân chập nhân cos bán kính r; r = min(`GIAY_TRON`·fps, f, F − 1 − f). Mọi giá trị trong cửa sổ ±r của bản
//! giãn đều ≥ cần(f) ⇒ kết quả ≥ cần(f); r → 0 ở hai đầu ⇒ khung đầu/cuối = cần = 0.

use crate::di_bo::ha_hong::can_ha;
use crate::kieu::{bat, dau_nghi, theo_ben, BanChan, Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, M3};

/// Bán kính làm trơn lượng hạ (s).
pub const GIAY_TRON: f64 = 0.2;

/// Lượng "cần hạ" của tư thế nghỉ (m; thường ≤ 0 hoặc rất nhỏ do ngưỡng duỗi 0,995).
pub fn can_nghi(k: &BoKhung) -> Result<f64, LoiDong> {
    let cd = ChuyenDong::nghi(k, 1, 30.0, "nghi");
    let mut dich = Vec::new();
    for ben in [Ben::Trai, Ben::Phai] {
        let a0 = dau_nghi(k, bat(k, theo_ben(ben, TenVrm::LeftFoot))?);
        dich.push((ben, BanChan { co_chan: vec![a0], d_ban: vec![M3::IDENTITY], d_ngon: vec![M3::IDENTITY] }));
    }
    Ok(can_ha(k, &cd, &dich)?[0])
}

/// Lượng hạ từng khung (m, ≥ 0) từ tư thế `cd` chưa hạ và quỹ đạo chân `chan`.
pub fn ha_theo_khung(k: &BoKhung, cd: &ChuyenDong, chan: &[(Ben, BanChan)], nghi: f64, fps: f64) -> Result<Vec<f64>, LoiDong> {
    let can: Vec<f64> = can_ha(k, cd, chan)?.into_iter().map(|c| (c - nghi).max(0.0)).collect();
    Ok(lam_tron(&can, (GIAY_TRON * fps).round().max(1.0) as usize))
}

/// Bao trên trơn của `e` (xem doc đầu file).
pub fn lam_tron(e: &[f64], w: usize) -> Vec<f64> {
    let n = e.len();
    (0..n)
        .map(|f| {
            let r = w.min(f).min(n - 1 - f);
            if r == 0 {
                return e[f];
            }
            let gian = |j: usize| e[j.saturating_sub(r)..=(j + r).min(n - 1)].iter().copied().fold(0.0, f64::max);
            let (mut s, mut m) = (0.0, 0.0);
            for j in f - r..=f + r {
                let kk = 0.5 * (1.0 + (std::f64::consts::PI * (j as f64 - f as f64) / (r as f64 + 1.0)).cos());
                s += kk * gian(j);
                m += kk;
            }
            s / m
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::lam_tron;

    #[test]
    fn bao_tren_va_hai_dau() {
        let e: Vec<f64> = (0..40).map(|f| if (10..20).contains(&f) { 0.05 } else if f == 30 { 0.02 } else { 0.0 }).collect();
        let h = lam_tron(&e, 6);
        assert!(h.iter().zip(&e).all(|(a, b)| a + 1e-12 >= *b));
        assert_eq!((h[0], h[39]), (0.0, 0.0));
    }
}
