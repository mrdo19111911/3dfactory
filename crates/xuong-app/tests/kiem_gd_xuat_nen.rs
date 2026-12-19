//! Kiểm độc lập (đợt 10): nút Xuất chạy NỀN (`ung_dung_xuat_nen.rs`). Dữ liệu GIẢ. Thư mục thử: nhiệt thời hệ thống.
//! Số đo ghi ra stdout (`[dot10_nen] …`); chạy `-- --nocapture` để xem.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_kieu::kieu::{LoiKieu, MayHinhNguoi, NhanVat, ThanhTruot, TuyChonDung, Vec3};
use xuong_app::ung_dung::UngDungXuong;
use xuong_app::ung_dung_xuat_nen::DANG_XUAT;
use xuong_bang::kieu::DangXuat;

fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem10_nen_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn tep_trong(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(p).map(|d| d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Máy người có một thanh "x" thật sự làm đổi nhân vật (dời mọi đỉnh theo x mét).
struct MayDoi {
    nv: NhanVat,
    thanh: Vec<ThanhTruot>,
    x: f32,
}

impl MayHinhNguoi for MayDoi {
    fn thanh(&self) -> &[ThanhTruot] {
        &self.thanh
    }
    fn gia_tri(&self, _k: usize) -> f32 {
        self.x
    }
    fn dat_thanh(&mut self, _k: usize, x: f32) {
        self.x = x.clamp(0.0, 1.0);
    }
    fn thanh_doi_xuong(&self, _k: usize) -> bool {
        true
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.nv.tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        ra.clear();
        ra.extend(self.nv.dinh.iter().map(|p| *p + Vec3::new(self.x, 0.0, 0.0)));
    }
    fn dung_nhan_vat(&self, _tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        let mut nv = self.nv.clone();
        nv.dinh.iter_mut().for_each(|p| p.x += self.x);
        Ok(nv)
    }
}

fn app_nen(thu_muc: &Path, nen: bool) -> UngDungXuong {
    let t = ThanhTruot { ten: "x".into(), nho_nhat: 0.0, lon_nhat: 1.0, mac_dinh: 0.0, nhom: "T".into() };
    let may = MayDoi { nv: xuong_vrm::gia::nhan_vat_a(), thanh: vec![t], x: 0.0 };
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(may), "máy đổi"), None);
    u.thu_muc_xuat = Some(thu_muc.to_path_buf());
    u.xuat_nen.bat = nen;
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    u
}

fn tb(u: &UngDungXuong) -> String {
    u.thong_bao_xuat.clone().unwrap_or_default()
}

#[test]
fn bam_khong_chan_luong_goi_va_ra_dung_mot_tep() {
    let (t1, t2) = (thu("dongbo"), thu("nen"));
    let mut a = app_nen(&t1, false);
    let mut u = app_nen(&t2, true);
    let t0 = Instant::now();
    a.bam_xuat(DangXuat::Glb);
    let dong_bo = t0.elapsed().as_secs_f64() * 1e3;
    let t0 = Instant::now();
    u.bam_xuat(DangXuat::Glb);
    let nen = t0.elapsed().as_secs_f64() * 1e3;
    println!("[dot10_nen] bấm đồng bộ {dong_bo:.2} ms, bấm nền {nen:.2} ms");
    assert!(u.dang_xuat_nen(), "sau khi bấm phải đang xuất");
    assert_eq!(tb(&u), DANG_XUAT);
    assert!(nen < dong_bo * 0.5 || nen < 2.0, "bấm nền {nen:.2} ms không nhẹ hơn đồng bộ {dong_bo:.2} ms");
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    assert!(tb(&u).starts_with("đã xuất"), "{}", tb(&u));
    let ds = tep_trong(&t2);
    assert_eq!(ds.len(), 1, "{ds:?}");
    assert_eq!(std::fs::read(t1.join(&tep_trong(&t1)[0])).unwrap(), std::fs::read(t2.join(&ds[0])).unwrap(), "nền và đồng bộ phải ra cùng byte");
}

