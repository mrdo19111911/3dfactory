//! MAT-7.1 trên dữ liệu thật (Antonia, dáng gốc, MẶT PHIM = 8 vùng + nguồn L3 + hình sửa phối hợp 6.3 — `tron_mat`).
//! Đo (in đủ số để chấm theo cách nào cũng được):
//! - khớp bản tham chiếu (`MatGhep::dang_vao` = `tron` + hình sửa phối hợp) ở w ngẫu nhiên;
//! - "lái được": dời max ở w = 1 ≥ 1 mm; mouthClose / tongueOut so với dáng jawOpen = 1;
//! - không núm nào bị lái hai lần: 4 núm nguồn L3 không đụng 8 vùng, nguồn L3 không đụng 48 núm còn lại;
//! - Smile/Frown qua BoTron ở w = 1 so L3 (trên đỉnh DA như MAT-6.2: max mọi đỉnh da, RMS vùng đích |L3| ≥ 2 % max);
//! - tốc độ kịch bản (a): trung vị nhiều khung w ngẫu nhiên, 1 luồng (≤ 1,5 ms chỉ chấm ở release).
//! Chạy: `cargo test -p xuong-mat-khop --offline --release --test tron_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
mod dung;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;
#[allow(dead_code)]
mod nap_phoi;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
mod nap_moi;
mod tron_mat;

use std::time::Instant;
use xuong_kieu::kieu::{Hinh, Vec3};
use xuong_mat::gia_tron::Lcg;
use xuong_mat::kieu::{NutArkit, TrongNut};
use xuong_mat::{BoTron, HeSua};
use xuong_mat_khop::{MatGhep, NUT_NGUON_L3};

const LAI_DUOC_MM: f32 = 1.0;
const NGUONG_MS: f64 = 1.5;
const RMS_MM: f64 = 0.2;
const MAX_MM: f64 = 0.8;

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

/// (max mọi đỉnh da, RMS vùng đích da) mm của `dat` so `nen + dich`.
fn so_l3(dat: &[Vec3], nen: &[Vec3], dich: &Hinh, la_da: &[bool]) -> (f64, f64) {
    let mut muc: Vec<glam::DVec3> = nen.iter().map(|p| p.as_dvec3()).collect();
    dich.chi_so.iter().zip(&dich.delta).for_each(|(&i, d)| muc[i as usize] += d.as_dvec3());
    let l3 = |i: usize| muc[i].distance(nen[i].as_dvec3());
    let lon = (0..nen.len()).map(l3).fold(0.0, f64::max);
    let (mut mx, mut s, mut d) = (0.0f64, 0.0f64, 0usize);
    for i in (0..nen.len()).filter(|&i| la_da[i]) {
        let e = dat[i].as_dvec3().distance(muc[i]) * 1e3;
        mx = mx.max(e);
        if l3(i) >= 0.02 * lon {
            (s, d) = (s + e * e, d + 1);
        }
    }
    (mx, (s / d.max(1) as f64).sqrt())
}

fn w_mot(nut: &[(NutArkit, f32)]) -> TrongNut {
    xuong_mat_khop::phoi_ghep::trong_so(nut)
}

/// Dời max (mm) của núm `k` (= 1) so với dáng ngữ cảnh (jawOpen = 1 cho mouthClose / tongueOut, nghỉ cho núm khác).
fn doi_nut(bo: &mut BoTron, nen: &[Vec3], k: NutArkit, out: &mut [Vec3], nen_j: &[Vec3]) -> f32 {
    let ngu_canh = matches!(k, NutArkit::MouthClose | NutArkit::TongueOut);
    let mut w = if ngu_canh { w_mot(&[(NutArkit::JawOpen, 1.0)]) } else { [0.0; 52] };
    w[k.chi_so()] = 1.0;
    bo.chay(&w, out).expect("chạy");
    lech(out, if ngu_canh { nen_j } else { nen }) * 1e3
}

