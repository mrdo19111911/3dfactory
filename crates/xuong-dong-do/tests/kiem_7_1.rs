//! Kiểm độc lập DONG-7.1 (agent kiểm): đáp án TỰ TÍNH bằng hình học (xoay bàn chân quanh cổ chân, tịnh tiến thế giới),
//! không dùng kỳ vọng của tác giả. `diem_de` nay là bản thật (DONG-1.3) — kiểm cả việc `diem_ti` dùng nó, không dùng dự phòng.
use xuong_dong::gia::{delta_tu_xoay_tg_nghi, khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong_do::chim::diem_ti;
use xuong_dong_do::gia::{cham_ca_clip, ra_chim_gia, ra_nghi_gia, ra_truot_gia};
use xuong_dong_do::kieu::*;

fn cac_khung() -> Vec<BoKhung> {
    use TenVrm::*;
    vec![khung_gia(0, true, &[]), khung_gia(5, false, &[]), khung_gia(9, true, &[LeftToes, RightToes]), khung_gia(2, false, &[RightToes])]
}
fn chan(k: &BoKhung, ben: Ben) -> usize {
    k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)).unwrap()
}
fn dat_tt(k: &BoKhung, cd: &mut ChuyenDong, f: usize, i: usize, d: V3) {
    let o = cd.o(f, i);
    cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, i, d);
}
fn dat_xoay(k: &BoKhung, cd: &mut ChuyenDong, f: usize, i: usize, ax: V3, g: f64) {
    let o = cd.o(f, i);
    cd.xoay[o] = delta_tu_xoay_tg_nghi(k, i, Q::from_axis_angle(ax, g));
}
fn cham(k: &BoKhung, ben: Ben, tu: usize, den: usize) -> Vec<KhoangCham> {
    cham_ca_clip(k, ben, 1).into_iter().map(|c| KhoangCham { tu, den, ..c }).collect()
}
fn ra(k: &BoKhung, f: usize, lap: bool, meta: &[(&str, &str)]) -> DongTacRa {
    let mut r = ra_nghi_gia(k, f);
    r.cd.lap = lap;
    r.cd.meta = meta.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    r
}
/// Điểm tì thật lúc nghỉ của chân trái (từ `diem_de`) + cổ chân (tâm xoay).
fn diem_trai(k: &BoKhung) -> (V3, Vec<V3>) {
    let d = diem_de(k, Ben::Trai).unwrap();
    let mut v = vec![d.got.vi_tri, d.de.vi_tri];
    v.extend(d.dau_ngon.map(|x| x.vi_tri));
    (xuong_dong::huong::dau_nghi(k, chan(k, Ben::Trai)), v)
}

#[test]
fn diem_ti_la_diem_de_that() {
    for k in cac_khung() {
        for ben in [Ben::Trai, Ben::Phai] {
            let d = diem_de(&k, ben).unwrap();
            let mut mong = vec![d.got, d.de];
            mong.extend(d.dau_ngon);
            let got = diem_ti(&k, ben);
            assert_eq!(got.len(), mong.len());
            for (g, m) in got.iter().zip(&mong) {
                let w = xuong_dong::huong::m4_sang_d(k.xuong[g.xuong].nghi).transform_point3(g.cuc_bo);
                assert_eq!(g.xuong, m.xuong);
                assert!((w - m.vi_tri).abs().max_element() < 1e-6, "{:?} {w:?} ≠ {:?}", g.ten, m.vi_tri);
            }
        }
    }
}

#[test]
fn truot_hinh_hoc_yaw_va_tinh_tien() {
    for k in cac_khung() {
        let (co, ds) = diem_trai(&k);
        let i = chan(&k, Ben::Trai);
        // (a) tịnh tiến ngang 30 mm theo hướng chéo, kèm lên xuống 50 mm (y không tính).
        let mut r = ra(&k, 11, false, &[]);
        for f in 0..11 {
            let s = f as f64 / 10.0;
            dat_tt(&k, &mut r.cd, f, i, V3::new(0.018 * s, 0.05 * (s * 7.0).sin(), 0.024 * s));
        }
        r.cham = cham(&k, Ben::Trai, 0, 10);
        let t = do_truot(&k, &r);
        println!("chéo 3-4-5 → 30 mm: đo {t:.6}");
        assert!((t - 30.0).abs() <= 0.01, "{t}");
        // (b) xoay yaw θ quanh cổ chân: dời ngang điểm = 2·r·sin(θ/2); r = khoảng ngang tới cổ chân.
        let th = 0.35f64;
        let mut r = ra(&k, 3, false, &[]);
        dat_xoay(&k, &mut r.cd, 1, i, V3::Y, th);
        dat_xoay(&k, &mut r.cd, 2, i, V3::Y, -th);
        r.cham = cham(&k, Ben::Trai, 0, 2);
        let mong = ds.iter().map(|p| ((p.x - co.x).powi(2) + (p.z - co.z).powi(2)).sqrt()).fold(0.0, f64::max) * 2.0 * (th / 2.0).sin() * 1000.0;
        let t = do_truot(&k, &r);
        println!("yaw {th} rad: đo {t:.6} mm, mong {mong:.6}");
        assert!((t - mong).abs() < 1e-3 && mong > 1.0, "{t} vs {mong}");
        // Khoảng chạm chỉ 1 khung (frame 0) → 0; chỉ điểm "got" → nhỏ hơn hoặc bằng tổng.
        r.cham = cham(&k, Ben::Trai, 0, 0);
        assert_eq!(do_truot(&k, &r), 0.0);
        // Chân phải đứng yên → khoảng chạm phải đo 0 dù chân trái xoay.
        r.cham = cham(&k, Ben::Phai, 0, 2);
        assert!(do_truot(&k, &r) < 1e-6);
    }
}

