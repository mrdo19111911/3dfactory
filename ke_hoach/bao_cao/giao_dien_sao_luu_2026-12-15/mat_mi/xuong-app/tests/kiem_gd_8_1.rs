//! KIỂM ĐỘC LẬP GD-8.1 (kịch bản tổng không cửa sổ), CHỈ trên tầng giả. Kịch bản của tôi KHÁC kịch bản tác giả
//! (thứ tự, giá trị, làm lại, lưu 2 lần, tên có dấu/khoảng trắng, tệp hỏng, thoát). Ảnh chuẩn `gd_8_1_kich_ban_gia.bmp` ĐÃ được người dùng duyệt ("Duyệt cả 13", 2026-12-12)
//! và được chấm ở test cuối file (dựng DuAn mong đợi độc lập, chụp, so ≤ 0,5 %, phản chứng).
use egui::{Event, Key, Modifiers};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

const HAN: Duration = Duration::from_secs(5);

fn tam(ten: &str) -> PathBuf {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("kiem_gd_8_1 {ten} {}_{s}", std::process::id()))
}

fn ctrl(key: Key, shift: bool) -> Vec<Event> {
    let m = Modifiers { ctrl: true, command: true, shift, ..Default::default() };
    let k = |nhan| Event::Key { key, physical_key: None, pressed: nhan, repeat: false, modifiers: m };
    vec![k(true), k(false)]
}

struct K {
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
}

