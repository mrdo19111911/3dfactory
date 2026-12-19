//! MAT-8.3 trên MẶT PHIM thật (Antonia, 9 nguồn + hình sửa phối hợp, qua `BoTron::chay`):
//! - 15 viseme có TrongNut (dời max mm ở w = 1);
//! - viseme PP: khe môi theo cột 1 mm giữa hai mép (u ∈ [−0,7; 0,7]) trên da + luật bỏ cột của MAT-5.6, ≤ 0,5 mm;
//!   in thêm (không chấm): PP ở w 0,25 / 0,5 / 0,75, PP trộn aa 50/50, cặp cắt môi mới so lưới nghỉ;
//! - tam giác da lật (pháp tuyến đổi dấu so lưới nghỉ): toàn da và vùng miệng/hàm (tâm tam giác cách tâm miệng
//!   ≤ 1,5 × rộng miệng), mỗi viseme ở w = 1, kèm số lật của riêng jawOpen cùng mức (tồn đọng tầng vùng) và của
//!   lưới nghỉ so chính nó. Mốc lịch sử: bản Python m4 cộng hàm lần hai → 178 mặt lật.
//! Quét bảng PP: `XUONG_QUET_PP=1`. Chạy: `cargo test -p xuong-mat-song --offline --release --test viseme_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
#[path = "../../xuong-mat-vung/tests/do_cat/mod.rs"]
#[allow(dead_code, unused_imports)]
mod do_cat;
#[path = "../../xuong-mat-vung/tests/do_mat/mod.rs"]
#[allow(dead_code)]
mod do_mat;
#[path = "../../xuong-mat-khop/tests/dung/mod.rs"]
#[allow(dead_code)]
mod dung;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;
#[path = "../../xuong-mat-khop/tests/nap_phoi/mod.rs"]
#[allow(dead_code)]
mod nap_phoi;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
mod nap_moi;
#[allow(dead_code)]
mod tron_mat;

use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{NutArkit, TrongNut};
use xuong_mat::{BoTron, HeSua};
use xuong_mat_song::kieu::{AmVi, Viseme};
use xuong_mat_song::viseme::{trong_nut_viseme, viseme};

/// Kế hoạch: viseme PP khe môi ≤ 0,5 mm.
const KHE_PP_MM: f32 = 0.5;
/// "Có TrongNut" lái được: dời max ≥ 1 mm (cùng mức "lái được" của MAT-7.1).
const LAI_DUOC_MM: f32 = 1.0;

struct Do {
    nen: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    vung: Vec<bool>,
    dc: do_cat::DoCat,
}

impl Do {
    /// (lật toàn da, lật vùng miệng/hàm).
    fn lat(&self, p: &[Vec3]) -> (usize, usize) {
        let n = |t: &[u32; 3], v: &[Vec3]| (v[t[1] as usize] - v[t[0] as usize]).cross(v[t[2] as usize] - v[t[0] as usize]);
        self.tam.iter().zip(&self.vung).filter(|(t, _)| n(t, p).dot(n(t, &self.nen)) < 0.0)
            .fold((0, 0), |(a, b), (_, &v)| (a + 1, b + usize::from(v)))
    }
    fn khe(&self, p: &[Vec3]) -> f32 {
        self.dc.khe(p, -0.7, 0.7) * 1e3
    }
    /// Cặp cắt môi MỚI so lưới nghỉ (có nhãn + không nhãn): (số, sâu max mm).
    fn cat_moi(&self, p: &[Vec3]) -> (usize, f32) {
        let (a, b) = (self.dc.cap_moi(&self.dc.cat(&self.nen), &self.dc.cat(p)), self.dc.cap_moi(&self.dc.tu_cat(&self.nen), &self.dc.tu_cat(p)));
        (a.so + b.so, a.sau.max(b.sau) * 1e3)
    }
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max) * 1e3
}

fn chi_ham(w: &TrongNut) -> TrongNut {
    let mut h = [0.0; 52];
    h[NutArkit::JawOpen.chi_so()] = w[NutArkit::JawOpen.chi_so()];
    h
}

fn tron2(a: &TrongNut, b: &TrongNut, t: f32) -> TrongNut {
    std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * t)
}

/// Quét bảng (chỉ khi `XUONG_QUET_PP=1`): PP = jawOpen × Close × Press; FF = jawOpen × RollLower × UpperUp × ShrugUpper.
fn quet_pp(bo: &mut BoTron, d: &Do, out: &mut [Vec3]) {
    use NutArkit::*;
    let mut in_w = |ten: &str, nut: &[(NutArkit, f32)]| {
        bo.chay(&xuong_mat_khop::phoi_ghep::trong_so(nut), out).expect("chạy");
        println!("  {ten} | khe {:.3} | lật {:?} | cắt mới {:?}", d.khe(out), d.lat(out), d.cat_moi(out));
    };
    println!("quét PP: jaw close press");
    for j in [0.0, 0.03, 0.05, 0.1] {
        for c in [0.0, 1.0] {
            for pr in [0.0, 0.6, 0.8, 0.9, 1.0] {
                in_w(&format!("{j:.2} {c:.1} {pr:.1}"), &[(JawOpen, j), (MouthClose, c), (MouthPressLeft, pr), (MouthPressRight, pr)]);
            }
        }
    }
    println!("quét FF: jaw rollLower upperUp shrugUpper");
    for j in [0.0, 0.05, 0.1] {
        for rl in [0.0, 0.2, 0.3, 0.5] {
            for uu in [0.0, 0.2, 0.4] {
                for su in [0.0, 0.3] {
                    in_w(&format!("{j:.2} {rl:.1} {uu:.1} {su:.1}"), &[(JawOpen, j), (MouthRollLower, rl), (MouthUpperUpLeft, uu), (MouthUpperUpRight, uu), (MouthShrugUpper, su)]);
                }
            }
        }
    }
}

