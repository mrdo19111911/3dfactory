//! DONG-2.6: bám sàn hậu xử lý — clip giả trượt 30 mm → ≤ 2 mm; chìm 5 mm → ≥ −0,5 mm; khoảng chạm tự dò khớp
//! khoảng thật ± 1 khung; gai ≤ 4. Đo bằng `xuong-dong-do` (dev-dependency): `do_truot`, `do_chim`, `do_gia_toc`.

use xuong_dong::gia::{chuyen_dong_nghi_gia, khung_gia};
use xuong_dong_do::gia::{ra_chim_gia, ra_truot_gia};
use xuong_dong_do::kieu::{do_chim, do_gia_toc, do_truot};
use xuong_dong_ik::kieu::*;

fn so(k: &BoKhung, ra: &DongTacRa) -> (f64, f64, f64) {
    (do_truot(k, ra), do_chim(k, &ra.cd), do_gia_toc(k, &ra.cd).1)
}

/// Clip trượt giả sau bám sàn (khoảng thật và tự dò): (trượt thật, trượt tự dò, trượt trên khoảng dò, chìm,
/// gia tốc max, gai) — lấy max của hai cách.
fn sua_truot(hat: u64, ngon: bool) -> (f64, [f64; 6]) {
    let k = khung_gia(hat, ngon, &[]);
    let goc = ra_truot_gia(&k, 60);
    let mut a = goc.clone();
    bam_san(&k, &mut a.cd, Some(&goc.cham));
    let mut b = goc.clone();
    let do_duoc = bam_san(&k, &mut b.cd, None);
    let t_do = do_truot(&k, &DongTacRa { cd: b.cd.clone(), cham: do_duoc, moc: vec![] });
    let (ga, gb) = (do_gia_toc(&k, &a.cd), do_gia_toc(&k, &b.cd));
    let ra = [do_truot(&k, &a), do_truot(&k, &b), t_do, do_chim(&k, &a.cd).min(do_chim(&k, &b.cd)), ga.0.max(gb.0), ga.1.max(gb.1)];
    (do_truot(&k, &goc), ra)
}

#[test]
fn truot_30mm_ve_duoi_2mm() {
    for (hat, ngon) in [(0u64, true), (2, false)] {
        let (t0, [t1, t2, t_do, c, a, g]) = sua_truot(hat, ngon);
        println!("hạt {hat}: trượt {t0:.3} → {t1:.4} mm (khoảng thật), {t2:.4} (tự dò), {t_do:.4} (trên khoảng dò); chìm {c:.4} mm; gia tốc max {a:.5} m/s²; gai {g:.3}");
        assert!((t0 - 30.0).abs() < 0.1);
        assert!(t1 <= 2.0 && t2 <= 2.0 && t_do <= 2.0 && c >= -0.5);
    }
}

/// Gai ≤ 4 trên clip trượt giả. Trước 2026-12-11 đo 6,6: ống chân trái có gia tốc ~6,6e-3 m/s² trong khi mọi
/// khớp khác đứng yên ⇒ p95 < sàn ⇒ gai = max / 1e-3. Nay gia tốc max < 0,1 m/s² thì gai = 0 (quyết định điều
/// phối, `xuong_dong_do::nguong::GIA_TOC_TOI_THIEU_GAI`).
#[test]
fn truot_gia_gai_duoi_4() {
    for (hat, ngon) in [(0u64, true), (2, false)] {
        let (_, r) = sua_truot(hat, ngon);
        println!("hạt {hat}: gia tốc max {:.5} m/s², gai {:.3}", r[4], r[5]);
        assert!(r[5] <= 4.0);
    }
}

