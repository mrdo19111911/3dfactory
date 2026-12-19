//! Test nội bộ NGUON-3.1 trên `gia::ncm_gia()`: bảng trục, kẹp, meta, đủ 5 loại, tên lạ.

use super::*;
use crate::gia::{ncm_gia, tham_so_gia};

#[test]
fn bang_truc_gia() {
    let nv = ncm_gia();
    let t = BangTruc::moi(&nv.thanh, nv.kho.so_morph());
    assert_eq!(t.loai, vec![DON, DUONG, AM, TO_HOP, TO_HOP, TO_HOP, TO_HOP, DON, TAT]);
    assert_eq!(t.truc0, vec![0, 1, 1, 2, 2, 2, 2, 0, 0]);
    // Thanh 0: Don_rong + bản riêng Kieu2; thanh 1: DUONG/AM; thanh 2, 3: 4 TO_HOP.
    assert_eq!(t.phu, vec![vec![0, 7], vec![1, 2], vec![3, 4, 5, 6], vec![3, 4, 5, 6]]);
    let th = t.to_hop[5].as_ref().unwrap();
    assert_eq!((th.thanh.clone(), th.dau.clone(), th.he_so), (vec![2, 3], vec![-1.0, 1.0], 0.5));
    assert!(t.to_hop[0].is_none() && t.to_hop[8].is_none());
}

#[test]
fn bang_truc_du_lieu_hong_khong_panic() {
    let mut b = ncm_gia().thanh;
    b.tr_con_tro.truncate(4);
    b.tr_thanh[0] = 99;
    let t = BangTruc::moi(&b, 9);
    assert_eq!(t.loai[5], TAT);
    assert!(t.phu.iter().all(|p| !p.contains(&0)));
}

#[test]
fn trong_so_tay() {
    let nv = ncm_gia();
    let p = tham_so_gia(); // Don_rong 0.4, Than_Cao 0.5, Mat_A 0.3, Mat_B −0.2, tuoi 0.5
    let (v, meta, kieu) = giai_tham_so(&nv, &p).unwrap();
    let (vc, cong) = gia_tri_cuoi(&nv, &v, &meta, true);
    // meta tuoi = 0.5: thanh 1 += 0.75·0.5, thanh 0 += 0.25·0.5.
    assert_eq!(cong, vec![0.125, 0.375, 0.0, 0.0]);
    assert!(vc.iter().zip([0.525, 0.875, 0.3, -0.2]).all(|(a, b)| (a - b).abs() < 1e-15), "{vc:?}");
    let w = trong_so_tham_so(&nv, &p, true).unwrap();
    let to_hop = |a: f64, b: f64| if a + b > 0.0 { (a + b) * 0.5 } else { 0.0 };
    let (a, b) = (vc[2], vc[3]);
    let can = [vc[0], vc[1], 0.0, to_hop(a, b), to_hop(a, -b), to_hop(-a, b), to_hop(-a, -b), 0.0, 0.0];
    assert_eq!(kieu, 0);
    for (m, (x, y)) in w.iter().zip(can).enumerate() {
        assert!((x - y).abs() < 1e-15, "morph {m}: {x} vs {y}");
    }
}

#[test]
fn kep_va_meta_am() {
    let nv = ncm_gia();
    let v = vec![2.0, -3.0, 0.0, 0.0];
    let (vc, _) = gia_tri_cuoi(&nv, &v, &[-2.0], true);
    // u = −1: thanh 1 += −(−0.5)·(−1) = −0.5; thanh 0 += 0 → kẹp [0,1] / [−1,1].
    assert_eq!(vc, vec![1.0, -1.0, 0.0, 0.0]);
    let (vc, cong) = gia_tri_cuoi(&nv, &v, &[-2.0], false);
    assert_eq!((vc, cong), (vec![2.0, -3.5, 0.0, 0.0], vec![0.0, -0.5, 0.0, 0.0]));
    assert!(kep_np(f64::NAN, 0.0, 1.0).is_nan());
}

#[test]
fn kieu2_va_ten_la() {
    let nv = ncm_gia();
    let mut p = tham_so_gia();
    p.kieu = "Kieu2".into();
    let w = trong_so_tham_so(&nv, &p, true).unwrap();
    assert_eq!(w[0], 0.0, "Kieu2 tắt bản chung");
    assert!(w[7] > 0.0, "Kieu2 dùng bản riêng");
    for (sua, loai) in [(0, "thanh"), (1, "meta"), (2, "kiểu thân")] {
        let mut q = tham_so_gia();
        match sua {
            0 => drop(q.gia_tri.insert("khong_co".into(), 1.0)),
            1 => drop(q.meta.insert("khong_co".into(), 1.0)),
            _ => q.kieu = "khong_co".into(),
        }
        match trong_so_tham_so(&nv, &q, true) {
            Err(LoiNguon::TenLa { loai: l, ten }) => assert_eq!((l, ten.as_str()), (loai, "khong_co")),
            r => panic!("cần TenLa {loai}, có {r:?}"),
        }
    }
}
