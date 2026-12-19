//! Ánh xạ tông ACES + mã hoá sRGB (XEM-4.1) — bản CPU thuần, TRÙNG công thức với `chung.wgsl`
//! (`tong_aces`, `ma_hoa_srgb`, `ra_man`) để test không cần GPU.
//!
//! Chuỗi màu kiểu mới: tính sáng TUYẾN TÍNH → nhân phơi sáng → ACES (xấp xỉ Narkowicz 2015, từng kênh)
//! → kẹp 0..1 → mã hoá sRGB chuẩn (đoạn thẳng + luỹ thừa 1/2,4) → ảnh đích Unorm 8 bit (làm tròn gần nhất).
//!
//! Phơi sáng mặc định: ACES nguyên bản (phơi sáng 1,0) đẩy xám 18 % lên ≈ 141/255 (không phải 118).
//! `PHOI_SANG_MAC_DINH` được chọn để ACES GIỮ NGUYÊN xám giữa: f(k · 0,18) = 0,18 → sRGB(0,18) ≈ 118/255
//! (`phoi_sang_giu_xam(0.18)`, test kiểm hằng số khớp lời giải).

/// Phơi sáng mặc định (≈ `phoi_sang_giu_xam(0.18)`): xám 18 % dưới đèn 1,0 ra ≈ 118/255.
pub const PHOI_SANG_MAC_DINH: f32 = 0.7232;

/// Hệ số xấp xỉ ACES của Narkowicz: f(x) = x(a·x + b) / (x(c·x + d) + e).
const A: f32 = 2.51;
const B: f32 = 0.03;
const C: f32 = 2.43;
const D: f32 = 0.59;
const E: f32 = 0.14;
/// Kẹp đầu vào ACES: f(1e6) đã = 1 sau kẹp, còn x ≳ 1e19 làm x·(a·x + b) tràn f32 → ∞/∞ = NaN (điểm ĐEN).
pub const ACES_TOI_DA: f32 = 1e6;

/// ACES (Narkowicz) cho một kênh tuyến tính ≥ 0, kết quả kẹp 0..1. Số âm/NaN → 0; rất lớn/+∞ → 1 (kẹp
/// `ACES_TOI_DA` trước khi nhân để không tràn).
pub fn tong_aces(x: f32) -> f32 {
    let x = if x.is_nan() { 0.0 } else { x.clamp(0.0, ACES_TOI_DA) };
    (x * (A * x + B) / (x * (C * x + D) + E)).clamp(0.0, 1.0)
}

/// Tuyến tính 0..1 → sRGB 0..1 (chuẩn IEC 61966-2-1, có đoạn thẳng gần 0).
pub fn ma_hoa_srgb(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

/// Màu tuyến tính (đã tính sáng) → màu sRGB 0..1 trên ảnh đích: phơi sáng → ACES → sRGB.
pub fn ra_man(c: [f32; 3], phoi_sang: f32) -> [f32; 3] {
    c.map(|x| ma_hoa_srgb(tong_aces(x * phoi_sang)))
}

/// Như `ra_man` nhưng ra byte 8 bit (làm tròn gần nhất, như GPU ghi ảnh Unorm).
pub fn ra_8bit(c: [f32; 3], phoi_sang: f32) -> [u8; 3] {
    ra_man(c, phoi_sang).map(|x| (x * 255.0).round() as u8)
}

/// Phơi sáng k sao cho ACES giữ nguyên mức xám `xam`: f(k·xam) = xam (giải phương trình bậc hai).
/// Dùng để kiểm / chọn lại `PHOI_SANG_MAC_DINH`. `xam` ngoài (0, 1) → 1.
pub fn phoi_sang_giu_xam(xam: f32) -> f32 {
    if !(xam > 0.0 && xam < 1.0) {
        return 1.0;
    }
    let y = xam as f64;
    let (a, b, c) = (A as f64 - C as f64 * y, B as f64 - D as f64 * y, -(E as f64) * y);
    let x = (-b + (b * b - 4.0 * a * c).sqrt()) / (2.0 * a);
    (x / y) as f32
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn aces_don_dieu_va_kep() {
        assert_eq!(tong_aces(0.0), 0.0);
        assert_eq!(tong_aces(-1.0), 0.0);
        assert_eq!(tong_aces(f32::NAN), 0.0);
        assert!(tong_aces(1e6) <= 1.0);
        // độ rọi cực lớn (≥ ~1e19 từng ra NaN → đen) và +∞ phải ra trắng
        for x in [1e6, 1e19, 2e19, 1e25, 1e30, f32::MAX, f32::INFINITY] {
            assert_eq!(tong_aces(x), 1.0, "x = {x}");
        }
        assert_eq!(ra_8bit([1e25, f32::INFINITY, 1e30], 1.0), [255; 3]);
        assert_eq!(ra_8bit([1e30; 3], PHOI_SANG_MAC_DINH), [255; 3], "nhân phơi sáng xong vẫn kẹp");
        let mut truoc = 0.0;
        for i in 1..200 {
            let y = tong_aces(i as f32 * 0.05);
            assert!(y >= truoc, "ACES phải không giảm");
            truoc = y;
        }
    }

    #[test]
    fn srgb_dung_chuan() {
        assert_eq!(ma_hoa_srgb(0.0), 0.0);
        assert!((ma_hoa_srgb(1.0) - 1.0).abs() < 1e-6);
        assert!((ma_hoa_srgb(0.18) * 255.0 - 117.6).abs() < 0.2);
        assert!((ma_hoa_srgb(0.002) - 0.002 * 12.92).abs() < 1e-7);
    }

    #[test]
    fn phoi_sang_mac_dinh_giu_xam_18() {
        let k = phoi_sang_giu_xam(0.18);
        assert!((k - PHOI_SANG_MAC_DINH).abs() < 1e-3, "hằng {PHOI_SANG_MAC_DINH} lệch lời giải {k}");
        assert!((tong_aces(0.18 * PHOI_SANG_MAC_DINH) - 0.18).abs() < 1e-3);
        assert_eq!(ra_8bit([0.18; 3], PHOI_SANG_MAC_DINH), [118; 3]);
    }
}
