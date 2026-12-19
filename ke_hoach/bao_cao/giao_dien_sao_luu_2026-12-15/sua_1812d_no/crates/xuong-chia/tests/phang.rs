//! Test 2 (mặt phẳng), 6 (noi_suy), 7 (điều kiện dừng), 9 (đầu vào xấu).
mod chung;
use chung::*;
use glam::Vec3;
use xuong_chia::{lap_bang, BangChia, ThamSo};

#[test]
fn t2_mat_phang_khong_chia() {
    let l = o_vuong(10, |_, _| 0.0);
    for luot in [1u8, 3] {
        let b = lap_bang(&l.0, &l.1, &ts(0.5, luot));
        assert!(b.khong_chia());
        assert_eq!(b.tam, l.1);
        assert_eq!(b.goc, (0..l.1.len() as u32).collect::<Vec<_>>());
        assert_eq!(b.so_dinh(), l.0.len());
        assert!(b.dung_cho(&l.1));
        let phap: Vec<Vec3> = (0..l.0.len()).map(|i| Vec3::new(i as f32, -0.0, f32::NAN)).collect();
        let (mut p, mut n) = (vec![Vec3::ONE; 3], Vec::new());
        b.dat_dinh(&l.0, &phap, &mut p, &mut n);
        let bit = |v: &[Vec3]| v.iter().flat_map(|x| x.to_array().map(f32::to_bits)).collect::<Vec<_>>();
        assert_eq!(bit(&p), bit(&l.0));
        assert_eq!(bit(&n), bit(&phap));
    }
}

#[test]
fn t6_noi_suy_va_dinh_goc() {
    let l = o_vuong(6, |x, y| 0.4 * ((x * 6.0).sin() + (y * 5.0).cos()));
    let (b, p) = chia(&l, &ts(5.0, 2));
    assert!(!b.khong_chia());
    let uv: Vec<[f32; 2]> = l.0.iter().map(|v| [v.x, v.y]).collect();
    let uv2 = b.noi_suy(&uv, |a, c| [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5]);
    assert_eq!(uv2.len(), b.so_dinh());
    assert_eq!(&uv2[..uv.len()], &uv[..]);
    for (k, c) in b.cha.iter().enumerate() {
        let (a, d) = (uv2[c[0] as usize], uv2[c[1] as usize]);
        assert_eq!(uv2[uv.len() + k], [(a[0] + d[0]) * 0.5, (a[1] + d[1]) * 0.5]);
    }
    // Đỉnh gốc chép nguyên; xy của đỉnh mới gần trung điểm (mặt z = h(x, y)).
    assert_eq!(&p[..l.0.len()], &l.0[..]);
    for (k, u) in uv2[uv.len()..].iter().enumerate() {
        let v = p[uv.len() + k];
        assert!((v.x - u[0]).abs() < 0.05 && (v.y - u[1]).abs() < 0.05, "{v:?} {u:?}");
    }
    // Thuộc tính ngắn hơn số đỉnh gốc: không panic, không thêm đỉnh mới.
    assert_eq!(b.noi_suy(&uv[..3], |a, _| *a).len(), 3);
}

#[test]
fn t7_dieu_kien_dung() {
    let l = cau(1);
    let mot = lap_bang(&l.0, &l.1, &ts(1.0, 1)).tam.len();
    let hai = lap_bang(&l.0, &l.1, &ts(1.0, 2)).tam.len();
    assert_eq!((mot, hai), (320, 1280));
    let tran = |t: usize| ThamSo { tam_toi_da: t, ..ts(1.0, 3) };
    assert!(lap_bang(&l.0, &l.1, &tran(319)).khong_chia());
    assert_eq!(lap_bang(&l.0, &l.1, &tran(320)).tam.len(), 320);
    assert_eq!(lap_bang(&l.0, &l.1, &tran(1279)).tam.len(), 320);
    assert_eq!(lap_bang(&l.0, &l.1, &tran(5119)).tam.len(), 1280);
    assert!(lap_bang(&l.0, &l.1, &ts(1.0, 0)).khong_chia());
    let lon = ThamSo { canh_nho_nhat: 10.0, ..ts(1.0, 3) };
    assert!(lap_bang(&l.0, &l.1, &lon).khong_chia());
    // Cạnh cầu 80 mặt ≈ 0,55: canh_nho_nhat 0,2 cho một lượt (0,55 ≥ 0,4) rồi dừng (0,28 < 0,4).
    let vua = ThamSo { canh_nho_nhat: 0.2, ..ts(1.0, 3) };
    assert_eq!(lap_bang(&l.0, &l.1, &vua).tam.len(), 320);
    assert!(lap_bang(&l.0, &l.1, &ts(f32::NAN, 3)).khong_chia());
}

fn chay_xau(p: &[Vec3], t: &[[u32; 3]]) {
    for ts in [ts(0.1, 3), ThamSo { canh_nho_nhat: f32::NAN, ..ts(0.1, 2) }, ts(-5.0, 2)] {
        let b = lap_bang(p, t, &ts);
        let (mut a, mut n) = (Vec::new(), Vec::new());
        b.dat_dinh(p, &[], &mut a, &mut n);
        b.dat_dinh(&p[..p.len() / 2], p, &mut a, &mut n);
        assert_eq!(a.len(), b.so_dinh());
        let _ = b.noi_suy(p, |x, y| *x + *y);
        let _ = b.dung_cho(t);
    }
}

#[test]
fn t9_dau_vao_xau_khong_panic() {
    chay_xau(&[], &[]);
    chay_xau(&[Vec3::ZERO], &[[0, 0, 0], [0, 5, 9]]);
    let (mut p, mut t) = cau(1);
    t.push([0, 1, 999]);
    t.push([2, 2, 3]);
    t.push(t[0]); // cạnh có 3+ tam giác
    t.push([t[1][0], t[1][2], t[1][1]]); // tam giác lật trùng
    chay_xau(&p, &t);
    p[5] = Vec3::NAN;
    p[7] = Vec3::new(f32::INFINITY, 0.0, 0.0);
    p.push(p[3]); // đỉnh trùng vị trí không dùng
    chay_xau(&p, &t);
    // Mép hở: hai tam giác gập 90°.
    let p = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    chay_xau(&p, &[[0, 1, 2], [1, 0, 3]]);
    // Tam giác suy biến (thẳng hàng) cạnh tam giác cong.
    let p = [Vec3::ZERO, Vec3::X, Vec3::X * 2.0, Vec3::Y, Vec3::Z];
    chay_xau(&p, &[[0, 1, 3], [1, 0, 4], [0, 1, 2]]);
    let _ = BangChia::default().noi_suy(&[1, 2], |a, _| *a);
    BangChia::default().dat_dinh(&[], &[], &mut Vec::new(), &mut Vec::new());
}
