//! Test DONG-7.1 — đo trượt điểm tì trong khoảng chạm (T-truot).

use xuong_dong::gia::{khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong_do::gia::{cham_ca_clip, ra_nghi_gia, ra_truot_gia, TRUOT_M};
use xuong_dong_do::kieu::*;
use xuong_dong_do::truot::{do_truot_chi_tiet, truot_quy_dao, van_toc_dat};

fn cac_khung() -> Vec<BoKhung> {
    vec![khung_gia(0, true, &[]), khung_gia(7, false, &[]), khung_gia(4, true, &[TenVrm::LeftToes, TenVrm::RightToes])]
}

fn ban_chan(k: &BoKhung, ben: Ben) -> usize {
    k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)).unwrap()
}

/// Dời bàn chân `ben` (Foot, kéo theo Toes) thêm `d` thế giới ở khung `f`.
fn doi_chan(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, f: usize, d: V3) {
    let i = ban_chan(k, ben);
    let o = cd.o(f, i);
    cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, i, d);
}

/// Khoảng chạm [tu, den] của mọi điểm tì chân `ben`.
fn cham(k: &BoKhung, ben: Ben, tu: usize, den: usize) -> Vec<KhoangCham> {
    cham_ca_clip(k, ben, 1).into_iter().map(|c| KhoangCham { tu, den, ..c }).collect()
}

#[test]
fn truot_30mm_do_30() {
    for k in cac_khung() {
        let r = ra_truot_gia(&k, 31);
        let ct = do_truot_chi_tiet(&k, &r);
        println!("trượt 30 mm: đo {:.6} mm tại khung {} ({:?})", ct.truot_mm, ct.khung, ct.cham);
        assert!((ct.truot_mm - TRUOT_M * 1000.0).abs() <= 0.1, "đo {}", ct.truot_mm);
        assert_eq!(ct.cham.unwrap().ben, Ben::Trai);
        assert_eq!(ct.khung, 30);
        assert_eq!(do_truot(&k, &r), ct.truot_mm);
    }
}

#[test]
fn dung_nghi_do_0() {
    for k in cac_khung() {
        let mut r = ra_nghi_gia(&k, 20);
        r.cham = cham_ca_clip(&k, Ben::Trai, 20);
        r.cham.extend(cham_ca_clip(&k, Ben::Phai, 20));
        let t = do_truot(&k, &r);
        println!("đứng nghỉ: trượt {t:e} mm");
        assert!(t <= 1e-6, "{t}");
    }
}

#[test]
fn truot_ngoai_khoang_cham_do_0() {
    for k in cac_khung() {
        let n = 31;
        let mut r = ra_nghi_gia(&k, n);
        r.cd.lap = false;
        for f in 0..n {
            let s = ((f as f64 - 10.0) / 10.0).clamp(0.0, 1.0);
            doi_chan(&k, &mut r.cd, Ben::Trai, f, TRUOC * (TRUOT_M * s));
        }
        r.cham = cham(&k, Ben::Trai, 0, 10);
        r.cham.extend(cham(&k, Ben::Trai, 20, 30));
        let t = do_truot(&k, &r);
        println!("trượt ngoài khoảng chạm: {t:e} mm");
        assert!(t <= 1e-6, "{t}");
        r.cham = cham(&k, Ben::Trai, 5, 25);
        assert!((do_truot(&k, &r) - 30.0).abs() <= 0.1);
    }
}

/// Clip 30 khung: cả người tịnh tiến TRUOC·v·f (`di_toi`), hoặc đứng yên; bàn chân trái dời `chan`·v·f.
fn clip_di(k: &BoKhung, di_toi: bool, chan: f64, v: f64, meta: &[(&str, &str)]) -> DongTacRa {
    let n = 30;
    let mut r = ra_nghi_gia(k, n);
    r.cd.lap = false;
    for f in 0..n {
        if di_toi {
            let o = r.cd.o(f, 0);
            r.cd.tinh_tien[o] = (TRUOC * (v * f as f64)).as_vec3();
        }
        doi_chan(k, &mut r.cd, Ben::Trai, f, TRUOC * (chan * v * f as f64));
    }
    r.cd.meta = meta.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    r.cham = cham(k, Ben::Trai, 5, 20);
    r
}

