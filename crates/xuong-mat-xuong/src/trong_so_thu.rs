use super::*;
use crate::gia::dau_gia;

#[test]
fn rigify_theo_ten() {
    let g = dau_gia();
    let mut xuong = g.xuong[..4].to_vec();
    xuong[1].ten = "jaw".into();
    let mut nhom = g.nhom.clone();
    nhom.them("DEF-ear.L", &[0, 1], &[1.0, 1.0]);
    nhom.them("MCH-jaw", &[0], &[0.5]);
    let h = hang_rigify(&nhom, &xuong, g.nv.dinh.len()).unwrap();
    // DEF-jaw → xương 1; DEF-eye.* không có xương tên eye.* → bỏ; tai bỏ; MCH-jaw cộng dồn vào xương 1.
    let (jaw, _) = g.nhom.nhom("DEF-jaw").unwrap();
    for i in 0..g.nv.dinh.len() {
        let can = if jaw.contains(&(i as u32)) { 1.0 } else { 0.0 } + if i == 0 { 0.5 } else { 0.0 };
        let co: f32 = h[i].iter().map(|x| x.1).sum();
        assert!((co - can).abs() < 1e-6, "đỉnh {i}");
        assert!(h[i].iter().all(|x| x.0 == 1));
    }
}

#[test]
fn gauss_lop_gan_xuong() {
    let g = dau_gia();
    let n = g.khoang[0].end as usize;
    let tam: Vec<[u32; 3]> = g.nv.tam.iter().copied().filter(|t| t.iter().all(|&i| (i as usize) < n)).collect();
    let ke = Ke::tu_tam(&tam, g.nv.dinh.len());
    let lop = &g.xuong[4..];
    let p = gauss_lop(&g.nv.dinh, &ke, lop, 20, 0.004, 0.008);
    assert_eq!(p.len(), g.nv.dinh.len());
    for (b, x) in lop.iter().enumerate() {
        // Đỉnh khớp đầu xương: phủ 1, xương đó nặng nhất.
        let i = x.dau.chi_so[0] as usize;
        assert!((p[i].phu - 1.0).abs() < 1e-6);
        assert_eq!(p[i].hang[0].0, 20 + b as u32);
    }
    for (i, q) in p.iter().enumerate() {
        if q.hang.is_empty() {
            assert_eq!(q.phu, 0.0);
            continue;
        }
        assert!((q.hang.iter().map(|x| x.1).sum::<f32>() - 1.0).abs() < 1e-5);
        assert!(q.phu > 0.0 && q.phu <= 1.0);
        // Mắt nằm ngoài da: không xương lớp mới nào với tới.
        assert!(i < n, "đỉnh mắt {i} có lớp Gauss");
    }
}

#[test]
fn nhom_hong_bao_loi() {
    let g = dau_gia();
    let xuong = g.xuong[..4].to_vec();
    let n = g.nv.dinh.len();
    let mut vuot = g.nhom.clone();
    *vuot.con_tro.last_mut().unwrap() += 5;
    let mut thieu = g.nhom.clone();
    thieu.con_tro.pop();
    let mut giam = g.nhom.clone();
    giam.con_tro[1] = giam.con_tro[2] + 1;
    for h in [vuot, thieu, giam] {
        assert!(hang_rigify(&h, &xuong, n).is_err(), "{:?}", h.con_tro);
    }
    for h in [NhomTrongSo::rong(), NhomTrongSo::default()] {
        assert!(hang_rigify(&h, &xuong, n).unwrap().iter().all(|h| h.is_empty()));
    }
}

#[test]
fn trong_mieng_khong_lai_da() {
    assert!(la_trong_mieng("teeth.B") && la_trong_mieng("tongue.002") && !la_trong_mieng("lip.B.L") && !la_trong_mieng("teethx"));
    // Xương 0 = teeth.B, 1 = lip.B.L, 2 = chin.L. Đỉnh 0: da trộn → bỏ răng, tổng giữ 1,5; đỉnh 1: da chỉ răng → giữ;
    // đỉnh 2: không phải da (lưới răng) trộn → giữ.
    let trong = [true, false, false];
    let tron = vec![(0, 0.5), (1, 0.6), (2, 0.4)];
    let mut h: Vec<Hang> = vec![tron.clone(), vec![(0, 1.0)], tron.clone()];
    bo_trong_mieng(&mut h, &trong, &[true, true, false]);
    assert_eq!(h[0].len(), 2);
    assert!((h[0][0].1 - 0.9).abs() < 1e-6 && (h[0][1].1 - 0.6).abs() < 1e-6, "{:?}", h[0]);
    assert_eq!(h[1], vec![(0, 1.0)]);
    assert_eq!(h[2], tron);
}
