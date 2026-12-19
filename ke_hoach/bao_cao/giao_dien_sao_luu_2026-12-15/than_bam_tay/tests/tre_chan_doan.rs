//! Chẩn đoán tạm: in trễ từng mẫu theo khung (không phải bài chấm).
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tre::DoTre;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const KHUNG: Duration = Duration::from_nanos(16_666_667);
fn dat(v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(v) }
}

#[test]
fn chan_doan() {
    let mut u = UngDungXuong::gia(3);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    let mut chay = |u: &mut UngDungXuong, lenh: &[Lenh], giay: f64| {
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), giay), |c| u.giao_dien(c)).drop_without_applying_deltas();
        u.xu_ly(lenh);
        let _ = u.khung(1.0 / 60.0, &mut bv);
    };
    chay(&mut u, &[], 0.0);
    u.xu_ly(&[dat(0.01)]);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    chay(&mut u, &[], 0.0);
    u.tre = DoTre::moi();
    u.xu_ly(&[Lenh::BatDauKeo]);
    let dau = Instant::now();
    let (mut tong, mut max) = (0u64, 0f32);
    for k in 0..290u32 {
        if let Some(con) = (dau + KHUNG * k).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        if k == 200 {
            u.xu_ly(&[Lenh::KetThucKeo]);
        }
        let l = if k < 200 { vec![dat(0.02 + k as f32 * 0.005)] } else { vec![] };
        chay(&mut u, &l, k as f64 / 60.0);
        if k < 40 { println!("[CD] k{k} the_he {} hien G{:?} T{:?} V{:?} mau {}", u.do_thi.the_he(), u.canh.the_he_tang(TangId::GanDa), u.canh.the_he_tang(TangId::Toc), u.canh.the_he_tang(TangId::Vai), u.tre.tong_mau()); }
        let (t, m) = (u.tre.tong_mau(), u.tre.phan_vi_ms(1.0).unwrap_or(0.0));
        if m > 60.0 && m > max || t > tong && k < 8 || k > 195 && t > tong {
            println!("[CD] khung {k}: tổng mẫu {t} (+{}), max {m:.1} ms, chờ {}", t - tong, u.tre.so_cho());
        }
        max = max.max(m);
        tong = t;
    }
    println!("[CD] p50 {:?} p90 {:?} p99 {:?} max {:?}", u.tre.p50_ms(), u.tre.phan_vi_ms(0.9), u.tre.p99_ms(), u.tre.phan_vi_ms(1.0));
}
