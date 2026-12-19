//! Ảnh nhìn thẳng (chiếu theo −z, z lớn = gần người xem) để đo môi ĐỘC LẬP với hàm tạo hình (MAT-5.6):
//! - lỗ miệng (Funnel): ô ảnh mà vật thấy đầu tiên là thứ lưới nghỉ KHÔNG thấy (lót miệng, hoặc trống), loang từ
//!   tâm miệng; loang chạm mép khung = hở ra ngoài (không phải lỗ);
//! - diện tích môi đỏ còn thấy (Roll): số ô mà tam giác thấy đầu tiên thuộc tập "môi đỏ".

use crate::kieu::Vec3;

/// Ảnh z-buffer: `id[hàng * rong + cột]` = chỉ số tam giác gần nhất (−1 = trống).
#[derive(Clone, Debug, Default)]
pub struct AnhThang {
    pub x0: f32,
    pub y0: f32,
    pub buoc: f32,
    pub rong: usize,
    pub cao: usize,
    pub id: Vec<i32>,
}

/// Lỗ miệng đo trên ảnh: diện tích (m²), tỉ lệ rộng/cao theo HỘP BAO lỗ, cao (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoMieng {
    pub dien_tich: f32,
    pub rong_tren_cao: f32,
    pub cao: f32,
}

/// Chụp các tam giác `chon` (chỉ số vào `tam`) trong khung [x0, x1] × [y0, y1], ô `buoc` mét.
pub fn chup(dinh: &[Vec3], tam: &[[u32; 3]], chon: &[u32], khung: [f32; 4], buoc: f32) -> AnhThang {
    let [x0, y0, x1, y1] = khung;
    let (rong, cao) = (((x1 - x0) / buoc).max(0.0) as usize, ((y1 - y0) / buoc).max(0.0) as usize);
    let mut anh = AnhThang { x0, y0, buoc, rong, cao, id: vec![-1; rong * cao] };
    let mut sau = vec![f32::NEG_INFINITY; rong * cao];
    for &k in chon {
        let [a, b, c] = tam[k as usize].map(|i| dinh[i as usize]);
        let mau = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
        if mau.abs() < 1e-14 || !mau.is_finite() {
            continue;
        }
        let o = |v: f32, g: f32| ((v - g) / buoc).floor();
        let (cx0, cx1) = (o(a.x.min(b.x).min(c.x), x0).max(0.0) as usize, (o(a.x.max(b.x).max(c.x), x0) + 1.0).clamp(0.0, rong as f32) as usize);
        let (cy0, cy1) = (o(a.y.min(b.y).min(c.y), y0).max(0.0) as usize, (o(a.y.max(b.y).max(c.y), y0) + 1.0).clamp(0.0, cao as f32) as usize);
        for r in cy0..cy1 {
            let y = y0 + (r as f32 + 0.5) * buoc;
            for q in cx0..cx1 {
                let x = x0 + (q as f32 + 0.5) * buoc;
                let l1 = ((b.y - c.y) * (x - c.x) + (c.x - b.x) * (y - c.y)) / mau;
                let l2 = ((c.y - a.y) * (x - c.x) + (a.x - c.x) * (y - c.y)) / mau;
                let l3 = 1.0 - l1 - l2;
                let z = l1 * a.z + l2 * b.z + l3 * c.z;
                let o = r * rong + q;
                if l1 >= 0.0 && l2 >= 0.0 && l3 >= 0.0 && z > sau[o] {
                    sau[o] = z;
                    anh.id[o] = k as i32;
                }
            }
        }
    }
    anh
}

/// Tam giác thấy được trong ảnh (độ dài `so_tam`).
pub fn thay_duoc(anh: &AnhThang, so_tam: usize) -> Vec<bool> {
    let mut t = vec![false; so_tam];
    anh.id.iter().filter(|&&k| k >= 0 && (k as usize) < so_tam).for_each(|&k| t[k as usize] = true);
    t
}

/// Diện tích (m²) các ô mà tam giác thấy đầu tiên thuộc `chon`.
pub fn dien_tich_thay(anh: &AnhThang, chon: &[bool]) -> f32 {
    let so = anh.id.iter().filter(|&&k| k >= 0 && chon.get(k as usize).copied().unwrap_or(false)).count();
    so as f32 * anh.buoc * anh.buoc
}

