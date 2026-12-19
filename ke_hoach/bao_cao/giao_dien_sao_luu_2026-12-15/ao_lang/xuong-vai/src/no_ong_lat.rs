//! Phần hình học của NỞ ỐNG (`no_ong`): trục chính PCA, tâm mặt cắt thân một lát, vòng bao kín theo quạt góc, lọc dọc trục.
//! Tất định (thứ tự cố định, không ngẫu nhiên, không HashMap).

use crate::kieu::Vec3;
use xuong_kieu::kieu::{DMat3, DVec3};

/// Số quạt góc khi xét vòng ống bao kín mặt cắt thân.
pub const SO_QUAT: usize = 8;
/// Dời tâm lát tối đa (m): ống giày công sở lệch ra trước ống chân 6–8 cm sau căn giày (đo 2026-12-16, lát 4 cm;
/// `chan_doan_xuyen_gian_2026-12-15.md` mục 5: tâm lát ngang mắt cá lệch 6,2 và 7,7 cm) → 12 cm. Lệch hơn → lát đó
/// coi như không có thân bên trong.
pub const DOI_MAX: f32 = 0.12;
/// Tầm lấy điểm thân quanh vòng (m, cộng vào bán kính ngoài của vòng): lượt 1 rộng (thân có thể lệch tới ~7 cm, bán kính
/// ống chân ~5,5 cm), lượt 2 quanh tâm thân vừa tìm (đo 2026-12-16, giày công sở; chân kia cách ≥ 25 cm).
pub const TIM_1: f32 = 0.06;
pub const TIM_2: f32 = 0.03;
/// Tỉ số dài tối thiểu của mặt cắt đáy (ống và thân) để có hướng chính: đáy giày công sở 1,9, bàn chân 2,4 (đo 2026-12-16).
pub const DAI_DAY_MIN: f32 = 1.5;

/// Trị riêng lớn nhất + véc-tơ riêng của ma trận đối xứng nửa xác định dương (lặp luỹ thừa, tất định).
fn rieng_lon(c: DMat3) -> (f64, DVec3) {
    let mut x = [c.x_axis, c.y_axis, c.z_axis].into_iter().fold(DVec3::ZERO, |a, v| if v.length_squared() > a.length_squared() { v } else { a });
    if x.length_squared() < 1e-30 {
        return (0.0, DVec3::Y);
    }
    x = x.normalize();
    for _ in 0..200 {
        let y = c * x;
        if y.length_squared() < 1e-30 {
            return (0.0, x);
        }
        x = y.normalize();
    }
    ((c * x).dot(x), x)
}

/// (tâm, trục chính đơn vị, tỉ số độ lệch chuẩn trục 1 / trục 2) của tập điểm.
pub fn truc_chinh(p: &[Vec3]) -> (Vec3, Vec3, f32) {
    let o = p.iter().fold(DVec3::ZERO, |a, q| a + q.as_dvec3()) / p.len().max(1) as f64;
    let mut c = DMat3::ZERO;
    for q in p {
        let d = q.as_dvec3() - o;
        c += DMat3::from_cols(d * d.x, d * d.y, d * d.z);
    }
    c *= 1.0 / p.len().max(1) as f64;
    let (l1, a) = rieng_lon(c);
    let (l2, _) = rieng_lon(c - DMat3::from_cols(a * a.x, a * a.y, a * a.z) * l1);
    let ti = if l2 > 1e-18 { (l1 / l2).sqrt() as f32 } else { f32::INFINITY };
    (o.as_vec3(), a.as_vec3(), ti)
}

/// (góc hướng chính rad, tỉ số độ lệch chuẩn trục 1 / trục 2) của tập điểm 2D; < 3 điểm → None.
pub fn huong_2d(p: &[[f32; 2]]) -> Option<(f32, f32)> {
    if p.len() < 3 {
        return None;
    }
    let n = p.len() as f64;
    let (mx, my) = p.iter().fold((0.0f64, 0.0f64), |(x, y), q| (x + q[0] as f64, y + q[1] as f64));
    let (mx, my) = (mx / n, my / n);
    let (mut a, mut b, mut c) = (0.0f64, 0.0f64, 0.0f64);
    for q in p {
        let (dx, dy) = (q[0] as f64 - mx, q[1] as f64 - my);
        (a, b, c) = (a + dx * dx, b + dx * dy, c + dy * dy);
    }
    let goc = 0.5 * (2.0 * b).atan2(a - c);
    let r = (((a - c) * 0.5).powi(2) + b * b).sqrt();
    let (l1, l2) = ((a + c) * 0.5 + r, (a + c) * 0.5 - r);
    Some((goc as f32, if l2 > 1e-18 * n { (l1 / l2).sqrt() as f32 } else { f32::INFINITY }))
}

