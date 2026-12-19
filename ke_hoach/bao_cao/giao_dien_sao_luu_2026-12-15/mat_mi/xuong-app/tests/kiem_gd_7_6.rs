//! GD-7.6 động tác + nút xuất GLB/VRM — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả). Người giả VRM `xuong_vrm::gia::nhan_vat_a` (không người thật).
//! Chấm: tư thế app = lấy mẫu lõi ≤ 1e-6 với giây cực đoan (âm, vượt độ dài, 1e30); xoay tay suy biến; clip lạ / khung thiếu xương;
//! dồn dập đổi clip thì huỷ thế hệ; xuất GLB/VRM đọc lại (xuong-glb, xuong-kiem-vrm), đè tệp, đuôi lạ, thư mục không có, đường dẫn có dấu;
//! xuất KHI CÒN ĐANG TÍNH. Phần xuất tóc/vải chưa có (tầng giả) — ghi số đo, không chấm.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use xuong_app::ghep::dong_clip::{KhoClipDong, FPS};
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::{KhoClip, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::ClipXem;
use xuong_dong::kieu::ThamSo;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{lay_mau_nghi, ma_tran_da, nghi_cuc_bo, sang_hoat_anh, the_gioi, ChuyenDong, Mat4, NhanVat, TuThe};

fn thu_muc(ten: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot7/gd_7_6").join(ten);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn app_vrm() -> (UngDungXuong, Khung, NhanVat) {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv.clone())), "người giả VRM");
    n.clip = Box::new(KhoClipDong::moi(Some(&nv.khung)));
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k, nv)
}

fn chon(u: &mut UngDungXuong, k: &mut Khung, clip: &str, giay: f32) {
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(clip.into()) }, Lenh::DatGiay(giay)]);
    k.on_dinh(u);
}

/// Ma trận da tham chiếu: DONG sinh → `sang_hoat_anh` → `lay_mau_nghi` (hàm lấy mẫu của lõi) → thế giới → ma trận da.
fn mtd_ref(nv: &NhanVat, cd: &ChuyenDong, g: f32) -> Vec<Mat4> {
    let mut tt = TuThe::default();
    lay_mau_nghi(&nghi_cuc_bo(&nv.khung), nv.hinh.len(), &sang_hoat_anh(nv, cd), g, &mut tt);
    let (mut tg, mut m) = (Vec::new(), Vec::new());
    the_gioi(&nv.khung, &tt, &mut tg);
    ma_tran_da(&nv.khung, &tg, &mut m);
    m
}

fn lech_mat(a: &[Mat4], b: &[Mat4]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (*x - *y).to_cols_array().iter().fold(0.0f32, |m, v| m.max(v.abs()))).fold(0.0, f32::max)
}

#[test]
fn tu_the_khop_loi_voi_giay_cuc_doan_va_7_dong_tac() {
    let (mut u, mut k, nv) = app_vrm();
    let ds = xuong_dong_tac::dang_ky::danh_sach();
    assert_eq!(u.xem.chuyen_dong.clip.len(), 7);
    let mut xau = Vec::new();
    for b in &ds {
        let cd = b.sinh(&nv.khung, &ThamSo::moi(FPS)).unwrap().cd;
        let dai = cd.so_khung as f32 / cd.fps;
        for g in [0.0, dai * 0.5, dai, dai * 1.0001, dai * 3.7, 123456.0, -0.5, -dai * 2.3, 1e30, f32::MAX, 1e-30] {
            chon(&mut u, &mut k, b.ten(), g);
            let mtd = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
            let l = lech_mat(&mtd, &mtd_ref(&nv, &cd, g));
            if !(l <= 1e-6) || mtd.iter().any(|m| !m.is_finite()) {
                xau.push(format!("{} giây {g:e}: lệch {l:e} (hữu hạn: {})", b.ten(), mtd.iter().all(|m| m.is_finite())));
            }
        }
    }
    println!("[kiem_7_6] 7 động tác × 11 giây cực đoan: {} ca xấu", xau.len());
    assert!(xau.is_empty(), "{xau:#?}");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn clip_la_va_khung_thieu_xuong_bao_loi_khong_sap() {
    let (mut u, mut k, _) = app_vrm();
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some("khong_co_dong_tac_nay".into()) }]);
    let ok = u.cho_tinh_xong(HAN);
    k.chay(&mut u);
    assert!(ok && u.nhat_ky.so_loi() >= 1, "clip lạ phải báo lỗi (xong={ok}, lỗi={})", u.nhat_ky.so_loi());
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: None }]);
    assert!(cho(&mut u, &mut k), "bỏ clip phải tính lại được");
    assert!(u.do_thi.ban().iter().all(|t| *t == TangId::Ve));
    // KHUNG THIẾU XƯƠNG VRM (ống 4 xương) + 7 động tác thật: mỗi động tác phải Err có tên xương, app không sập
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nhan_vat_gia(12, 25))), "ống 4 xương");
    n.clip = Box::new(KhoClipDong::moi(None));
    let mut u2 = UngDungXuong::moi_ghep(n, None);
    let mut k2 = Khung::moi();
    k2.on_dinh(&mut u2);
    for b in xuong_dong_tac::dang_ky::danh_sach() {
        u2.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(b.ten().into()) }]);
        assert!(u2.cho_tinh_xong(HAN), "{}: treo", b.ten());
        k2.chay(&mut u2);
    }
    let loi = u2.nhat_ky.xem().loi;
    println!("[kiem_7_6] khung thiếu xương: {} lỗi, ví dụ: {:?}", loi.len(), loi.first());
    assert!(loi.len() >= 7, "mỗi động tác không chạy được phải có 1 lỗi");
}

