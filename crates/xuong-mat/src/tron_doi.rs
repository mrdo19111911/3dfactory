//! Núm DẪN XUẤT của bộ trộn (`BoTron`): đổi biến đầu vào TRƯỚC khi trộn, giữ nguyên mọi hình/trường đã dựng.
//!
//! mouthClose theo quy ước ARKit (quyết định điều phối 2026-12-12): mức khép = Close / jawOpen, khép hẳn khi Close = jaw,
//! Close > jaw kẹp ở khép hẳn. Rig phim cũ nghĩa "Close = 1 khép ở mọi jaw", nên phim_mới(jaw, C) = phim_cũ(jaw, C_hd):
//!   C_hd = s(x), x = clamp(C / ĵ, 0, 1), s(x) = 2x − x², ĵ = √(j0² + (1 − j0²)·jaw²).
//! - ĵ > 0 mọi jaw (ĵ(0) = j0) nên không chia 0; ĵ(1) = 1 ĐÚNG nên (jaw 1, Close 1) ra C_hd = 1 đúng bit — nướng game
//!   (lấy hình ở jaw 1 + Close 1) không đổi. ĵ ≈ jaw khi jaw ≫ j0 (jaw 0,25: ĵ = 0,2546).
//! - C1 theo cả hai biến ở MỌI chỗ (kể cả đường kẹp C = ĵ): s'(1) = 0 nên ∂C_hd/∂C = 2(1 − x)/ĵ và ∂C_hd/∂jaw
//!   = −2(1 − x)·x·ĵ'/ĵ cùng về 0 ở x = 1, khớp phía kẹp (hằng 1). Đạo hàm bậc hai nhảy ở đường kẹp (không cần).
//! - jaw nhỏ: j0 = 0,05 trùng mốc khép của vùng môi (`xuong_mat_vung::moi_dong_moc::MOC_KHEP`): mọi hình Close của
//!   rig phim đều nhân hệ số jaw (em(jaw/0,05), jawⁿ), nên ở jaw = 0 Close vẫn không dời gì như cũ (khe nghỉ, lời
//!   5.6 "Close không có việc phải làm"); ở jaw ≥ 0,05 với Close = 1 (điểm chấm 5.6) x ≥ 1 → C_hd = 1 như cũ.
//! Ánh xạ đi VÀO miền cũ (C_hd ∈ [0, 1]) nên mọi tiêu chí đã đạt trên cả miền cũ vẫn đạt; chỉ đổi điểm nào ứng với
//! (jaw, Close) cụ thể. Không cấp phát (mảng 52 trên stack).

use crate::kieu::{NutArkit, TrongNut};

/// Một núm dẫn xuất: w[nut] ← ti_so_khep(w[nut], w[theo], j0) (đọc từ w GỐC).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoiBien {
    pub nut: NutArkit,
    pub theo: NutArkit,
    pub j0: f32,
}

/// j0 của mouthClose theo jawOpen (= `MOC_KHEP` của vùng môi; crate này không phụ thuộc `xuong-mat-vung`).
pub const J0_CLOSE: f32 = 0.05;
/// mouthClose = Close / jawOpen (ARKit).
pub const DOI_CLOSE: DoiBien = DoiBien { nut: NutArkit::MouthClose, theo: NutArkit::JawOpen, j0: J0_CLOSE };
/// Cờ mặc định: BẬT đổi biến mouthClose cho mọi `BoTron::moi`. Tắt từng bộ: `BoTron::dat_doi_bien(&[])`.
pub const DOI_BIEN_BAT: bool = true;

/// Bảng đổi biến mặc định của `BoTron::moi` (theo `DOI_BIEN_BAT`).
pub fn doi_bien_mac_dinh() -> &'static [DoiBien] {
    if DOI_BIEN_BAT {
        &[DOI_CLOSE]
    } else {
        &[]
    }
}

/// ĵ = √(j0² + (1 − j0²)·j²).
#[inline]
pub fn j_mu(j: f32, j0: f32) -> f32 {
    let j02 = j0 * j0;
    (j02 + (1.0 - j02) * j * j).sqrt()
}

/// C_hd = s(clamp(c / ĵ, 0, 1)), s(x) = 2x − x². j0 ≤ 0 coi như tắt (trả `c`).
#[inline]
pub fn ti_so_khep(c: f32, j: f32, j0: f32) -> f32 {
    if j0 <= 0.0 {
        return c;
    }
    let x = (c / j_mu(j, j0)).clamp(0.0, 1.0);
    x * (2.0 - x)
}

