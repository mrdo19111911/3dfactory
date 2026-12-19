//! DONG-1.1: hằng hướng, don_vi, huong, truc_gap, q_truc — tính chất + so golden `vang/dong/xoay.npz` (< 1e-9).

use xuong_dong::huong::q_tu_truc_goc_d;
use xuong_dong::kieu::*;
use xuong_vang::kieu::Vang;

fn vang() -> Vang {
    xuong_vang::nap::nap("dong", "xoay").expect("đọc xoay.npz").expect("thiếu golden vang/dong/xoay.npz")
}

fn v3(a: &[f64], i: usize) -> V3 {
    V3::new(a[3 * i], a[3 * i + 1], a[3 * i + 2])
}

fn lech(a: V3, b: V3) -> f64 {
    (a - b).abs().max_element()
}

#[test]
fn hang_huong_gltf() {
    assert_eq!((TRUOC, TRAI, LEN, SAN), (V3::Z, V3::X, V3::Y, 0.0));
    let v = vang();
    for (k, h) in [("ra.TRUOC", TRUOC), ("ra.TRAI", TRAI), ("ra.LEN", LEN)] {
        assert_eq!(v3(&v.f64(k).unwrap(), 0), h, "{k}");
    }
}

#[test]
fn don_vi_huong_tinh_chat() {
    let v = V3::new(3.0, -4.0, 12.0);
    assert!((don_vi(v, None).length() - 1.0).abs() < 1e-15);
    assert_eq!(don_vi(V3::ZERO, None), V3::ZERO);
    assert_eq!(don_vi(V3::splat(1e-11), Some(LEN)), LEN);
    assert_eq!(don_vi(V3::ZERO, Some(TRAI)), TRAI);
    assert!(lech(huong(V3::ONE, V3::new(1.0, 3.0, 1.0)), LEN) < 1e-15);
}

#[test]
fn truc_gap_va_q_truc_tinh_chat() {
    // Xoay DƯƠNG quanh trục gập đưa d về phía `toi`.
    let (d, toi) = (V3::new(0.2, -1.0, 0.1), V3::new(0.0, 0.3, 1.0));
    let t = truc_gap(d, toi).unwrap();
    assert!((t.length() - 1.0).abs() < 1e-15 && t.dot(d).abs() < 1e-15 && t.dot(toi).abs() < 1e-15);
    let d2 = q_truc(t, 0.1) * d.normalize();
    assert!(d2.dot(toi.normalize()) > d.normalize().dot(toi.normalize()));
    assert!(matches!(truc_gap(LEN, LEN * 2.0), Err(LoiDong::NgoaiTam(_))));
    assert!(matches!(truc_gap(LEN, -LEN), Err(LoiDong::NgoaiTam(_))));
    // q_truc khớp glam (góc thường) và chuẩn hoá trục.
    let q = q_truc(V3::new(0.0, 0.0, 5.0), 0.7);
    assert!(q.abs_diff_eq(Q::from_axis_angle(V3::Z, 0.7), 1e-15));
    assert_eq!(q_truc(TRAI, 0.0), Q::IDENTITY);
    assert_eq!(q_tu_truc_goc_d(V3::ZERO), Q::IDENTITY);
}

#[test]
fn vang_don_vi_huong() {
    let v = vang();
    let (vv, du) = (v.f64("vao.don_vi.v").unwrap(), v.f64("vao.don_vi.du_phong").unwrap());
    let (r1, r2) = (v.f64("ra.don_vi.khong_du_phong").unwrap(), v.f64("ra.don_vi.co_du_phong").unwrap());
    let mut m: f64 = 0.0;
    for i in 0..vv.len() / 3 {
        m = m.max(lech(don_vi(v3(&vv, i), None), v3(&r1, i)));
        m = m.max(lech(don_vi(v3(&vv, i), Some(v3(&du, 0))), v3(&r2, i)));
    }
    let (a, b, r) = (v.f64("vao.huong.a").unwrap(), v.f64("vao.huong.b").unwrap(), v.f64("ra.huong.ket_qua").unwrap());
    for i in 0..a.len() / 3 {
        m = m.max(lech(huong(v3(&a, i), v3(&b, i)), v3(&r, i)));
    }
    println!("don_vi + huong: lệch golden max = {m:e}");
    assert!(m < 1e-9, "lệch {m:e}");
}

#[test]
fn vang_truc_gap() {
    let v = vang();
    let (d, toi) = (v.f64("vao.truc_gap.d").unwrap(), v.f64("vao.truc_gap.toi").unwrap());
    let (r, loi) = (v.f64("ra.truc_gap.truc").unwrap(), v.i64("ra.truc_gap.la_loi").unwrap());
    let (mut m, mut so_loi): (f64, usize) = (0.0, 0);
    for i in 0..d.len() / 3 {
        match truc_gap(v3(&d, i), v3(&toi, i)) {
            Ok(t) => {
                assert_eq!(loi[i], 0, "ca {i}: Python báo lỗi, Rust không");
                m = m.max(lech(t, v3(&r, i)));
            }
            Err(_) => {
                assert_ne!(loi[i], 0, "ca {i}: Rust báo lỗi, Python không");
                so_loi += 1;
            }
        }
    }
    println!("truc_gap: lệch golden max = {m:e}, {so_loi} ca lỗi khớp");
    assert!(m < 1e-9 && so_loi > 0);
}

#[test]
fn vang_q_truc() {
    let v = vang();
    let (truc, goc, q) = (v.f64("vao.q_truc.truc").unwrap(), v.f64("vao.q_truc.goc").unwrap(), v.f64("ra.q_truc.q").unwrap());
    let qm = v.f64("ra.q_truc.mang.q").unwrap();
    let q4 = |a: &[f64], i: usize| Q::from_xyzw(a[4 * i], a[4 * i + 1], a[4 * i + 2], a[4 * i + 3]);
    let lq = |a: Q, b: Q| (a - b).to_array().iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut m: f64 = 0.0;
    for i in 0..goc.len() {
        m = m.max(lq(q_truc(v3(&truc, i), goc[i]), q4(&q, i)));
    }
    for i in 0..qm.len() / 4 {
        m = m.max(lq(q_truc(v3(&truc, 0), goc[i]), q4(&qm, i)));
    }
    println!("q_truc: lệch golden max (từng thành phần) = {m:e}");
    assert!(m < 1e-9);
}
