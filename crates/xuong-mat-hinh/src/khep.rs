//! Ràng buộc khép: kéo các cặp đỉnh (bờ mí/môi trên ↔ dưới) về gần nhau tới khe ≤ ngưỡng.
//! Bản THÔ (chỉ dời đỉnh cặp, không lan, không chống xuyên) — giữ cho tương thích. Toán tử MAT-2.4 đã thay
//! nằm ở `khep_lan::khep_lan` (lan điều hoà, quay quanh tâm nhãn cầu); đo khe/xuyên ở `khep_do`.

use crate::kieu::{CapKhep, Vec3};

/// Mỗi cặp có khe > `khe_toi_da` được kéo về khe đúng bằng `khe_toi_da` dọc đường nối; `ty_le_tren` ∈ [0, 1]
/// = phần quãng đường đỉnh trên đi (mí: ~0,8). Trả khe lớn nhất sau khi khép (mét).
pub fn khep(dinh: &mut [Vec3], cap: &CapKhep, khe_toi_da: f32, ty_le_tren: f32) -> f32 {
    let mut lon = 0.0f32;
    for (&a, &b) in cap.tren.iter().zip(&cap.duoi) {
        let (pa, pb) = (dinh[a as usize], dinh[b as usize]);
        let khe = pa.distance(pb);
        if khe > khe_toi_da {
            let huong = (pb - pa) / khe;
            let thieu = khe - khe_toi_da;
            dinh[a as usize] = pa + huong * thieu * ty_le_tren;
            dinh[b as usize] = pb - huong * thieu * (1.0 - ty_le_tren);
        }
        lon = lon.max(dinh[a as usize].distance(dinh[b as usize]));
    }
    lon
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khe_8mm_ve_0_2mm() {
        let mut d = vec![Vec3::new(0.0, 0.004, 0.0), Vec3::new(0.0, -0.004, 0.0)];
        let c = CapKhep { tren: vec![0], duoi: vec![1] };
        let k = khep(&mut d, &c, 0.0002, 0.8);
        assert!(k <= 0.0002 + 1e-7, "{k}");
        assert!((d[0].y - (0.004 - 0.0078 * 0.8)).abs() < 1e-6);
    }
}
