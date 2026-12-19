//! GD-2.3 đo trễ lệnh → hình (`tre.rs`) + "rảnh mới gửi" của app, không cửa sổ.
//! Ngưỡng thời gian CHẤM ở bản release: `cargo test --release -p xuong-app --offline --test tre`
//! (bản debug chỉ in số đo).
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tre::{DoTre, SO_MAU};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const KHUNG: Duration = Duration::from_nanos(16_666_667);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn bo_dem_vong_co_dinh_phan_vi_dung() {
    let mut d = DoTre::moi();
    let suc = d.suc_chua();
    let t0 = Instant::now();
    for g in 1..=3000u64 {
        d.bat_dau(g, t0);
        d.hien(g, t0 + ms(g));
    }
    assert_eq!((d.so_mau(), d.tong_mau(), d.so_cho()), (SO_MAU, 3000, 0));
    assert_eq!(d.suc_chua(), suc, "bộ đệm không được lớn thêm");
    // giữ 1024 mẫu cuối: 1977..=3000 ms
    assert_eq!(d.p50_ms(), Some(2488.0));
    assert_eq!(d.p99_ms(), Some(2990.0));
    assert_eq!(d.phan_vi_ms(1.0), Some(3000.0));
    assert_eq!(DoTre::moi().p95_ms(), None);
}

#[test]
fn kenh_chi_chot_khi_moi_kenh_da_hien() {
    let mut d = DoTre::moi();
    let t0 = Instant::now();
    d.gui_kenh(1, [7, 4], t0); // gửi thế hệ 1, chờ GanDa + Toc
    d.bat_dau(2, t0 + ms(1)); // thế hệ 2 chưa gửi (thợ bận)
    d.kenh_hien(7, 1);
    d.chot(t0 + ms(5));
    assert_eq!(d.so_mau(), 0, "Toc chưa hiện");
    d.kenh_hien(4, 1);
    d.gui_kenh(2, [7], t0 + ms(12));
    d.chot(t0 + ms(13));
    assert_eq!((d.so_mau(), d.p50_ms()), (1, Some(13.0)), "chỉ thế hệ 1");
    d.kenh_hien(7, 2);
    d.chot(t0 + ms(20));
    assert_eq!((d.so_mau(), d.phan_vi_ms(1.0)), (2, Some(19.0)));
    let p = std::env::temp_dir().join(format!("xuong_app_tre_{}.log", std::process::id()));
    d.ghi_log(&p).unwrap();
    assert!(std::fs::read_to_string(&p).unwrap().contains("p99"));
}

fn dat(v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: "Chiều cao".into(), cu: None, moi: Some(v) }
}

fn pv(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64 * q).ceil() as usize).clamp(1, v.len()) - 1]
}

#[test]
fn keo_thanh_200_khung_tang_gia_3ms() {
    let mut u = UngDungXuong::gia(3);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    let mut chay = |u: &mut UngDungXuong, lenh: &[Lenh], giay: f64| {
        let t = Instant::now();
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), giay), |c| u.giao_dien(c)).drop_without_applying_deltas();
        u.xu_ly(lenh);
        let _ = u.khung(1.0 / 60.0, &mut bv);
        t.elapsed().as_secs_f64() * 1e3
    };
    chay(&mut u, &[], 0.0); // khung đầu dựng phông egui
    // thời gian chuỗi tầng (9 tầng × 3 ms) khi rảnh
    let t = Instant::now();
    u.xu_ly(&[dat(0.01)]);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let chuoi = t.elapsed().as_secs_f64() * 1e3;
    chay(&mut u, &[], 0.0);
    u.tre = DoTre::moi();
    u.xu_ly(&[Lenh::BatDauKeo]);
    let dau = Instant::now();
    let mut ui = Vec::new();
    for k in 0..200u32 {
        if let Some(con) = (dau + KHUNG * k).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        ui.push(chay(&mut u, &[dat(0.02 + k as f32 * 0.005)], k as f64 / 60.0));
    }
    let trong_keo = u.tre.tong_mau();
    u.xu_ly(&[Lenh::KetThucKeo]);
    for k in 200..290u32 {
        if let Some(con) = (dau + KHUNG * k).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        chay(&mut u, &[], k as f64 / 60.0);
    }
    let (p50, p99) = (u.tre.p50_ms().unwrap(), u.tre.p99_ms().unwrap());
    let nguong = 2.0 * KHUNG.as_secs_f64() * 1e3 + chuoi;
    let (ui50, ui99, ui_max) = (pv(&mut ui, 0.5), pv(&mut ui, 0.99), pv(&mut ui, 1.0));
    let ban = if cfg!(debug_assertions) { "debug" } else { "release" };
    println!("[GD-2.3 {ban}] chuỗi 9 tầng giả {chuoi:.1} ms; 200 khung kéo: {} mẫu trong lúc kéo, tổng {}, còn chờ {}", trong_keo, u.tre.tong_mau(), u.tre.so_cho());
    println!("[GD-2.3 {ban}] trễ p50 {p50:.1} ms, p99 {p99:.1} ms (ngưỡng 2 khung + chuỗi = {nguong:.1} ms)");
    println!("[GD-2.3 {ban}] khung UI (giao_dien + xu_ly + khung) p50 {ui50:.2} p99 {ui99:.2} max {ui_max:.2} ms");
    assert_eq!(u.tre.so_cho(), 0, "sau khi thả mọi lệnh phải đã hiện");
    assert!(u.tre.tong_mau() >= 200, "mỗi khung một thế hệ → ≥ 200 mẫu");
    assert!(trong_keo >= 150, "trong lúc kéo hình phải đổi đều (không đói tầng cuối): {trong_keo} mẫu");
    if !cfg!(debug_assertions) {
        assert!(p99 as f64 <= nguong, "trễ p99 {p99:.1} ms > {nguong:.1} ms");
        assert!(ui99 <= 20.0, "khung UI p99 {ui99:.2} ms > 20 ms (ngưỡng GD-2.2)");
    }
}
