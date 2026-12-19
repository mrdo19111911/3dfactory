//! Đo giờ tóc sống theo ĐÚNG đường app mỗi khung (`Khung::chay` = giao diện + `UngDungXuong::khung` với bộ vẽ giả):
//! Antonia + tóc đuôi ngựa dài, phát Đi bộ, nhịp ~20 ms/khung như app thật, ≥ 300 khung sau khi tóc sống dựng xong.
//! In trung vị (ms/khung) từng pha: dựng bản LBS (`tao_dang_toc_vai`, đo riêng trên bản sao `moi`), LBS thân, lò xo,
//! gắn da, đẩy khỏi thân, pháp tuyến, cả bước tóc; số bước con. Chạy với `XUONG_DO_KHUNG=1` thì `do_khung` in thêm
//! trung bình mỗi 2 s của tao_dang / toc_song / ao_song / canh_len (stderr).
//! `cargo test --offline -p xuong-app --profile thu --test toc_do_gio_khung -- --ignored --nocapture`
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_theo::tao_dang;

const SO_KHUNG: usize = 300;
const NHIP: Duration = Duration::from_millis(20);

#[test]
#[ignore = "đo giờ, cần Antonia + tóc thật"]
fn do_gio_toc_song_di_bo() {
    let goc = xuong_app::ghep::goc_du_an();
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    if !tep.exists() {
        println!("BỎ QUA: không có thân Antonia {}", tep.display());
        return;
    }
    let mut u = UngDungXuong::moi_ghep(xuong_app::ghep::nguon_tu_tep(&tep).expect("nạp Antonia"), None);
    u.toc_song.bat = true;
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("voluminous_long_ponytail_with_bones".into()) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(600)), "{:?}", u.nhat_ky.xem());
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("di_bo".into()) }, Lenh::Phat(true)]);
    let t0 = Instant::now();
    while !u.toc_song.san_sang() {
        assert!(t0.elapsed() < Duration::from_secs(120), "không dựng được TocSong; {:?}", u.nhat_ky.xem());
        k.chay(&mut u);
        std::thread::sleep(NHIP);
    }
    let mut cot: [Vec<f64>; 11] = Default::default();
    for _ in 0..SO_KHUNG {
        let t = Instant::now();
        // Dựng bản LBS riêng (bản sao `moi` như khung thật nhận Dong mới), chỉ để đo; khung thật làm lại y hệt.
        let mut moi = BTreeMap::from([(TangId::Dong, u.kho[&TangId::Dong].clone())]);
        let t1 = Instant::now();
        u.tao_dang_toc_vai(&mut moi);
        cot[0].push(t1.elapsed().as_secs_f64() * 1e3);
        // Riêng phần tóc của bản LBS (phần mà tóc sống ghi đè ngay sau đó).
        let mtd = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap_or_default();
        let t1 = Instant::now();
        std::hint::black_box(tao_dang(&u.kho[&TangId::Toc], &mtd, 0));
        cot[10].push(t1.elapsed().as_secs_f64() * 1e3);
        k.chay(&mut u);
        let p = u.toc_song.pha;
        for (c, v) in cot[1..].iter_mut().zip([p.lbs_than, p.lo_xo, p.gan_da, p.day, p.phap, u.toc_song.ms, p.so_buoc as f32, p.so_xet as f32]) {
            c.push(v as f64);
        }
        cot[9].push(*k.ms.last().unwrap_or(&0.0));
        std::thread::sleep(NHIP.saturating_sub(t.elapsed()));
    }
    let ten = ["tao_dang (LBS tóc+áo)", "LBS thân", "lò xo", "gắn da", "đẩy", "pháp tuyến", "tóc cả bước", "số bước con", "số lượt đo đỉnh", "cả khung (UI+khung)", "  trong đó LBS riêng tóc"];
    println!("{SO_KHUNG} khung, nhịp {} ms; ms/khung trung vị (p95):", NHIP.as_millis());
    for (t, c) in ten.iter().zip(&cot) {
        let mut s = c.clone();
        s.sort_by(f64::total_cmp);
        let tb = s.iter().sum::<f64>() / s.len().max(1) as f64;
        println!("  {t:24} {:7.3} ({:7.3}) tb {:7.3}", phan_vi(&s, 0.5), phan_vi(&s, 0.95), tb);
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
