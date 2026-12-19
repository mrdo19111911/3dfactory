//! Kiểm nhân nhanh (`nhan`, `nhan_uon`, `xen_ke`, `tich_phan_gop`) so với bản tham chiếu (`keo`, `uon`,
//! `neo_xa`, `tich_phan`): cùng kết quả tới làm tròn f32 / sai số atan2 đa thức.

use xuong_pbd::kieu::*;
use xuong_pbd::nhan::{atan2_nhanh, quet_keo, quet_neo, GoiKeo, GoiNeo, GoiUon};
use xuong_pbd::nhan_uon::quet_uon;
use xuong_pbd::xen_ke::xen_ke;
use std::sync::atomic::AtomicU32;
use xuong_pbd::{gia, keo, neo_xa, tich_phan, tich_phan_gop, uon, vi_tri};

/// Số giả ngẫu nhiên xác định trong [−1, 1).
fn ngau(s: &mut u64) -> f32 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*s >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
}

#[test]
fn atan2_sai_so_nho() {
    let mut s = 7u64;
    let mut lon = 0.0f32;
    for _ in 0..200_000 {
        let (y, x) = (ngau(&mut s) * 3.0, ngau(&mut s) * 3.0);
        lon = lon.max((atan2_nhanh(y, x) - y.atan2(x)).abs());
    }
    for (y, x) in [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (1.0, 1.0), (-1.0, -1.0)] {
        lon = lon.max((atan2_nhanh(y, x) - f32::atan2(y, x)).abs());
    }
    assert_eq!(atan2_nhanh(0.0, 0.0), 0.0);
    assert!(lon < 2e-5, "sai số atan2 {lon}");
}

#[test]
fn keo_va_neo_trung_tham_chieu() {
    let mut s = 3u64;
    for _ in 0..1000 {
        let x0: Vec<Vec3> = (0..3).map(|_| Vec3::new(ngau(&mut s), ngau(&mut s), ngau(&mut s))).collect();
        let w = [0.0, 2.0 + ngau(&mut s), 1.0 + ngau(&mut s)];
        let r = RangBuocKeo { a: 1, b: 2, l0: 0.5 + 0.4 * ngau(&mut s), mem: 1e-4 * (1.0 + ngau(&mut s)) };
        let dt = 1.0 / 960.0;
        let (mut xa, mut la) = (x0.clone(), 0.3f32);
        assert!(keo::giai_keo(&mut xa, &w, &r, &mut la, dt));
        let alpha = r.mem / (dt * dt);
        let goi = [GoiKeo { a: 1, b: 2, l0: r.l0, wa: w[1], wb: w[2], alpha, nghich_mau: 1.0 / (w[1] + w[2] + alpha) }];
        let (mut xb, mut lb) = (x0.clone(), [0.3f32]);
        assert_eq!(quet_keo(&mut xb[..], &goi, &mut lb), 0);
        // Mảng chung cho đúng cùng bit.
        let (xc, mut lc) = (vi_tri::tu_vec(&x0), [0.3f32]);
        quet_keo(&mut vi_tri::Chung(&xc), &goi, &mut lc);
        assert_eq!(vi_tri::ra_vec(&xc), xb);
        assert!((la - lb[0]).abs() <= 1e-4 * la.abs().max(1.0));
        assert!(xa.iter().zip(&xb).all(|(p, q)| (*p - *q).length() < 1e-5), "{xa:?} {xb:?}");
        // Neo: đỉnh 1 cách ghim (đỉnh 0) không quá 0,3.
        let g = [Ghim { dinh: 0, dich: x0[0], mem: 0.0 }];
        let (mut ya, mut yb) = (x0.clone(), x0.clone());
        neo_xa::giai_neo_xa(&mut ya, &w, &neo_xa::NeoXa { dinh: 1, ghim: 0, d: 0.3 }, &g);
        quet_neo(&mut yb[..], &[GoiNeo { dinh: 1, ghim: 0, d: 0.3 }], &g);
        assert!((ya[1] - yb[1]).length() < 1e-6);
    }
}

