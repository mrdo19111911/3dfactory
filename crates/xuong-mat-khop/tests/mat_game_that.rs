//! `dung_mat_game` / `dung_tu_vao` (2026-12-15): (i) lõi trên đầu vào golden trùng đường test cũ (`tron_mat` +
//! `BoTron` + `nuong`, như `nuong_that`) ≤ 1e-6 m; (ii) nguồn THẬT Antonia (NGUON `doc_ncm` + `doc_mat`, như
//! `xuong-app` `ghep`): chạy được, 52 hình, `kiem_game`; in khe mouthClose, cặp xuyên thêm (52 núm ở w = 1, núm nền jawOpen = 1), thời gian. Phần mảnh từng
//! đỉnh SUY từ nhóm lưới (vật liệu suy) CHƯA CÓ ĐÁP ÁN: chỉ in số đỉnh lệch mảnh golden.
//! Chạy: `cargo test -p xuong-mat-khop --offline --release --test mat_game_that -- --nocapture`.

#[path = "../../xuong-mat-xuong/tests/chung/mod.rs"]
#[allow(dead_code)]
mod chung;
mod dung;
mod gan;
#[allow(dead_code)]
mod kiem_hinh;
#[path = "../../xuong-mat-xuong/tests/nap_mat/mod.rs"]
mod nap_mat;
#[allow(dead_code)]
mod nap_phoi;
#[path = "../../xuong-mat-vung/tests/nap_moi/mod.rs"]
#[allow(dead_code)]
mod nap_moi;
#[allow(dead_code)]
mod tron_mat;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use xuong_kieu::kieu::{Hinh, MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_mat::kieu::{KhopRigify, NutArkit, TrongNut};
use xuong_mat::nuong::{chay_game, nuong, nut_nen};
use xuong_mat::nuong_game::kiem_game;
use xuong_mat::{BoTron, HeSua};
use xuong_mat_khop::mat_ca::VaoMatGoc;
use xuong_mat_khop::{dung_mat_game, dung_tu_vao};
use xuong_nguon::kieu::DuLieuMat;

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

fn dac(h: &Hinh, n: usize) -> Vec<Vec3> {
    let mut d = vec![Vec3::ZERO; n];
    h.chi_so.iter().zip(&h.delta).for_each(|(&i, v)| d[i as usize] = *v);
    d
}

#[test]
fn loi_trung_duong_cu() {
    let Some(m) = tron_mat::dung_mat() else { return };
    let l3 = dung::nap_l3().expect("mat_l3");
    let vung = tron_mat::vung9();
    let mut bo = BoTron::moi(&vung, &m.ra, &m.nen).expect("BoTron");
    bo.them_sua(&m.phoi, HeSua::TheGioi).expect("phối hợp");
    let cu = nuong(&mut bo).expect("nướng");
    let du = &m.ca.du;
    let v = VaoMatGoc { dinh: &du.dang[0], tam: &du.tam, manh: &du.manh, khop: &du.nguon.khop, nhom: &du.nguon.nhom, l3: &l3, moc: &du.moc, da_than: &du.da_than, ten_than: &du.ten_than };
    let t = Instant::now();
    let (g, nen) = dung_tu_vao(&v).expect("lõi");
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let n = nen.len();
    let l_nen = lech(&nen, &m.nen);
    let l_hinh = g.hinh.iter().zip(&cu.hinh).map(|(a, b)| lech(&dac(a, n), &dac(b, n))).fold(0.0f32, f32::max);
    let khac_bang = g.bang.dong.len() != cu.bang.dong.len()
        || g.bang.dong.iter().zip(&cu.bang.dong).any(|(a, b)| a.0 != b.0 || a.1 != b.1 || (a.2.t - b.2.t).length() > 1e-6 || (a.2.r - b.2.r).length() > 1e-6 || (a.2.s - b.2.s).length() > 1e-6);
    println!("DO mat_game_vang_lech_nen_m={l_nen:.3e}; lech_hinh_m={l_hinh:.3e}; bảng lái {} dòng, khác: {khac_bang}; xương giống: {}; da giống: {}; lõi {ms:.0} ms",
        g.bang.dong.len(), g.xuong == cu.xuong, g.da == cu.da);
    assert_eq!(g.hinh.len(), 52);
    assert!(l_nen <= 1e-6 && l_hinh <= 1e-6, "lõi lệch đường cũ: nền {l_nen} m, hình {l_hinh} m");
    assert!(!khac_bang, "bảng lái khác đường cũ");
}

fn mot(k: NutArkit) -> TrongNut {
    let mut w = [0.0; 52];
    w[k.chi_so()] = 1.0;
    nut_nen(k).iter().for_each(|c| w[c.chi_so()] = 1.0);
    w
}

/// Mảnh từng đỉnh suy như `dung_mat_game` (chỉ để đo trong test).
fn manh_suy(nv: &NhanVat, du: &DuLieuMat) -> Vec<u32> {
    let mut manh = vec![0u32; nv.dinh.len()];
    for (g, nl) in du.nhom_luoi.iter().enumerate() {
        for k in nl.tam.clone() {
            nv.tam[du.thu_tu_tam[k as usize] as usize].iter().for_each(|&i| manh[i as usize] = g as u32);
        }
    }
    manh
}

fn bo_qua(ly_do: &str) {
    assert!(std::env::var("XUONG_VANG_BAT_BUOC").map_or(true, |v| v != "1"), "thiếu nguồn thật: {ly_do}");
    println!("BỎ QUA nguồn thật: {ly_do}");
}

#[test]
fn nguon_that_antonia() {
    let goc = PathBuf::from(std::env::var("SP4_GOC").unwrap_or_else(|_| r"D:\single-person-v4".into()));
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    let Ok(ncm) = xuong_nguon::doc_ncm::nap(&tep) else { return bo_qua(&format!("{}", tep.display())) };
    let du = match xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(&goc), &ncm) {
        Ok(d) => d,
        Err(e) => return bo_qua(&format!("dữ liệu mặt: {e}")),
    };
    let nv = xuong_nguon::kieu::MayHinh::moi(Arc::new(ncm)).dung_nhan_vat(&TuyChonDung::default()).expect("dựng nhân vật");
    let t = Instant::now();
    let (g, nen) = dung_mat_game(&nv, &du).expect("dung_mat_game");
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let n = nen.len();
    kiem_game(&g, n).expect("kiem_game");
    println!("DO mat_game_that_ms={ms:.0} ms; {n} đỉnh; {} hình; xương thật {}; lưới gỡ lệch nv.dinh max {:.3} mm",
        g.hinh.len(), g.xuong.len(), lech(&nen, &nv.dinh) * 1e3);
    assert_eq!(g.hinh.len(), 52);
    // `gan_mat_game` + `lai_xuong_mat` (2026-12-15) trên cùng lần dựng: tests/gan.
    gan::kiem(&nv, &g, &nen);
    // Mảnh suy so golden (nếu có, cùng số đỉnh): chỉ in.
    let manh = manh_suy(&nv, &du);
    if let Some(v) = nap_mat::nap().filter(|v| v.manh.len() == n) {
        let lech_manh = v.manh.iter().zip(&manh).filter(|(a, b)| a != b).count();
        println!("DO manh_suy_lech_golden={lech_manh} đỉnh; lưới nghỉ nv vs golden max {:.3} mm", lech(&nv.dinh, &v.dang[0]) * 1e3);
    }
    let la_da: Vec<bool> = manh.iter().map(|&m| m == 0).collect();
    let tam_da: Vec<[u32; 3]> = nv.tam.iter().copied().filter(|t| t.iter().all(|&i| la_da[i as usize])).collect();
    let khop = KhopRigify { ten: du.khop.ten.clone(), khop: du.khop.khop.clone() };
    let moc = xuong_mat_xuong::bang_duong::moc_tu_khop(&nv.dinh, &khop, Some(&la_da)).expect("mốc môi");
    let o = |t: &str| moc.iter().find(|m| m.0 == t).expect("mốc").1 as usize;
    let (mt, md) = (o("moi_tren_giua"), o("moi_duoi_giua"));
    let mut p = vec![Vec3::ZERO; n];
    let khe = |w: &TrongNut, p: &mut Vec<Vec3>| {
        chay_game(&g, &nen, w, p).expect("game");
        p[mt].distance(p[md]) * 1e3
    };
    let (mut w_jc, w_j) = (mot(NutArkit::JawOpen), mot(NutArkit::JawOpen));
    w_jc[NutArkit::MouthClose.chi_so()] = 1.0;
    let (k0, kj, kjc) = (khe(&[0.0; 52], &mut p), khe(&w_j, &mut p), khe(&w_jc, &mut p));
    println!("DO khe_close_that_mm={kjc:.3} (jaw 1 + close 1); nghỉ {k0:.3}; jaw 1 {kj:.3} mm");
    // Xuyên: cặp tam giác da cắt THÊM so nghỉ, sâu > ngưỡng chấm (`kiem_hinh`), 52 núm ở w = 1 (+ jawOpen nếu là núm nền).
    let kh = kiem_hinh::KiemHinh::moi(&nen, &tam_da, &la_da);
    let (mut co_xuyen, mut sau) = (Vec::new(), 0.0f32);
    for k in NutArkit::tat_ca() {
        chay_game(&g, &nen, &mot(k), &mut p).expect("game");
        let d = kh.do_dang(&p);
        if d.cap_them_sau > 0 {
            co_xuyen.push(format!("{} {} cặp {:.2} mm", k.ten(), d.cap_them_sau, d.sau_them_mm));
        }
        sau = sau.max(d.sau_them_mm);
    }
    println!("DO xuyen_that_so_nut={} /52; sâu thêm max {sau:.2} mm: {co_xuyen:?}", co_xuyen.len());
}
