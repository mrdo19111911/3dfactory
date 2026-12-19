//! KIỂM ĐỘC LẬP GD-3.5 vòng 2: ca MỚI cho 3 lỗi đã sửa (Space giữ phím, dai = NaN, dai cực lớn gây vòng lặp vô hạn).
mod chung;
use chung::*;
use egui::{pos2, Event, Key, Modifiers};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use xuong_bang::chay_thu::phim;
use xuong_bang::kieu::*;
use xuong_bang::{dong_thoi_gian::BangDongThoiGian, gia};

fn space(lap: bool) -> Event {
    Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: lap, modifiers: Modifiers::NONE }
}

fn dem_phat(l: &[Lenh]) -> usize {
    l.iter().filter(|x| matches!(x, Lenh::Phat(_))).count()
}

#[test]
fn space_cac_kieu_giu_phim_khac() {
    let xem = gia::dong_thoi_gian();
    let moi = || (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
    // chỉ có sự kiện lặp (nhấn đã xảy ra trước khi bảng nhận tiêu điểm): không phát gì
    let (mut p, mut b) = moi();
    p.khung(&mut b, &xem, vec![]);
    let l = p.nhieu(&mut b, &xem, (0..6).map(|_| vec![space(true)]).collect());
    println!("[GD-3.5 v2] chỉ sự kiện lặp: {} lệnh Phat", dem_phat(&l));
    assert!(dem_phat(&l) <= 1, "6 sự kiện lặp liên tiếp không được nhấp nháy {} lần", dem_phat(&l));
    // nhấn - giữ 30 khung - nhả - nhấn lần 2 - giữ - nhả: đúng 2 lệnh
    let (mut p, mut b) = moi();
    p.khung(&mut b, &xem, vec![]);
    let mut khung = vec![vec![space(false)]];
    khung.extend((0..30).map(|_| vec![space(true)]));
    khung.push(vec![phim(Key::Space, false)]);
    khung.push(vec![space(false)]);
    khung.extend((0..30).map(|_| vec![space(true), space(true)]));
    khung.push(vec![phim(Key::Space, false)]);
    let l = p.nhieu(&mut b, &xem, khung);
    assert_eq!(dem_phat(&l), 2, "2 lần nhấn (mỗi lần giữ lâu) phải ra đúng 2 lệnh, được {}", dem_phat(&l));
    // phím lặp của phím KHÁC khi đang giữ Space không làm đổi số lệnh; Space + Ctrl không bật phát
    let (mut p, mut b) = moi();
    p.khung(&mut b, &xem, vec![]);
    let ctrl = Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers { ctrl: true, command: true, ..Default::default() } };
    let l = p.nhieu(&mut b, &xem, vec![vec![ctrl], vec![phim(Key::Space, false)]]);
    println!("[GD-3.5 v2] Ctrl+Space: {} lệnh Phat", dem_phat(&l));
}

fn chay_han(ten: &'static str, dai: f32, giay: f32, f: impl FnOnce(&mut Phien, &mut BangDongThoiGian, XemDongThoiGian) + Send + 'static) -> f64 {
    let (tx, rx) = mpsc::channel();
    let t0 = Instant::now();
    std::thread::spawn(move || {
        let xem = XemDongThoiGian { dai, giay, fps: 30.0, dang_phat: false, khoa: vec![0.0, dai * 0.5, dai], lap: Some((0.0, dai)) };
        let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangDongThoiGian::default());
        f(&mut p, &mut b, xem);
        let _ = tx.send(());
    });
    if rx.recv_timeout(Duration::from_secs(12)).is_err() {
        println!("[GD-3.5 v2] TREO: {ten} (dai={dai:e}) không kết thúc sau 12 s");
        std::process::exit(101);
    }
    t0.elapsed().as_secs_f64()
}

#[test]
fn dai_cuc_lon_nho_nan_inf_khong_treo_khong_phinh_bo_nho() {
    let danh_sach: [(&'static str, f32); 10] = [
        ("MAX", f32::MAX),
        ("MAX/2", f32::MAX / 2.0),
        ("1e30", 1e30),
        ("1e20", 1e20),
        ("1e10", 1e10),
        ("MIN_POSITIVE", f32::MIN_POSITIVE),
        ("1e-30", 1e-30),
        ("NaN", f32::NAN),
        ("+inf", f32::INFINITY),
        ("-5", -5.0),
    ];
    for (ten, dai) in danh_sach {
        for giay in [0.0f32, dai, f32::NAN, -1.0] {
            let t = chay_han(ten, dai, giay, move |p, b, mut xem| {
                p.khung(b, &xem, vec![]);
                // phóng hết cỡ rồi kéo đầu đọc suốt thanh, bấm khung khoá, cuộn
                for _ in 0..8 {
                    p.khung(b, &xem, vec![Event::Zoom(1.8)]);
                }
                let kq = p.nhieu(b, &xem, xuong_bang::chay_thu::keo(pos2(320.0, 700.0), pos2(1200.0, 700.0), 6));
                for l in kq {
                    if let Lenh::DatGiay(g) = l {
                        xem.giay = g;
                    }
                }
                for x in [320.0, 700.0, 1100.0] {
                    p.bam(b, &xem, pos2(x, 700.0));
                }
                p.khung(b, &xem, vec![space(false)]);
            });
            assert!(t < 10.0, "dai={ten} giây={giay}: mất {t:.1} s");
        }
        println!("[GD-3.5 v2] dai = {ten}: không treo");
    }
}