#[test]
fn uon_trung_tham_chieu_ke_ca_kep() {
    let mut s = 11u64;
    let (mut so_kep, mut so_giai) = (0, 0);
    for _ in 0..2000 {
        let phi = ngau(&mut s) * 3.1;
        let mut x0 = gia::tam_gap(phi);
        x0.iter_mut().for_each(|p| *p += Vec3::new(ngau(&mut s), ngau(&mut s), ngau(&mut s)) * 0.01);
        let w = [1.0 + ngau(&mut s), 1.0, 0.5 + ngau(&mut s).abs(), 2.0];
        let u = RangBuocUon { p: [0, 1, 2, 3], goc0: ngau(&mut s) * 3.0, mem: if ngau(&mut s) > 0.0 { 0.0 } else { 1e-3 } };
        let dt = 1.0 / 240.0;
        let (mut xa, mut la) = (x0.clone(), 0.0f32);
        let kq = uon::giai_uon_kep(&mut xa, &w, &u, &mut la, dt, uon::KEP_UON);
        let goi = [GoiUon { p: u.p, goc0: u.goc0, alpha: u.mem / (dt * dt), w }];
        let (mut xb, lb, mut dem) = (x0.clone(), [AtomicU32::new(0)], (0u64, 0u64));
        quet_uon(&mut xb[..], &goi, &lb, uon::KEP_UON, &mut dem);
        let (xc, lc) = (vi_tri::tu_vec(&x0), [AtomicU32::new(0)]);
        quet_uon(&mut vi_tri::Chung(&xc), &goi, &lc, uon::KEP_UON, &mut (0, 0));
        assert_eq!(vi_tri::ra_vec(&xc), xb);
        // Gần góc ±π hai bản có thể bọc khác phía (sai số atan2): bỏ qua ca |C| sát π.
        let c = uon::boc_goc(uon::goc_nhi_dien(&x0, u.p) - u.goc0);
        if c.abs() > 3.1 {
            continue;
        }
        assert_eq!(kq == uon::KetQuaUon::Kep, dem.1 == 1, "kẹp khác nhau: {kq:?} {dem:?}");
        assert_eq!(dem.0, 0);
        so_kep += dem.1;
        so_giai += 1;
        assert!(xa.iter().zip(&xb).all(|(p, q)| (*p - *q).length() < 2e-4 * 0.1), "{xa:?} {xb:?}");
    }
    assert!(so_kep > 50 && so_giai > 1500, "{so_kep} {so_giai}");
}

/// Tô màu: hoán vị, trong một màu không hai ràng buộc chung đỉnh.
#[test]
fn to_mau_khong_chung_dinh() {
    let (dinh, tam) = gia::luoi_5k();
    let (_, _, u) = xuong_pbd::dung::dung(&dinh, &tam, 0.2);
    let tt: Vec<u32> = (0..u.len() as u32).collect();
    let b = xuong_pbd::to_mau::to_mau(&tt, dinh.len(), |j| u[j as usize].p);
    let mut sap = b.thu_tu.clone();
    sap.sort_unstable();
    assert_eq!(sap, tt);
    assert!(!b.tuan_tu && b.dau.len() < 40);
    for c in b.dau.windows(2) {
        let mut d: Vec<u32> = b.thu_tu[c[0]..c[1]].iter().flat_map(|&j| u[j as usize].p).collect();
        let n = d.len();
        d.sort_unstable();
        d.dedup();
        assert_eq!(d.len(), n, "màu có đỉnh chung");
    }
}

#[test]
fn xen_ke_la_hoan_vi_va_tranh_lien_ke() {
    let (dinh, tam) = gia::luoi_5k();
    let canh = xuong_pbd::dung::canh(&tam);
    let tt: Vec<u32> = (0..canh.len() as u32).collect();
    let ra = xen_ke(&tt, |j| [canh[j as usize].0, canh[j as usize].1, u32::MAX, u32::MAX], (8, 1));
    let mut sap = ra.clone();
    sap.sort_unstable();
    assert_eq!(sap, tt);
    let chung = ra.windows(2).filter(|c| {
        let (p, q) = (canh[c[0] as usize], canh[c[1] as usize]);
        p.0 == q.0 || p.0 == q.1 || p.1 == q.0 || p.1 == q.1
    });
    assert!(chung.count() * 100 < ra.len(), "còn nhiều cặp liền kề chung đỉnh");
    assert_eq!(dinh.len(), 5041);
}

#[test]
fn tich_phan_gop_trung_tham_chieu() {
    let mut s = 5u64;
    let n = 64;
    let mut v = Vai {
        x: (0..n).map(|_| Vec3::new(ngau(&mut s), ngau(&mut s), ngau(&mut s))).collect(),
        v: (0..n).map(|_| Vec3::new(ngau(&mut s), ngau(&mut s), ngau(&mut s)) * 40.0).collect(),
        w: (0..n).map(|i| if i % 7 == 0 { 0.0 } else { 1.0 }).collect(),
    };
    let mut b = v.clone();
    let (g, dt) = (Vec3::new(0.0, -9.81, 0.0), 1.0 / 960.0);
    let mut xc = vec![Vec3::ZERO; n];
    tich_phan::du_doan(&mut v, g, 0.1, dt, &mut xc);
    v.x.iter_mut().for_each(|p| p.y += 1e-4);
    tich_phan::cap_nhat_van_toc(&mut v, &xc, dt);
    let kep = tich_phan::kep_van_toc(&mut v, 30.0);
    let (mut xc2, mut vc2) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    tich_phan_gop::du_doan(&mut b.x, &mut b.v, &b.w, &mut xc2, &mut vc2, g, 0.1, dt);
    b.x.iter_mut().for_each(|p| p.y += 1e-4);
    let (kep2, hong) = tich_phan_gop::ket_thuc(&b.x, &mut b.v, &b.w, &xc2, dt, 30.0);
    assert_eq!((kep as u64, None), (kep2, hong));
    assert!(kep > 0);
    assert_eq!(v, b);
}
