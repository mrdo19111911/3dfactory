//! DA-3.14: bảng ngưỡng N/P (17 tư thế × 10 chỉ số) — luật N từ nền, ô P đúng bảng A, ô chưa đặt chỉ là đề xuất.

use xuong_do_da::kieu::*;
use xuong_do_da::nguong::*;
use xuong_do_da::tu_the_chuan::TEN_17;

/// 10 chỉ số của bảng: V, r, lật, xuyên, nếp, giãn>2, bẹp, cạnh max, cạnh min, lồi/lõm — ô có xét không.
fn o_co(n: &Nguong) -> [bool; 10] {
    [
        n.v_min.is_some() || n.v_max.is_some(),
        n.r_min.is_some(),
        n.lat_max.is_some(),
        n.xuyen_max.is_some(),
        n.nep_max.is_some(),
        n.gian2_max.is_some(),
        n.bep05_max.is_some(),
        n.canh_max_max.is_some(),
        n.canh_min_min.is_some(),
        n.loi_max_mm.is_some() || n.lom_min_mm.is_some(),
    ]
}

#[test]
fn du_17_tu_the_ca_hai_cap() {
    let mut dem = 0;
    for t in TEN_17 {
        let (n, p) = (nguong(t, CapCong::N), nguong(t, CapCong::P));
        assert_ne!(p, Nguong::default(), "{t}: thiếu ô P");
        assert_eq!(n == Nguong::default(), CHUA_CO_NEN.contains(&t), "{t}: ô N");
        dem += o_co(&n).iter().chain(o_co(&p).iter()).filter(|&&b| b).count();
    }
    println!("17 × 10 × 2 = 340 ô, có ngưỡng: {dem}");
    assert_eq!(nguong("la", CapCong::P), Nguong::default());
    assert_eq!(nguong("la", CapCong::N), Nguong::default());
}

#[test]
fn luat_n_tu_nen() {
    let n = nguong("khuyu_120", CapCong::N); // nền 0,928 · 0 · 0 · 0 · 1 · 22 · cạnh 1,66 · +5,2/−0,6
    let gan = |a: Option<f32>, b: f32| (a.unwrap() - b).abs() < 1e-5;
    assert!(gan(n.v_min, 1.0 - 0.072 * 1.05 - 0.001) && gan(n.v_max, 1.0 + 0.072 * 1.05 + 0.001));
    assert_eq!((n.lat_max, n.xuyen_max, n.nep_max, n.gian2_max, n.bep05_max), (Some(1), Some(1), Some(1), Some(2), Some(24)));
    assert!(gan(n.canh_max_max, 1.0 + 0.66 * 1.05 + 0.01));
    assert!(gan(n.loi_max_mm, 5.2 * 1.05 + 0.1) && gan(n.lom_min_mm, -(0.6 * 1.05 + 0.1)));
    assert_eq!((n.r_min, n.canh_min_min), (None, None));
    let h = nguong("hang_90", CapCong::N); // 51 · 89 · 43 · 95 · 96
    assert_eq!((h.lat_max, h.xuyen_max, h.nep_max, h.gian2_max, h.bep05_max), (Some(54), Some(94), Some(46), Some(100), Some(101)));
    assert!(gan(nguong("khuyu_140", CapCong::N).r_min, 1.0 - 0.05 * 1.05 - 0.001));
}

