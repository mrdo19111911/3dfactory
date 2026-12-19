//! KIỂM ĐỘC LẬP GD-2.3 (đo trễ thanh trượt → hình, `tre.rs`), CHỈ phần tầng giả. Phần "người thật" (p95 trên 100 lần kéo:
//! núm mặt ≤ 33 ms, tóc ≤ 100 ms, thanh thân ≤ 50 ms + khung xương ≤ 3,5 s) CHƯA kiểm — chờ tầng thật (GD-7.1/7.3/7.4).
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::tre::{DoTre, SO_CHO, SO_MAU};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const KHUNG: Duration = Duration::from_nanos(16_666_667);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn phan_vi_nearest_rank_va_cac_ca_bien() {
    let t0 = Instant::now();
    let mut d = DoTre::moi();
    for g in 1..=100u64 {
        d.bat_dau(g, t0);
        d.hien(g, t0 + ms(g));
    }
    // mẫu 1..100 ms: nearest-rank → p50 = 50, p95 = 95, p99 = 99, p100 = 100
    assert_eq!((d.p50_ms(), d.p95_ms(), d.p99_ms(), d.phan_vi_ms(1.0), d.phan_vi_ms(0.0)), (Some(50.0), Some(95.0), Some(99.0), Some(100.0), Some(1.0)));
    for q in [f32::NAN, -5.0, 7.0, f32::INFINITY] {
        let v = d.phan_vi_ms(q);
        assert!(v.is_some_and(|x| (1.0..=100.0).contains(&x)), "q = {q}: {v:?}");
    }
    assert_eq!(DoTre::moi().p50_ms(), None);
    // thế hệ không tăng → bỏ; hiện thế hệ chưa bắt đầu → không mẫu; đồng hồ đi lùi → 0 (không âm/NaN)
    let mut d = DoTre::moi();
    d.bat_dau(5, t0 + ms(10));
    d.bat_dau(5, t0);
    d.bat_dau(3, t0);
    assert_eq!(d.so_cho(), 1);
    d.hien(2, t0 + ms(50));
    assert_eq!(d.so_mau(), 0);
    d.hien(5, t0);
    assert_eq!((d.so_mau(), d.p50_ms()), (1, Some(0.0)), "đồng hồ lùi phải thành 0 ms");
    // bộ đệm lệnh chờ đầy: bỏ cái cũ, không panic, không phình
    let mut d = DoTre::moi();
    let suc = d.suc_chua();
    for g in 1..=(SO_CHO as u64 * 3) {
        d.bat_dau(g, t0);
    }
    assert_eq!(d.so_cho(), SO_CHO);
    d.hien(u64::MAX, t0 + ms(7));
    assert_eq!((d.so_mau(), d.so_cho(), d.suc_chua()), (SO_CHO, 0, suc));
    // vòng mẫu: sau SO_MAU + 500 mẫu chỉ giữ SO_MAU mẫu MỚI nhất (mẫu g = g ms)
    let mut d = DoTre::moi();
    for g in 1..=(SO_MAU as u64 + 500) {
        d.bat_dau(g, t0);
        d.hien(g, t0 + ms(g));
    }
    assert_eq!((d.so_mau(), d.tong_mau()), (SO_MAU, SO_MAU as u64 + 500));
    assert_eq!(d.phan_vi_ms(0.0), Some(501.0), "mẫu cũ nhất còn giữ phải là mẫu thứ 501");
    // log: một dòng nối thêm, số trùng API, tạo thư mục thiếu
    let p = std::env::temp_dir().join(format!("kiem_gd_2_3_{}", std::process::id())).join("thu_muc_con").join("tre.log");
    d.ghi_log(&p).unwrap();
    d.ghi_log(&p).unwrap();
    let nd = std::fs::read_to_string(&p).unwrap();
    assert_eq!(nd.lines().count(), 2);
    assert!(nd.contains(&format!("p95 {:.2} ms", d.p95_ms().unwrap())) && nd.contains(&format!("{} mau", SO_MAU)));
    let _ = std::fs::remove_file(&p);
}

fn dat(tang: TangId, ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang, ten: ten.into(), cu: None, moi: Some(v) }
}

