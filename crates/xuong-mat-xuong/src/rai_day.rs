//! Tinh chỉnh vị trí xương trên đường HỞ cong gắt (nếp mí trên rẽ 65–85° tại mốc giữa): rải đều theo cung thật
//! làm dây 3D giữa hai xương kẹp chỗ rẽ ngắn hơn hẳn (19 % ở `nep_mi_tren.R`). Luật chung: dời các xương TRONG
//! (giữ xương đầu và cuối) về phía "dây 3D bằng nhau", nhưng chỉ tới mức lệch đều theo cung còn ≤ `LECH_CUNG_TOI_DA`
//! (nửa ngưỡng ±15 % của MAT-4.3). Đường thẳng/cong đều: dây đã đều theo cung nên gần như không dời.

use crate::kieu::Vec3;
use crate::rai::tim_doan;

/// Lệch đều theo cung tối đa sau tinh chỉnh (tỉ lệ).
pub const LECH_CUNG_TOI_DA: f32 = 0.075;
/// Số vòng Gauss–Seidel cân dây.
const SO_VONG: usize = 200;

/// Vị trí tại cung `s` trên đa tuyến `p` (`cum` = cung tích luỹ, cùng độ dài với `p` cho đường hở).
fn tai_cung(p: &[Vec3], cum: &[f32], s: f32) -> Vec3 {
    let (k, t) = tim_doan(cum, s);
    p[k.min(p.len() - 1)].lerp(p[(k + 1).min(p.len() - 1)], t)
}

/// max |khoảng/tb − 1| của các khoảng liên tiếp trong `v` (đã là độ dài).
pub fn lech_deu(v: &[f32]) -> f32 {
    let tb = v.iter().sum::<f32>() / v.len().max(1) as f32;
    if tb <= 0.0 {
        return 0.0;
    }
    v.iter().map(|x| (x / tb - 1.0).abs()).fold(0.0, f32::max)
}

fn khoang_cung(s: &[f32]) -> Vec<f32> {
    s.windows(2).map(|w| w[1] - w[0]).collect()
}

/// Vị trí cung làm dây 3D giữa các xương liên tiếp bằng nhau (xương đầu, cuối đứng yên).
fn can_day_hoan_toan(p: &[Vec3], cum: &[f32], s: &[f32]) -> Vec<f32> {
    let mut c = s.to_vec();
    for _ in 0..SO_VONG {
        for k in 1..c.len().saturating_sub(1) {
            let (a, b) = (tai_cung(p, cum, c[k - 1]), tai_cung(p, cum, c[k + 1]));
            // f(x) = |P(x) − a| − |b − P(x)| tăng dần theo x trên [c[k−1], c[k+1]] (đường không quay lại): chia đôi.
            let (mut lo, mut hi) = (c[k - 1], c[k + 1]);
            for _ in 0..30 {
                let m = 0.5 * (lo + hi);
                let x = tai_cung(p, cum, m);
                if x.distance(a) < x.distance(b) {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            c[k] = 0.5 * (lo + hi);
        }
    }
    c
}

/// Tinh chỉnh tại chỗ các cung `s` (tăng dần, đã cách đều) trên đường hở `p`: pha trộn s + α·(s_dây − s) với α
/// lớn nhất (tìm chia đôi) mà lệch đều theo cung ≤ `LECH_CUNG_TOI_DA`. Ít hơn 3 xương: giữ nguyên.
pub fn can_day(p: &[Vec3], cum: &[f32], s: &mut [f32]) {
    if s.len() < 3 || p.len() < 2 {
        return;
    }
    let day = can_day_hoan_toan(p, cum, s);
    let tron = |a: f32| -> Vec<f32> { s.iter().zip(&day).map(|(x, y)| x + a * (y - x)).collect() };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    if lech_deu(&khoang_cung(&tron(1.0))) <= LECH_CUNG_TOI_DA {
        lo = 1.0;
    } else {
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if lech_deu(&khoang_cung(&tron(m))) <= LECH_CUNG_TOI_DA {
                lo = m;
            } else {
                hi = m;
            }
        }
    }
    s.copy_from_slice(&tron(lo));
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::rai::cung_tich_luy;

    #[test]
    fn can_day_tren_duong_gap() {
        // Đường gập góc (rẽ 90°, như nếp mí) dài 2 × 30 mm, 4 xương trong: dây giữa hai xương kẹp đỉnh V ngắn hẳn.
        let mut p: Vec<Vec3> = (0..=30).map(|i| Vec3::new(i as f32 * 1e-3, 0.0, 0.0)).collect();
        let r = Vec3::new(-(90f32.to_radians().cos()), 90f32.to_radians().sin(), 0.0);
        p.extend((1..=30).map(|i| Vec3::new(0.03, 0.0, 0.0) - r * (i as f32 * 1e-3)));
        let cum = cung_tich_luy(&p, false);
        let l = cum[cum.len() - 1];
        let mut s: Vec<f32> = (1..=4).map(|k| l * k as f32 / 5.0).collect();
        let day = |s: &[f32]| lech_deu(&s.windows(2).map(|w| tai_cung(&p, &cum, w[0]).distance(tai_cung(&p, &cum, w[1]))).collect::<Vec<_>>());
        let truoc = day(&s);
        can_day(&p, &cum, &mut s);
        assert!(lech_deu(&khoang_cung(&s)) <= LECH_CUNG_TOI_DA + 1e-4, "{s:?}");
        assert!(day(&s) < truoc - 0.03, "dây {truoc} → {}", day(&s));
        // Đường thẳng: không đổi.
        let q: Vec<Vec3> = (0..=40).map(|i| Vec3::new(i as f32 * 1e-3, 0.0, 0.0)).collect();
        let cq = cung_tich_luy(&q, false);
        let mut t = vec![0.008, 0.016, 0.024, 0.032];
        can_day(&q, &cq, &mut t);
        assert!(t.iter().zip([0.008, 0.016, 0.024, 0.032]).all(|(a, b)| (a - b).abs() < 1e-6), "{t:?}");
    }
}