/// Lớp nền gỡ cài của đường L3 (`NenGo`): mọi núm = 0 → đúng lưới đã gỡ (≤ 1e-6 m); trừ lớp nền → so golden trên
/// lưới GỐC (sai số khớp 6.1 + sửa 6.2 như cũ, chấm theo ngưỡng 6.2).
fn kiem_nen_go(m: &tron_mat::MatPhim) {
    println!("đường L3 mọi núm = 0 so lưới đã gỡ: {:.2e} m (≤ 1e-6)", m.lech_nghi_l3);
    assert!(m.lech_nghi_l3 <= 1e-6, "đường L3 nghỉ lệch lưới đã gỡ {} m", m.lech_nghi_l3);
    let (goc, la_da) = (&m.ca.du.dang[0], m.ca.la_da());
    let mut sai = Vec::new();
    for (nut, dang) in &m.duong {
        let k = m.ca.nut.iter().position(|x| x == nut).expect("núm có L3");
        let tru_nen: Vec<Vec3> = dang.iter().zip(&m.nen).zip(goc).map(|((q, g), p)| *q - (*g - *p)).collect();
        let (mx, rms) = so_l3(&tru_nen, goc, &m.ca.dich[k], &la_da);
        println!("{:<16} đường L3 − lớp nền so golden (lưới gốc): max da {mx:.4} / RMS {rms:.4} mm", nut.ten());
        println!("DO duong_l3_{}_max_mm={mx:.4} mm", nut.ten());
        println!("DO duong_l3_{}_rms_mm={rms:.4} mm", nut.ten());
        sai.push((nut.ten(), mx, rms));
    }
    assert!(sai.iter().all(|s| s.1 <= MAX_MM && s.2 <= RMS_MM), "đường L3 so golden vượt {MAX_MM} / {RMS_MM} mm: {sai:?}");
}

