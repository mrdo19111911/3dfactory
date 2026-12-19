//! Test luồng riêng của tóc/áo trong `tho.rs`.
use super::*;
use crate::gia::tang_gia_cho;
use std::time::Duration;

/// Áo tính 400 ms: kéo thân 5 lượt vẫn nhận đủ 5 kết quả thân, áo chỉ ra MỘT lần, đúng thế hệ cuối.
#[test]
fn than_khong_cho_ao() {
    let (than, vai) = (tang_gia_cho(TangId::Than, 0), tang_gia_cho(TangId::Vai, 400));
    let mut tho = Tho::moi(vec![Box::new(than), Box::new(vai.clone())]);
    let (dau, mut ra) = (Instant::now(), Vec::new());
    for _ in 0..5 {
        let g = tho.gui(DuAn::default(), vec![TangId::Than, TangId::Vai]);
        while ra.last() != Some(&(TangId::Than, g)) {
            assert!(dau.elapsed() < Duration::from_secs(5), "thân phải về dù áo đang tính: {ra:?}");
            ra.extend(tho.nhan().iter().map(|k| (k.tang.unwrap(), k.the_he)));
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    assert!(ra.iter().all(|x| x.0 == TangId::Than), "áo về trước khi kéo xong: {ra:?}");
    while ra.last() != Some(&(TangId::Vai, 5)) {
        assert!(dau.elapsed() < Duration::from_secs(10), "áo của thế hệ cuối phải về: {ra:?}");
        ra.extend(tho.nhan().iter().map(|k| (k.tang.unwrap(), k.the_he)));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(ra.len(), 6);
    assert!(vai.so_lan() <= 2, "áo tính {} lần", vai.so_lan());
}

/// Áo tính 40 ms, kéo 12 lượt × 15 ms: `lay_giua` cho vài kết quả giữa chừng, thế hệ luôn tăng, lưới khớp dự án đi kèm; `nhan` chỉ
/// trả áo của lượt cuối, và sau đó không còn kết quả giữa chừng nào.
#[test]
fn giua_chung_tang_dan_roi_toi_luot_cuoi() {
    let du_an = |g: u64| DuAn { than: [("x".to_string(), g as f32)].into(), ..Default::default() };
    let cao = |k: &KetQuaTang| k.luoi[0].vi_tri.iter().fold(0.0f32, |a, p| a.max(p.y));
    let mut tho = Tho::moi(vec![Box::new(tang_gia_cho(TangId::Vai, 40))]);
    let (dau, mut giua, mut cuoi) = (Instant::now(), Vec::new(), Vec::new());
    while cuoi.is_empty() {
        assert!(dau.elapsed() < Duration::from_secs(10), "lượt cuối phải về: {giua:?}");
        if tho.the_he() < 12 {
            tho.gui(du_an(tho.the_he() + 1), vec![TangId::Vai]);
        }
        std::thread::sleep(Duration::from_millis(15));
        cuoi = tho.nhan();
        assert!(cuoi.iter().all(|k| k.the_he == tho.the_he()), "nhan chỉ trả lượt mới nhất");
        for (kq, da) in tho.lay_giua().into_values() {
            assert!(kq.the_he < tho.the_he());
            assert_eq!((da.as_ref(), cao(&kq)), (&du_an(kq.the_he), 1.0 + 0.1 * kq.the_he as f32), "dự án đi kèm = dự án đã dùng");
            giua.push(kq.the_he);
        }
    }
    assert!(giua.len() >= 2 && giua.is_sorted_by(|a, b| a < b), "giữa chừng phải có và tăng dần: {giua:?}");
    assert!(cuoi[0].the_he > *giua.last().unwrap());
    if cuoi[0].the_he == 12 {
        std::thread::sleep(Duration::from_millis(60));
        assert!(tho.nhan().is_empty() && tho.lay_giua().is_empty(), "sau lượt cuối không còn gì");
    }
}