#[test]
fn chim_5mm_ve_tren_tru_0_5() {
    for (hat, ngon) in [(1u64, true), (3, false)] {
        let k = khung_gia(hat, ngon, &[]);
        let goc = ra_chim_gia(&k, 40);
        let c0 = do_chim(&k, &goc.cd);
        let mut a = goc.clone();
        bam_san(&k, &mut a.cd, Some(&goc.cham));
        let mut b = goc.clone();
        let do_duoc = bam_san(&k, &mut b.cd, None);
        let (t1, c1, g1) = so(&k, &a);
        let (t2, c2, g2) = so(&k, &b);
        println!("hạt {hat}: chìm {c0:.4} → {c1:.5} / {c2:.5} mm; trượt {t1:.4}/{t2:.4} mm; gai {g1:.3}/{g2:.3}; dò {} khoảng", do_duoc.len());
        assert!((c0 + 5.0).abs() < 0.01);
        assert!(c1 >= -0.5 && c2 >= -0.5 && t1 <= 2.0 && t2 <= 2.0 && g1 <= 4.0 && g2 <= 4.0);
        assert!(!do_duoc.is_empty());
    }
}

/// Clip bước giả: hông hạ 5 cm và đung đưa (cả người chuyển động ⇒ p95 gia tốc có nghĩa); chân trái chạm
/// [0, 19] và [40, 59] (đứng yên), bước bay [20, 39] cao 8 cm; chân phải chạm cả clip, trượt đều 30 mm.
fn clip_buoc(k: &BoKhung) -> (ChuyenDong, Vec<KhoangCham>) {
    let f_n = 60;
    let mut cd = chuyen_dong_nghi_gia(k, f_n, 30.0);
    cd.lap = false;
    let ih = bat(k, TenVrm::Hips).unwrap();
    for f in 0..f_n {
        let s = f as f64 / 30.0;
        let v = V3::new(0.02 * (3.0 * s).sin(), -0.08 + 0.01 * (5.0 * s).sin(), 0.01 * (2.0 * s).cos());
        xuong_dong::xoay_tg::dat_tinh_tien_tg(k, &mut cd, f, ih, v);
    }
    let muot = |t: f64| t * t * (3.0 - 2.0 * t);
    for (ben, trai) in [(Ben::Trai, true), (Ben::Phai, false)] {
        let co0 = dau_nghi(k, bat(k, theo_ben(ben, TenVrm::LeftFoot)).unwrap());
        let dich: Vec<V3> = (0..f_n)
            .map(|f| {
                let (z, y) = if !trai {
                    (-0.03 + 0.03 * f as f64 / 59.0, 0.0)
                } else if f < 20 {
                    (-0.10, 0.0)
                } else if f < 40 {
                    let s = (f - 19) as f64 / 21.0;
                    (-0.10 + 0.2 * muot(s), 0.08 * (std::f64::consts::PI * s).sin().powi(2))
                } else {
                    (0.10, 0.0)
                };
                co0 + V3::new(0.0, y, z)
            })
            .collect();
        dat_chan(k, &mut cd, ben, &dich, None, None).unwrap();
    }
    let mut that = Vec::new();
    for d in [DIEM_GOT, DIEM_DE, DIEM_DAU_NGON] {
        that.push(KhoangCham { ben: Ben::Trai, diem: d, tu: 0, den: 19 });
        that.push(KhoangCham { ben: Ben::Trai, diem: d, tu: 40, den: 59 });
        that.push(KhoangCham { ben: Ben::Phai, diem: d, tu: 0, den: 59 });
    }
    (cd, that)
}

