//! Đo trễ kéo thanh Chiều cao trên Antonia thật (đồ lót mặc sẵn), tóc tắt rồi tóc bật. Không cửa sổ, bộ vẽ giả.
//! `#[ignore]`: cần Antonia thật. Chỉ in số đo, không chấm.
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tre::DoTre;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const KHUNG: Duration = Duration::from_nanos(16_666_667);

fn keo(u: &mut UngDungXuong, ten: &str, khung: u32) {
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    let mut chay = |u: &mut UngDungXuong, lenh: &[Lenh], giay: f64| {
        let t = Instant::now();
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), giay), |c| u.giao_dien(c)).drop_without_applying_deltas();
        u.xu_ly(lenh);
        let _ = u.khung(1.0 / 60.0, &mut bv);
        t.elapsed().as_secs_f64() * 1e3
    };
    u.tre = DoTre::moi();
    u.xu_ly(&[Lenh::BatDauKeo]);
    let (dau, mut ui) = (Instant::now(), Vec::new());
    for k in 0..khung {
        if let Some(con) = (dau + KHUNG * k).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        let v = 0.4 + 0.2 * ((k as f32) / khung as f32);
        ui.push(chay(u, &[Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(v) }], k as f64 / 60.0));
    }
    let trong = u.tre.tong_mau();
    u.xu_ly(&[Lenh::KetThucKeo]);
    let t_tha = Instant::now();
    let mut k = khung;
    while u.tre.so_cho() > 0 && t_tha.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(16));
        chay(u, &[], k as f64 / 60.0);
        k += 1;
    }
    ui.sort_by(f64::total_cmp);
    println!("[THAT {ten}] {khung} khung kéo: {trong} mẫu trong lúc kéo, tổng {}; trễ p50 {:.0} p95 {:.0} p99 {:.0} max {:.0} ms; sau thả còn {:.0} ms mới hiện hết; khung UI p99 {:.2} ms",
        u.tre.tong_mau(), u.tre.p50_ms().unwrap_or(0.0), u.tre.p95_ms().unwrap_or(0.0), u.tre.p99_ms().unwrap_or(0.0), u.tre.phan_vi_ms(1.0).unwrap_or(0.0),
        t_tha.elapsed().as_secs_f64() * 1e3, ui[(ui.len() * 99 / 100).min(ui.len() - 1)]);
}

#[test]
#[ignore = "cần Antonia thật"]
fn keo_chieu_cao_do_lot_toc_tat_va_bat() {
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    let t = Instant::now();
    while !xuong_app::ghep::mat_nguon::co_mat_moi() && t.elapsed() < Duration::from_secs(300) {
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("[THAT] đồ lót: {:?}", u.du_an.do_lot.mac);
    for lan in 0..3 {
        keo(&mut u, &format!("toc_tat lan{lan}"), 90);
    }
    let toc = u.xem.chon_toc.kieu[0].id.clone();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(toc) }]);
    assert!(u.cho_tinh_xong(Duration::from_secs(900)), "{:?}", u.nhat_ky.xem());
    for lan in 0..3 {
        keo(&mut u, &format!("toc_bat lan{lan}"), 90);
    }
}
