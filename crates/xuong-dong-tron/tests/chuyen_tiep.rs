//! DONG-5.3: chuyển tiếp. Tiêu chuẩn: trộn chéo và quán tính 0,1–0,5 s: gia tốc tại mối ≤ 1,5 × max của hai clip
//! (chấm trên clip THỰC phát: dai tự nâng tới `dai_toi_thieu` — quyết định người dùng 2026-12-11);
//! nghỉ→đi→nghỉ: T-truot ≤ 3 mm sau bam_san.

mod chung_tron;

use chung_tron::{gia_toc_cua_so, lech_khung, nap_di};
use glam::Quat;
use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia_toc::do_gia_toc_chi_tiet;
use xuong_dong_do::truot::do_truot;
use xuong_dong_tron::chuyen_tiep::{dai_toi_thieu, KHOA_CHUYEN_TIEP};
use xuong_dong_tron::gia::clip_con_lac_gia;
use xuong_dong_tron::kieu::*;

const HAI_KIEU: [KieuChuyenTiep; 2] = [KieuChuyenTiep::TronCheo, KieuChuyenTiep::QuanTinh];
const MOI_DAI: [f64; 4] = [0.1, 0.2, 0.3, 0.5];

/// Clip xương `b` xoay quanh x góc A·sin(2π·k/F + pha) (lặp kín).
fn clip_sin(k: &BoKhung, b: usize, a: f64, pha: f64, f: usize) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, f, 30.0, "sin");
    for i in 0..f {
        let o = cd.o(i, b);
        cd.xoay[o] = Quat::from_rotation_x((a * (std::f64::consts::TAU * i as f64 / f as f64 + pha).sin()) as f32);
    }
    cd
}

/// dai thực dùng, đọc từ meta `chuyen_tiep`.
fn dai_thuc(cd: &ChuyenDong) -> f64 {
    let v: serde_json::Value = serde_json::from_str(&cd.meta[KHOA_CHUYEN_TIEP]).unwrap();
    v["dai_giay"].as_f64().unwrap()
}

#[test]
fn truoc_moc_la_a_sau_cua_so_la_b() {
    let k = khung_gia(0, true, &[]);
    let a = clip_con_lac_gia(&k, 60);
    let b = clip_sin(&k, k.vrm_xuong(TenVrm::LeftLowerLeg).unwrap(), 0.7, 0.3, 45);
    for kieu in HAI_KIEU {
        for dai in [0.0, 0.2, 0.5] {
            let ra = chuyen_tiep(&a, &b, 1.0, dai, kieu);
            let d = dai_thuc(&ra);
            assert_eq!((ra.so_khung, ra.lap, ra.fps), (30 + 44 + 1, false, 30.0));
            assert!(d >= dai && (d - dai.max(dai_toi_thieu(&a, &b, 1.0))).abs() < 1e-12);
            let truoc = (0..30).map(|f| lech_khung(&ra, f, &a, f)).fold(0.0, f64::max);
            let sau_tu = 30 + (d * 30.0 - 1e-9).ceil() as usize;
            let sau = (sau_tu..ra.so_khung).map(|f| lech_khung(&ra, f, &b, f - 30)).fold(0.0, f64::max);
            // Tại mối (τ = 0): quán tính / trộn chéo đều bắt đầu ĐÚNG tư thế a (khi dai > 0).
            let moi = if d > 0.0 { lech_khung(&ra, 30, &a, 30) } else { lech_khung(&ra, 30, &b, 0) };
            println!("{kieu:?} dai xin {dai} → thực {d:.4}: trước mốc lệch a {truoc:e}; sau cửa sổ lệch b {sau:e}; tại mối {moi:.1e}");
            assert!(truoc == 0.0 && sau == 0.0 && moi <= 1e-6);
            let q = ra.xoay.iter().map(|q| (q.length() - 1.0).abs()).fold(0.0f32, f32::max);
            assert!(q <= 1e-6);
        }
    }
    // Clip hỏng → bản sao clip kia; tai/dai không hữu hạn không panic.
    assert_eq!(chuyen_tiep(&a, &ChuyenDong::default(), 1.0, 0.2, KieuChuyenTiep::QuanTinh), a);
    assert_eq!(chuyen_tiep(&ChuyenDong::default(), &b, 1.0, 0.2, KieuChuyenTiep::TronCheo), b);
    let ra = chuyen_tiep(&a, &b, f64::NAN, f64::INFINITY, KieuChuyenTiep::QuanTinh);
    assert_eq!(ra.so_khung, 45);
}