/// w sau đổi biến (`bang` rỗng: chép nguyên). Mỗi dòng đọc w gốc.
#[inline]
pub fn ap_doi_bien(bang: &[DoiBien], w: &TrongNut) -> TrongNut {
    let mut o = *w;
    for d in bang {
        o[d.nut.chi_so()] = ti_so_khep(w[d.nut.chi_so()], w[d.theo.chi_so()], d.j0);
    }
    o
}

#[cfg(test)]
mod thu {
    use super::*;

    const J0: f32 = J0_CLOSE;

    #[test]
    fn cheo_va_tren_cheo_khep_han() {
        assert_eq!(ti_so_khep(1.0, 1.0, J0), 1.0, "(1, 1) đúng bit");
        for j in [0.25f32, 0.5, 0.75, 1.0] {
            let d = ti_so_khep(j, j, J0);
            assert!(d > 0.9995, "chéo jaw {j}: {d}");
            for c in [j + 0.01, 1.0] {
                assert!(ti_so_khep(c.min(1.0), j, J0) >= d, "trên chéo không kém chéo");
            }
            assert!((ti_so_khep(j * 0.5, j, J0) - 0.75).abs() < 0.01, "dưới chéo Close = jaw/2 ≈ s(0,5)");
        }
        assert_eq!(ti_so_khep(0.0, 0.3, J0), 0.0);
        assert_eq!(ti_so_khep(1.0, 0.0, J0), 1.0, "jaw 0: Close 1 kẹp");
        assert_eq!(ti_so_khep(0.7, 0.3, 0.0), 0.7, "j0 = 0: tắt");
    }

    #[test]
    fn don_dieu_va_c1() {
        // Đơn điệu tăng theo Close, giảm theo jaw; gradient liên tục (sai phân hai phía khớp nhau) cả qua đường kẹp.
        let h = 1e-3f64;
        let f = |c: f64, j: f64| {
            let jm = (0.0025 + 0.9975 * j * j).sqrt();
            let x = (c / jm).clamp(0.0, 1.0);
            x * (2.0 - x)
        };
        let mut nhay = 0.0f64;
        for a in 1..100 {
            for b in 0..100 {
                let (c, j) = (a as f64 * 0.01, b as f64 * 0.01);
                assert!(f(c + h, j) >= f(c, j) && f(c, j + h) <= f(c, j) + 1e-12);
                // Đạo hàm một phía trái/phải theo từng biến: bước nhảy → 0 cỡ h (C1), ở kẹp không có nhảy O(1).
                let (dc_t, dc_p) = ((f(c, j) - f(c - h, j)) / h, (f(c + h, j) - f(c, j)) / h);
                let (dj_t, dj_p) = ((f(c, j) - f(c, j - h)) / h, (f(c, j + h) - f(c, j)) / h);
                let jm = (0.0025 + 0.9975 * j * j).sqrt();
                // Hàm C2 từng mảnh có đạo hàm bậc hai ≲ 4/ĵ² → nhảy sai phân ≲ 4h/ĵ²; gãy C1 (vd s(x) = x) cho nhảy ~1/ĵ.
                let k = 8.0 * h / (jm * jm);
                nhay = nhay.max(((dc_t - dc_p).abs() / k).max(if b > 0 { (dj_t - dj_p).abs() / k } else { 0.0 }));
                // So rút f32 với f64.
                assert!((ti_so_khep(c as f32, j as f32, J0) as f64 - f(c, j)).abs() < 2e-6);
            }
        }
        assert!(nhay <= 1.0, "nhảy đạo hàm / (bậc h) = {nhay}");
    }

    #[test]
    fn ap_bang() {
        let mut w = [0.0f32; 52];
        w[NutArkit::JawOpen.chi_so()] = 0.5;
        w[NutArkit::MouthClose.chi_so()] = 0.25;
        w[3] = 0.4;
        let o = ap_doi_bien(&[DOI_CLOSE], &w);
        assert!((o[NutArkit::MouthClose.chi_so()] - ti_so_khep(0.25, 0.5, J0)).abs() < 1e-7);
        assert_eq!((o[3], o[NutArkit::JawOpen.chi_so()]), (0.4, 0.5));
        assert_eq!(ap_doi_bien(&[], &w), w);
    }
}