/// Lỗ miệng loang từ điểm `(x, y)`: ô "lỗ" = trống hoặc tam giác thấy đầu tiên không thấy được ở lưới nghỉ
/// (`thay_goc`). None khi điểm đầu không phải lỗ; Some với `cao` âm khi loang chạm mép khung (hở ra ngoài).
pub fn lo_mieng(anh: &AnhThang, thay_goc: &[bool], diem: (f32, f32)) -> Option<LoMieng> {
    let lo = |o: usize| anh.id[o] < 0 || !thay_goc.get(anh.id[o] as usize).copied().unwrap_or(false);
    let (q, r) = (((diem.0 - anh.x0) / anh.buoc) as isize, ((diem.1 - anh.y0) / anh.buoc) as isize);
    if q < 0 || r < 0 || q as usize >= anh.rong || r as usize >= anh.cao || !lo(r as usize * anh.rong + q as usize) {
        return None;
    }
    let mut da = vec![false; anh.id.len()];
    let mut hang = vec![(r as usize, q as usize)];
    da[r as usize * anh.rong + q as usize] = true;
    let (mut so, mut bien) = (0usize, false);
    let (mut ymin, mut ymax, mut xmin, mut xmax) = (usize::MAX, 0usize, usize::MAX, 0usize);
    while let Some((r, q)) = hang.pop() {
        so += 1;
        (ymin, ymax, xmin, xmax) = (ymin.min(r), ymax.max(r), xmin.min(q), xmax.max(q));
        for (dr, dq) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let (r2, q2) = (r as isize + dr, q as isize + dq);
            if r2 < 0 || q2 < 0 || r2 as usize >= anh.cao || q2 as usize >= anh.rong {
                bien = true;
                continue;
            }
            let o = r2 as usize * anh.rong + q2 as usize;
            if !da[o] && lo(o) {
                da[o] = true;
                hang.push((r2 as usize, q2 as usize));
            }
        }
    }
    let ty_le = (xmax + 1 - xmin) as f32 / (ymax + 1 - ymin) as f32;
    let cao = (ymax + 1 - ymin) as f32 * anh.buoc;
    Some(LoMieng { dien_tich: so as f32 * anh.buoc * anh.buoc, rong_tren_cao: ty_le, cao: if bien { -cao } else { cao } })
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn chup_va_lo_hinh_vuong_thung() {
        // Khung vuông 10 mm có lỗ vuông 4 × 2 mm ở giữa (8 tam giác viền), nền phía sau z = −1.
        let p = |x: f32, y: f32, z: f32| Vec3::new(x * 1e-3, y * 1e-3, z * 1e-3);
        let dinh = vec![p(-5., -5., 0.), p(5., -5., 0.), p(5., 5., 0.), p(-5., 5., 0.), p(-2., -1., 0.), p(2., -1., 0.), p(2., 1., 0.), p(-2., 1., 0.), p(-6., -6., -1.), p(6., -6., -1.), p(6., 6., -1.), p(-6., 6., -1.)];
        let tam = vec![[0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7], [8, 9, 10], [8, 10, 11]];
        let khung = [-0.0055, -0.0055, 0.0055, 0.0055];
        let chon: Vec<u32> = (0..10).collect();
        let anh = chup(&dinh, &tam, &chon, khung, 1e-4);
        // Lưới "nghỉ" coi như chỉ thấy 8 tam giác viền: nền (8, 9) không thấy → lỗ.
        let thay: Vec<bool> = (0..10).map(|k| k < 8).collect();
        let lo = lo_mieng(&anh, &thay, (0.0, 0.0)).unwrap();
        assert!((lo.dien_tich - 8e-6).abs() < 0.3e-6, "{lo:?}");
        assert!((lo.rong_tren_cao - 2.0).abs() < 0.05 && (lo.cao - 0.002).abs() < 2e-4, "{lo:?}");
        let vien: Vec<bool> = (0..10).map(|k| k < 8).collect();
        assert!((dien_tich_thay(&anh, &vien) - 92e-6).abs() < 1e-6);
        // Ngoài khung viền (|x| > 5 mm) cũng là lỗ và chạm mép → cao âm.
        assert!(lo_mieng(&anh, &thay, (0.0052, 0.0)).unwrap().cao < 0.0);
        assert!(lo_mieng(&anh, &thay, (-0.004, 0.0)).is_none());
    }
}
