//! Kịch bản tổng KHÔNG cửa sổ với TẦNG GIẢ (nền của GD-8.1): mở mẫu → kéo 3 thanh → đổi tóc (tầng Toc panic giữa
//! chừng) → hoàn tác 3 (Ctrl+Z qua egui) → lưu → mở lại → chụp 2 lần bằng `ve_ngoai`.
//! Ảnh ghi `xuong/kiem/anh_moi/app_gia/` (BMP); tệp dự án + tự lưu ghi vào thư mục tạm hệ thống (dọn sau).
use egui::{Event, Key, Modifiers};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use xuong_app::gia::{self, TangGia};
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::chay_thu::dau_vao;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{MayQuay, UngDung};

const MS_TANG: u64 = 3;
const HAN: Duration = Duration::from_secs(5);

/// App trên bộ tầng giả; trả kèm bản sao tầng giả (chung công tắc) để bật panic từ ngoài.
fn app_gia() -> (UngDungXuong, Vec<TangGia>) {
    let tang = gia::bo_tang_gia(MS_TANG);
    let may = tang.iter().cloned().map(|t| Box::new(t) as Box<dyn MayTang>).collect();
    let mut u = UngDungXuong::moi_voi_may(may, None);
    u.xem = xuong_bang::gia::bo_cuc();
    (u, tang)
}

/// Bộ chạy khung UI giả: egui không cửa sổ + `BoVeGia`, đo ms mỗi khung (giao_dien + khung).
struct Khung {
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
    ms: Vec<f64>,
}