/// Góc xoay (rad, trong (−π/2, π/2]) đưa hướng chính của `ong` về hướng chính của `than` (điểm 2D); một trong hai
/// gần tròn (tỉ số < `DAI_DAY_MIN`) hoặc thiếu điểm → 0.
pub fn goc_xoay(ong: &[[f32; 2]], than: &[[f32; 2]]) -> f32 {
    let (Some((go, ro)), Some((gt, rt))) = (huong_2d(ong), huong_2d(than)) else { return 0.0 };
    if !(ro >= DAI_DAY_MIN && rt >= DAI_DAY_MIN) {
        return 0.0;
    }
    let pi = std::f32::consts::PI;
    let g = (gt - go + pi / 2.0).rem_euclid(pi) - pi / 2.0;
    if g <= -pi / 2.0 { g + pi } else { g }
}

fn quat(d: [f32; 2]) -> usize {
    let g = d[1].atan2(d[0]); // −π..π
    (((g + std::f32::consts::PI) / std::f32::consts::TAU * SO_QUAT as f32) as usize).min(SO_QUAT - 1)
}

/// Giữa hộp 2D của các điểm; rỗng → None.
pub fn giua_hop<'a>(p: impl Iterator<Item = &'a [f32; 2]>) -> Option<[f32; 2]> {
    let (lo, hi) = p.fold(([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
    lo[0].is_finite().then(|| [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5])
}

fn kc2(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Tâm mặt cắt thân trong lát quanh vòng tâm `c`, bán kính ngoài `r_max`: giữa hộp các điểm thân cách `c` ≤ r_max +
/// `TIM_1`, rồi giữa hộp các điểm cách tâm đó ≤ r_max + `TIM_2`. None khi < 3 điểm hoặc tâm lệch `c` > `DOI_MAX`.
pub fn tam_than(than: &[[f32; 2]], c: [f32; 2], r_max: f32) -> Option<[f32; 2]> {
    let mut t = c;
    for tim in [TIM_1, TIM_2] {
        let gan: Vec<&[f32; 2]> = than.iter().filter(|q| kc2(**q, t) <= r_max + tim).collect();
        if gan.len() < 3 {
            return None;
        }
        t = giua_hop(gan.into_iter())?;
    }
    (kc2(t, c) <= DOI_MAX).then_some(t)
}

/// Vòng `vong` bao kín quanh `c`: cả `SO_QUAT` quạt 45° đều có điểm.
pub fn bao_kin(vong: &[[f32; 2]], c: [f32; 2]) -> bool {
    let mut co = [false; SO_QUAT];
    for p in vong {
        co[quat([p[0] - c[0], p[1] - c[1]])] = true;
    }
    co.iter().all(|&x| x)
}

/// Trung bình trượt bán kính `w` (biên co cửa sổ).
pub fn tb_truot<T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(x: &[T], w: usize) -> Vec<T> {
    (0..x.len())
        .map(|k| {
            let (a, b) = (k.saturating_sub(w), (k + w).min(x.len() - 1));
            let tong = x[a + 1..=b].iter().fold(x[a], |s, v| s + *v);
            tong * (1.0 / (b - a + 1) as f32)
        })
        .collect()
}

/// Bao trên trơn: giãn cực đại bán kính `w + 1` rồi trung bình trượt bán kính `w` → kết quả ≥ x ở mọi lát và ở hai
/// lát kề (nội suy tuyến tính giữa hai lát không xuống dưới giá trị của lát gần nhất).
pub fn bao_tren_tron(x: &[f32], w: usize) -> Vec<f32> {
    let gian: Vec<f32> = (0..x.len()).map(|k| x[k.saturating_sub(w + 1)..=(k + w + 1).min(x.len() - 1)].iter().copied().fold(f32::MIN, f32::max)).collect();
    tb_truot(&gian, w)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn truc_chinh_tru_dung() {
        let p: Vec<Vec3> = (0..200).map(|i| { let g = i as f32 * 0.7; Vec3::new(0.05 * g.cos(), i as f32 * 0.003, 0.05 * g.sin()) }).collect();
        let (_, a, ti) = truc_chinh(&p);
        assert!(a.y.abs() > 0.99 && ti > 3.0, "{a} {ti}");
    }

    #[test]
    fn tam_than_lech_va_bao_kin() {
        let tron = |r: f32, x: f32| -> Vec<[f32; 2]> { (0..48).map(|i| { let g = i as f32 / 48.0 * std::f32::consts::TAU; [x + r * g.cos(), r * g.sin()] }).collect() };
        let (vong, mut than) = (tron(0.06, 0.0), tron(0.05, 0.07));
        than.extend(tron(0.05, 0.4)); // chân kia, xa
        let t = tam_than(&than, [0.0, 0.0], 0.06).expect("có thân");
        assert!((t[0] - 0.07).abs() < 1e-3 && t[1].abs() < 1e-3, "{t:?}");
        assert!(bao_kin(&vong, [0.03, 0.0]) && !bao_kin(&vong, [0.07, 0.0]));
        let s = bao_tren_tron(&[1.0, 1.0, 1.3, 1.0, 1.0, 1.0, 1.0], 1);
        assert!(s[1] >= 1.3 && s[2] >= 1.3 && s[3] >= 1.3 && s[6] < 1.3, "{s:?}");
    }
}