#[test]
fn viseme_mat_phim() {
    let Some(m) = tron_mat::dung_mat() else { return };
    let (nen, n) = (&m.nen, m.nen.len());
    let vung9 = tron_mat::vung9();
    let mut bo = BoTron::moi(&vung9, &m.ra, nen).expect("dựng BoTron");
    bo.them_sua(&m.phoi, HeSua::TheGioi).expect("hình sửa phối hợp");
    let h = &m.moi;
    let r = 1.5 * h.rong;
    let tam_tg = |t: &[u32; 3]| t.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / 3.0;
    let vung: Vec<bool> = m.tam_da.iter().map(|t| tam_tg(t).distance(h.tam) <= r).collect();
    let dc = do_cat::DoCat::moi(nen, &m.tam_da, h.khoe, [h.giua_tren, h.giua_duoi]);
    let d = Do { nen: nen.clone(), tam: m.tam_da.clone(), vung, dc };
    let mut p = vec![Vec3::ZERO; n];
    println!("{n} đỉnh, {} tam giác da ({} vùng miệng/hàm ≤ {:.1} mm); rộng miệng {:.1} mm", d.tam.len(), d.vung.iter().filter(|x| **x).count(), r * 1e3, h.rong * 1e3);
    println!("lưới nghỉ: lật so chính nó {:?}; khe nghỉ {:.3} mm", d.lat(nen), d.khe(nen));
    if std::env::var("XUONG_QUET_PP").is_ok_and(|v| v == "1") {
        quet_pp(&mut bo, &d, &mut p);
    }
    // 1 + 3. 15 viseme ở w = 1: dời, lật (viseme / riêng jawOpen cùng mức), khe, cắt mới.
    println!("{:<4} {:>6} {:>8} | {:>11} | {:>11} | {:>7} | cắt mới", "vis", "jaw", "dời mm", "lật da/vùng", "jaw da/vùng", "khe mm");
    let (mut khong_lai, mut lat_vis, mut lat_tang) = (Vec::new(), Vec::new(), Vec::new());
    let mut q = vec![Vec3::ZERO; n];
    for v in Viseme::TAT_CA {
        let w = trong_nut_viseme(v);
        bo.chay(&w, &mut p).expect("chạy");
        bo.chay(&chi_ham(&w), &mut q).expect("chạy");
        let (doi, lv, lj) = (lech(&p, nen), d.lat(&p), d.lat(&q));
        if v != Viseme::Sil && doi < LAI_DUOC_MM {
            khong_lai.push(v.ten());
        }
        if lv.1 > 0 {
            lat_vis.push((v.ten(), lv.1));
        }
        if lv.1 > lj.1 {
            lat_tang.push((v.ten(), lv.1 - lj.1));
        }
        println!("DO viseme_{}_doi_mm={doi:.3} mm", v.ten());
        println!("{:<4} {:>6.2} {doi:>8.3} | {:>5}/{:<5} | {:>5}/{:<5} | {:>7.3} | {:?}", v.ten(), w[NutArkit::JawOpen.chi_so()], lv.0, lv.1, lj.0, lj.1, d.khe(&p), d.cat_moi(&p));
    }
    // 2. PP: w = 1 (chấm) + w trung gian, trộn aa (in).
    let (pp, aa) = (trong_nut_viseme(Viseme::Pp), trong_nut_viseme(Viseme::Aa));
    bo.chay(&pp, &mut p).expect("chạy");
    let khe_pp = d.khe(&p);
    println!("PP w=1: {}", d.dc.khe_cot(&p, -0.7, 0.7).dong());
    for t in [0.25, 0.5, 0.75] {
        bo.chay(&tron2(&[0.0; 52], &pp, t), &mut p).expect("chạy");
        println!("PP w={t}: khe {:.3} mm; lật {:?}", d.khe(&p), d.lat(&p));
    }
    bo.chay(&tron2(&pp, &aa, 0.5), &mut p).expect("chạy");
    println!("PP+aa 50/50: khe {:.3} mm; lật {:?}", d.khe(&p), d.lat(&p));
    // Tốc độ: 1 phút thoại → TrongNut (60 fps) và một khung BoTron.
    let am: Vec<(AmVi, f32, f32)> = (0..600).map(|i| (AmVi::TAT_CA[i * 7 % 21], i as f32 * 0.1, i as f32 * 0.1 + 0.1)).collect();
    let t = Instant::now();
    let k = viseme(&am, 60.0);
    let ms_vis = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    bo.chay(&k[100], &mut p).expect("chạy");
    println!("1 phút thoại → {} khung TrongNut: {ms_vis:.3} ms; một khung BoTron {:.3} ms", k.len(), t.elapsed().as_secs_f64() * 1e3);
    println!("DO viseme_pp_khe_mm={khe_pp:.3} mm");
    println!("DO viseme_khong_lai={} viseme", khong_lai.len());
    println!("DO viseme_lat_hon_jaw={} viseme", lat_tang.len());
    println!("DO viseme_1phut_ms={ms_vis:.3} ms");
    println!("PP khe {khe_pp:.3} mm (≤ {KHE_PP_MM}); không lái: {khong_lai:?}; lật vùng: {lat_vis:?}; lật hơn riêng jawOpen: {lat_tang:?}");
    assert!(khong_lai.is_empty(), "viseme không lái được: {khong_lai:?}");
    assert!(khe_pp <= KHE_PP_MM, "khe PP {khe_pp} mm");
    assert!(lat_tang.is_empty(), "viseme lật hơn riêng jawOpen cùng mức: {lat_tang:?}");
}