/// Phát một lệnh, chạy khung đều 60 Hz tới khi có mẫu trễ. Trả (trễ do app đo ms, trễ do đồng hồ ngoài ms).
fn do_mot_lan(u: &mut UngDungXuong, lenh: Lenh, k: u32) -> (f32, f32) {
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    u.tre = DoTre::moi();
    let t0 = Instant::now();
    u.xu_ly(&[lenh]);
    for i in 0..1200u32 {
        if let Some(con) = (t0 + KHUNG * i).checked_duration_since(Instant::now()) {
            std::thread::sleep(con);
        }
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), (k * 1000 + i) as f64 / 60.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut bv);
        if u.tre.tong_mau() > 0 && u.tre.so_cho() == 0 {
            return (u.tre.p50_ms().unwrap(), t0.elapsed().as_secs_f32() * 1e3);
        }
    }
    panic!("không có mẫu trễ sau 1200 khung (20 s)");
}

#[test]
fn tre_do_trong_app_khop_dong_ho_ngoai_va_kenh_ngan_hon_chuoi_dai() {
    let mut u = UngDungXuong::gia(15);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let mut lech_toi_da = 0.0f32;
    let (mut than, mut mat, mut toc) = (vec![], vec![], vec![]);
    for k in 0..6u32 {
        let v = 0.1 + k as f32 * 0.05;
        for (ten, lenh, dich) in [
            ("thân", dat(TangId::Than, "Chiều cao", v), &mut than),
            ("mặt", dat(TangId::Mat, "jawOpen", v), &mut mat),
            ("tóc", Lenh::ChonToc { cu: None, moi: Some(format!("toc{k}")) }, &mut toc),
        ] {
            let (tre, ngoai) = do_mot_lan(&mut u, lenh, k);
            println!("[GD-2.3] lần {k} {ten}: app đo {tre:.1} ms, đồng hồ ngoài {ngoai:.1} ms");
            lech_toi_da = lech_toi_da.max((ngoai - tre).abs());
            assert!(tre <= ngoai + 1.0, "app báo trễ ({tre}) lớn hơn thời gian thật ({ngoai})");
            dich.push(tre);
        }
    }
    println!("[GD-2.3] lệch lớn nhất giữa app đo và đồng hồ ngoài: {lech_toi_da:.1} ms");
    assert!(lech_toi_da <= 20.0, "đo sai: lệch {lech_toi_da:.1} ms (> 1 khung + dung sai)");
    let tb = |v: &Vec<f32>| v.iter().sum::<f32>() / v.len() as f32;
    println!("[GD-2.3] trung bình: thân {:.1} ms, mặt {:.1} ms, tóc {:.1} ms (tầng giả ngủ 15 ms mỗi tầng)", tb(&than), tb(&mat), tb(&toc));
    assert!(tb(&mat) < tb(&than) && tb(&toc) < tb(&than), "đổi mặt/tóc chỉ chạy chuỗi tầng ngắn hơn thanh thân (GD-2.1)");
    assert!(tb(&than) >= 15.0 * 3.0, "thanh thân đi qua nhiều tầng nên trễ ≥ 45 ms với tầng ngủ 15 ms");
}

#[test]
fn keo_lien_tuc_khong_don_mau_vo_han_va_khong_doi_cho() {
    let mut u = UngDungXuong::gia(5);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let (ctx, mut bv) = (ctx_moi(), BoVeGia::default());
    let suc = u.tre.suc_chua();
    u.xu_ly(&[Lenh::BatDauKeo]);
    let t0 = Instant::now();
    // 1500 khung "không ngủ" (nhanh hơn thời gian thật): hàng chờ bị chặn, bộ nhớ không phình, thế hệ cuối vẫn hiện
    for k in 0..1500u32 {
        u.xu_ly(&[dat(TangId::Than, "Chiều cao", 0.1 + (k % 50) as f32 * 0.01)]);
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), k as f64 / 60.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut bv);
        assert!(u.tre.so_cho() <= SO_CHO);
        if k % 4 == 0 {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    let han = Instant::now() + Duration::from_secs(20); // chờ theo thời gian thật (máy có thể đang tải)
    while Instant::now() < han {
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), 99.0), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut bv);
        if !u.dang_tinh() && u.tre.so_cho() == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    println!("[GD-2.3] 1500 lệnh trong {:.2}s: tổng mẫu {}, còn chờ {}, sức chứa {:?}→{:?}", t0.elapsed().as_secs_f32(), u.tre.tong_mau(), u.tre.so_cho(), suc, u.tre.suc_chua());
    assert_eq!(u.tre.suc_chua(), suc, "bộ đệm đo trễ phình");
    assert_eq!(u.tre.so_cho(), 0, "còn lệnh treo (không bao giờ hiện) sau khi thả");
    assert!(u.tre.p99_ms().unwrap().is_finite());
}