impl K {
    fn chay(&mut self, u: &mut UngDungXuong, sk: Vec<Event>) {
        self.gio += 1.0 / 60.0;
        self.ctx.run_pass(dau_vao(1280.0, 800.0, sk, self.gio), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
}

fn than(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

fn keo(u: &mut UngDungXuong, k: &mut K, ten: &str, v: f32, n: usize) {
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=n {
        u.xu_ly(&[than(ten, v * i as f32 / n as f32)]);
        k.chay(u, vec![]);
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
}

#[test]
fn kich_ban_lam_lai_luu_hai_lan_ten_co_dau_mo_lai() {
    let t0 = Instant::now();
    let goc = tam("kịch bản");
    let mut k = K { ctx: ctx_moi(), bv: BoVeGia::default(), gio: 0.0 };
    let mut u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    assert!(u.cho_tinh_xong(HAN));
    k.chay(&mut u, vec![]);
    let d0 = u.du_an.clone();
    keo(&mut u, &mut k, "Chiều cao", 0.7, 7);
    keo(&mut u, &mut k, "Cơ bắp", -0.35, 5);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_5".into()) }]);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("clip_2".into()) }]);
    k.chay(&mut u, vec![]);
    assert_eq!(u.lich_su.so_buoc_lui(), 4, "2 lần kéo + tóc + clip");
    let d_day_du = u.du_an.clone();
    // hoàn tác 2 (clip, tóc) rồi làm lại 1 (tóc), Ctrl+Shift+Z hoặc lam_lai — dùng API để không phụ thuộc phím tắt
    k.chay(&mut u, ctrl(Key::Z, false));
    k.chay(&mut u, ctrl(Key::Z, false));
    assert_eq!((u.du_an.toc.clone(), u.du_an.clip.clone()), (None, None));
    assert!(u.lam_lai());
    assert_eq!((u.du_an.toc.as_deref(), u.du_an.clip.clone()), (Some("toc_5"), None));
    let mong = u.du_an.clone();
    assert_ne!(mong, d_day_du);
    // Ctrl+S lần 1: tên tự sinh; thêm một thay đổi + Ctrl+S lần 2: GHI ĐÈ đúng tệp đó, không sinh tệp thứ hai
    k.chay(&mut u, ctrl(Key::S, false));
    let p1 = u.duong_du_an.clone().expect("Ctrl+S phải lưu");
    keo(&mut u, &mut k, "Tuổi", 0.25, 4);
    k.chay(&mut u, ctrl(Key::S, false));
    assert_eq!(u.duong_du_an.as_ref(), Some(&p1), "Ctrl+S lần 2 đổi sang tệp khác");
    let so_tep = std::fs::read_dir(p1.parent().unwrap()).unwrap().filter(|e| e.as_ref().is_ok_and(|e| e.file_name().to_string_lossy().ends_with(".xuong.json"))).count();
    assert_eq!(so_tep, 1, "lưu 2 lần ra {so_tep} tệp");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
    let cuoi = u.du_an.clone();
    // lưu thêm một bản ở đường có dấu + khoảng trắng, mở lại bằng đường của bin
    let dac_biet = goc.join("thư mục có dấu").join("dự án số 1.xuong.json");
    std::fs::create_dir_all(dac_biet.parent().unwrap()).unwrap();
    u.luu(&dac_biet).unwrap();
    for p in [&p1, &dac_biet] {
        let u2 = dung_app_tai(&DoiSo { gia: true, du_an: Some(p.clone()), ..Default::default() }, &tam("mo"));
        assert_eq!(u2.du_an, cuoi, "mở lại {p:?} không khớp");
        assert_eq!(u2.lich_su.so_buoc_lui(), 0, "dự án mới mở phải có lịch sử trống");
        assert_eq!(u2.nhat_ky.so_loi(), 0);
    }
    assert_ne!(cuoi, d0);
    // mở lại rồi hoàn tác: không có gì để hoàn tác (không lùi qua ranh giới mở tệp)
    let mut u3 = dung_app_tai(&DoiSo { gia: true, du_an: Some(p1.clone()), ..Default::default() }, &tam("mo2"));
    assert!(!u3.hoan_tac());
    assert_eq!(u3.du_an, cuoi);
    println!("[GD-8.1] kịch bản tầng giả: {:.2} s", t0.elapsed().as_secs_f32());
    assert!(t0.elapsed().as_secs_f32() <= 20.0);
}

#[test]
fn tep_hong_va_thieu_giu_du_an_hien_tai_khong_panic_va_thoat_idempotent() {
    let goc = tam("hong");
    let mut u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    assert!(u.cho_tinh_xong(HAN));
    u.xu_ly(&[than("Chiều cao", 0.4)]);
    let truoc = u.du_an.clone();
    let hong = goc.join("hong.xuong.json");
    std::fs::write(&hong, b"{\"phien_ban\": 1, \"than\": ").unwrap();
    assert!(u.mo(&hong).is_err());
    assert_eq!(u.du_an, truoc, "mở tệp hỏng phải giữ dự án cũ");
    assert!(u.nhat_ky.so_loi() >= 1, "lỗi mở tệp phải vào nhật ký");
    assert!(u.mo(&goc.join("khong_co.xuong.json")).is_err());
    assert_eq!(u.du_an, truoc);
    // --mo tệp hỏng lúc khởi động: app vẫn dựng được với dự án mặc định
    let u2 = dung_app_tai(&DoiSo { gia: true, du_an: Some(hong.clone()), ..Default::default() }, &tam("hong2"));
    assert_eq!(u2.du_an, DuAn::default());
    assert!(u2.nhat_ky.so_loi() >= 1);
    // thoát: dự án bẩn → tự lưu lần cuối đúng 1 tệp; gọi lần nữa không ghi thêm
    let r1 = u.thoat();
    let r2 = u.thoat();
    println!("[GD-8.1] thoát lần 1: {r1:?}; lần 2: {r2:?}");
    assert!(r1.tu_luu.as_ref().is_some_and(|p| p.exists()), "dự án bẩn phải được tự lưu khi thoát");
    assert_eq!(r2.tu_luu, None, "thoát lần 2 không có gì để ghi");
    let n = xuong_app::tu_luu::tep_tu_luu(&goc.join("tu_luu")).len();
    assert_eq!(n, 1, "{n} tệp tự lưu");
    drop(u); // Drop gọi thoat() lần nữa: không panic, không thêm tệp
    assert_eq!(xuong_app::tu_luu::tep_tu_luu(&goc.join("tu_luu")).len(), 1);
}

fn rgb(a: &xuong_ve::kieu::AnhRgba8) -> Vec<u8> {
    a.dl.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

fn chup_du_an(d: &DuAn) -> Option<xuong_ve::kieu::AnhRgba8> {
    let mut u = UngDungXuong::gia(0);
    for (ten, v) in &d.than {
        u.xu_ly(&[than(ten, *v)]);
    }
    assert_eq!(&u.du_an, d);
    assert!(u.cho_tinh_xong(HAN));
    if xuong_ve::ve_ngoai(&mut u, 64, 64, &xuong_ve::kieu::MayQuay::default(), 0.0).is_err() {
        println!("BỎ QUA: không có GPU");
        return None;
    }
    let mut may = xuong_ve::kieu::MayQuay::default();
    may.vua_khung(u.canh.hop);
    Some(xuong_ve::ve_ngoai(&mut u, 640, 400, &may, 0.0).unwrap())
}

/// Chấm ảnh chuẩn đã duyệt: DuAn mong đợi dựng độc lập (Chiều cao 0,5; Cân nặng 0,2) → chụp → so ≤ 0,5 %;
/// phản chứng: DuAn khác (Chiều cao 0,9; Cân nặng -0,6) phải LỆCH > 0,5 % (so ảnh có tác dụng).
#[test]
fn anh_chuan_da_duyet_cham_dung_du_an_va_phan_chung() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_chuan/gd/gd_8_1_kich_ban_gia.bmp");
    let (r, c, chuan) = xuong_ve::chup::doc_bmp(&std::fs::read(&p).expect("thiếu ảnh chuẩn đã duyệt")).unwrap();
    assert!(chuan.chunks_exact(3).any(|px| px != &chuan[..3]), "ảnh chuẩn không được trống");
    let mut mong = DuAn::default();
    mong.than.insert("Chiều cao".into(), 0.5);
    mong.than.insert("Cân nặng".into(), 0.2);
    let Some(a) = chup_du_an(&mong) else { return };
    assert_eq!((a.rong, a.cao), (r, c));
    let lech = xuong_ve::chup::ti_le_lech(&rgb(&a), &chuan, 8) * 100.0;
    println!("[GD-8.1] DuAn mong đợi dựng độc lập vs ảnh chuẩn: lệch {lech:.4} %");
    assert!(lech <= 0.5, "lệch {lech} % > 0,5 %");
    let mut khac = DuAn::default();
    khac.than.insert("Chiều cao".into(), 0.9);
    khac.than.insert("Cân nặng".into(), -0.6);
    let b = chup_du_an(&khac).unwrap();
    let lech_khac = xuong_ve::chup::ti_le_lech(&rgb(&b), &chuan, 8) * 100.0;
    println!("[GD-8.1] phản chứng: DuAn khác vs ảnh chuẩn: lệch {lech_khac:.4} %");
    assert!(lech_khac > 0.5, "DuAn khác mà vẫn lệch chỉ {lech_khac} % — so ảnh không phân biệt");
}
