//! Áo đung đưa (`ung_dung_ao_song.rs`): `--gia`/test mặc định TẮT, kho giả không có mô phỏng → ô mờ, hành vi cũ giữ
//! nguyên. `#[ignore]`: Antonia thật + 3 bộ + `di_bo` ~1 s — đỉnh hữu hạn, áo không rời thân (p95 kc áo–thân không hơn
//! LBS quá 5 cm), có lệch so với LBS (có đung đưa, trừ bộ không có mảnh rộng), tắt → trùng LBS; in ms/khung.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_kieu::kieu::Vec3;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

#[test]
fn gia_mac_dinh_tat_ao_dung_dua() {
    let goc = std::env::temp_dir().join(format!("xuong_ao_song_{}", std::process::id()));
    let u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    let x = u.xem_de_dung();
    assert!(!u.ao_song.bat && !x.ao_dung_dua);
    assert_eq!(x.ao_cho.as_deref(), Some("chưa mặc áo"));
    let mut u = UngDungXuong::gia(0);
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    // kho giả không cấp bộ đã mặc → không dựng, không lỗi, ô mờ
    assert!(u.kho[&TangId::Vai].du_lieu.ao_bo.is_none());
    assert_eq!(u.xem_de_dung().ao_cho.as_deref(), Some("không mô phỏng được"));
    u.xu_ly(&[Lenh::Xem(LenhXem::AoDungDua(true))]);
    assert!(u.ao_song.bat && u.xem_de_dung().ao_dung_dua);
    k.on_dinh(&mut u);
    assert!(!u.ao_song.san_sang());
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Một khung như `khung` (phần áo). Trả (bản LBS, bản đã qua áo sống) — mọi lưới Vai nối lại.
fn mot_khung(u: &mut UngDungXuong) -> (Vec<Vec3>, Vec<Vec3>) {
    u.buoc_phat(1.0 / 60.0);
    assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let noi = |m: &BTreeMap<TangId, KetQuaTang>| m[&TangId::Vai].luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect::<Vec<_>>();
    let lbs = noi(&moi);
    u.buoc_ao_song(&mut moi);
    (lbs, noi(&moi))
}

/// p95 |kc| (m) từ các điểm `p` tới thân đã gắn da của khung này.
fn p95(u: &UngDungXuong, p: &[Vec3]) -> f32 {
    let t = &u.kho[&TangId::GanDa].luoi[0];
    let kc = KcHop::moi(&t.vi_tri, &t.tam, 1e-6);
    let mut d: Vec<f32> = p.iter().map(|&x| kc.kc(x).0.abs()).collect();
    d.sort_by(f32::total_cmp);
    d[(d.len() - 1) * 95 / 100]
}

#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn antonia_ao_di_bo_dung_dua() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    assert!(!u.ao_song.bat);
    for bo in std::env::var("AO_BO").map_or(vec!["bo_cong_so".to_string(), "vay_xanh_mu".into(), "do_chien".into()], |b| vec![b]) {
        let bo = bo.as_str();
        u.xu_ly(&[Lenh::MacDo { id: bo.into(), mac: true }]);
        assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
        k.chay(&mut u);
        let t0 = Instant::now();
        while !u.ao_song.san_sang() {
            assert_eq!(u.xem_de_dung().ao_cho.as_deref(), Some("đang chuẩn bị…"));
            assert!(t0.elapsed() < Duration::from_secs(300), "không dựng được AoNhanh; {:?}", u.nhat_ky.xem());
            k.chay(&mut u);
            std::thread::sleep(Duration::from_millis(50));
        }
        println!("[{bo}] dựng AoNhanh + BoRong (luồng riêng, chưa bật ô): {:.1} s", t0.elapsed().as_secs_f64());
        assert!(u.xem_de_dung().ao_cho.is_none());
        u.xu_ly(&[Lenh::Xem(LenhXem::AoDungDua(true)), Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
        let (mut lech_max, mut kc_lbs, mut kc_song, mut ms) = (0.0f32, 0.0f32, 0.0f32, Vec::new());
        for _ in 0..60 {
            let (lbs, ra) = mot_khung(&mut u);
            ms.push(u.ao_song.ms as f64);
            assert!(ra.iter().all(|p| p.is_finite()), "[{bo}] đỉnh không hữu hạn");
            lech_max = lech_max.max(lech(&lbs, &ra));
            kc_lbs = kc_lbs.max(p95(&u, &lbs));
            kc_song = kc_song.max(p95(&u, &ra));
            std::thread::sleep(Duration::from_millis(5));
        }
        let tb = ms.iter().sum::<f64>() / ms.len() as f64;
        ms.sort_by(f64::total_cmp);
        println!("[{bo}] lệch so LBS max {:.1} cm; p95 kc áo–thân (max qua khung) LBS {:.1} mm, sống {:.1} mm; ms/khung tb {tb:.2} p50 {:.2} p95 {:.2} (debug)",
            lech_max * 100.0, kc_lbs * 1e3, kc_song * 1e3, phan_vi(&ms, 0.5), phan_vi(&ms, 0.95));
        assert!(kc_song < kc_lbs + 0.05, "[{bo}] áo rời thân: p95 {kc_song} m so LBS {kc_lbs} m");
        if bo != "do_chien" {
            assert!(lech_max > 0.005, "[{bo}] không đung đưa ({lech_max} m)");
        }
        assert!(lech_max < 1.2, "[{bo}] lệch quá lớn {lech_max} m");
        u.xu_ly(&[Lenh::Xem(LenhXem::AoDungDua(false))]);
        let (lbs, ra) = mot_khung(&mut u);
        assert_eq!(lbs, ra, "[{bo}] tắt → trùng LBS");
        u.xu_ly(&[Lenh::ChonClip { cu: Some("di_bo".into()), moi: None }, Lenh::MacDo { id: bo.into(), mac: false }]);
        assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
        k.chay(&mut u);
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
