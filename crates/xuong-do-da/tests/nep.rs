//! DA-3.10 — nếp gắt mới (nhị diện > 60° mới, < 30° lúc nghỉ). Dữ liệu giả + so đáp án `do_*.npz`.

mod chung_lat;

use std::sync::OnceLock;

use chung_lat::*;
use xuong_do_da::{gia, nep::*};
use xuong_kieu::kieu::*;

/// Hai tam giác chung cạnh 0–1 (trục x), cánh thứ hai gập góc `goc_do` độ quanh trục x.
fn ban_le(goc_do: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let g = goc_do.to_radians();
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::new(0.5, 0.0, -1.0), Vec3::new(0.5, -g.sin(), g.cos())];
    (d, vec![[0, 1, 2], [1, 0, 3]])
}

#[test]
fn gia_ban_le() {
    let (phang, tam) = ban_le(0.0);
    let nd = nhi_dien(&phang, &tam);
    assert_eq!(nd.len(), 1);
    assert_eq!(nd[0].0, (0, 1));
    assert!(nd[0].1.abs() < 1e-3, "phẳng: {}", nd[0].1);
    for (goc, ky_vong) in [(45.0f32, 0u32), (59.9, 0), (60.1, 1), (90.0, 1), (170.0, 1)] {
        let (d, _) = ban_le(goc);
        let kq = nep_gat(&phang, &d, &tam);
        assert!((kq.nhi_dien_max - goc as f64).abs() < 1e-3, "{goc}: {}", kq.nhi_dien_max);
        assert_eq!(kq.so, ky_vong, "góc {goc}");
        assert_eq!(nep_moi(&phang, &d, &tam), ky_vong);
    }
    // nghỉ đã gập 35° (≥ 30°) → gập 90° KHÔNG là nếp mới
    let (nghi35, _) = ban_le(35.0);
    assert_eq!(nep_moi(&nghi35, &ban_le(90.0).0, &tam), 0);
    // cạnh biên (1 tam giác) không tính
    assert!(nhi_dien(&phang, &tam[..1]).is_empty());
    assert!(nep_gat(&phang, &phang, &tam[..1]).nhi_dien_max.is_nan());
}

/// Ống gập 90°: lúc nghỉ mọi cạnh trong ≤ 30° (trừ mép nắp 90°), nếp chỉ nằm ở dải quanh vòng y = 0.
#[test]
fn gia_ong_gap() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let nghi = nhi_dien(&o.nghi, &o.tam);
    assert_eq!(nghi.len(), 3 * o.tam.len() / 2, "ống kín: mọi cạnh là cạnh trong");
    let kq = nep_gat(&o.nghi, &o.gap, &o.tam);
    println!("ong_gap_90: {} nếp, nhị diện max {:.2}°", kq.so, kq.nhi_dien_max);
    assert!(kq.so > 0 && kq.nhi_dien_max > 60.0);
    assert!(kq.canh.windows(2).all(|w| w[0] < w[1]), "cạnh phải tăng dần");
    let goc_nghi: std::collections::HashMap<_, _> = nghi.into_iter().collect();
    let goc_moi: std::collections::HashMap<_, _> = nhi_dien(&o.gap, &o.tam).into_iter().collect();
    for c in &kq.canh {
        assert!(goc_nghi[c] < 30.0 && goc_moi[c] > 60.0);
        let y = |i: u32| o.nghi[i as usize].y.abs();
        assert!(y(c.0).max(y(c.1)) < 0.05, "nếp {c:?} xa vòng gập");
    }
}

/// Thống kê (tat, bat) tính MỘT lần cho cả hai test đáp án.
fn thong_ke() -> &'static [ThongKe; 2] {
    static TK: OnceLock<[ThongKe; 2]> = OnceLock::new();
    TK.get_or_init(|| {
        let mut tk = [ThongKe::default(), ThongKe::default()];
        moi_ca(|ca| {
            for (b, t) in ca.bien.iter().zip(tk.iter_mut()) {
                for g in &ca.nhom {
                    t.so_nhom += 1;
                    let kq = nep_gat_f64(&ca.dinh_nghi, &b.dinh_moi, &g.tam);
                    let k = |s: &str| khoa_ra(b.ten, &g.ten, s);
                    let ten = |s: String| format!("{}/{}/{} {s}", ca.ten, b.ten, g.ten);
                    let dv = so_nguyen(&ca.v, &k("nep_moi"));
                    t.o(kq.so as i64 == dv, 0.0, || ten(format!("nep_moi {} ≠ {dv}", kq.so)));
                    let cv: Vec<(u32, u32)> = ca.v.i64(&k("nep_canh")).expect("nep_canh")
                        .chunks_exact(2).map(|c| (c[0] as u32, c[1] as u32)).collect();
                    t.o(kq.canh == cv, 0.0, || ten(format!("nep_canh {:?} ≠ {:?}", kq.canh, cv)));
                    let (r, v) = (kq.nhi_dien_max, so_thuc(&ca.v, &k("nhi_dien_max")));
                    let l = lech_td(r, v);
                    t.o(l <= 1e-4, l, || ten(format!("nhi_dien_max {r} ≠ {v}")));
                }
            }
        });
        tk
    })
}

#[test]
fn vang_tat_nep() {
    let t = &thong_ke()[0];
    t.in_ra("DA-3.10 tat (nep_moi, nep_canh, nhi_dien_max)");
    assert!(t.lech.is_empty(), "tat lệch: {:?}", t.lech);
}

#[test]
fn tam_vang_bat_nep() {
    let t = &thong_ke()[1];
    t.in_ra("DA-3.10 bat TẠM (nep_moi, nep_canh, nhi_dien_max)");
    assert!(t.lech.is_empty(), "bat lệch: {:?}", t.lech);
}
