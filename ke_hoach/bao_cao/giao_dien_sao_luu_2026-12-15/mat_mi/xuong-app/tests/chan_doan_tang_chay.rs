//! CHẨN ĐOÁN (không phải kiểm): lúc mẫu trễ đầu tiên chốt, mỗi tầng giả đã chạy bao nhiêu lần, và tổng sau khi yên.
//! Chạy: cargo test --offline --release -p xuong-app --test chan_doan_tang_chay -- --ignored --nocapture
use std::time::{Duration, Instant};
use xuong_app::gia::{bo_tang_gia, TangGia};
use xuong_app::kieu::*;
use xuong_app::tre::DoTre;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const KHUNG: Duration = Duration::from_nanos(16_666_667);

fn dem(g: &[TangGia]) -> Vec<usize> {
    g.iter().map(|t| t.so_lan()).collect()
}

fn mot_lan(u: &mut UngDungXuong, g: &[TangGia], ten: &str, lenh: Lenh, k: u32) {
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    u.tre = DoTre::moi();
    let truoc = dem(g);
    let t0 = Instant::now();
    u.xu_ly(&[lenh]);
    for i in 0..1200u32 {
        if let Some(con) = (t0 + KHUNG * i).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), (k * 1000 + i) as f64 / 60.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut bv);
        if u.tre.tong_mau() > 0 && u.tre.so_cho() == 0 {
            break;
        }
    }
    let (ms, luc) = (u.tre.p50_ms().unwrap_or(f32::NAN), dem(g));
    u.cho_tinh_xong(Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(300));
    let sau = dem(g);
    let hieu = |a: &[usize], b: &[usize]| -> Vec<String> {
        TangId::TAT_CA.iter().zip(a.iter().zip(b)).map(|(t, (x, y))| format!("{t:?}={}", x - y)).collect()
    };
    println!("{ten}: trễ {ms:.1} ms | lúc hiện: {:?} | sau khi yên: {:?}", hieu(&luc, &truoc), hieu(&sau, &truoc));
}

#[test]
#[ignore]
fn chan_doan_tang_chay() {
    for ms in [15u64, 40] {
        let g = bo_tang_gia(ms);
        let may = g.iter().cloned().map(|t| Box::new(t) as Box<dyn MayTang>).collect();
        let mut u = UngDungXuong::moi_voi_may(may, None);
        u.xem = xuong_bang::gia::bo_cuc();
        assert!(u.cho_tinh_xong(Duration::from_secs(10)));
        println!("--- tầng giả ngủ {ms} ms ---");
        for k in 0..3u32 {
            let v = 0.1 + k as f32 * 0.05;
            mot_lan(&mut u, &g, "thân", Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(v) }, k);
            mot_lan(&mut u, &g, "mặt", Lenh::DatThanh { tang: TangId::Mat, ten: "jawOpen".into(), cu: None, moi: Some(v) }, k);
            mot_lan(&mut u, &g, "tóc", Lenh::ChonToc { cu: None, moi: Some(format!("toc{k}")) }, k);
        }
    }
}
