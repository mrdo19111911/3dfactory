//! GD-3.5: bảng Chuyển động + Dòng thời gian. RawInput kéo đầu đọc tới 50 % → `DatGiay(dai/2 ± 1 khung)`;
//! Space → `Phat`; phóng; khung khoá trước/sau; chọn clip; toán cửa sổ nhìn.
mod chung;
use chung::*;
use egui::{pos2, Key};
use xuong_bang::chay_thu::phim;
use xuong_bang::kieu::*;
use xuong_bang::thoi_gian::{bat_khung, buoc_vach, CuaSo};
use xuong_bang::{chuyen_dong::BangChuyenDong, dong_thoi_gian::BangDongThoiGian, gia};

/// Kéo trên thanh giờ từ tỉ lệ `a` tới tỉ lệ `b` của bề rộng thanh.
fn keo_ti_le(p: &mut Phien, b: &mut BangDongThoiGian, xem: &XemDongThoiGian, a: f32, c: f32) -> Vec<Lenh> {
    let o = b.o_thanh;
    let y = o.center().y;
    p.keo(b, xem, pos2(o.left() + a * o.width(), y), pos2(o.left() + c * o.width(), y))
}

fn giay_cuoi(l: &[Lenh]) -> f32 {
    l.iter().rev().find_map(|x| if let Lenh::DatGiay(t) = x { Some(*t) } else { None }).unwrap()
}

#[test]
fn keo_dau_doc_toi_50_phan_tram() {
    let xem = gia::dong_thoi_gian();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangDongThoiGian::default();
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
    assert!(b.o_thanh.width() > 100.0, "{:?}", b.o_thanh);
    let l = keo_ti_le(&mut p, &mut b, &xem, 0.1, 0.5);
    assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatGiay(t) if (0.0..=xem.dai).contains(t))), "{l:?}");
    let t = giay_cuoi(&l);
    println!("kéo tới 50 %: DatGiay({t}) ({} lệnh)", l.len());
    assert!((t - xem.dai / 2.0).abs() <= 1.0 / xem.fps + 1e-5, "{t}");
    // giá trị bắt về khung
    assert!(((t * xem.fps) - (t * xem.fps).round()).abs() < 1e-3);
    // kéo quá mép phải → ép về dai
    let l = keo_ti_le(&mut p, &mut b, &xem, 0.5, 1.3);
    assert!((giay_cuoi(&l) - xem.dai).abs() < 1e-5);
}

#[test]
fn phong_to_roi_keo_giua() {
    let xem = gia::dong_thoi_gian();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangDongThoiGian::default();
    p.khung(&mut b, &xem, vec![]);
    let o = b.vi_tri.lay("Phóng to").unwrap();
    assert!(p.bam(&mut b, &xem, o.center()).is_empty(), "phóng không phát lệnh");
    assert_eq!(b.cua_so.phong, 2.0);
    let cs = b.cua_so;
    let mong = cs.dau + cs.tam(xem.dai) / 2.0;
    let l = keo_ti_le(&mut p, &mut b, &xem, 0.2, 0.5);
    assert!((giay_cuoi(&l) - mong).abs() <= 1.0 / xem.fps + 1e-5, "{l:?} mong {mong}");
    let o = b.vi_tri.lay("Vừa").unwrap();
    p.bam(&mut b, &xem, o.center());
    assert_eq!(b.cua_so, CuaSo::default());
}

#[test]
fn space_phat_dung() {
    let mut xem = gia::dong_thoi_gian(); // đang phát
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangDongThoiGian::default();
    p.khung(&mut b, &xem, vec![]);
    let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)]]);
    assert_eq!(l, vec![Lenh::Phat(false)]);
    xem.dang_phat = false;
    let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)]]);
    assert_eq!(l, vec![Lenh::Phat(true)]);
    // không có clip → Space không phát gì
    let rong = XemDongThoiGian::default();
    let l = p.nhieu(&mut b, &rong, vec![vec![phim(Key::Space, true)], vec![]]);
    assert!(l.is_empty(), "{l:?}");
}

#[test]
fn nut_khoa_truoc_sau() {
    let xem = gia::dong_thoi_gian(); // giây 0.3, khoá 0 / 0.4 / 0.8 / 1.2
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangDongThoiGian::default();
    p.khung(&mut b, &xem, vec![]);
    let o = b.vi_tri.lay("Khoá sau").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::DatGiay(0.4)]);
    let o = b.vi_tri.lay("Khoá trước").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::DatGiay(0.0)]);
    let o = b.vi_tri.lay("Phát").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::Phat(false)]);
}

#[test]
fn bang_chuyen_dong_chon_clip_phat() {
    let xem = gia::chuyen_dong(); // đang chọn di_bo, đang phát
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangChuyenDong::default();
    p.khung(&mut b, &xem, vec![]);
    let o = b.o[3];
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::ChonClip { cu: Some("di_bo".into()), moi: Some("chay".into()) }]);
    let o = b.o[0];
    assert!(p.bam(&mut b, &xem, o.center()).is_empty(), "bấm clip đang chọn: không phát");
    let o = b.vi_tri.lay("Không clip").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::ChonClip { cu: Some("di_bo".into()), moi: None }]);
    let o = b.vi_tri.lay("Phát").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::Phat(false)]);
    let o = b.vi_tri.lay("Về đầu").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::DatGiay(0.0)]);
    let o = b.vi_tri.lay("Tốc độ").unwrap();
    let l = p.keo(&mut b, &xem, pos2(o.right() - 60.0, o.center().y), pos2(o.right() - 50.0, o.center().y));
    assert!(!l.is_empty() && l.iter().all(|x| matches!(x, Lenh::Xem(LenhXem::TocDo(v)) if (0.1..=3.0).contains(v))), "{l:?}");
}

#[test]
fn toan_cua_so() {
    assert_eq!(bat_khung(0.61, 1.2, 30.0), 0.6);
    assert_eq!(bat_khung(5.0, 1.2, 30.0), 1.2);
    assert_eq!(bat_khung(f32::NAN, 1.2, 30.0), 0.0);
    assert_eq!(bat_khung(0.61, 1.2, 0.0), 0.61);
    let mut cs = CuaSo::default();
    assert_eq!(cs.giay_tai(500.0, 0.0, 1000.0, 1.2, 30.0), 0.6);
    // phóng quanh 0.9: 0.9 đứng yên trên màn hình
    let x0 = cs.x_cua(0.9, 0.0, 1000.0, 1.2);
    cs.phong_quanh(4.0, 0.9, 1.2);
    assert!((cs.x_cua(0.9, 0.0, 1000.0, 1.2) - x0).abs() < 1e-3, "{cs:?}");
    assert!((cs.tam(1.2) - 0.3).abs() < 1e-6);
    cs.phong_quanh(1e9, 0.0, 1.2);
    assert!(cs.phong <= xuong_bang::thoi_gian::PHONG_MAX && cs.dau >= 0.0);
    assert!(buoc_vach(1.2, 1000.0, 60.0) >= 0.072 && buoc_vach(1.2, 1000.0, 60.0) / 1.2 * 1000.0 >= 60.0);
}
