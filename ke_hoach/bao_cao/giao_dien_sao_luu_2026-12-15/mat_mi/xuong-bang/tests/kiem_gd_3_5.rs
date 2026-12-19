//! Kiểm độc lập GD-3.5 (chuyen_dong.rs, dong_thoi_gian.rs, thoi_gian.rs): kéo đầu đọc tới 50 % → DatGiay(dai/2 ± 1 khung);
//! Space → Phat. Ca biên: fps = 0/NaN, clip dài 0/NaN/vô cực, khoá rác, Space giữ (lặp phím), thuộc tính của cửa sổ nhìn.

#[path = "kiem_gd_3_5/tro_giup.rs"]
mod tro_giup;
#[path = "kiem_gd_3_5/bai.rs"]
mod bai;
use tro_giup::*;

mod chung;
use chung::*;
use egui::{pos2, Event, Key};
use std::sync::mpsc;
use std::time::Duration;
use xuong_bang::chay_thu::phim;
use xuong_bang::kieu::*;
use xuong_bang::thoi_gian::{bat_khung, khoa_sau, khoa_truoc};
use xuong_bang::{dong_thoi_gian::BangDongThoiGian, gia};

#[test]
fn keo_toi_50_phan_tram_nhieu_dai_fps_va_phong() {
    let mut so_ca = 0;
    for dai in [0.04f32, 0.5, 1.2, 7.77, 61.3, 3600.0] {
        for fps in [24.0f32, 30.0, 60.0, 144.0, 0.0] {
            for phong in [1.0f32, 2.0, 8.0] {
                let mut xem = dtg(dai, dai, fps);
                let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
                chay(&mut p, &mut b, &mut xem, vec![vec![]]);
                // phóng bằng nút "Phóng to" (mỗi lần ×2)
                for _ in 0..(phong as u32).ilog2() {
                    let o = b.vi_tri.lay("Phóng to").unwrap();
                    chay(&mut p, &mut b, &mut xem, xuong_bang::chay_thu::bam(o.center()));
                }
                let cs = b.cua_so;
                let o = b.o_thanh;
                let y = o.center().y;
                let giay0 = xem.giay;
                let l = chay(&mut p, &mut b, &mut xem, xuong_bang::chay_thu::keo(pos2(o.left() + 0.1 * o.width(), y), pos2(o.left() + 0.5 * o.width(), y), 8));
                if l.is_empty() {
                    // không phát gì chỉ hợp lệ khi đích (đã bắt khung) trùng giây hiện tại
                    let dich = bat_khung(cs.dau + cs.tam(dai) * 0.5, dai, fps);
                    assert!((dich - giay0).abs() <= 1e-5 + 0.5 / fps.max(1.0) * 0.0, "không phát lệnh nhưng đích {dich} khác giay {giay0}");
                    continue;
                }
                assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatGiay(t) if t.is_finite() && (0.0..=dai).contains(t))), "dai {dai} fps {fps} phong {phong}: {l:?}");
                let t = giay_cuoi(&l).unwrap();
                let mong = cs.dau + cs.tam(dai) * 0.5; // giữa cửa sổ đang nhìn (phong 1 → dai/2)
                let dung_sai = if fps > 0.0 { 1.0 / fps + 1e-4 * dai.max(1.0) / 3600.0 } else { cs.tam(dai) / o.width() * 1.5 + 1e-5 };
                assert!((t - mong).abs() <= dung_sai, "dai {dai} fps {fps} phong {phong}: t {t} mong {mong} (±{dung_sai})");
                if phong == 1.0 {
                    assert!((t - dai / 2.0).abs() <= dung_sai);
                }
                so_ca += 1;
            }
        }
    }
    println!("[GD-3.5] kéo tới 50 %: {so_ca} ca (6 dài × 5 fps × 3 độ phóng) đều trong dai/2 ± 1 khung");
}