#[test]
fn chim_hinh_hoc_chuc_mui_va_chim_con_so() {
    for k in cac_khung() {
        let (co, ds) = diem_trai(&k);
        let i = chan(&k, Ben::Trai);
        for th in [0.2f64, -0.25, 0.6] {
            let mut r = ra(&k, 2, false, &[]);
            dat_xoay(&k, &mut r.cd, 1, i, V3::X, th);
            let y_moi = |p: &V3| co.y + (p.y - co.y) * th.cos() - (p.z - co.z) * th.sin();
            let mong = ds.iter().map(y_moi).fold(0.0, f64::min) * 1000.0;
            let c = do_chim(&k, &r.cd);
            println!("pitch {th}: chìm đo {c:.5} mm, mong {mong:.5}");
            assert!((c - mong).abs() < 1e-3, "{c} vs {mong}");
        }
        // Nâng cả người 10 mm → +10 (min dương: mọi điểm cao hơn sàn); hạ 1 mm/khung → −7 ở khung 7.
        let mut r = ra(&k, 8, false, &[]);
        for f in 0..8 {
            let o = r.cd.o(f, 0);
            r.cd.tinh_tien[o] = glam::Vec3::new(0.0, -0.001 * f as f32, 0.0);
        }
        let c = do_chim(&k, &r.cd);
        assert!((c + 7.0).abs() <= 0.01, "{c}");
        for f in 0..8 {
            let o = r.cd.o(f, 0);
            r.cd.tinh_tien[o] = glam::Vec3::new(0.0, 0.01, 0.0);
        }
        assert!((do_chim(&k, &r.cd) - 10.0).abs() <= 0.01);
        // Chỉ chân phải chìm 3 mm.
        let mut r = ra(&k, 4, false, &[]);
        dat_tt(&k, &mut r.cd, 2, chan(&k, Ben::Phai), V3::new(0.0, -0.003, 0.0));
        assert!((do_chim(&k, &r.cd) + 3.0).abs() <= 0.01);
    }
}

#[test]
fn bat_buoc_30mm_5mm_nghi() {
    for k in cac_khung() {
        let t = do_truot(&k, &ra_truot_gia(&k, 31));
        let c = do_chim(&k, &ra_chim_gia(&k, 12).cd);
        let mut nghi = ra_nghi_gia(&k, 15);
        nghi.cham = cham_ca_clip(&k, Ben::Trai, 15);
        nghi.cham.extend(cham_ca_clip(&k, Ben::Phai, 15));
        let (tn, cn) = (do_truot(&k, &nghi), do_chim(&k, &nghi.cd));
        println!("trượt 30 → {t:.6}; chìm 5 → {c:.9}; đứng nghỉ trượt {tn:e}, chìm {cn:e}");
        assert!((t - 30.0).abs() <= 0.1 && (c + 5.0).abs() <= 0.01 && tn.abs() <= 1e-3 && cn.abs() <= 1e-3);
    }
}

