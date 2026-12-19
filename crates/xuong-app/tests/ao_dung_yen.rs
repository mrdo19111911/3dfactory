//! Áo đung đưa lúc app ĐỨNG YÊN (ung_dung_ao_song.rs): đặt lại chạy ở luồng nền; xong mà không còn bản Vai mới nào tới
//! (dừng rồi tua, hoặc xoay tay không clip) thì vải vẫn phải rơi tiếp từng khung tới khi lắng (≤ 2 s), rồi không làm gì nữa.
//! `#[ignore]`: Antonia thật + bộ công sở, vài chục giây.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::Vec3;

fn vai(m: &BTreeMap<TangId, KetQuaTang>) -> Vec<Vec3> {
    m[&TangId::Vai].luoi.iter().flat_map(|l| l.vi_tri.iter().copied()).collect()
}

/// Khung có Dong mới (như sau khi tua): bản LBS của Vai. Rồi khung "trống" tới khi bản mô phỏng hiện ra và lắng (khung
/// trống không đưa thêm Vai nữa). Trả (LBS, bản lắng); sau đó 30 khung trống nữa cũng không được đưa thêm Vai nào.
fn tua_roi_dung_yen(u: &mut UngDungXuong) -> (Vec<Vec3>, Vec<Vec3>) {
    u.buoc_phat(1.0 / 60.0);
    assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let lbs = vai(&moi);
    u.buoc_ao_song(&mut moi);
    (lbs, cho_lang(u))
}

/// Khung trống tới khi áo hiện ra rồi lắng: trả bản cuối.
fn cho_lang(u: &mut UngDungXuong) -> Vec<Vec3> {
    let (t0, mut ra, mut so) = (Instant::now(), Vec::new(), 0);
    loop {
        let mut trong = BTreeMap::new();
        u.ao_song.gio_cho += 1.0 / 60.0; // như `khung`
        u.buoc_ao_song(&mut trong);
        if trong.contains_key(&TangId::Vai) {
            let moi = vai(&trong);
            let doi = if so == 0 { 0.0 } else { lech(&ra, &moi) };
            assert!(so < 9 || doi < 0.2, "áo giật {doi} m trong một khung (khung {so})");
            (ra, so) = (moi, so + 1);
        } else if so > 0 {
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(20), "áo đứng mãi ở bản bám da / không lắng");
        std::thread::sleep(Duration::from_millis(16));
    }
    println!("hiện ra rồi lắng sau {so} khung, {:.2} s kể cả đặt lại", t0.elapsed().as_secs_f32());
    assert!(so <= 125, "quá 2 s chưa lắng");
    for _ in 0..30 {
        let mut trong = BTreeMap::new();
        u.buoc_ao_song(&mut trong);
        assert!(!trong.contains_key(&TangId::Vai), "lắng rồi mà áo vẫn bị tính/vẽ liên tục");
    }
    ra
}

#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn ao_dung_yen_roi_toi_khi_lang() {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::MacDo { id: "bo_cong_so".into(), mac: true }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    k.chay(&mut u);
    let t0 = Instant::now();
    while !u.ao_song.san_sang() {
        assert!(t0.elapsed() < Duration::from_secs(300), "không dựng được áo; {:?}", u.nhat_ky.xem());
        k.chay(&mut u);
        std::thread::sleep(Duration::from_millis(50));
    }
    // 1) động tác Ngồi, dừng, tua tới lúc ngồi thấp
    u.xu_ly(&[Lenh::Xem(LenhXem::AoDungDua(true)), Lenh::ChonClip { cu: None, moi: Some("ngoi".into()) }, Lenh::DatGiay(2.0)]);
    let (lbs, ra) = tua_roi_dung_yen(&mut u);
    let l = lech(&lbs, &ra);
    println!("ngồi, tua: lệch mô phỏng so LBS max {:.1} cm", l * 100.0);
    assert!(ra.iter().all(|p| p.is_finite()) && l > 0.01, "áo vẫn là bản bám da ({l} m)");
    // Tắt rồi bật lại ô hai lần: cùng một kết quả.
    for _ in 0..2 {
        for bat in [false, true] {
            u.xu_ly(&[Lenh::Xem(LenhXem::AoDungDua(bat))]);
            assert!(u.cho_tinh_xong(Duration::from_secs(300)));
            let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
            u.tao_dang_toc_vai(&mut moi);
            u.buoc_ao_song(&mut moi);
        }
        let l = lech(&ra, &cho_lang(&mut u));
        println!("tắt-bật: lệch lần trước max {:.2} cm", l * 100.0);
        assert!(l < 0.01, "tắt-bật ra kết quả khác ({l} m)");
    }
    // 2) không clip, xoay đùi bằng tay
    u.xu_ly(&[Lenh::ChonClip { cu: Some("ngoi".into()), moi: None }]);
    let q = xuong_app::kieu::Quat::from_rotation_x(1.2);
    u.xu_ly(&[Lenh::XoayXuong { xuong: "thigh.L".into(), cu: None, moi: Some(q) }, Lenh::XoayXuong { xuong: "thigh.R".into(), cu: None, moi: Some(q) }]);
    let (lbs, ra) = tua_roi_dung_yen(&mut u);
    let l = lech(&lbs, &ra);
    println!("xoay tay đùi: lệch mô phỏng so LBS max {:.1} cm", l * 100.0);
    assert!(ra.iter().all(|p| p.is_finite()) && l > 0.01, "áo vẫn là bản bám da ({l} m)");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
