//! Đối xứng trái/phải của vùng môi qua cặp đỉnh gương (mặt phẳng x = 0, hệ glTF: Left = +x). Dùng để khử lệch
//! nhỏ do tam giác hoá không gương nhau (trắc địa, thứ tự lặp của phép lan) — không thay cho việc dựng đối xứng.

use crate::kieu::Vec3;

/// Đỉnh gương cách ảnh gương < mức này (m) thì coi là cặp đối xứng.
pub const GH_GUONG: f32 = 1e-4;

/// Ảnh gương của véc-tơ (x → −x).
pub fn lat(v: Vec3) -> Vec3 {
    Vec3::new(-v.x, v.y, v.z)
}

/// Cặp (i, j) gương nhau (đỉnh trên mặt giữa: j = i), chỉ số trong phạm vi `n`.
fn cap(guong: &[Option<u32>], n: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    guong.iter().enumerate().take(n).filter_map(move |(i, g)| g.map(|j| j as usize).filter(|&j| j < n).map(|j| (i, j)))
}

/// Trung bình giá trị vô hướng với đỉnh gương (bỏ qua vô hạn; cả hai vô hạn giữ nguyên).
pub fn doi_xung_vo_huong(v: &mut [f32], guong: &[Option<u32>]) {
    let goc = v.to_vec();
    for (i, j) in cap(guong, goc.len()) {
        v[i] = match (goc[i].is_finite(), goc[j].is_finite()) {
            (true, true) => 0.5 * (goc[i] + goc[j]),
            (false, true) => goc[j],
            _ => goc[i],
        };
    }
}

/// Trường tự đối xứng (núm giữa): d(i) = ½ (d(i) + gương d(j)).
pub fn doi_xung_truong(d: &mut [Vec3], guong: &[Option<u32>]) {
    let goc = d.to_vec();
    for (i, j) in cap(guong, goc.len()) {
        d[i] = 0.5 * (goc[i] + lat(goc[j]));
    }
}

/// Cặp núm trái/phải: trái(i) = ½ (trái(i) + gương phải(j)), rồi phải(j) = gương trái(i) — gương nhau đúng.
pub fn doi_xung_cap(trai: &mut [Vec3], phai: &mut [Vec3], guong: &[Option<u32>]) {
    let n = trai.len().min(phai.len());
    let (l0, r0) = (trai[..n].to_vec(), phai[..n].to_vec());
    for (i, j) in cap(guong, n) {
        trai[i] = 0.5 * (l0[i] + lat(r0[j]));
    }
    for (i, j) in cap(guong, n) {
        phai[j] = lat(trai[i]);
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn guong_ba_dinh() {
        // Đỉnh 0 ↔ 1 gương nhau, đỉnh 2 nằm trên mặt giữa (tự ghép).
        let g = vec![Some(1), Some(0), Some(2)];
        let mut d = vec![Vec3::new(1.0, 2.0, 0.0), Vec3::new(-3.0, 0.0, 0.0), Vec3::Y];
        doi_xung_truong(&mut d, &g);
        assert_eq!(d[0], lat(d[1]));
        let (mut l, mut r) = (vec![Vec3::X, Vec3::ZERO, Vec3::Z], vec![Vec3::ZERO, -Vec3::X * 3.0, Vec3::Z]);
        doi_xung_cap(&mut l, &mut r, &g);
        assert!(l[0].abs_diff_eq(Vec3::X * 2.0, 1e-6) && r[1] == lat(l[0]));
        let mut v = vec![1.0, f32::INFINITY, 5.0];
        doi_xung_vo_huong(&mut v, &g);
        assert_eq!(v, vec![1.0, 1.0, 5.0]);
    }
}