/// Tỉ số (gia tốc lớn nhất trên CẢ đoạn chuyển [mốc − 1, mốc + dai THỰC + 1] khung) / max gia tốc hai clip, từng
/// (kiểu, dai xin). Trả (tỉ số, dai thực).
fn bang_ti_so(k: &BoKhung, ten: &str, a: &ChuyenDong, b: &ChuyenDong, tai: f64, ds_dai: &[f64]) -> Vec<(f64, f64)> {
    let max_ab = do_gia_toc_chi_tiet(k, a).max.max(do_gia_toc_chi_tiet(k, b).max);
    let mut ra = Vec::new();
    for kieu in HAI_KIEU {
        let mut dong = format!("{ten:<28} {:>4.0}fps {kieu:<9?} max hai clip {max_ab:7.2} m/s² |", a.fps);
        for &dai in ds_dai {
            let cd = chuyen_tiep(a, b, tai, dai, kieu);
            let (d, fps) = (dai_thuc(&cd), cd.fps as f64);
            let moc = (tai * fps).round() as usize;
            let g = gia_toc_cua_so(k, &cd, moc.saturating_sub(1), moc + (d * fps).ceil() as usize + 1);
            dong += &format!(" {dai}→{d:.3}s: {:5.2}×", g / max_ab);
            ra.push((g / max_ab, d));
        }
        println!("{dong}");
    }
    ra
}

fn max(v: &[(f64, f64)]) -> f64 {
    v.iter().map(|x| x.0).fold(0.0, f64::max)
}

#[test]
fn gia_toc_tai_moi_noi_di_di() {
    let (k, p1) = nap_di("di_bo_p1_tai_cho_chot_sau");
    let (_, p2) = nap_di("di_bo_p2_tai_cho_chot_sau");
    let (_, t1) = nap_di("di_bo_p1_tien_chot_sau");
    let (_, t3) = nap_di("di_bo_p3_tien_chot_sau");
    let chu_ky = 32.0 / 30.0;
    let mut di = bang_ti_so(&k, "đi P1 → đi P2 (cùng pha)", &p1, &p2, chu_ky, &MOI_DAI);
    di.extend(bang_ti_so(&k, "đi P1 tiến → P3 tiến 24fps", &t1, &t3, 2.0 * chu_ky, &MOI_DAI));
    // Con lắc: tham khảo, KHÔNG chấm — tai = 0,25 s hai clip trùng vị trí + vận tốc; tai = 0,5 s nhảy 1 rad.
    let kc = khung_gia(0, true, &[]);
    let x = kc.vrm_xuong(TenVrm::LeftUpperArm).unwrap();
    let (l0, l1) = (clip_sin(&kc, x, 0.5, 0.0, 30), clip_sin(&kc, x, 0.5, 1.5708, 30));
    bang_ti_so(&kc, "con lắc lệch pha (tai 0,25)", &l0, &l1, 0.25, &MOI_DAI);
    bang_ti_so(&kc, "con lắc lệch pha (tai 0,5)", &l0, &l1, 0.5, &MOI_DAI);
    println!("max tỉ số đi → đi: {:.2} (vòng 2: 1,24)", max(&di));
    assert!(max(&di) <= 1.30, "đi → đi ≤ 1,5 và không xấu hơn vòng 1 (1,30)");
    assert!(di.iter().zip(MOI_DAI.iter().cycle()).all(|((_, d), xin)| d == xin), "đi → đi không bị nâng dai");
}

