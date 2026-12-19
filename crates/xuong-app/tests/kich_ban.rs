//! GD-8.1 — kịch bản tổng KHÔNG cửa sổ, chạy trên TẦNG GIẢ (`--gia`; tầng thật chờ GD-7.1/7.5):
//! mở mẫu (thư viện trên đĩa) → kéo 3 thanh → đổi tóc → hoàn tác 3 (Ctrl+Z) → lưu (Ctrl+S, dự án chưa có tệp →
//! tên tự sinh) → mở lại (`--mo`) → chụp (`ve_ngoai`).
//! Tiêu chí kiểm ở đây: `DuAn` cuối == mong đợi; ảnh của dự án mở lại lệch ảnh của cùng dự án dựng trực tiếp
//! ≤ 0,5 % (ngưỡng kênh 8/255) và lệch ảnh chuẩn ≤ 0,5 % NẾU đã có ảnh chuẩn duyệt; chạy ≤ 20 s.
//! App dựng bằng `dung_app_tai` (đường thật của bin: hook panic, nhật ký tệp, tự lưu, thư mục dự án) dưới thư mục
//! tạm hệ thống. Ảnh ứng viên: `xuong/kiem/anh_moi/gd_8_1/kich_ban_gia_<giây>.bmp` (tên mới mỗi lần, không ghi đè).
use egui::{Event, Key, Modifiers};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use xuong_app::kieu::*;
use xuong_app::thu_vien::luu_mau;
use xuong_app::ung_dung::{dung_app_tai, DoiSo, UngDungXuong};
use xuong_bang::chay_thu::{ctx_moi, dau_vao};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{MayQuay, UngDung};

const HAN: Duration = Duration::from_secs(5);
/// Ảnh chuẩn (chỉ so khi người dùng đã duyệt và chép vào đây).
const ANH_CHUAN: &str = "../../kiem/anh_chuan/gd/gd_8_1_kich_ban_gia.bmp";

struct Khung {
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
    ms: Vec<f64>,
}