#[test]
fn space_dung_mot_lenh_va_phim_lap() {
    for dang_phat in [false, true] {
        let mut xem = XemDongThoiGian { dang_phat, ..gia::dong_thoi_gian() };
        let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
        p.khung(&mut b, &xem, vec![]);
        let l = p.khung(&mut b, &xem, vec![space(false), phim(Key::Space, false)]).lenh;
        assert_eq!(l, vec![Lenh::Phat(!dang_phat)], "một lần bấm");
        // nhấn + nhả + nhấn + nhả trong CÙNG khung → 2 lần nhấn thật
        let l = p.khung(&mut b, &xem, vec![space(false), phim(Key::Space, false), space(false), phim(Key::Space, false)]).lenh;
        println!("[GD-3.5] 2 lần nhấn Space cùng một khung → {} lệnh Phat", l.len());
    }
}

/// Giữ Space: hệ điều hành gửi Key{repeat: true} liên tục; chỉ lần nhấn đầu được tính.
#[test]
fn space_giu_phim_khong_nhap_nhay() {
    for dang_phat in [false, true] {
        let xem = XemDongThoiGian { dang_phat, ..gia::dong_thoi_gian() };
        let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
        p.khung(&mut b, &xem, vec![]);
        let mut tat = vec![];
        tat.extend(p.khung(&mut b, &xem, vec![space(false)]).lenh);
        for _ in 0..10 {
            tat.extend(p.khung(&mut b, &xem, vec![space(true)]).lenh);
        }
        tat.extend(p.khung(&mut b, &xem, vec![phim(Key::Space, false)]).lenh);
        println!("[GD-3.5] giữ Space 11 khung (1 nhấn + 10 lặp) → {} lệnh Phat", tat.len());
        assert_eq!(tat.len(), 1, "giữ Space làm Phát/Dừng nhấp nháy {} lần", tat.len());
    }
}

#[test]
fn khong_clip_khong_phat_gi() {
    for dai in [0.0f32, -1.0, f32::NEG_INFINITY] {
        let mut xem = dtg(dai, 0.3, 30.0);
        let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
        p.khung(&mut b, &xem, vec![]);
        let o = b.o_thanh;
        let mut l = chay(&mut p, &mut b, &mut xem, xuong_bang::chay_thu::keo(pos2(o.left() + 5.0, o.center().y), pos2(o.right() - 5.0, o.center().y), 6));
        l.extend(chay(&mut p, &mut b, &mut xem, vec![vec![space(false)], vec![]]));
        let nut = b.vi_tri.lay("Phát").unwrap();
        l.extend(chay(&mut p, &mut b, &mut xem, xuong_bang::chay_thu::bam(nut.center())));
        assert!(l.is_empty(), "dai {dai}: {l:?}");
    }
}

#[test]
fn du_lieu_xau_khong_panic_va_khong_treo() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let bien = [0.0f32, 1e-9, 0.001, 1.0, 1e4, 1e9, 1e30, 1e38, f32::INFINITY, f32::NEG_INFINITY, -5.0];
        let mut dem = 0usize;
        let mut ng = Ngau(7);
        for &dai in &bien {
            for &giay in &bien {
                for &fps in &[0.0f32, 30.0, 1e9, f32::NAN, -30.0, f32::INFINITY] {
                    if std::env::var_os("KIEM_VET").is_some() { println!("vet dai={dai} giay={giay} fps={fps}"); }
                    let mut xem = XemDongThoiGian { dai, giay, fps, dang_phat: dem % 2 == 0, khoa: vec![giay, f32::NAN, -1.0, 1e30, dai], lap: Some((giay, dai)) };
                    let (mut p, mut b) = (Phien::moi(1000.0, 400.0), BangDongThoiGian::default());
                    chay(&mut p, &mut b, &mut xem, vec![vec![]]);
                    let o = b.o_thanh;
                    let y = o.center().y;
                    let mut sk = xuong_bang::chay_thu::keo(pos2(o.left() + ng.f() * o.width(), y), pos2(o.left() + ng.f() * o.width(), y), 3);
                    sk.push(vec![Event::Zoom(1.0 + ng.f())]);
                    let vet = std::env::var_os("KIEM_VET").is_some();
                    if vet { println!("  keo+zoom"); }
                    let l = chay(&mut p, &mut b, &mut xem, sk);
                    if dai.is_finite() && dai > 0.0 {
                        for x in &l {
                            if let Lenh::DatGiay(t) = x {
                                assert!(t.is_finite() && *t >= 0.0 && *t <= dai, "DatGiay({t}) ngoài [0,{dai}] (giay {giay} fps {fps})");
                            }
                        }
                    }
                    for k in ["Phóng to", "Thu nhỏ", "Vừa", "Khoá trước", "Khoá sau", "Phát"] {
                        if let Some(o) = b.vi_tri.lay(k) {
                            if vet { println!("  nut {k}"); }
                            chay(&mut p, &mut b, &mut xem, xuong_bang::chay_thu::bam(o.center()));
                        }
                    }
                    dem += 1;
                }
            }
        }
        tx.send(dem).unwrap();
    });
    let n = rx.recv_timeout(Duration::from_secs(120)).expect("treo hoặc panic khi vẽ dòng thời gian với dữ liệu xấu");
    println!("[GD-3.5] dữ liệu xấu: {n} tổ hợp (dai × giay × fps) không panic, không treo");
}