#[test]
fn tron_mat_phim() {
    let Some(m) = tron_mat::dung_mat() else { return };
    let (nen, n) = (&m.nen, m.nen.len());
    let vung = tron_mat::vung9();
    println!("lưới nghỉ hai bộ nạp lệch {:.2e} m; {} đỉnh", m.lech_nen, n);
    assert!(m.lech_nen < 1e-6);
    kiem_nen_go(&m);
    let t = Instant::now();
    let mut bo = BoTron::moi(&vung, &m.ra, nen).expect("dựng BoTron");
    bo.them_sua(&m.phoi, HeSua::TheGioi).expect("hình sửa phối hợp");
    let dung_ms = t.elapsed().as_secs_f64() * 1e3;
    let (_, so_xuong, so_muc, so_sua, so_delta) = bo.co();
    let xuong_vung: usize = m.ra[..8].iter().map(|r| r.xuong.len()).sum();
    println!("BoTron: {so_xuong} xương (8 vùng {xuong_vung}; nguồn L3 {} gồm {} xương thân đứng yên + {} xương phim), {so_muc} mục da, {so_sua} hình sửa (vùng {}, nguồn L3 {}, phối hợp {}; {so_delta} delta); dựng {dung_ms:.1} ms",
        m.ra[8].xuong.len(), m.ca.so_than, m.ca.bo.xuong.len(), m.ra[..8].iter().map(|r| r.sua.len()).sum::<usize>(), m.ra[8].sua.len(), m.phoi.len());
    // 1. Khớp bản tham chiếu.
    let mg = MatGhep { vung: &vung, ra: &m.ra, nen };
    let (mut a, mut b) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    let mut g = Lcg(71);
    let ws: Vec<TrongNut> = (0..300).map(|_| std::array::from_fn(|_| g.f())).collect();
    let mut lon = 0.0f32;
    for w in &ws[..10] {
        // Tham chiếu chạy trên w đã đổi biến (núm dẫn xuất `tron_doi` của BoTron: mouthClose = Close/jaw, 2026-12-12).
        mg.dang_vao(&xuong_mat::tron_doi::ap_doi_bien(bo.doi_bien(), w), &m.phoi, &mut a);
        bo.chay(w, &mut b).expect("chạy");
        lon = lon.max(lech(&a, &b));
    }
    println!("lệch BoTron so tham chiếu (10 khung w ngẫu nhiên): {:.3e} mm", lon * 1e3);
    assert!(lon < 1e-6, "lệch tham chiếu {lon} m");
    // 2. Lái được 52/52 (+ 3. không lái hai lần).
    let mut nen_j = vec![Vec3::ZERO; n];
    bo.chay(&w_mot(&[(NutArkit::JawOpen, 1.0)]), &mut nen_j).expect("chạy");
    let mut bo8 = BoTron::moi(&vung[..8], &m.ra[..8], nen).expect("8 vùng");
    let mut bo_l3 = BoTron::moi(&vung[8..], &m.ra[8..], nen).expect("nguồn L3");
    let (mut j8, mut jl) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    bo8.chay(&w_mot(&[(NutArkit::JawOpen, 1.0)]), &mut j8).expect("chạy");
    bo_l3.chay(&[0.0; 52], &mut jl).expect("chạy");
    let nghi_l3 = lech(&jl, nen);
    println!("BoTron chỉ nguồn L3, mọi núm = 0, so lưới đã gỡ: {nghi_l3:.2e} m");
    assert!(nghi_l3 <= 1e-6);
    bo_l3.chay(&w_mot(&[(NutArkit::JawOpen, 1.0)]), &mut jl).expect("chạy");
    let (mut dat, mut hai_lan) = (0, Vec::new());
    println!("{:<20} {:>9} {:>9} {:>9}", "núm", "mặt mm", "8 vùng", "nguồn L3");
    for k in NutArkit::tat_ca() {
        let d = doi_nut(&mut bo, nen, k, &mut a, &nen_j);
        let (d8, dl) = (doi_nut(&mut bo8, nen, k, &mut a, &j8), doi_nut(&mut bo_l3, nen, k, &mut a, &jl));
        let l3 = NUT_NGUON_L3.contains(&k);
        if (l3 && d8 != 0.0) || (!l3 && dl != 0.0) {
            hai_lan.push(k.ten());
        }
        dat += usize::from(d >= LAI_DUOC_MM);
        println!("DO bien_do_{}_mm={d:.3} mm", k.ten());
        println!("{:<20} {d:>9.3} {d8:>9.3} {dl:>9.3}{}", k.ten(), if d >= LAI_DUOC_MM { "" } else { "  < 1 mm" });
    }
    println!("DO lai_duoc_nut={dat} /52");
    println!("DO lech_botron_tham_chieu_mm={:.3e} mm", lon * 1e3);
    println!("DO lech_l3_nghi_m={nghi_l3:.3e} m");
    println!("lái được (≥ {LAI_DUOC_MM} mm): {dat}/52; lái hai lần: {hai_lan:?}");
    // 4. Smile/Frown so L3.
    let la_da = m.ca.la_da();
    let mut sai = Vec::new();
    for nut in NUT_NGUON_L3 {
        let k = m.ca.nut.iter().position(|&x| x == nut).expect("núm có L3");
        bo.chay(&w_mot(&[(nut, 1.0)]), &mut a).expect("chạy");
        let (mx, rms) = so_l3(&a, nen, &m.ca.dich[k], &la_da);
        let dang = &m.duong.iter().find(|d| d.0 == nut).expect("dáng đường L3").1;
        let theo = (0..n).filter(|&i| la_da[i]).map(|i| a[i].distance(dang[i])).fold(0.0f32, f32::max) * 1e3;
        println!("{:<16} qua BoTron so L3: max da {mx:.4} / RMS {rms:.4} mm; so dáng đường L3 max da {theo:.4} mm", nut.ten());
        println!("DO botron_l3_{}_max_mm={mx:.4} mm", nut.ten());
        println!("DO botron_l3_{}_rms_mm={rms:.4} mm", nut.ten());
        sai.push((nut.ten(), mx, rms));
    }
    // 5. Tốc độ (a).
    for w in &ws[..20] {
        bo.chay(w, &mut b).expect("chạy");
    }
    let mut ms: Vec<f64> = ws.iter().map(|w| {
        let t = Instant::now();
        bo.chay(w, &mut b).expect("chạy");
        t.elapsed().as_secs_f64() * 1e3
    }).collect();
    ms.sort_by(f64::total_cmp);
    let tv = ms[ms.len() / 2];
    let t = Instant::now();
    mg.dang_vao(&ws[0], &m.phoi, &mut a);
    println!("tốc độ (a) mặt thật, {} khung, 1 luồng: trung vị {tv:.3} / p95 {:.3} / max {:.3} ms; tham chiếu {:.3} ms",
        ms.len(), ms[ms.len() * 95 / 100], ms[ms.len() - 1], t.elapsed().as_secs_f64() * 1e3);
    println!("DO tron_that_ms_trung_vi={tv:.3} ms");
    println!("DO tron_that_ms_p95={:.3} ms", ms[ms.len() * 95 / 100]);
    println!("DO tron_that_ms_max={:.3} ms", ms[ms.len() - 1]);
    assert!(hai_lan.is_empty(), "núm bị lái hai lần: {hai_lan:?}");
    assert_eq!(dat, 52, "lái được {dat}/52");
    assert!(sai.iter().all(|s| s.1 <= MAX_MM && s.2 <= RMS_MM), "Smile/Frown so L3 vượt {MAX_MM} / {RMS_MM} mm: {sai:?}");
    if !cfg!(debug_assertions) {
        assert!(tv <= NGUONG_MS, "trung vị {tv} ms > {NGUONG_MS}");
    }
}