#[test]
fn xoay_tay_suy_bien_khong_lam_hong_tu_the() {
    let (mut u, mut k, nv) = app_vrm();
    let ten = nv.khung.xuong[3].ten.clone();
    let mtd0 = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
    for q in [Quat::from_xyzw(0.0, 0.0, 0.0, 0.0), Quat::from_xyzw(1e-30, 0.0, 0.0, 0.0), Quat::from_xyzw(1e30, 1e30, 0.0, 0.0), Quat::from_xyzw(5.0, 0.0, 0.0, 0.0)] {
        u.xu_ly(&[Lenh::XoayXuong { xuong: ten.clone(), cu: None, moi: Some(q) }]);
        k.on_dinh(&mut u);
        let mtd = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
        let hu = mtd.iter().any(|m| !m.is_finite());
        println!("[kiem_7_6] xoay tay {q:?}: ma trận hữu hạn {}; lệch so nghỉ {:e}", !hu, lech_mat(&mtd, &mtd0));
        assert!(!hu, "quaternion {q:?} làm ma trận da NaN/∞");
    }
    for ten in ["", "khong_co_xuong", &"x".repeat(5000)] {
        u.xu_ly(&[Lenh::XoayXuong { xuong: ten.into(), cu: None, moi: Some(Quat::from_rotation_x(0.3)) }]);
        k.on_dinh(&mut u);
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Kho clip chậm + đếm.
struct ClipCham {
    trong: KhoClipDong,
    dem: Arc<AtomicUsize>,
}

impl KhoClip for ClipCham {
    fn danh_muc(&self) -> Vec<ClipXem> {
        self.trong.danh_muc()
    }
    fn chuyen_dong(&mut self, ten: &str, nv: &NhanVat) -> Result<Arc<ChuyenDong>, String> {
        self.dem.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(5));
        self.trong.chuyen_dong(ten, nv)
    }
}

#[test]
fn don_dap_300_lenh_doi_clip_huy_the_he() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let dem = Arc::new(AtomicUsize::new(0));
    let mut n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv.clone())), "người giả VRM");
    n.clip = Box::new(ClipCham { trong: KhoClipDong::moi(Some(&nv.khung)), dem: dem.clone() });
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let ten: Vec<String> = xuong_dong_tac::dang_ky::danh_sach().iter().map(|b| b.ten().to_string()).collect();
    for i in 0..300 {
        u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(ten[i % 7].clone()) }, Lenh::DatGiay(i as f32 * 0.01)]);
        if i % 5 == 0 {
            k.chay(&mut u);
        }
    }
    assert!(cho(&mut u, &mut k));
    let lan = dem.load(Ordering::SeqCst);
    println!("[kiem_7_6] 300 lệnh đổi clip dồn dập: sinh động tác {lan} lần");
    assert!(lan < 200, "{lan}/300 lần — không huỷ thế hệ cũ");
    let b = &xuong_dong_tac::dang_ky::danh_sach()[299 % 7];
    let cd = b.sinh(&nv.khung, &ThamSo::moi(FPS)).unwrap().cd;
    let l = lech_mat(&u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap(), &mtd_ref(&nv, &cd, 2.99));
    assert!(l <= 1e-6, "kết quả cuối không phải của lệnh cuối (lệch {l:e})");
}