/// Nghỉ ↔ đi: mọi dai xin 0,1–0,5 s; xin 0,1 → dai thực ≥ 0,2 (cận dưới vật lý ở 0,1 s là 1,54×).
#[test]
fn gia_toc_tai_moi_noi_nghi_di() {
    let (k, p1) = nap_di("di_bo_p1_tai_cho_chot_sau");
    let nghi = ChuyenDong::nghi(&k, 30, 30.0, "nghi");
    let mut ds = bang_ti_so(&k, "nghỉ → đi P1", &nghi, &p1, 0.5, &MOI_DAI);
    ds.extend(bang_ti_so(&k, "đi P1 → nghỉ", &p1, &nghi, 32.0 / 30.0, &MOI_DAI));
    println!("max tỉ số nghỉ ↔ đi: {:.2}", max(&ds));
    assert!(ds.iter().zip(MOI_DAI.iter().cycle()).all(|((_, d), xin)| *d >= xin.max(0.2) - 1e-12));
    assert!(max(&ds) <= 1.5);
}

/// Dựng ở 120 fps (hai clip đổi fps bằng `doi_fps`), CHẤM ở fps đó: nghỉ↔đi xin 0,1 → dai thực ≥ 0,2 s và tỉ số
/// ≤ 1,5; đi→đi không bị nâng oan, ≤ 1,5 (luật dai theo giây — quyết định 2026-12-11).
#[test]
fn gia_toc_120_fps() {
    let (k, p1) = nap_di("di_bo_p1_tai_cho_chot_sau");
    let (_, p2) = nap_di("di_bo_p2_tai_cho_chot_sau");
    let nghi = ChuyenDong::nghi(&k, 30, 30.0, "nghi");
    let (p1, p2, nghi) = (doi_fps(&p1, 120.0), doi_fps(&p2, 120.0), doi_fps(&nghi, 120.0));
    let chu_ky = 32.0 / 30.0;
    let di = bang_ti_so(&k, "đi P1 → đi P2 (cùng pha)", &p1, &p2, chu_ky, &MOI_DAI);
    let mut ds = bang_ti_so(&k, "nghỉ → đi P1", &nghi, &p1, 0.5, &MOI_DAI);
    ds.extend(bang_ti_so(&k, "đi P1 → nghỉ", &p1, &nghi, chu_ky, &MOI_DAI));
    println!("120 fps max tỉ số: đi → đi {:.2}; nghỉ ↔ đi {:.2}", max(&di), max(&ds));
    assert!(di.iter().zip(MOI_DAI.iter().cycle()).all(|((_, d), xin)| d == xin), "đi → đi không bị nâng dai");
    assert!(ds.iter().zip(MOI_DAI.iter().cycle()).all(|((_, d), xin)| *d >= xin.max(0.2) - 1e-12));
    assert!(max(&di) <= 1.5 && max(&ds) <= 1.5);
}

#[test]
fn meta_a_giu_b_them_trung_ghi_sau() {
    let k = khung_gia(0, false, &[]);
    let (mut a, mut b) = (clip_sin(&k, 1, 0.3, 0.0, 30), clip_sin(&k, 2, 0.3, 0.0, 20));
    for (k, v) in [("dong_tac", "\"nghi\""), ("chi_a", "1"), ("quang_duong_chu_ky", "1.3")] {
        a.meta.insert(k.into(), v.into());
    }
    for (k, v) in [("dong_tac", "\"di_bo\""), ("chi_b", "2"), ("lech_pha", "0.2")] {
        b.meta.insert(k.into(), v.into());
    }
    let m = chuyen_tiep(&a, &b, 0.5, 0.2, KieuChuyenTiep::TronCheo).meta;
    assert_eq!((m["dong_tac"].as_str(), m["sau.dong_tac"].as_str()), ("\"nghi\"", "\"di_bo\""));
    assert_eq!((m["chi_a"].as_str(), m["chi_b"].as_str()), ("1", "2"));
    assert!(!m.contains_key("quang_duong_chu_ky") && !m.contains_key("lech_pha") && m.contains_key(KHOA_CHUYEN_TIEP));
}

