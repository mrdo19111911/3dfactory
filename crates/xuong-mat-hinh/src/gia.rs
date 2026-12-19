//! Dữ liệu giả của toán tử bề mặt: cầu UV và mảng phẳng lưới vuông (không phụ thuộc xuong-mat).

use crate::kieu::Vec3;

/// Cầu UV tâm `tam`, bán kính `r`, `vong` vòng × `doan` đoạn + 2 cực; tam giác hướng ra ngoài.
pub fn cau(tam: Vec3, r: f32, vong: usize, doan: usize) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    cau_bo(tam, r, vong, doan, |_, _| false)
}

/// Như `cau` nhưng bỏ ô (i, j) khi `bo_qua(i, j)` (tạo khe/lỗ có biên).
pub fn cau_bo(tam: Vec3, r: f32, vong: usize, doan: usize, bo_qua: impl Fn(usize, usize) -> bool) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d = vec![tam + Vec3::Y * r];
    for i in 1..=vong {
        let th = std::f32::consts::PI * i as f32 / (vong + 1) as f32;
        for j in 0..doan {
            let ph = std::f32::consts::TAU * j as f32 / doan as f32;
            d.push(tam + r * Vec3::new(th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos()));
        }
    }
    d.push(tam - Vec3::Y * r);
    let v = |i: usize, j: usize| (1 + (i - 1) * doan + j % doan) as u32;
    let (cuoi, mut t) = ((d.len() - 1) as u32, Vec::new());
    for j in 0..doan {
        t.push([0, v(1, j), v(1, j + 1)]);
        t.push([cuoi, v(vong, j + 1), v(vong, j)]);
        for i in (1..vong).filter(|&i| !bo_qua(i, j)) {
            t.push([v(i, j), v(i + 1, j), v(i + 1, j + 1)]);
            t.push([v(i, j), v(i + 1, j + 1), v(i, j + 1)]);
        }
    }
    (d, t)
}

/// Mảng phẳng n × n đỉnh trên mặt z = 0, cạnh `buoc` mét, pháp tuyến +z.
pub fn mang_phang(n: usize, buoc: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let d = (0..n * n).map(|k| Vec3::new((k % n) as f32 * buoc, (k / n) as f32 * buoc, 0.0)).collect();
    let mut t = Vec::new();
    for y in 0..n - 1 {
        for x in 0..n - 1 {
            let a = (y * n + x) as u32;
            let n = n as u32;
            t.push([a, a + 1, a + n + 1]);
            t.push([a, a + n + 1, a + n]);
        }
    }
    (d, t)
}

/// Đầu giả (tất định): ê-líp 0.09 m có mũi nhô, khe miệng (có biên) và hai nhãn cầu rời.
pub fn dau_gia() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    const VONG: usize = 24;
    const DOAN: usize = 48;
    // Khe miệng: vòng 15, nửa trước, 5 ô giữa.
    let khe = |i: usize, j: usize| i == 15 && (j < 3 || j >= DOAN - 2);
    let (mut d, mut t) = cau_bo(Vec3::ZERO, 0.09, VONG, DOAN, khe);
    let mui = Vec3::new(0.0, -0.005, 0.09);
    for p in d.iter_mut() {
        let g = (-p.distance_squared(mui) / (2.0 * 0.012 * 0.012)).exp();
        *p = Vec3::new(p.x * 0.85, p.y * 1.15, p.z) + Vec3::Z * (0.015 * g);
    }
    for x in [0.032f32, -0.032] {
        let (dm, tm) = cau(Vec3::new(x, 0.02, 0.062), 0.012, 7, 12);
        let o = d.len() as u32;
        t.extend(tm.iter().map(|a| a.map(|i| i + o)));
        d.extend(dm);
    }
    (d, t)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn co_dung() {
        let (d, t) = cau(Vec3::ZERO, 1.0, 9, 16);
        assert_eq!(d.len(), 2 + 9 * 16);
        assert_eq!(t.len(), 2 * 16 * 9);
        let (d, t) = mang_phang(5, 0.01);
        assert_eq!((d.len(), t.len()), (25, 32));
        let (d, t) = dau_gia();
        assert_eq!(d.len(), 2 + 24 * 48 + 2 * (2 + 7 * 12));
        assert_eq!(t.len(), 2 * 48 * 24 - 2 * 5 + 2 * 2 * 12 * 7);
    }
}
