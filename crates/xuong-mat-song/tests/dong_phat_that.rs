//! MAT-8.4 trên MẶT PHIM thật (9 nguồn + hình sửa phối hợp, qua `BoTron::chay`), dựng như `viseme_that.rs`:
//! - khe môi (cột 1 mm giữa hai mép, luật MAT-5.6) ở khung tốt nhất của MỖI âm PP trong chuỗi thử đồng phát âm
//!   (câu thử có phụ âm 40 ms, 3 chuỗi toàn 40 ms) — đồng phát không được làm hở môi quá 0,5 mm (ngưỡng MAT-8.3);
//! - in (không chấm): khe ở mọi khung trong âm PP, tam giác lật vùng miệng/hàm mỗi khung so riêng jawOpen cùng mức.
//! Chạy: `cargo test -p xuong-mat-song --offline --release --test dong_phat_that -- --nocapture`.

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

use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::{NutArkit, TrongNut};
use xuong_mat::{BoTron, HeSua};
use xuong_mat_song::dong_phat::{dong_phat_am_vi, ThamSoDongPhat};
use xuong_mat_song::dong_phat_do::{dao_ham_max, dat_dinh};
use xuong_mat_song::gia::{cau_40ms, cau_dong_phat};
use xuong_mat_song::kieu::{AmVi, Viseme};

/// Ngưỡng khe PP của MAT-8.3, giữ qua đồng phát âm.
const KHE_PP_MM: f32 = 0.5;

struct Do {
    nen: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    vung: Vec<bool>,
    dc: do_cat::DoCat,
}

impl Do {
    /// Số tam giác da lật trong vùng miệng/hàm (pháp tuyến đổi dấu so lưới nghỉ).
    fn lat(&self, p: &[Vec3]) -> usize {
        let n = |t: &[u32; 3], v: &[Vec3]| (v[t[1] as usize] - v[t[0] as usize]).cross(v[t[2] as usize] - v[t[0] as usize]);
        self.tam.iter().zip(&self.vung).filter(|(t, v)| **v && n(t, p).dot(n(t, &self.nen)) < 0.0).count()
    }
    fn khe(&self, p: &[Vec3]) -> f32 {
        self.dc.khe(p, -0.7, 0.7) * 1e3
    }
}

fn chi_ham(w: &TrongNut) -> TrongNut {
    let mut h = [0.0; 52];
    h[NutArkit::JawOpen.chi_so()] = w[NutArkit::JawOpen.chi_so()];
    h
}

/// Kết quả một chuỗi: (khe max ở khung tốt nhất của các PP, số khung lật hơn riêng jawOpen).
fn chay_chuoi(ten: &str, am: &[(AmVi, f32, f32)], fps: f32, bo: &mut BoTron, d: &Do, p: &mut [Vec3], q: &mut [Vec3]) -> (f32, usize) {
    let k = dong_phat_am_vi(am, fps, &ThamSoDongPhat::MAC_DINH);
    let dat = dat_dinh(&k, am, fps);
    let (dh, gt) = dao_ham_max(&k, fps);
    let mut khe_max = 0.0f32;
    let mut dong = Vec::new();
    for (x, a) in dat.iter().zip(am).filter(|(x, _)| x.vis == Viseme::Pp) {
        bo.chay(&k[x.khung], p).expect("chạy");
        let kt = d.khe(p);
        khe_max = khe_max.max(kt);
        // Khe ở mọi khung trong âm PP (in).
        let ca: Vec<String> = (0..k.len()).filter(|&f| { let t = f as f32 / fps; t >= a.1 && t < a.2 })
            .map(|f| { bo.chay(&k[f], p).expect("chạy"); format!("{:.2}", d.khe(p)) }).collect();
        dong.push(format!("{:.2}s w{:.3} khe {kt:.3} [{}]", a.1, x.muc, ca.join(" ")));
    }
    let (mut lat_hon, mut lat_max, mut hon_max) = (0, 0, 0i64);
    for w in &k {
        bo.chay(w, p).expect("chạy");
        bo.chay(&chi_ham(w), q).expect("chạy");
        let (lv, lj) = (d.lat(p), d.lat(q));
        lat_max = lat_max.max(lv);
        if lv > lj {
            lat_hon += 1;
            hon_max = hon_max.max(lv as i64 - lj as i64);
        }
    }
    let ngan = dat.iter().zip(am).filter(|(x, a)| x.vis != Viseme::Sil && a.2 - a.1 <= 0.0401).map(|(x, _)| x.muc).fold(1.0, f32::min);
    println!("{ten} {fps} fps: {} khung; âm 40 ms min {ngan:.3}; đạo hàm {dh:.2}/s, gia tốc {gt:.0}/s²; PP khe max {khe_max:.3} mm; lật vùng max {lat_max}, {lat_hon} khung lật hơn riêng jawOpen (hơn max {hon_max})", k.len());
    println!("DO dong_phat_{}fps_am_40ms_min={ngan:.3} dinh", fps as u32);
    println!("DO dong_phat_{}fps_dao_ham={dh:.2} /s", fps as u32);
    println!("DO dong_phat_{}fps_khe_pp_mm={khe_max:.3} mm", fps as u32);
    println!("DO dong_phat_{}fps_lat_hon_jaw={lat_hon} khung", fps as u32);
    for x in dong {
        println!("   PP {x}");
    }
    (khe_max, lat_hon)
}

#[test]
fn dong_phat_mat_phim() {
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
    let (mut p, mut q) = (vec![Vec3::ZERO; n], vec![Vec3::ZERO; n]);
    println!("lưới nghỉ: khe {:.3} mm; lật vùng so chính nó {}", d.khe(nen), d.lat(nen));
    let mut ds: Vec<(String, Vec<(AmVi, f32, f32)>, f32)> = vec![
        ("câu thử".into(), cau_dong_phat(), 30.0),
        ("câu thử".into(), cau_dong_phat(), 60.0),
    ];
    for seed in 0..3 {
        ds.push((format!("toàn 40 ms #{seed}"), cau_40ms(60, seed), 60.0));
        ds.push((format!("toàn 40 ms #{seed}"), cau_40ms(60, seed), 30.0));
    }
    let mut khe = 0.0f32;
    for (ten, am, fps) in &ds {
        khe = khe.max(chay_chuoi(ten, am, *fps, &mut bo, &d, &mut p, &mut q).0);
    }
    println!("DO dong_phat_khe_pp_max_mm={khe:.3} mm");
    println!("KHE PP max (khung tốt nhất, mọi chuỗi) {khe:.3} mm (≤ {KHE_PP_MM})");
    assert!(khe <= KHE_PP_MM, "đồng phát âm làm hở môi ở âm PP: {khe} mm");
}