#[test]
fn tai_cuc_lon_bi_kep() {
    let k = khung_gia(0, false, &[]);
    let a = clip_sin(&k, 1, 0.3, 0.0, 30);
    let mut a_khong_lap = a.clone();
    a_khong_lap.lap = false;
    let b = clip_sin(&k, 2, 0.3, 0.0, 20);
    for kieu in HAI_KIEU {
        let ra = chuyen_tiep(&a, &b, 1e9, 1e9, kieu);
        // a lặp: tai ≤ 64 vòng × 1 s; dai ≤ 19/30 s → 64·30 + 19 + 1 khung.
        assert_eq!(ra.so_khung, 64 * 30 + 20);
        let ra = chuyen_tiep(&a_khong_lap, &b, 1e9, 0.2, kieu);
        assert_eq!(ra.so_khung, 29 + 20, "a không lặp: tai ≤ 29/30 s");
        assert_eq!(chuyen_tiep(&a, &b, -5.0, 0.2, kieu).so_khung, 20);
    }
}

#[test]
fn goc_di_tiep_khong_giat_ve() {
    let (_, t1) = nap_di("di_bo_p1_tien_chot_sau");
    let (_, t3) = nap_di("di_bo_p3_tien_chot_sau");
    for kieu in HAI_KIEU {
        let cd = chuyen_tiep(&t1, &t3, 64.0 / 30.0, 0.3, kieu);
        let z: Vec<f32> = (0..cd.so_khung).map(|f| cd.tinh_tien[cd.o(f, 0)].z).collect();
        let buoc_max = z.windows(2).map(|w| w[1] - w[0]).fold(0.0f32, f32::max);
        let buoc_min = z.windows(2).map(|w| w[1] - w[0]).fold(f32::MAX, f32::min);
        println!("{kieu:?}: gốc tiến {:.3} m → {:.3} m; bước/khung trong [{buoc_min:.4}; {buoc_max:.4}] m", z[0], z[z.len() - 1]);
        assert!(buoc_min > 0.0 && buoc_max < 1.7 / 24.0, "gốc luôn tiến, không nhảy");
        // Khung cuối: a đã đi 2 chu kỳ (2,6 m), b (24 fps, 22 khung/1,5 m) ở τ = (F−1)/30 − 64/30 giây.
        let tau = (cd.so_khung - 1) as f64 / 30.0 - 64.0 / 30.0;
        let mong = 2.6 + 1.5 * tau * 24.0 / 22.0;
        assert!((z[z.len() - 1] as f64 - mong).abs() < 1e-5, "{} vs {mong}", z[z.len() - 1]);
    }
}

#[test]
fn nghi_di_nghi_bam_san_truot() {
    let (k, di) = nap_di("di_bo_p1_tien_chot_sau");
    let nghi = ChuyenDong::nghi(&k, 30, 30.0, "nghi");
    for kieu in HAI_KIEU {
        let c1 = chuyen_tiep(&nghi, &di, 0.5, 0.3, kieu);
        let mut cd = chuyen_tiep(&c1, &nghi, xuong_dong_tron::noi_suy::thoi_luong(&c1), 0.3, kieu);
        let cham = xuong_dong_ik::bam_san::bam_san(&k, &mut cd, None);
        let truot = do_truot(&k, &DongTacRa { cd, cham, moc: vec![] });
        println!("{kieu:?}: nghỉ → đi → nghỉ sau bam_san trượt {truot:.3} mm");
        assert!(truot <= 3.0);
    }
}
