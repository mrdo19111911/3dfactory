//! Áo đung đưa lúc app ĐỨNG YÊN (ung_dung_ao_song.rs): đặt lại chạy ở luồng nền; xong mà không còn bản Vai mới nào tới
//! (dừng rồi tua, hoặc xoay tay không clip) thì áo phải được vẽ lại MỘT lần bằng bản mô phỏng, rồi không làm gì nữa.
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

/// Khung có Dong mới (như sau khi tua): trả bản LBS của Vai. Rồi khung "trống" tới khi bản mô phỏng hiện ra.
/// Trả (LBS, bản hiện ra, số khung trống phải chờ); sau đó 30 khung trống nữa không được đưa thêm Vai nào.
fn tua_roi_dung_yen(u: &mut UngDungXuong) -> (Vec<Vec3>, Vec<Vec3>) {
    u.buoc_phat(1.0 / 60.0);
    assert!(u.cho_tinh_xong(Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
    u.tao_dang_toc_vai(&mut moi);
    let lbs = vai(&moi);
    u.buoc_ao_song(&mut moi);
    let t0 = Instant::now();
    let ra = loop {
        let mut trong = BTreeMap::new();
        u.buoc_ao_song(&mut trong);
        if trong.contains_key(&TangId::Vai) {
            break vai(&trong);
        }
        assert!(t0.elapsed() < Duration::from_secs(20), "áo đứng mãi ở bản bám da");
        std::thread::sleep(Duration::from_millis(16));
    };
    for _ in 0..30 {
        let mut trong = BTreeMap::new();
        u.buoc_ao_song(&mut trong);
        assert!(!trong.contains_key(&TangId::Vai), "đứng yên mà áo vẫn bị tính/vẽ liên tục");
    }
    (lbs, ra)
}

#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn ao_dung_yen_ve_lai_mot_lan() {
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
