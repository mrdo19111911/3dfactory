//! Tóc đung đưa (`ung_dung_toc_song.rs`): `--gia`/test mặc định TẮT (hành vi cũ giữ nguyên); `#[ignore]`: Antonia
//! thật + tóc đuôi ngựa, phát `di_bo` ~1 s — đỉnh hữu hạn, gốc tóc bám đầu, ngọn có đung đưa (≤ 30 cm), tắt → LBS.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_kieu::kieu::{TenVrm, Vec3};

#[test]
fn gia_mac_dinh_tat_toc_dung_dua() {
    let goc = std::env::temp_dir().join(format!("xuong_toc_song_{}", std::process::id()));
    let u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    assert!(!u.toc_song.bat && !u.xem_de_dung().toc_dung_dua);
    let mut u = UngDungXuong::gia(0);
    assert!(!u.toc_song.bat);
    u.xu_ly(&[Lenh::Xem(LenhXem::TocDungDua(true))]);
    assert!(u.toc_song.bat && u.xem_de_dung().toc_dung_dua);
    // kho giả không cấp lưới thô → không dựng, không lỗi
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    assert!(!u.toc_song.san_sang());
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Một khung như `khung` (phần tóc): tiến giờ, chờ tính, LBS rồi vật lý. Trả (bản LBS, bản đã qua tóc sống).
fn mot_khung(u: &mut UngDungXuong) -> (Vec<Vec3>, Vec<Vec3>) {
    u.buoc_phat(1.0 / 60.0);
    assert!(u.cho_tinh_xong(Duration::from_secs(120)), "{:?}", u.nhat_ky.xem());
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let lbs = moi[&TangId::Toc].luoi[0].vi_tri.clone();
    u.buoc_toc_song(&mut moi);
    (lbs, moi[&TangId::Toc].luoi[0].vi_tri.clone())
}

#[test]
#[ignore = "cần Antonia + tóc thật"]
fn antonia_duoi_ngua_di_bo_dung_dua() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.toc_song.bat = true;
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("voluminous_long_ponytail_with_bones".into()) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(600)), "{:?}", u.nhat_ky.xem());
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let t0 = Instant::now();
    while !u.toc_song.san_sang() {
        assert!(t0.elapsed() < Duration::from_secs(120), "không dựng được TocSong; {:?}", u.nhat_ky.xem());
        mot_khung(&mut u);
        std::thread::sleep(Duration::from_millis(15));
    }
    println!("dựng TocSong (luồng riêng): {:.2} s", t0.elapsed().as_secs_f64());
    let nv = u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap();
    let head = nv.khung.dau(nv.khung.vrm_xuong(TenVrm::Head).unwrap());
    let nghi = u.kho[&TangId::Toc].luoi[0].vi_tri.clone();
    // gốc = 10 % đỉnh tóc gần đầu xương Head nhất ở dáng nghỉ
    let mut thu: Vec<usize> = (0..nghi.len()).collect();
    thu.sort_by(|&a, &b| (nghi[a] - head).length().total_cmp(&(nghi[b] - head).length()));
    let goc_toc = &thu[..nghi.len() / 10];
    let (mut lech_max, mut lech_goc, mut ms) = (0.0f32, 0.0f32, Vec::new());
    for _ in 0..60 {
        let (lbs, ra) = mot_khung(&mut u);
        ms.push(u.toc_song.ms as f64);
        assert!(ra.iter().all(|p| p.is_finite()), "đỉnh không hữu hạn");
        lech_max = lech_max.max(lech(&lbs, &ra));
        lech_goc = lech_goc.max(goc_toc.iter().map(|&i| (lbs[i] - ra[i]).length()).fold(0.0, f32::max));
        std::thread::sleep(Duration::from_millis(10));
    }
    ms.sort_by(f64::total_cmp);
    let (l, t) = (&u.kho[&TangId::Toc].luoi[0], Instant::now());
    xuong_kieu::kieu::phap_tuyen(&l.vi_tri, &l.tam, &mut Vec::new());
    println!("{} đỉnh tóc; riêng pháp tuyến {:.2} ms (debug)", l.vi_tri.len(), t.elapsed().as_secs_f64() * 1e3);
    println!("tóc sống: lệch so LBS-Head max {:.1} cm, gốc {:.2} cm; bước+pháp tuyến p50 {:.2} ms, p95 {:.2} ms (debug)", lech_max * 100.0, lech_goc * 100.0, phan_vi(&ms, 0.5), phan_vi(&ms, 0.95));
    assert!(lech_goc < 0.03, "gốc tóc rời đầu {lech_goc} m");
    assert!(lech_max > 0.005 && lech_max < 0.30, "lệch ngọn {lech_max} m");
    u.xu_ly(&[Lenh::Xem(LenhXem::TocDungDua(false))]);
    let (lbs, ra) = mot_khung(&mut u);
    assert_eq!(lbs, ra, "tắt → trùng LBS-Head");
    k.chay(&mut u);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