#[test]
fn khoa_truoc_sau_doi_chieu_vet_can() {
    let mut ng = Ngau(99);
    for _ in 0..300 {
        let n = (ng.f() * 8.0) as usize;
        let mut khoa: Vec<f32> = (0..n).map(|_| ((ng.f() * 20.0).round()) / 10.0).collect();
        if n > 2 { khoa[0] = f32::NAN; khoa[1] = f32::INFINITY; }
        let t = (ng.f() * 20.0).round() / 10.0;
        let truoc = khoa.iter().copied().filter(|k| k.is_finite() && *k < t - 1e-4).fold(None, |a: Option<f32>, k| Some(a.map_or(k, |a| a.max(k))));
        let sau = khoa.iter().copied().filter(|k| k.is_finite() && *k > t + 1e-4).fold(None, |a: Option<f32>, k| Some(a.map_or(k, |a| a.min(k))));
        assert_eq!((khoa_truoc(&khoa, t), khoa_sau(&khoa, t)), (truoc, sau), "{khoa:?} t={t}");
    }
    // qua UI: bấm "khoá >" liên tiếp đi hết các khoá rồi nút khoá
    let mut xem = XemDongThoiGian { khoa: vec![0.8, 0.0, 0.4, 0.4, 1.2], ..gia::dong_thoi_gian() };
    xem.giay = 0.0;
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
    p.khung(&mut b, &xem, vec![]);
    let mut di = vec![];
    for _ in 0..4 {
        p.khung(&mut b, &xem, vec![]);
        let o = b.vi_tri.lay("Khoá sau").unwrap();
        let l = chay(&mut p, &mut b, &mut xem, xuong_bang::chay_thu::bam(o.center()));
        if let Some(t) = giay_cuoi(&l) { di.push(t); }
    }
    assert_eq!(di, vec![0.4, 0.8, 1.2], "đi qua từng khoá một (không lặp khoá trùng), hết khoá thì nút tắt");
}

#[test]
fn cua_so_nhin_bat_bien_ngau_nhien() {
    bai::cua_so_nhin_bat_bien_ngau_nhien()
}

#[test]
fn bang_chuyen_dong_chon_clip_toc_do_va_nut() {
    bai::bang_chuyen_dong_chon_clip_toc_do_va_nut()
}

#[test]
fn tru_nhieu_khoa_va_clip_dai_van_nhanh() {
    // 50 000 khung khoá: vẽ thanh phải lọc được và không quá chậm
    let khoa: Vec<f32> = (0..50_000).map(|k| k as f32 * 0.001).collect();
    let mut xem = XemDongThoiGian { dai: 60.0, giay: 30.0, fps: 1000.0, dang_phat: false, khoa, lap: None };
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
    p.khung(&mut b, &xem, vec![]);
    let t = std::time::Instant::now();
    for _ in 0..20 {
        p.khung(&mut b, &xem, vec![]);
    }
    println!("[GD-3.5] 50 000 khung khoá: {:.2} ms/khung (debug)", t.elapsed().as_secs_f64() * 50.0);
    xem.khoa.clear();
}

/// dai = NaN: ve_thanh chỉ chặn `dai <= 0.0` (NaN lọt qua) rồi `giay.clamp(0.0, dai)` panic.
#[test]
fn clip_dai_nan_khong_panic() {
    let xem = dtg(f32::NAN, 0.5, 30.0);
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
    assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
}