#[test]
fn nen_dat_n_va_xau_hon_thi_truot() {
    for t in TEN_17.iter().chain(&P_CHUA_DAT) {
        let Some(x) = nen(t) else { continue };
        let ng = nguong_n(&x);
        let cs = ChiSo {
            v_v0: x.v.unwrap_or(1.0),
            r_r0: x.r.unwrap_or(1.0),
            lat: x.lat.unwrap_or(0),
            xuyen_them: x.xuyen.unwrap_or(0),
            nep_moi: x.nep.unwrap_or(0),
            gian2: x.gian2.unwrap_or(0),
            bep05: x.bep05.unwrap_or(0),
            canh_max: x.canh_max.unwrap_or(1.0),
            canh_min: 1.0,
            loi_mm: x.loi.unwrap_or(0.0),
            lom_mm: x.lom.unwrap_or(0.0),
        };
        assert!(kiem(&cs, &ng).is_empty(), "{t}: nền phải đạt N: {:?}", kiem(&cs, &ng));
        let mut xau = cs.clone();
        xau.v_v0 = if cs.v_v0 < 1.0 { cs.v_v0 - 0.2 } else { cs.v_v0 + 0.2 };
        xau.lat += 100;
        xau.bep05 += 1000;
        xau.loi_mm += 50.0;
        let tr = kiem(&xau, &ng);
        assert!(tr.iter().any(|s| s.starts_with("v_")) && tr.contains(&"lat".into()), "{t}: {tr:?}");
        assert_eq!(tr.contains(&"bep05".into()), ng.bep05_max.is_some(), "{t}");
        assert_eq!(tr.contains(&"loi".into()), ng.loi_max_mm.is_some(), "{t}");
    }
}

#[test]
fn o_p_dung_bang_a() {
    let p = |t| nguong(t, CapCong::P);
    let k90 = p("khuyu_90");
    assert_eq!((k90.v_min, k90.v_max, k90.lat_max, k90.xuyen_max, k90.nep_max), (Some(0.95), Some(1.05), Some(0), Some(5), Some(5)));
    assert_eq!((k90.loi_max_mm, k90.lom_min_mm), (Some(4.0), Some(-3.0)));
    let v150 = p("vai_150");
    assert_eq!((v150.bep05_max, v150.canh_min_min, v150.canh_max_max), (Some(37), Some(0.43), Some(3.0)));
    assert_eq!(p("khuyu_140").r_min, Some(0.95));
    assert_eq!(p("van_cang_tay_90").r_min, Some(0.95));
    let nt = p("nam_tay");
    assert_eq!((nt.v_min, nt.v_max, nt.lat_max, nt.loi_max_mm), (Some(0.93), Some(1.05), Some(0), Some(2.0)));
    let g = p("goi_120");
    assert_eq!((g.lat_max, g.gian2_max, g.bep05_max), (Some(5), Some(15), Some(40)));
    // ô "chưa đặt": cổng không dùng (không giới hạn), chỉ có đề xuất chờ quyết
    for t in P_CHUA_DAT {
        assert_eq!(p(t), Nguong::default(), "{t}");
        assert!(nguong_p_de_xuat(t).is_some() && nen(t).is_some(), "{t}");
    }
    assert!(nguong_p_de_xuat("khuyu_90").is_none());
}

#[test]
fn nguong_toan_cuc() {
    let p = nguong_chung(CapCong::P);
    assert_eq!(
        (p.lech_trai_phai_mm, p.the_tich_than, p.cat_k, p.cat_k_w_max, p.cat_k_lech_mm),
        // w cắt: người dùng nới 3 % → 5 % ngày 2026-12-10 khi chốt k = 6 (đo 3,94 %)
        (Some(0.05), Some(0.02), Some(4), Some(0.05), Some(1.0))
    );
    let n = nguong_chung(CapCong::N);
    assert!((n.lech_trai_phai_mm.unwrap() - 4.30 * 1.05).abs() < 1e-5 && n.cat_k == Some(4));
}

#[test]
fn nan_la_truot_none_la_khong_xet() {
    let ng = Nguong { v_min: Some(0.9), loi_max_mm: Some(1.0), ..Default::default() };
    let cs = ChiSo { v_v0: f32::NAN, loi_mm: f32::NAN, lat: 999, ..Default::default() };
    assert_eq!(kiem(&cs, &ng), vec!["v_min".to_string(), "loi".to_string()]);
    assert!(kiem(&cs, &Nguong::default()).is_empty());
}