#[test]
fn tu_do_khop_khoang_that_va_sua() {
    let k = khung_gia(4, true, &[]);
    let (cd, that) = clip_buoc(&k);
    let do_duoc = do_khoang_cham(&k, &cd);
    let mut lech_max = 0usize;
    for t in &that {
        let gan = do_duoc
            .iter()
            .filter(|d| d.ben == t.ben && d.diem == t.diem && d.tu <= t.den + 1 && t.tu <= d.den + 1)
            .map(|d| d.tu.abs_diff(t.tu).max(d.den.abs_diff(t.den)))
            .min();
        let l = gan.unwrap_or_else(|| panic!("không dò được {t:?}; dò: {do_duoc:?}"));
        lech_max = lech_max.max(l);
    }
    println!("dò {} khoảng (thật {}), lệch biên max {lech_max} khung", do_duoc.len(), that.len());
    assert_eq!(do_duoc.len(), that.len(), "dò: {do_duoc:?}");
    assert!(lech_max <= 1);
    let goc = DongTacRa { cd: cd.clone(), cham: that.clone(), moc: vec![] };
    let (t0, c0, g0) = so(&k, &goc);
    let mut sua = goc.clone();
    bam_san(&k, &mut sua.cd, None);
    let (t1, c1, g1) = so(&k, &sua);
    let a0 = do_gia_toc(&k, &goc.cd).0;
    let a1 = do_gia_toc(&k, &sua.cd).0;
    let (x0, x1) = (xuong_dong_do::gia_toc::do_gia_toc_chi_tiet(&k, &goc.cd), xuong_dong_do::gia_toc::do_gia_toc_chi_tiet(&k, &sua.cd));
    println!("max trước: khớp {} khung {} p95 {:.4}; sau: khớp {} khung {} p95 {:.4}", k.xuong[x0.khop].ten, x0.khung, x0.p95, k.xuong[x1.khop].ten, x1.khung, x1.p95);
    println!("bước giả: trượt {t0:.3} → {t1:.4} mm; chìm {c0:.4} → {c1:.4} mm; gai {g0:.3} → {g1:.3}; gia tốc max {a0:.3} → {a1:.3} m/s²");
    assert!(t1 <= 2.0 && c1 >= -0.5 && g1 <= 4f64.max(1.05 * g0) && a1 <= 1.05 * a0);
}

#[test]
fn khung_khong_can_sua_giu_nguyen_bit() {
    let k = khung_gia(0, true, &[]);
    let goc = chuyen_dong_nghi_gia(&k, 10, 30.0);
    let mut cd = goc.clone();
    let cham = bam_san(&k, &mut cd, None);
    assert_eq!(cd, goc, "đứng nghỉ trên sàn: không đổi bit nào");
    assert!(!cham.is_empty(), "đứng nghỉ: hai chân chạm");
}

#[test]
fn clip_hong_khong_panic() {
    let k = khung_gia(1, false, &[]);
    for f in [0usize, 1, 2] {
        let mut cd = chuyen_dong_nghi_gia(&k, f, 30.0);
        let c = bam_san(&k, &mut cd, None);
        assert!(f == 0 || !c.is_empty());
    }
    // Không khung chạm: cả người nhấc 0,5 m.
    let mut bay = chuyen_dong_nghi_gia(&k, 5, 30.0);
    for f in 0..5 {
        let o = bay.o(f, 0);
        bay.tinh_tien[o].y += 0.5;
    }
    let truoc = bay.clone();
    assert!(bam_san(&k, &mut bay, None).is_empty());
    assert_eq!(bay, truoc);
    // NaN: không sửa, không trả khoảng.
    let mut nan = chuyen_dong_nghi_gia(&k, 4, 30.0);
    let o = nan.o(2, 0);
    nan.tinh_tien[o].x = f32::NAN;
    let truoc = nan.clone();
    assert!(bam_san(&k, &mut nan, None).is_empty());
    assert!(nan.tinh_tien.iter().zip(&truoc.tinh_tien).all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits)));
    // Khoảng chạm ngoài phạm vi / vắt mối khi không lặp → bỏ qua, không panic.
    let mut cd = chuyen_dong_nghi_gia(&k, 4, 30.0);
    let la = [KhoangCham { ben: Ben::Trai, diem: DIEM_GOT, tu: 9, den: 12 }, KhoangCham { ben: Ben::Phai, diem: DIEM_DE, tu: 3, den: 1 }];
    assert_eq!(bam_san(&k, &mut cd, Some(&la)).len(), 2);
    // Thiếu chân phải.
    let k2 = khung_gia(1, false, &[TenVrm::RightToes, TenVrm::RightFoot]);
    let mut cd2 = chuyen_dong_nghi_gia(&k2, 3, 30.0);
    let c2 = bam_san(&k2, &mut cd2, None);
    assert!(c2.iter().all(|c| c.ben == Ben::Trai));
}