#[test]
fn xuat_glb_vrm_doc_lai_de_tep_duoi_la_duong_dan() {
    let (mut u, mut k, nv) = app_vrm();
    let ten = xuong_dong_tac::dang_ky::danh_sach()[1].ten().to_string();
    chon(&mut u, &mut k, &ten, 0.4);
    let d = thu_muc("xuat");
    let glb = d.join(format!("nguoi_{}.glb", std::process::id()));
    let kq = u.xuat_tep(&glb).unwrap();
    let doc = xuong_glb::kieu::doc_tep(&glb).unwrap();
    assert_eq!((doc.nhan_vat.dinh.len(), doc.nhan_vat.khung.so_xuong(), doc.hoat_anh.len()), (nv.dinh.len(), nv.khung.so_xuong(), 1));
    println!("[kiem_7_6] glb {} byte, {} cảnh báo", kq.byte.len(), kq.canh_bao.len());
    // đè tệp có sẵn (nội dung cũ KHÔNG được mất nếu xuất lỗi; xuất tốt thì thay hẳn, không để .tam)
    let truoc = std::fs::read(&glb).unwrap();
    u.xuat_tep(&glb).unwrap();
    assert_eq!(std::fs::read(&glb).unwrap(), truoc, "xuất lại cùng trạng thái phải ra cùng byte (tất định)");
    let con_tam: Vec<_> = std::fs::read_dir(&d).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().ends_with(".tam")).collect();
    assert!(con_tam.is_empty(), "còn tệp .tam: {con_tam:?}");
    // vrm + kiem-vrm
    let vrm = d.join(format!("nguoi_{}.vrm", std::process::id()));
    let kq = u.xuat_tep(&vrm).unwrap();
    let loi: Vec<_> = xuong_kiem_vrm::chay::kiem_byte(&kq.byte).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).collect();
    assert!(loi.is_empty(), "kiem-vrm: {loi:?}");
    // đường dẫn có dấu + khoảng trắng + đuôi viết hoa
    let dau = d.join(format!("tệp xuất có dấu {}.GLB", std::process::id()));
    u.xuat_tep(&dau).unwrap();
    assert!(xuong_glb::kieu::doc_tep(&dau).is_ok());
    // lỗi: đuôi lạ, không đuôi, thư mục đích không có, đích là thư mục
    let n0 = u.nhat_ky.so_loi();
    for p in [d.join("a.obj"), d.join("khong_duoi"), d.join("khong_co_thu_muc").join("a.glb"), d.clone()] {
        assert!(u.xuat_tep(&p).is_err(), "{p:?} phải Err");
    }
    assert_eq!(u.nhat_ky.so_loi(), n0 + 4, "mỗi lỗi xuất phải vào nhật ký");
    assert!(!d.join("khong_co_thu_muc").exists(), "xuất lỗi không được tạo thư mục");
    assert!(std::fs::read_dir(&d).unwrap().filter_map(|e| e.ok()).all(|e| !e.file_name().to_string_lossy().ends_with(".tam")), "xuất lỗi để lại .tam");
}

/// Xuất ngay sau khi đổi thanh, TRƯỚC khi tầng tính xong: `xuat_tep` đọc `kho` cũ → phải Err ("đang tính") hoặc ra bản MỚI; ra bản CŨ lặng lẽ là sai.
#[test]
fn xuat_khi_con_dang_tinh_khong_duoc_ra_ban_cu_lang_le() {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let x_cu = u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap().dinh.iter().map(|p| p.x).fold(f32::MIN, f32::max);
    u.xu_ly(&[dat("dai_tay", 1.2)]); // dài thêm 20 % → x lớn nhất đổi
    let glb = thu_muc("xuat").join(format!("dang_tinh_{}.glb", std::process::id()));
    let r = u.xuat_tep(&glb);
    let kq = match &r {
        Err(e) => format!("Err: {e}"),
        Ok(_) => {
            let x = xuong_glb::kieu::doc_tep(&glb).unwrap().nhan_vat.dinh.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            format!("Ok, x lớn nhất trong tệp {x:.3} (bản cũ {x_cu:.3})")
        }
    };
    println!("[kiem_7_6] xuất ngay sau khi đổi thanh (đang tính: {}): {kq}", u.dang_tinh());
    if r.is_ok() {
        let x = xuong_glb::kieu::doc_tep(&glb).unwrap().nhan_vat.dinh.iter().map(|p| p.x).fold(f32::MIN, f32::max);
        assert!((x - x_cu).abs() > 1e-3, "xuất ra BẢN CŨ mà không báo ({x:.3} = {x_cu:.3}) trong khi tầng đang tính");
    }
    assert!(cho(&mut u, &mut k));
    // sau khi tính xong thì ra bản mới
    u.xuat_tep(&glb).unwrap();
    let x = xuong_glb::kieu::doc_tep(&glb).unwrap().nhan_vat.dinh.iter().map(|p| p.x).fold(f32::MIN, f32::max);
    assert!((x - x_cu).abs() > 1e-3);
}

/// Ghi số đo: tóc/vải đang chọn KHÔNG vào tệp xuất (tầng giả, `vat_lieu: &[]`, chỉ nhân vật + clip) — phần chờ miền TOC/VAI/XUAT.
#[test]
fn ghi_so_do_toc_vai_khong_vao_tep_xuat() {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some("toc_gia_dai".into()) }, Lenh::MacDo { id: "tay_ao_gia".into(), mac: true }]);
    k.on_dinh(&mut u);
    let glb = thu_muc("xuat").join(format!("co_toc_ao_{}.glb", std::process::id()));
    u.xuat_tep(&glb).unwrap();
    let doc = xuong_glb::kieu::doc_tep(&glb).unwrap();
    let nv_dinh = u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap().dinh.len();
    println!("[kiem_7_6] cảnh có tóc ({} đỉnh) + áo ({} đỉnh); GLB chỉ có {} đỉnh (= thân {nv_dinh}) → tóc/áo KHÔNG được xuất", u.kho[&TangId::Toc].luoi.iter().map(|l| l.vi_tri.len()).sum::<usize>(), u.kho[&TangId::Vai].luoi.iter().map(|l| l.vi_tri.len()).sum::<usize>(), doc.nhan_vat.dinh.len());
}