impl Khung {
    fn moi() -> Self {
        Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0, ms: Vec::new() }
    }

    fn chay(&mut self, u: &mut UngDungXuong, su_kien: Vec<Event>) {
        let t = Instant::now();
        self.gio += 1.0 / 60.0;
        self.ctx.run_pass(dau_vao(1280.0, 800.0, su_kien, self.gio), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
        self.ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
}

fn ctrl_z() -> Event {
    let m = Modifiers { ctrl: true, command: true, ..Default::default() };
    Event::Key { key: Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: m }
}

fn dat_than(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

/// Kéo một thanh từ 0 tới `v` qua 10 khung (UI không chờ tầng tính).
fn keo(u: &mut UngDungXuong, k: &mut Khung, ten: &str, v: f32) {
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=10 {
        u.xu_ly(&[dat_than(ten, v * i as f32 / 10.0)]);
        k.chay(u, Vec::new());
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
}

fn du_an_mong_doi() -> DuAn {
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), 0.5); // từ mẫu
    d.than.insert("Cân nặng".into(), 0.2); // thanh 1 (thanh 2, 3 + tóc đã hoàn tác)
    d
}

/// Bước 1–4: mở mẫu, kéo 3 thanh, đổi tóc (Toc panic), hoàn tác 3. Trả app đã tính xong.
fn sua_va_hoan_tac(k: &mut Khung) -> UngDungXuong {
    let (mut u, tang) = app_gia();
    assert!(u.cho_tinh_xong(HAN), "khởi đầu: tầng giả không tính xong");
    k.chay(&mut u, Vec::new());
    assert_eq!(u.canh.vat.len(), 3, "cảnh = lưới GanDa + Toc + Vai");
    // mở mẫu thân từ thư viện giả
    let mau = xuong_bang::gia::thu_vien().mau.into_iter().find(|m| m.id == "mau_than").unwrap();
    u.xu_ly(&[Lenh::ApMau { cu: Box::new(u.du_an.tom_tat(&mau.noi_dung)), moi: Box::new(mau.noi_dung) }]);
    for (ten, v) in [("Cân nặng", 0.2), ("Cơ bắp", 0.4), ("Tuổi", -0.3)] {
        keo(&mut u, k, ten, v);
    }
    assert_eq!(u.lich_su.so_buoc_lui(), 4, "mẫu + 3 lần kéo = 4 bước");
    // đổi tóc, tầng Toc sập giữa chừng
    tang[TangId::Toc as usize].dat_panic(true);
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_3".into()) }]);
    let het = Instant::now() + HAN;
    while u.nhat_ky.so_loi() == 0 && Instant::now() < het {
        k.chay(&mut u, Vec::new());
    }
    let loi = u.nhat_ky.xem().loi;
    assert!(loi.iter().any(|d| d.tang == Some(TangId::Toc) && d.noi_dung.contains("panic")), "panic Toc phải vào bảng lỗi: {loi:?}");
    tang[TangId::Toc as usize].dat_panic(false);
    // hoàn tác 3 bằng Ctrl+Z (mỗi khung một lần)
    for _ in 0..3 {
        k.chay(&mut u, vec![ctrl_z()]);
    }
    assert_eq!(u.lich_su.so_buoc_lui(), 2);
    assert_eq!(u.lich_su.so_buoc_toi(), 3);
    assert!(u.cho_tinh_xong(HAN), "sau hoàn tác: tầng giả không tính xong");
    k.chay(&mut u, Vec::new());
    assert_eq!(u.du_an, du_an_mong_doi());
    u
}

#[test]
fn kich_ban_tong_tang_gia() {
    let t0 = Instant::now();
    let mut k = Khung::moi();
    let mut u = sua_va_hoan_tac(&mut k);
    // không tầng nào đổi → không gọi BoVe lần nào
    let truoc = k.bv.clone();
    for _ in 0..5 {
        k.chay(&mut u, Vec::new());
    }
    assert_eq!((k.bv.so_tai_luoi, k.bv.so_ghi_dinh, k.bv.so_bo), (truoc.so_tai_luoi, truoc.so_ghi_dinh, truoc.so_bo));
    assert_eq!(k.bv.so_tai_luoi, 3, "lưới cùng cấu trúc chỉ được ghi đỉnh, không tải lại");
    assert!(k.bv.so_ghi_dinh > 0 && k.bv.loi.is_empty(), "lỗi BoVe: {:?}", k.bv.loi);

    // tự lưu theo đồng hồ giả + lưu + mở lại
    let tam = std::env::temp_dir().join(format!("xuong_app_kich_ban_{}", std::process::id()));
    u.bat_tu_luu(tam.join("tu_luu"), Duration::from_secs(60));
    let dh = Instant::now();
    assert_eq!(u.buoc_tu_luu(dh), None);
    u.xu_ly(&[dat_than("Mỡ", 0.1)]);
    assert!(u.buoc_tu_luu(dh + Duration::from_secs(61)).is_some(), "đủ 60 s + dự án đổi → tự lưu 1 tệp");
    assert!(u.hoan_tac());
    let p: PathBuf = tam.join("kich_ban.xuong.json");
    u.luu(&p).unwrap();
    let (mut u2, _tang2) = app_gia();
    u2.mo(&p).unwrap();
    assert_eq!(u2.du_an, du_an_mong_doi());
    assert!(u2.cho_tinh_xong(HAN));
    // tệp thử để lại trong thư mục tạm hệ thống (không xoá file nào)

    chup_hai_lan(&mut u2);
    println!("kich_ban_gia: khung UI đầu (dựng phông egui) {:.2} ms", k.ms[0]);
    let mut ms = k.ms[1..].to_vec();
    ms.sort_by(f64::total_cmp);
    let p99 = ms[(ms.len() * 99 / 100).min(ms.len() - 1)];
    let giay = t0.elapsed().as_secs_f64();
    println!("kich_ban_gia: {giay:.2} s, {} khung UI, ms/khung trung vị {:.2}, p99 {p99:.2}, max {:.2}", ms.len(), ms[ms.len() / 2], ms[ms.len() - 1]);
    assert!(giay <= 20.0, "kịch bản {giay:.1} s > 20 s");
}

/// Chụp 2 lần cùng máy quay bằng `ve_ngoai`: phải trùng 0 %. Ghi BMP vào `kiem/anh_moi/app_gia/`.
fn chup_hai_lan(u: &mut UngDungXuong) {
    // khung đầu đưa lưới lên bộ vẽ ngoài màn hình (cũng là chỗ biết có GPU không)
    if let Err(e) = xuong_ve::ve_ngoai(u, 64, 64, &MayQuay::default(), 0.0) {
        println!("BỎ QUA chụp: không có GPU ({e})");
        return;
    }
    assert_eq!(u.canh.vat.len(), 3);
    let mut may = MayQuay::default();
    may.vua_khung(u.canh.hop);
    let a = xuong_ve::ve_ngoai(u, 640, 400, &may, 1.0 / 60.0).unwrap();
    let b = xuong_ve::ve_ngoai(u, 640, 400, &may, 1.0 / 60.0).unwrap();
    let lech = xuong_ve::chup::ti_le_lech(&a.dl, &b.dl, 0);
    assert_eq!(lech, 0.0, "chụp 2 lần lệch {lech} %");
    assert!(a.dl.chunks_exact(4).any(|p| p != &a.dl[..4]), "ảnh phải có hình, không một màu");
    let thu_muc = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/app_gia");
    std::fs::create_dir_all(&thu_muc).unwrap();
    let rgb: Vec<u8> = a.dl.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    // không ghi đè ảnh cũ: mỗi lần chạy một tên mới (mốc giây unix)
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    std::fs::write(thu_muc.join(format!("kich_ban_gia_{s}.bmp")), xuong_ve::chup::bmp(a.rong, a.cao, &rgb)).unwrap();
}