impl Khung {
    fn chay(&mut self, u: &mut UngDungXuong, sk: Vec<Event>) {
        let t = Instant::now();
        self.gio += 1.0 / 60.0;
        self.ctx.run_pass(dau_vao(1280.0, 800.0, sk, self.gio), |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
        self.ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
}

/// Ctrl+`key` nhấn rồi nhả trong một khung.
fn ctrl(key: Key) -> Vec<Event> {
    let m = Modifiers { ctrl: true, command: true, ..Default::default() };
    let k = |nhan| Event::Key { key, physical_key: None, pressed: nhan, repeat: false, modifiers: m };
    vec![k(true), k(false)]
}

fn dat_than(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

/// Kéo thanh `ten` từ 0 tới `v` qua 10 khung — đúng dãy lệnh bảng tạo thân phát (GD-3.2).
fn keo(u: &mut UngDungXuong, k: &mut Khung, ten: &str, v: f32) {
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=10 {
        u.xu_ly(&[dat_than(ten, v * i as f32 / 10.0)]);
        k.chay(u, Vec::new());
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
}

fn tam(ten: &str) -> PathBuf {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("xuong_gd_8_1_{ten}_{}_{s}", std::process::id()))
}

fn mau_than() -> DuAn {
    let mut d = DuAn::default();
    d.than.insert("Chiều cao".into(), 0.5);
    d
}

fn du_an_mong_doi() -> DuAn {
    let mut d = mau_than();
    d.than.insert("Cân nặng".into(), 0.2); // thanh 1 còn; thanh 2, 3 + tóc đã hoàn tác
    d
}

/// Bước 1–5: mở mẫu → kéo 3 thanh → đổi tóc → hoàn tác 3 → Ctrl+S. Trả đường dẫn tệp đã lưu.
fn sua_roi_luu(goc: &Path, k: &mut Khung) -> PathBuf {
    let thu_vien = goc.join("thu_vien");
    luu_mau(&thu_vien, "than", "Cao", &mau_than()).unwrap();
    let mut u = dung_app_tai(&DoiSo { gia: true, thu_vien: Some(thu_vien), ..Default::default() }, goc);
    assert!(u.cho_tinh_xong(HAN));
    k.chay(&mut u, Vec::new());
    let id = u.thu_vien.iter().find(|m| m.loai == "than").expect("mẫu thân phải được quét").id.clone();
    assert!(u.ap_mau(&id), "áp mẫu phải đổi dự án");
    for (ten, v) in [("Cân nặng", 0.2), ("Cơ bắp", 0.4), ("Tuổi", -0.3)] {
        keo(&mut u, k, ten, v);
    }
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_3".into()) }]);
    k.chay(&mut u, Vec::new());
    assert_eq!(u.lich_su.so_buoc_lui(), 5, "mẫu + 3 lần kéo + tóc = 5 bước");
    for _ in 0..3 {
        k.chay(&mut u, ctrl(Key::Z));
    }
    assert_eq!((u.lich_su.so_buoc_lui(), u.lich_su.so_buoc_toi()), (2, 3));
    assert_eq!(u.du_an, du_an_mong_doi());
    assert_eq!(u.duong_du_an, None);
    k.chay(&mut u, ctrl(Key::S));
    let p = u.duong_du_an.clone().expect("Ctrl+S phải lưu vào thư mục dự án mặc định");
    assert!(p.starts_with(goc.join("du_an")), "{p:?}");
    assert_eq!(u.nhat_ky.so_loi(), 0, "lỗi: {:?}", u.nhat_ky.xem());
    p
}

/// Chụp `u` 640×400, máy vừa khung hộp cảnh (khung 64×64 đầu đưa lưới lên bộ vẽ). None = không có GPU.
fn chup(u: &mut UngDungXuong) -> Option<xuong_ve::kieu::AnhRgba8> {
    assert!(u.cho_tinh_xong(HAN));
    if let Err(e) = xuong_ve::ve_ngoai(u, 64, 64, &MayQuay::default(), 0.0) {
        println!("BỎ QUA chụp: không có GPU ({e})");
        return None;
    }
    assert_eq!(u.canh.vat.len(), 3, "cảnh = lưới GanDa + Toc + Vai");
    let mut may = MayQuay::default();
    may.vua_khung(u.canh.hop);
    Some(xuong_ve::ve_ngoai(u, 640, 400, &may, 0.0).unwrap())
}

#[test]
fn gd_8_1_kich_ban_tong_tang_gia() {
    let t0 = Instant::now();
    let goc = tam("goc");
    let mut k = Khung { ctx: ctx_moi(), bv: BoVeGia::default(), gio: 0.0, ms: Vec::new() };
    let p = sua_roi_luu(&goc, &mut k);
    // mở lại bằng đường của bin (`--mo`), thư mục app khác
    let mut u2 = dung_app_tai(&DoiSo { gia: true, du_an: Some(p.clone()), ..Default::default() }, &tam("mo_lai"));
    assert_eq!(u2.du_an, du_an_mong_doi(), "mở lại phải ra đúng dự án");
    assert_eq!(u2.duong_du_an.as_ref(), Some(&p));
    // cùng dự án dựng trực tiếp (không qua tệp) để so ảnh
    let mut u3 = UngDungXuong::gia(0);
    let d = du_an_mong_doi();
    u3.xu_ly(&[dat_than("Chiều cao", d.than["Chiều cao"]), dat_than("Cân nặng", d.than["Cân nặng"])]);
    assert_eq!(u3.du_an, d);
    if let (Some(a), Some(b)) = (chup(&mut u2), chup(&mut u3)) {
        let lech = xuong_ve::chup::ti_le_lech(&rgb(&a), &rgb(&b), 8) * 100.0;
        println!("gd_8_1: ảnh mở lại vs dựng trực tiếp lệch {lech:.4} %");
        assert!(lech <= 0.5, "lệch {lech} % > 0,5 %");
        assert!(a.dl.chunks_exact(4).any(|px| px != &a.dl[..4]), "ảnh phải có hình");
        so_anh_chuan(&a);
    }
    let mut ms = k.ms[1..].to_vec();
    ms.sort_by(f64::total_cmp);
    let p99 = ms[(ms.len() * 99 / 100).min(ms.len() - 1)];
    let giay = t0.elapsed().as_secs_f64();
    println!("gd_8_1: {giay:.2} s, {} khung UI, ms/khung trung vị {:.2}, p99 {p99:.2}", ms.len(), ms[ms.len() / 2]);
    assert!(giay <= 20.0, "kịch bản {giay:.1} s > 20 s");
}

/// RGBA → RGB (dạng `ti_le_lech` / BMP dùng).
fn rgb(a: &xuong_ve::kieu::AnhRgba8) -> Vec<u8> {
    a.dl.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

/// Ghi ảnh ứng viên (tên mới); có ảnh chuẩn đã duyệt thì so ≤ 0,5 %.
fn so_anh_chuan(a: &xuong_ve::kieu::AnhRgba8) {
    let rgb = rgb(a);
    let goc = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let thu_muc = goc.join("../../kiem/anh_moi/gd_8_1");
    std::fs::create_dir_all(&thu_muc).unwrap();
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let moi = thu_muc.join(format!("kich_ban_gia_{s}.bmp"));
    if !moi.exists() {
        std::fs::write(&moi, xuong_ve::chup::bmp(a.rong, a.cao, &rgb)).unwrap();
    }
    // ứng viên nền/sàn MỚI (NEN_APP) để người dùng duyệt: tên mới, không ghi đè ảnh cũ
    let cho_duyet = goc.join("../../kiem/anh_moi/cho_duyet");
    let v2 = cho_duyet.join("gd_8_1_kich_ban_gia_v2.bmp");
    if std::fs::create_dir_all(&cho_duyet).is_ok() && !v2.exists() {
        std::fs::write(&v2, xuong_ve::chup::bmp(a.rong, a.cao, &rgb)).unwrap();
    }
    let Ok(byte) = std::fs::read(goc.join(ANH_CHUAN)) else {
        println!("gd_8_1: CHƯA CÓ ẢNH CHUẨN {ANH_CHUAN} — ảnh ứng viên {}", moi.display());
        return;
    };
    let (r, c, chuan) = xuong_ve::chup::doc_bmp(&byte).unwrap();
    assert_eq!((r, c), (a.rong, a.cao), "cỡ ảnh chuẩn khác");
    let lech = xuong_ve::chup::ti_le_lech(&rgb, &chuan, 8) * 100.0;
    println!("gd_8_1: lệch ảnh chuẩn {lech:.4} %");
    assert!(lech <= 0.5, "lệch ảnh chuẩn {lech} % > 0,5 %");
}
