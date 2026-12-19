//! Dữ liệu giả: mảng phẳng n × n (cạnh 1 cm) và bản nén/giãn đều theo trục x.

use crate::kieu::Vec3;

/// Co giãn theo x với hệ số `k` (k < 1 = nén).
pub fn co_gian_x(dinh: &[Vec3], k: f32) -> Vec<Vec3> {
    dinh.iter().map(|p| Vec3::new(p.x * k, p.y, p.z)).collect()
}

/// Mảng phẳng n × n đỉnh (z = 0), cạnh `buoc`; trả (đỉnh, tam giác).
pub fn mang(n: usize, buoc: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let d = (0..n * n).map(|k| Vec3::new((k % n) as f32 * buoc, (k / n) as f32 * buoc, 0.0)).collect();
    let mut t = Vec::new();
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            let (a, n) = ((y * n + x) as u32, n as u32);
            t.push([a, a + 1, a + n + 1]);
            t.push([a, a + n + 1, a + n]);
        }
    }
    (d, t)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mang_co_dung() {
        let (d, t) = mang(4, 0.01);
        assert_eq!((d.len(), t.len()), (16, 18));
        assert!((co_gian_x(&d, 0.8)[3].x - 0.024).abs() < 1e-7);
    }
}
