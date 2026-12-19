//! Đo khép (MAT-2.4): khe lớn nhất của các cặp và độ xuyên qua bờ đối diện.
//! Xuyên: với mỗi đỉnh phía trên, lấy cặp có điểm giữa (dáng mới) gần nhất, chiếu (p − giữa) lên hướng
//! "lên" của cặp ở dáng GỐC (dưới → trên); âm nghĩa là đỉnh trên đã vượt xuống dưới đường khép. Phía dưới
//! ngược lại. Hướng lấy ở dáng gốc vì sau khép hai bờ gần trùng, hướng dáng mới mất nghĩa (và lật khi xuyên).

use crate::kieu::{CapKhep, Vec3};

/// Khe lớn nhất giữa hai đỉnh của các cặp (mét); cặp sai chỉ số bị bỏ.
pub fn khe_lon_nhat(dinh: &[Vec3], cap: &CapKhep) -> f32 {
    cap.tren
        .iter()
        .zip(&cap.duoi)
        .filter_map(|(&a, &b)| Some(dinh.get(a as usize)?.distance(*dinh.get(b as usize)?)))
        .fold(0.0, f32::max)
}

/// Độ xuyên lớn nhất (mét, ≥ 0) của đỉnh `tren` / `duoi` qua đường khép, đo trên `moi` với hướng từ `goc`.
pub fn do_xuyen(goc: &[Vec3], moi: &[Vec3], cap: &CapKhep, tren: &[u32], duoi: &[u32]) -> f32 {
    let mut cap_do = Vec::new();
    for (&a, &b) in cap.tren.iter().zip(&cap.duoi) {
        let (Some(&ga), Some(&gb), Some(&ma), Some(&mb)) =
            (goc.get(a as usize), goc.get(b as usize), moi.get(a as usize), moi.get(b as usize))
        else {
            continue;
        };
        if let Some(len) = (ga - gb).try_normalize() {
            cap_do.push(((ma + mb) * 0.5, len));
        }
    }
    let xuyen_ben = |dinh_ben: &[u32], dau: f32| -> f32 {
        let mut lon = 0f32;
        for &v in dinh_ben {
            let Some(&p) = moi.get(v as usize) else { continue };
            let gan = cap_do.iter().min_by(|x, y| x.0.distance_squared(p).total_cmp(&y.0.distance_squared(p)));
            if let Some(&(giua, len)) = gan {
                lon = lon.max(-dau * (p - giua).dot(len));
            }
        }
        lon
    };
    xuyen_ben(tren, 1.0).max(xuyen_ben(duoi, -1.0))
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn do_dung_tren_cap_don() {
        let goc = vec![Vec3::new(0.0, 0.004, 0.0), Vec3::new(0.0, -0.004, 0.0), Vec3::new(0.0, 0.006, 0.0)];
        let cap = CapKhep { tren: vec![0], duoi: vec![1] };
        assert!((khe_lon_nhat(&goc, &cap) - 0.008).abs() < 1e-7);
        assert_eq!(do_xuyen(&goc, &goc, &cap, &[0, 2], &[1]), 0.0);
        // Đỉnh trên (2) bị kéo xuống dưới đường khép 1 mm.
        let moi = vec![Vec3::new(0.0, 0.0001, 0.0), Vec3::ZERO, Vec3::new(0.0, -0.001, 0.0)];
        assert!((do_xuyen(&goc, &moi, &cap, &[0, 2], &[1]) - 0.00105).abs() < 1e-7);
    }
}