#[test]
fn tai_cho_tru_van_toc_dat() {
    let v = 0.01; // mét/khung ⇒ quãng đường chu kỳ 30 khung = 0,3 m
    let mong = v * (20 - 5) as f64 * 1000.0; // công thức: qd·(den − tu)/F = 150 mm
    for k in cac_khung() {
        // đi tới thật, chân trụ dính đất (thế giới) ⇒ 0
        let r = clip_di(&k, true, -1.0, v, &[("tai_cho", "false"), ("quang_duong_chu_ky", "0.3")]);
        let t0 = do_truot(&k, &r);
        // cùng dữ liệu nhưng khai tại chỗ ⇒ theo công thức
        let r = clip_di(&k, true, -1.0, v, &[("tai_cho", "true"), ("quang_duong_chu_ky", "0.3")]);
        let t1 = do_truot(&k, &r);
        let r = clip_di(&k, true, -1.0, v, &[("tai_cho", "true"), ("toc_do", "0.3")]);
        let t2 = do_truot(&k, &r);
        // đi tại chỗ (máy chạy bộ): chân trôi về sau v/khung ⇒ khai tai_cho=true đo 0, khai false đo 150
        let r = clip_di(&k, false, -1.0, v, &[("tai_cho", "true"), ("quang_duong_chu_ky", "0.3")]);
        let t3 = do_truot(&k, &r);
        let r = clip_di(&k, false, -1.0, v, &[("tai_cho", "false")]);
        let t4 = do_truot(&k, &r);
        println!("đi tới F→{t0:e}, T(qd)→{t1:.6}, T(toc_do)→{t2:.6}; tại chỗ T→{t3:e}, F→{t4:.6} (mong {mong})");
        assert!(t0 <= 1e-3 && t3 <= 1e-3, "{t0} {t3}");
        for t in [t1, t2, t4] {
            assert!((t - mong).abs() <= 0.01, "{t}");
        }
    }
    let r = clip_di(&khung_gia(0, true, &[]), false, 0.0, v, &[("tai_cho", "\"true\""), ("quang_duong_chu_ky", "0.3")]);
    assert!((van_toc_dat(&r.cd) - 0.01).abs() < 1e-12);
}

#[test]
fn vat_qua_moi_lap_va_bien() {
    let k = khung_gia(0, true, &[]);
    let mut r = ra_nghi_gia(&k, 30);
    r.cham = cham(&k, Ben::Phai, 25, 3); // vắt qua mối lặp
    assert!(do_truot(&k, &r) <= 1e-6);
    r.cd.lap = false;
    assert_eq!(do_truot(&k, &r), 0.0);
    for (tu, den) in [(100, 120), (29, 500), (7, 7), (0, 0)] {
        r.cham = cham(&k, Ben::Trai, tu, den);
        let t = do_truot(&k, &r);
        assert!(t.is_finite() && t <= 1e-6, "[{tu}, {den}] → {t}");
    }
    r.cham.clear();
    assert_eq!(do_truot_chi_tiet(&k, &r), Default::default());
    for n in [0, 1] {
        let mut r = ra_nghi_gia(&k, n);
        r.cham = cham(&k, Ben::Trai, 0, 3);
        assert_eq!(do_truot(&k, &r), 0.0);
    }
}

#[test]
fn loi_thuan() {
    assert_eq!(truot_quy_dao(&[], V3::ZERO), (0.0, 0));
    assert_eq!(truot_quy_dao(&[V3::ONE], V3::X), (0.0, 0));
    // chỉ lên/xuống (y) không tính là trượt
    assert_eq!(truot_quy_dao(&[V3::ZERO, V3::Y, V3::Y * 2.0], V3::ZERO).0, 0.0);
    // NaN bị bỏ, max đúng chỗ
    let p = [V3::ZERO, V3::new(f64::NAN, 0.0, 0.0), V3::new(0.003, 0.0, 0.004), V3::new(0.001, 0.0, 0.0)];
    assert_eq!(truot_quy_dao(&p, V3::ZERO), (0.005, 2));
    // trôi đều −z bù đúng bằng v_dat = +z
    let p: Vec<V3> = (0..5).map(|i| V3::new(0.0, 0.0, -0.01 * i as f64)).collect();
    assert!(truot_quy_dao(&p, TRUOC * 0.01).0 < 1e-15);
}
