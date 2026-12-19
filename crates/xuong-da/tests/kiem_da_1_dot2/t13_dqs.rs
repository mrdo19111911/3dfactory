//! DA-1.3 (DQS).
use super::chung::*;
use glam::{DMat4, DQuat, DVec3, Mat4, Vec3};
use xuong_da::dqs::{dqs_qk, quat_kep_tu, QuatKep};
use xuong_da::kieu::*;

/// Ống dọc x, 21 tầng × 16 đỉnh, r = 0,05; xương 0 đứng yên, xương 1 theo `m1`; w1 = smoothstep dọc ống.
fn ong(m1: Mat4) -> (Vec<Vec3>, Da, Vec<Mat4>) {
    let (mut d, mut da) = (vec![], Da { con_tro: vec![0], ..Default::default() });
    for t in 0..21 {
        let s = t as f32 / 20.0;
        let w1 = s * s * (3.0 - 2.0 * s);
        for j in 0..16 {
            let a = std::f32::consts::TAU * j as f32 / 16.0;
            d.push(Vec3::new(s, 0.05 * a.cos(), 0.05 * a.sin()));
            if w1 > 0.5 { da.xuong.extend([1, 0]); da.trong_so.extend([w1, 1.0 - w1]); } else { da.xuong.extend([0, 1]); da.trong_so.extend([1.0 - w1, w1]); }
            da.con_tro.push(da.xuong.len() as u32);
        }
    }
    (d, da, vec![Mat4::IDENTITY, m1])
}
fn r_min(o: &[Vec3]) -> f32 { o.iter().map(|p| Vec3::new(0.0, p.y, p.z).length() / 0.05).fold(f32::MAX, f32::min) }
#[test]
fn t13_van_ong() {
    for g in [30.0f32, 90.0, 150.0, 180.0] {
        let (d, da, ma) = ong(Mat4::from_rotation_x(g.to_radians()));
        let (rd, rl) = (r_min(&gan_dqs(&da, &ma, &d)), r_min(&gan_lbs(&da, &ma, &d)));
        println!("T13 vặn {g}°: r/r0 nhỏ nhất DQS {rd:.4}, LBS {rl:.4}");
        assert!(rd >= 0.98);
        if g == 180.0 { assert!(rl < 0.1 && rd > rl + 0.8, "LBS phải sụp khi vặn 180°"); }
    }
    // uốn 120° quanh z tại x = 0,5: chu vi vòng nhỏ nhất, DQS không kém LBS
    let pv = Mat4::from_translation(Vec3::X * 0.5) * Mat4::from_rotation_z(120f32.to_radians()) * Mat4::from_translation(-Vec3::X * 0.5);
    let (d, da, ma) = ong(pv);
    let chu = |o: &[Vec3]| (0..21).map(|t| (0..16).map(|j| (o[t * 16 + j] - o[t * 16 + (j + 1) % 16]).length()).sum::<f32>()).fold(f32::MAX, f32::min);
    let (cd, cl) = (chu(&gan_dqs(&da, &ma, &d)), chu(&gan_lbs(&da, &ma, &d)));
    println!("T13 uốn 120°: chu vi vòng nhỏ nhất / gốc: DQS {:.4}, LBS {:.4}", cd / chu(&d), cl / chu(&d));
    assert!(cd >= cl - 1e-6);
}
/// Đáp số DQS tự viết (dạng R·v + t từ quaternion kép, khác công thức của tác giả), ma trận cứng.
fn dqs_ref(da: &Da, q: &[DQuat], t: &[DVec3], d: &[Vec3]) -> Vec<DVec3> {
    (0..d.len()).map(|i| {
        let (xs, ws) = da.hang(i);
        let tr = xs.iter().zip(ws).fold((0.0, 0), |a, (&b, &w)| if w as f64 > a.0 { (w as f64, b as usize) } else { a }).1;
        let (mut b0, mut be) = (DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0), DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0));
        for (&b, &w) in xs.iter().zip(ws) {
            let b = b as usize;
            let s = if q[b].dot(q[tr]) < 0.0 { -1.0 } else { 1.0 } * w as f64;
            b0 = b0 + q[b] * s;
            be = be + DQuat::from_xyzw(t[b].x, t[b].y, t[b].z, 0.0) * q[b] * (0.5 * s);
        }
        let n = b0.length();
        let (c0, ce) = (b0 * (1.0 / n), be * (1.0 / n));
        let tt = ce * c0.conjugate() * 2.0;
        c0 * d[i].as_dvec3() + DVec3::new(tt.x, tt.y, tt.z)
    }).collect()
}
#[test]
#[allow(clippy::approx_constant)] // 3.14159 là hằng thử cố định, không đổi để giữ nguyên kết quả
fn t13_toan_hoc() {
    let mut r = R(5);
    let (dinh, _, da) = luoi(4000, 7, 4, &mut r);
    let q: Vec<DQuat> = (0..7).map(|_| DQuat::from_axis_angle(DVec3::new(r.s(), r.s(), r.s() + 1e-3).normalize(), r.s() * 3.14159)).collect();
    let t: Vec<DVec3> = (0..7).map(|_| DVec3::new(r.s(), r.s(), r.s()) * 0.5).collect();
    let ma: Vec<Mat4> = q.iter().zip(&t).map(|(q, t)| DMat4::from_rotation_translation(*q, *t).as_mat4()).collect();
    let o = gan_dqs(&da, &ma, &dinh);
    let l = lech64(&o, &dqs_ref(&da, &q, &t, &dinh));
    println!("T13 DQS vs tự viết (R·v+t, góc tới ±π): {l:.3e} m");
    assert!(l <= 1e-6);
    // q ≡ −q: đảo dấu tập con xương ngẫu nhiên
    let qk: Vec<QuatKep> = ma.iter().map(quat_kep_tu).collect();
    let mut lq = 0f64;
    for m in 0..64u32 {
        let qd: Vec<QuatKep> = qk.iter().enumerate().map(|(i, k)| if m >> (i % 6) & 1 == 1 { k.doi_dau() } else { *k }).collect();
        let mut o2 = vec![Vec3::NAN; dinh.len()];
        dqs_qk(&da, &qd, &dinh, &mut o2);
        lq = lq.max(lech(&o, &o2));
    }
    println!("T13 q/−q: {lq:.3e} m");
    assert!(lq <= 1e-6);
    // bất biến thứ tự xương trong hàng
    let mut da2 = da.clone();
    for i in 0..dinh.len() { let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize); da2.xuong[a..b].reverse(); da2.trong_so[a..b].reverse(); }
    let lp = lech(&o, &gan_dqs(&da2, &ma, &dinh));
    println!("T13 đảo thứ tự xương/hàng: {lp:.3e} m");
    assert!(lp <= 1e-6);
    // 1 xương/đỉnh (cả có tỉ lệ/cắt) = LBS
    let (d1, _, da1) = luoi(2000, 6, 1, &mut r);
    let mg: Vec<Mat4> = (0..6).map(|_| (r.cung() * DMat4::from_cols_array(&[1.4, 0.2, 0.0, 0.0, 0.0, 0.7, 0.3, 0.0, 0.1, 0.0, 1.2, 0.0, 0.0, 0.0, 0.0, 1.0])).as_mat4()).collect();
    let l1 = lech(&gan_dqs(&da1, &mg, &d1), &gan_lbs(&da1, &mg, &d1));
    println!("T13 1 xương/đỉnh (tỉ lệ+cắt): |DQS−LBS| {l1:.3e} m");
    assert!(l1 <= 1e-5);
    // mọi xương cùng ma trận → M·p
    let m = vec![ma[2]; 7];
    assert!(lech(&gan_dqs(&da, &m, &dinh), &gan_lbs(&da, &m, &dinh)) <= 1e-6);
    // chịu lỗi: ma trận 0, NaN, phản chiếu, xương ngoài, hàng rỗng, w = 0: không panic; hàng không dính NaN thì hữu hạn
    let mut xau = ma.clone();
    xau[0] = Mat4::ZERO; xau[1] = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)); xau[2] = Mat4::from_cols_array(&[f32::NAN; 16]);
    let ox = gan_dqs(&da, &xau, &dinh);
    let hong = (0..dinh.len()).filter(|&i| !da.hang(i).0.iter().any(|&b| b == 2) && !ox[i].is_finite()).count();
    let dd = Da { con_tro: vec![0, 0, 1, 2], xuong: vec![99, 0], trong_so: vec![1.0, 0.0] };
    let od = gan_dqs(&dd, &ma, &[Vec3::X; 4]);
    println!("T13 lỗi: đỉnh không dính NaN mà ra không hữu hạn = {hong}; hàng rỗng/xương ngoài: {:?}", &od[..3]);
    assert_eq!(hong, 0);
    assert_eq!(bits(&od[..2]), bits(&[Vec3::X; 2]));
    assert_eq!(bits(&gan_dqs(&da, &ma, &dinh)), bits(&o), "tất định");
}
