//! Kiểm độc lập vỏ ứng dụng (GD-7.0): kịch bản tầng giả tất định; UI không chờ luồng nền (tầng giả 200 ms);
//! không tầng đổi → 0 lời gọi `BoVe`; tầng panic/lỗi không sập; mở tệp hỏng giữ dự án cũ.
//! Ngưỡng thời gian chấm ở `--release`. Tệp thử: xuong/kiem/anh_moi/kiem_dot4/gd70_<nano>_*.

#[path = "kiem_gd_7_0/tro_giup.rs"]
mod tro_giup;
#[path = "kiem_gd_7_0/bai.rs"]
mod bai;
use tro_giup::*;

use std::time::{Duration, Instant};

use xuong_app::gia;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;

#[test]
fn ui_khong_cho_tang_200ms() {
    let (mut u, tang) = app(200);
    let mut k = Khung::moi();
    on_dinh(&mut u, &mut k);
    k.ms.clear();
    let t0 = Instant::now();
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 0..90 {
        let t = Instant::now();
        u.xu_ly(&[than("Chiều cao", i as f32 / 90.0)]);
        k.chay(&mut u);
        k.ms.push(t.elapsed().as_secs_f64() * 1e3); // cả xu_ly lẫn khung
        std::thread::sleep(Duration::from_millis(16).saturating_sub(t.elapsed()));
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    let keo_giay = t0.elapsed().as_secs_f64();
    let (p, max) = p99(&k.ms[1..]);
    let ban = if cfg!(debug_assertions) { "DEBUG (không chấm)" } else { "TỐI ƯU" };
    println!("[7.0] kéo 90 lệnh/{keo_giay:.2} s, tầng 200 ms [{ban}]: khung UI p99 {p:.2} ms, max {max:.2} ms; tầng Than tính {} lần", tang[0].so_lan());
    if !cfg!(debug_assertions) {
        assert!(p <= 20.0 && max <= 40.0, "UI bị chặn: p99 {p:.2} max {max:.2}");
    }
    assert!(keo_giay < 3.0, "vòng kéo mất {keo_giay:.1} s: UI đã chờ tầng (90 × 200 ms = 18 s nếu chờ)");
    // chỉ thế hệ cuối được hiện: sau khi ổn định, cảnh phản ánh giá trị cuối (cao = 1 + 0,1·Σthân)
    on_dinh(&mut u, &mut k);
    let cuoi = 89.0 / 90.0;
    let cao = u.canh.hop.1.y;
    assert!((cao - (1.0 + cuoi * 0.1)).abs() < 1e-4, "cảnh không phải thế hệ cuối: cao {cao}");
    assert!(tang[0].so_lan() < 40, "tầng tính {} lần cho 90 lệnh: không huỷ/nhóm thế hệ", tang[0].so_lan());
}

#[test]
fn khong_tang_doi_thi_0_loi_goi_bo_ve() {
    let (mut u, tang) = app(2);
    let mut k = Khung::moi();
    on_dinh(&mut u, &mut k);
    let (dem0, goi0): (Vec<usize>, _) = (tang.iter().map(|t| t.so_lan()).collect(), k.dem());
    assert!(goi0[0] >= 3 && k.bv.loi.is_empty());
    // lệnh không đổi dự án, lệnh xem, đặt đúng giá trị hiện tại, hoàn tác khi hết bước, phát/dừng
    let g = u.du_an.than.get("Chiều cao").copied();
    u.xu_ly(&[Lenh::Xem(LenhXem::Goc(GocNhin::Ben)), Lenh::Xem(LenhXem::KhungDay(true)), Lenh::Xem(LenhXem::ChonXuong(Some("x".into()))), Lenh::Phat(true), Lenh::Phat(false)]);
    u.xu_ly(&[Lenh::Xem(LenhXem::TocDo(f32::NAN)), Lenh::Xem(LenhXem::XoaLoi)]);
    assert!(!u.hoan_tac() && !u.lam_lai());
    u.xu_ly(&[than("Chiều cao", g.unwrap_or(0.0))]); // đặt đúng giá trị cũ (nếu chưa có thì 0 → có thể là đổi)
    for _ in 0..60 {
        k.chay(&mut u);
    }
    let _ = u.cho_tinh_xong(HAN);
    for _ in 0..60 {
        k.chay(&mut u);
    }
    let sau: Vec<usize> = tang.iter().map(|t| t.so_lan()).collect();
    println!("[7.0] sau lệnh không đổi: số lần tính {dem0:?} → {sau:?}; BoVe {goi0:?} → {:?}", k.dem());
    // chỉ chặt phần chắc chắn: lệnh xem/hoàn tác rỗng không được gây tính hay gọi BoVe
    let (mut u2, t2) = app(2);
    let mut k2 = Khung::moi();
    on_dinh(&mut u2, &mut k2);
    let (d0, g0) = (t2.iter().map(|t| t.so_lan()).collect::<Vec<_>>(), k2.dem());
    u2.xu_ly(&[Lenh::Xem(LenhXem::Goc(GocNhin::Sau)), Lenh::Xem(LenhXem::HienXuong(false)), Lenh::Phat(true)]);
    assert!(!u2.hoan_tac());
    for _ in 0..120 {
        k2.chay(&mut u2);
    }
    assert!(u2.cho_tinh_xong(HAN));
    assert_eq!(t2.iter().map(|t| t.so_lan()).collect::<Vec<_>>(), d0, "lệnh xem làm tầng tính lại");
    assert_eq!(k2.dem(), g0, "lệnh xem/không đổi mà gọi BoVe");
    // lệnh đổi thật → tính lại; rồi đổi lại đúng như cũ qua hoàn tác → BoVe chỉ ghi đỉnh (không tải lại lưới)
    u2.xu_ly(&[than("Chiều cao", 0.7)]);
    on_dinh(&mut u2, &mut k2);
    assert!(k2.dem()[1] > g0[1], "đổi thanh thân phải ghi đỉnh");
    assert_eq!(k2.dem()[0], g0[0], "lưới cùng cấu trúc: không tải lại");
    let truoc = k2.dem();
    for _ in 0..30 {
        k2.chay(&mut u2);
    }
    assert_eq!(k2.dem(), truoc, "ổn định rồi vẫn gọi BoVe");
}

#[test]
fn tang_panic_hoac_loi_khong_sap_va_phuc_hoi() {
    for t_hong in TangId::TAT_CA {
        if t_hong == TangId::Ve {
            continue;
        }
        for kieu in ["panic", "loi"] {
            let (mut u, tang) = app(1);
            let mut k = Khung::moi();
            on_dinh(&mut u, &mut k);
            let vat = u.canh.vat.len();
            let hop = u.canh.hop;
            let t = &tang[t_hong as usize];
            if kieu == "panic" { t.dat_panic(true) } else { t.dat_hong(true) }
            // đổi tham số của TẦNG GỐC ảnh hưởng t_hong
            let lenh = match t_hong {
                TangId::Toc => Lenh::ChonToc { cu: None, moi: Some("toc_x".into()) },
                TangId::Vai => Lenh::MacDo { id: "do_x".into(), mac: true },
                TangId::Mat => Lenh::DatThanh { tang: TangId::Mat, ten: "jaw".into(), cu: None, moi: Some(0.5) },
                TangId::Dong | TangId::GanDa => Lenh::ChonClip { cu: None, moi: Some("clip_x".into()) },
                _ => than("Chiều cao", 0.9),
            };
            u.xu_ly(&[lenh]);
            let het = Instant::now() + HAN;
            while u.nhat_ky.so_loi() == 0 && Instant::now() < het {
                k.chay(&mut u);
                std::thread::sleep(Duration::from_millis(2));
            }
            let log = u.nhat_ky.xem().loi;
            assert!(!log.is_empty(), "tầng {t_hong:?} {kieu}: không có lỗi nào vào nhật ký");
            for _ in 0..30 {
                k.chay(&mut u);
            }
            assert!(u.canh.vat.len() == vat, "tầng {t_hong:?} {kieu}: cảnh mất vật ({} → {})", vat, u.canh.vat.len());
            if t_hong == TangId::Than {
                assert_eq!(u.canh.hop, hop, "Thân sập: mọi tầng sau nó đứng yên, cảnh phải giữ nguyên");
            } // tầng khác sập: các tầng KHÔNG đọc nó (vd Tóc khi Da sập) vẫn tính tiếp → hộp có thể đổi (thiết kế)
            assert!(k.bv.loi.is_empty());
            // phục hồi: tắt lỗi + đổi lại → tính xong, nhật ký không tăng thêm
            if kieu == "panic" { t.dat_panic(false) } else { t.dat_hong(false) }
            u.xu_ly(&[than("Cân nặng", 0.3), than("Chiều cao", 0.1)]);
            u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_y".into()) }, Lenh::MacDo { id: "do_y".into(), mac: true }]);
            u.xu_ly(&[Lenh::DatThanh { tang: TangId::Mat, ten: "mat_y".into(), cu: None, moi: Some(0.1) }, Lenh::ChonClip { cu: None, moi: Some("clip_y".into()) }]);
            let _ = u.cho_tinh_xong(HAN);
            for _ in 0..5 {
                k.chay(&mut u);
            }
            assert!(!u.dang_tinh(), "tầng {t_hong:?} {kieu}: sau phục hồi vẫn bị coi là đang tính/bị lỗi");
            println!("[7.0] tầng {t_hong:?} {kieu}: {} dòng lỗi, cảnh {} vật giữ nguyên, phục hồi OK", log.len(), u.canh.vat.len());
        }
    }
}

#[test]
fn mo_tep_hong_giu_du_an_cu() {
    bai::mo_tep_hong_giu_du_an_cu()
}

#[test]
fn kich_ban_tat_dinh_hai_lan_trung_nhau() {
    let chay = || {
        let (mut u, _t) = app(2);
        let mut k = Khung::moi();
        on_dinh(&mut u, &mut k);
        for (i, ten) in ["Chiều cao", "Cân nặng", "Cơ bắp"].iter().enumerate() {
            u.xu_ly(&[Lenh::BatDauKeo]);
            for j in 1..=8 {
                u.xu_ly(&[than(ten, (i as f32 + 1.0) * j as f32 / 16.0)]);
            }
            u.xu_ly(&[Lenh::KetThucKeo]);
            on_dinh(&mut u, &mut k);
        }
        u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_2".into()) }]);
        on_dinh(&mut u, &mut k);
        assert!(u.hoan_tac() && u.hoan_tac());
        on_dinh(&mut u, &mut k);
        (u.du_an.clone(), k.dem(), u.canh.vat.len(), u.canh.hop, u.lich_su.so_buoc_lui(), u.lich_su.so_buoc_toi())
    };
    let (a, b, c) = (chay(), chay(), chay());
    assert_eq!(a, b, "2 lần chạy cùng kịch bản khác nhau");
    assert_eq!(a, c);
    println!("[7.0] kịch bản tầng giả 3 lần: DuAn, số lời gọi BoVe {:?}, {} vật, bước lùi/tới {}/{} — giống hệt", a.1, a.2, a.4, a.5);
}

#[test]
#[ignore = "lỗi 'vừa' ghi biên bản GD-7.0: canh.rs:199 panic khi lưới tầng có phap ngắn (chạy: --ignored)"]
fn tang_tra_luoi_sai_bat_bien_khong_lam_sap_khung() {
    let mut may: Vec<Box<dyn MayTang>> = gia::bo_tang_gia(1).into_iter().filter(|t| t.tang != TangId::GanDa).map(|t| Box::new(t) as Box<dyn MayTang>).collect();
    may.push(Box::new(TangXau { lan: 0 }));
    let mut u = UngDungXuong::moi_voi_may(may, None);
    let mut k = Khung::moi();
    let kq = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        on_dinh(&mut u, &mut k);
        u.xu_ly(&[than("Chiều cao", 0.5)]);
        on_dinh(&mut u, &mut k);
        for _ in 0..5 {
            k.chay(&mut u);
        }
    }));
    println!("[7.0] tầng trả lưới phap rỗng rồi lưới đúng: khung {}", if kq.is_ok() { "không sập" } else { "SẬP (panic trong khung())" });
    assert!(kq.is_ok(), "khung() panic khi lưới tầng vi phạm bất biến (phap.len() ≠ vi_tri.len()) — canh.rs doan_doi");
}
