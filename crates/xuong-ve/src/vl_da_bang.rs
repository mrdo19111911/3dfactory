//! Bảng tiền tích phân tán xạ dưới da theo độ cong (kiểu Penner 2011, XEM-3.3) — thuần CPU, test không GPU.
//!
//! Ý tưởng: ánh sáng vào da tại một điểm rồi loang ra theo hồ sơ khuếch tán R(d). Trên mặt cong bán kính r,
//! điểm ở góc θ so với đèn nhận trung bình có trọng số của cos⁺ trên một vòng tròn:
//!   D(θ, a) = ∫ cos⁺(θ + x) · R(2r·sin(x/2)) dx / ∫ R(2r·sin(x/2)) dx,   r = 1/a,
//! với độ dài tính theo đơn vị "bán kính tán xạ" ρ của kênh màu, a = ρ · độ cong (1/m) — không thứ nguyên.
//! a = 0 (mặt phẳng hoặc tắt tán xạ) → D = cos⁺ θ đúng Lambert; a lớn → dải sáng–tối loang rộng.
//! Shader (`da.wgsl`) tra bảng 2 chiều, nội suy song tuyến, MỖI KÊNH một ρ riêng (đỏ loang xa nhất) → vùng chuyển
//! sáng–tối ngả đỏ. Bảng tính MỘT lần mỗi tiến trình (`OnceLock`), ≈ 1,1 triệu lần tính hàm mũ.
//!
//! Hồ sơ R: tổng 2 Gauss 2 chiều (hẹp σ = 0,25ρ nặng 0,6 + rộng σ = ρ nặng 0,4) — dáng gần hồ sơ da nhiều Gauss của
//! d'Eon nhưng một kênh; khác kênh do co giãn ρ (chọn rẻ hơn 3 bảng màu cố định và cho `VlDa.tan_xa` ý nghĩa).

use std::sync::OnceLock;

/// Số cột (theo N·L từ −1 tới 1). Lẻ để N·L = 0 rơi đúng điểm lưới → a = 0 ra Lambert chính xác.
pub const BANG_RONG: usize = 65;
/// Số hàng (theo a, chia theo √a để dày ở a nhỏ — vùng hay gặp).
pub const BANG_CAO: usize = 33;
/// a lớn nhất của bảng (hàng cuối); a lớn hơn bị kẹp.
pub const A_TOI_DA: f32 = 2.0;
/// Số vec4 của bảng khi gửi GPU (làm tròn lên bội 4).
pub const SO_VEC4: usize = (BANG_RONG * BANG_CAO).div_ceil(4);

/// Hồ sơ khuếch tán (chưa chuẩn hoá — tỉ số trong D tự khử hằng số), d theo đơn vị ρ.
fn ho_so(d: f64) -> f64 {
    let gauss = |v: f64| (-d * d / (2.0 * v)).exp() / v;
    0.6 * gauss(0.25 * 0.25) + 0.4 * gauss(1.0)
}

/// a của hàng `j` (a = A_TOI_DA · (j/(H−1))²).
pub fn a_hang(j: usize) -> f32 {
    let t = j as f32 / (BANG_CAO - 1) as f32;
    A_TOI_DA * t * t
}

/// D(θ, a) tính trực tiếp (tích phân theo cung s = r·x, chỉ trong ±4ρ nơi R đáng kể; 512 điểm giữa).
pub fn tinh_d(cos_theta: f32, a: f32) -> f32 {
    let c = cos_theta.clamp(-1.0, 1.0) as f64;
    if a < 1e-6 {
        return c.max(0.0) as f32;
    }
    let theta = c.acos();
    let r = 1.0 / a as f64;
    let s_max = (std::f64::consts::PI * r).min(4.0);
    const M: usize = 512;
    let buoc = 2.0 * s_max / M as f64;
    let (mut tu, mut mau) = (0.0f64, 0.0f64);
    for k in 0..M {
        let x = (-s_max + (k as f64 + 0.5) * buoc) / r;
        let w = ho_so(2.0 * r * (0.5 * x).sin().abs());
        tu += w * (theta + x).cos().max(0.0);
        mau += w;
    }
    (tu / mau.max(1e-300)) as f32
}

/// Bảng phẳng: phần tử `j·BANG_RONG + i` = D(N·L = 2i/(W−1) − 1, a_hang(j)). Tính một lần.
pub fn bang() -> &'static [f32] {
    static BANG: OnceLock<Vec<f32>> = OnceLock::new();
    BANG.get_or_init(|| {
        let mut v = vec![0.0f32; SO_VEC4 * 4];
        for j in 0..BANG_CAO {
            let a = a_hang(j);
            for i in 0..BANG_RONG {
                let ndl = 2.0 * i as f32 / (BANG_RONG - 1) as f32 - 1.0;
                v[j * BANG_RONG + i] = tinh_d(ndl, a);
            }
        }
        v
    })
}

/// Tra bảng y như shader (nội suy song tuyến) — dùng cho test so CPU/GPU và kiểm tính chất.
pub fn tra(ndl: f32, a: f32) -> f32 {
    let b = bang();
    let x = (ndl * 0.5 + 0.5).clamp(0.0, 1.0) * (BANG_RONG - 1) as f32;
    let y = (a / A_TOI_DA).clamp(0.0, 1.0).sqrt() * (BANG_CAO - 1) as f32;
    let (i0, j0) = ((x as usize).min(BANG_RONG - 2), (y as usize).min(BANG_CAO - 2));
    let (fx, fy) = (x - i0 as f32, y - j0 as f32);
    let k = j0 * BANG_RONG + i0;
    let lerp = |p: f32, q: f32, t: f32| p + (q - p) * t;
    lerp(lerp(b[k], b[k + 1], fx), lerp(b[k + BANG_RONG], b[k + BANG_RONG + 1], fx), fy)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn a_khong_la_lambert_dung() {
        for i in 0..BANG_RONG {
            let ndl = 2.0 * i as f32 / (BANG_RONG - 1) as f32 - 1.0;
            assert_eq!(bang()[i], ndl.max(0.0));
        }
        assert!((tra(0.37, 0.0) - 0.37).abs() < 1e-6 && tra(-0.4, 0.0) == 0.0);
    }

    #[test]
    fn loang_qua_vach_toi_va_tang_theo_a() {
        // sau vạch tối (N·L < 0) vẫn có sáng khi a > 0, nhiều hơn khi a lớn hơn
        let (nho, lon) = (tinh_d(-0.1, 0.05), tinh_d(-0.1, 0.5));
        assert!(nho > 0.0 && lon > nho, "D(-0.1): a=0,05 → {nho}, a=0,5 → {lon}");
        // mặt sáng thẳng đèn tối đi một chút khi loang (cos lõm ở đỉnh), không vượt 1
        let d = tinh_d(1.0, 1.0);
        assert!(d < 1.0 && d > 0.3, "D(1, 1) = {d}");
        // a rất lớn → gần trung bình cos⁺ trên vòng = 1/π
        assert!((tinh_d(0.0, 50.0) - std::f32::consts::FRAC_1_PI).abs() < 0.05);
        // đơn điệu theo N·L
        for j in 0..BANG_CAO {
            let h = &bang()[j * BANG_RONG..][..BANG_RONG];
            assert!(h.windows(2).all(|w| w[1] >= w[0] - 1e-6), "hàng {j} không đơn điệu");
        }
    }
}