#[test]
fn bam_nam_lan_lien_tiep_dung_mot_tep_va_bao_dang_xuat() {
    let t = thu("nam_lan");
    let mut u = app_nen(&t, true);
    u.bam_xuat(DangXuat::Glb);
    for lan in 2..=5 {
        u.bam_xuat(DangXuat::Glb);
        assert!(tb(&u).contains("đang xuất"), "lần {lan}: {}", tb(&u));
    }
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    let ds = tep_trong(&t);
    assert_eq!(ds.len(), 1, "5 lần bấm phải ra đúng 1 tệp: {ds:?}");
    assert!(ds[0].ends_with(".glb"));
    // sau khi xong bấm lại được: tệp thứ hai tên mới, tệp đầu giữ nguyên
    let byte1 = std::fs::read(t.join(&ds[0])).unwrap();
    u.bam_xuat(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    assert_eq!(tep_trong(&t).len(), 2);
    assert_eq!(std::fs::read(t.join(&ds[0])).unwrap(), byte1);
    // một lần bấm qua lệnh giao diện (đường thật của nút) cũng chạy nền
    u.xu_ly(&[Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
    assert!(u.dang_xuat_nen());
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    assert_eq!(tep_trong(&t).len(), 3);
}

#[test]
fn loi_ghi_ve_bang_loi_khong_tep_va_bam_lai_duoc() {
    let t = thu("loi");
    let chan = t.join("la_tep");
    std::fs::write(&chan, b"x").unwrap();
    let mut u = app_nen(&chan, true); // thư mục xuất là một TỆP → không tạo được
    let truoc = u.nhat_ky.so_loi();
    u.bam_xuat(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    assert!(u.nhat_ky.so_loi() > truoc, "lỗi phải vào nhật ký");
    assert!(!tb(&u).starts_with("đã xuất"), "{}", tb(&u));
    assert_eq!(std::fs::read(&chan).unwrap(), b"x");
    assert!(!u.dang_xuat_nen(), "sau lỗi nút phải mở lại");
    // đổi sang thư mục tốt → xuất được
    u.thu_muc_xuat = Some(t.join("tot"));
    u.bam_xuat(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    assert_eq!(tep_trong(&t.join("tot")).len(), 1);
}

#[test]
fn thoat_app_khi_dang_xuat_khong_de_tep_tam_hay_tep_hong() {
    let t = thu("thoat");
    let mut u = app_nen(&t, true);
    u.bam_xuat(DangXuat::Vrm);
    drop(u); // thoát ngay khi luồng nền đang chạy (tiến trình test còn sống nên luồng chạy nốt)
    let t0 = Instant::now();
    while !tep_trong(&t).iter().any(|n| n.ends_with(".vrm")) && t0.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(2));
    }
    std::thread::sleep(Duration::from_millis(200));
    let ds = tep_trong(&t);
    assert!(ds.iter().all(|n| !n.ends_with(".tam")), "còn tệp tạm: {ds:?}");
    let byte = std::fs::read(t.join(ds.iter().find(|n| n.ends_with(".vrm")).expect("không ra tệp vrm"))).unwrap();
    assert!(xuong_kiem_vrm::chay::kiem_byte(&byte).iter().all(|l| l.muc != xuong_kiem_vrm::kieu::Muc::Loi));
}

#[test]
fn du_an_doi_ngay_sau_khi_bam_tep_ra_la_ban_luc_bam() {
    let (t1, t2, t3) = (thu("goc"), thu("nen"), thu("sau"));
    // đáp án: xuất đồng bộ bản lúc bấm
    let mut a = app_nen(&t1, false);
    a.bam_xuat(DangXuat::Glb);
    let goc = std::fs::read(t1.join(&tep_trong(&t1)[0])).unwrap();
    // nền: bấm rồi LẬP TỨC đổi thanh x và tính lại
    let mut u = app_nen(&t2, true);
    let mut k = Khung::moi();
    u.bam_xuat(DangXuat::Glb);
    u.xu_ly(&[dat("x", 1.0)]);
    k.on_dinh(&mut u);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    let nen = std::fs::read(t2.join(&tep_trong(&t2)[0])).unwrap();
    assert_eq!(nen, goc, "tệp nền phải là bản lúc bấm, không lẫn bản sau khi đổi");
    // bản sau khi đổi có khác thật (nếu không, phép thử vô nghĩa)
    u.thu_muc_xuat = Some(t3.clone());
    u.bam_xuat(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(30)));
    let sau = std::fs::read(t3.join(&tep_trong(&t3)[0])).unwrap();
    assert_ne!(sau, goc, "đổi thanh x không làm đổi tệp xuất: phép thử vô nghĩa");
}

/// LỖI ĐÃ NGHI (đợt 10): nút Xuất chọn tên "chưa tồn tại" rồi ghi bằng `CachXuat::default()` (`cho_de = true` → `rename` đè).
/// Hai ứng dụng (hai tiến trình app, hoặc app + luồng khác) cùng thư mục bấm cùng lúc cùng chọn `x.glb` → một tệp bị đè.
/// Đánh `ignore` vì đỏ có chủ ý; chạy bằng `-- --ignored`. Mỗi vòng đo số tệp: đúng = 2.
#[test]
fn hai_ung_dung_cung_thu_muc_bam_cung_luc_khong_de_nhau() {
    let mut mat = 0;
    for _ in 0..30 {
        let t = thu("dua");
        let (mut a, mut b) = (app_nen(&t, true), app_nen(&t, true));
        a.bam_xuat(DangXuat::Glb); // hai luồng nền khởi động sát nhau; mỗi luồng chọn tên rồi mới dựng byte (vài ms)
        b.bam_xuat(DangXuat::Glb);
        a.cho_xuat_nen_xong(Duration::from_secs(30));
        b.cho_xuat_nen_xong(Duration::from_secs(30));
        let n = tep_trong(&t).iter().filter(|x| x.ends_with(".glb")).count();
        println!("[dot10_nen] đua: {n} tệp .glb (đúng = 2)");
        mat += usize::from(n < 2);
    }
    assert_eq!(mat, 0, "{mat}/30 vòng mất một tệp do hai lần xuất đè nhau");
}