/// Chân trụ dính đất khi thân đi tới Q mét/chu kỳ; khoảng chạm vắt mối lặp (15..4).
#[test]
fn vat_moi_lap_chan_tru_dinh_dat() {
    let (n, q) = (20usize, 0.8f64);
    for k in cac_khung() {
        let i = chan(&k, Ben::Trai);
        let z_chan = |f: usize| if f >= 15 { 0.30 } else if f <= 4 { 0.30 - q } else { 0.30 - q * (f as f64 - 4.0) / 11.0 };
        let mut r = ra(&k, n, true, &[("quang_duong_chu_ky", "0.8"), ("tai_cho", "false")]);
        for f in 0..n {
            dat_tt(&k, &mut r.cd, f, i, V3::new(0.0, 0.0, z_chan(f)));
        }
        r.cham = cham(&k, Ben::Trai, 15, 4);
        let t = do_truot(&k, &r);
        assert!(t < 1e-3, "chân dính đất qua mối lặp phải 0, đo {t}");
        dat_tt(&k, &mut r.cd, 2, i, V3::new(0.012, 0.0, z_chan(2)));
        let t2 = do_truot(&k, &r);
        println!("vắt mối lặp: dính đất {t:e} mm; lệch 12 mm ở khung 2 → {t2:.5}");
        assert!((t2 - 12.0).abs() < 0.01);
        r.cd.lap = false;
        assert_eq!(do_truot(&k, &r), 0.0, "không lặp mà tu > den → bỏ qua");
    }
}

#[test]
fn tai_cho_chan_troi_theo_mat_dat() {
    let (n, v) = (30usize, 0.02f64); // 0,6 m/chu kỳ
    for k in cac_khung() {
        let i = chan(&k, Ben::Trai);
        let dat = |meta: &[(&str, &str)], troi: f64| {
            let mut r = ra(&k, n, false, meta);
            for f in 0..n {
                dat_tt(&k, &mut r.cd, f, i, V3::new(0.0, 0.0, -troi * f as f64));
            }
            r.cham = cham(&k, Ben::Trai, 5, 20);
            do_truot(&k, &r)
        };
        let mong = v * 15.0 * 1000.0;
        let (a, b, c) = (
            dat(&[("tai_cho", "true"), ("quang_duong_chu_ky", "0.6")], v),
            dat(&[("tai_cho", "true"), ("toc_do", "0.6")], v),
            dat(&[("tai_cho", "false")], v),
        );
        println!("tại chỗ: qd {a:e}, toc_do {b:e}; không khai tại chỗ → {c:.6} (mong {mong})");
        assert!(a < 1e-3 && b < 1e-3 && (c - mong).abs() < 0.01);
        // meta rác → không panic, coi như v = 0.
        let d = dat(&[("tai_cho", "true"), ("quang_duong_chu_ky", "abc")], v);
        let e = dat(&[("tai_cho", "xyz")], v);
        assert!(d.is_finite() && e.is_finite());
    }
}

#[test]
fn ca_xau_khong_panic() {
    let k = khung_gia(1, true, &[]);
    let i = chan(&k, Ben::Trai);
    let mut r = ra(&k, 10, true, &[]);
    r.cham = vec![
        KhoangCham { ben: Ben::Trai, diem: "khong_co", tu: 0, den: 9 },
        KhoangCham { ben: Ben::Trai, diem: DIEM_GOT, tu: 50, den: 60 },
        KhoangCham { ben: Ben::Trai, diem: DIEM_GOT, tu: 3, den: usize::MAX },
        KhoangCham { ben: Ben::Phai, diem: DIEM_DE, tu: usize::MAX, den: 0 },
        KhoangCham { ben: Ben::Phai, diem: DIEM_DE, tu: 9, den: 0 },
    ];
    assert!(do_truot(&k, &r).is_finite() && do_chim(&k, &r.cd).is_finite());
    // NaN trong tịnh tiến chân: không panic; đo hữu hạn hoặc 0.
    let o = r.cd.o(3, i);
    r.cd.tinh_tien[o] = glam::Vec3::NAN;
    r.cham = cham(&k, Ben::Trai, 0, 9);
    let (t, c) = (do_truot(&k, &r), do_chim(&k, &r.cd));
    println!("NaN trong chân: trượt {t}, chìm {c}");
    assert!(t.is_nan() && c.is_nan(), "sau sửa: NaN → trả NaN, không im lặng: trượt {t}, chìm {c}");
    // Khung 0 / 1, khoảng chạm rỗng, xương thiếu.
    for f in [0usize, 1] {
        let mut r = ra(&k, f, true, &[]);
        r.cham = cham(&k, Ben::Trai, 0, 0);
        assert_eq!((do_truot(&k, &r), do_chim(&k, &r.cd) == 0.0 || f == 1), (0.0, true));
    }
    let k2 = khung_gia(1, false, &[TenVrm::LeftFoot, TenVrm::LeftToes]);
    let mut r = ra(&k2, 5, false, &[]);
    r.cham = cham(&k2, Ben::Trai, 0, 4);
    assert_eq!((do_truot(&k2, &r), do_chim(&k2, &r.cd).abs() < 1e-3), (0.0, true));
}
