//! GD-7.1 thân + khung — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả). Lệnh → tầng bẩn đúng tập → tính lại → cảnh đổi; hoàn tác/làm
//! lại; huỷ theo thế hệ khi lệnh dồn dập; máy người xấu (panic/Err/NaN/lưới ngắn) và tệp `--nguon` hỏng không làm sập app.
//! Chạy: `cargo test -p xuong-app --offline --test kiem_gd_7_1 -- --test-threads=1 --nocapture` (tệp thử ở `kiem/anh_moi/kiem_dot7/gd_7_1/`).
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::collections::BTreeSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::Arc;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};

fn app() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k)
}

fn tat_ca() -> BTreeSet<TangId> {
    TangId::TAT_CA.into_iter().collect()
}

#[test]
fn tap_ban_dung_theo_thanh_co_doi_xuong_hay_khong() {
    let (mut u, mut k) = app();
    let xuong0 = u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap();
    // "phinh" không đổi khung: Xuong, Dong KHÔNG bẩn; Da/Toc/Vai/Mat/GanDa (đọc Than trực tiếp) bẩn
    u.xu_ly(&[dat("phinh", 0.7)]);
    let mong: BTreeSet<_> = [TangId::Than, TangId::Da, TangId::Mat, TangId::Toc, TangId::Vai, TangId::GanDa, TangId::Ve].into();
    assert_eq!(tap(&u), mong, "thanh không đổi xương");
    k.on_dinh(&mut u);
    assert!(Arc::ptr_eq(&xuong0, u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap()), "Xuong bị tính lại dù thanh không đổi xương");
    // "dai_tay" đổi khung: mọi tầng bẩn, nhân vật mới
    u.xu_ly(&[dat("dai_tay", 1.15)]);
    assert_eq!(tap(&u), tat_ca(), "thanh đổi xương");
    k.on_dinh(&mut u);
    assert!(!Arc::ptr_eq(&xuong0, u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap()));
    // lệnh không đổi gì (cùng giá trị / tên thanh lạ) không làm bẩn
    u.xu_ly(&[dat("dai_tay", 1.15), dat("khong_co_thanh_nay", 3.0)]);
    let ban = tap(&u);
    println!("[kiem_7_1] sau lệnh trùng + thanh lạ, tầng bẩn: {ban:?}");
    k.on_dinh(&mut u);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn luoi_va_khung_khop_may_truc_tiep() {
    let (mut u, mut k) = app();
    let mut may = NguonGhep::gia().may_nguoi;
    for (x, y) in [(1.1f32, 0.3f32), (0.85, 1.0), (1.0, 0.0), (1.2, 0.55)] {
        u.xu_ly(&[dat("dai_tay", x), dat("phinh", y)]);
        k.on_dinh(&mut u);
        may.dat_thanh(0, x);
        may.dat_thanh(1, y);
        let mut ref_ = Vec::new();
        may.luoi_nghi(&mut ref_);
        let ung = u.kho[&TangId::Than].du_lieu.dinh_nghi.as_ref().unwrap();
        assert!(lech(&ref_, ung) <= 1e-6, "lưới nghỉ lệch ({x}, {y})");
        let nv = may.dung_nhan_vat(&TuyChonDung::default()).unwrap();
        let nv_app = u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap();
        assert_eq!(nv_app.khung.so_xuong(), nv.khung.so_xuong());
        assert!(lech(&nv.dinh, &nv_app.dinh) <= 1e-6);
        let (ten, doan) = (&u.kho[&TangId::Xuong].ten_doan, &u.kho[&TangId::Xuong].doan);
        assert_eq!((ten.len(), doan.len()), (nv.khung.so_xuong(), nv.khung.so_xuong()));
        assert_eq!(ten.iter().collect::<BTreeSet<_>>().len(), ten.len(), "tên xương trùng");
        // cảnh nhận đúng lưới GanDa (ở tư thế nghỉ = lưới nghỉ cộng nút gạt không đổi)
        assert!(!u.kho[&TangId::GanDa].luoi.is_empty());
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn hoan_tac_lam_lai_chuoi_dung_tung_bit() {
    let (mut u, mut k) = app();
    let goc = vi_tri(&u, TangId::GanDa);
    let lenh = [dat("dai_tay", 1.2), dat("phinh", 0.9), dat("dai_tay", 0.8), dat("phinh", 0.1), dat("dai_tay", 1.05)];
    for l in &lenh {
        u.xu_ly(std::slice::from_ref(l));
        k.on_dinh(&mut u);
    }
    let cuoi = vi_tri(&u, TangId::GanDa);
    let du_an_cuoi = u.du_an.clone();
    for _ in 0..lenh.len() {
        assert!(u.hoan_tac());
        k.on_dinh(&mut u);
    }
    assert_eq!(u.du_an, DuAn::default(), "hoàn tác hết phải về dự án mặc định từng bit");
    assert!(lech(&goc, &vi_tri(&u, TangId::GanDa)) <= 1e-6, "lưới sau hoàn tác hết ≠ lưới ban đầu");
    assert!(!u.hoan_tac(), "hết bước");
    for _ in 0..lenh.len() {
        assert!(u.lam_lai());
        k.on_dinh(&mut u);
    }
    assert_eq!(u.du_an, du_an_cuoi);
    assert!(lech(&cuoi, &vi_tri(&u, TangId::GanDa)) <= 1e-6);
}

#[test]
fn don_dap_300_lenh_huy_theo_the_he_chi_con_ket_qua_cuoi() {
    // máy cố tình chậm 4 ms mỗi lần dựng khung: 300 lệnh dồn dập thì thợ phải BỎ các thế hệ cũ
    let mut m = MayThu::moi(Hong::Khong);
    m.cham_ms = 4;
    let dem = m.dem.clone();
    let mut u = app_may(m);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    let (lan0, t) = (dem.load(std::sync::atomic::Ordering::SeqCst), std::time::Instant::now());
    for i in 0..300 {
        u.xu_ly(&[dat("x", 0.05 + 0.85 * ((i * 37 % 100) as f32 / 99.0)), dat("y", (i % 10) as f32 / 10.0)]);
        if i % 3 == 0 {
            k.chay(&mut u);
        }
    }
    let (x, y) = (u.du_an.than["x"], u.du_an.than["y"]);
    assert!(cho(&mut u, &mut k), "không tính xong; {:?}", u.nhat_ky.xem());
    let lan = dem.load(std::sync::atomic::Ordering::SeqCst) - lan0;
    println!("[kiem_7_1] 300 lệnh dồn dập: dựng khung {lan} lần (thay vì 300), {:.0} ms tới ổn định", t.elapsed().as_secs_f64() * 1e3);
    assert!(lan < 150, "dựng khung {lan}/300 lần: thợ không bỏ thế hệ cũ");
    let mut ref_ = Vec::new();
    let mut may = MayThu::moi(Hong::Khong);
    may.dat_thanh(0, x);
    may.dat_thanh(1, y);
    may.luoi_nghi(&mut ref_);
    assert!(lech(&ref_, u.kho[&TangId::Than].du_lieu.dinh_nghi.as_ref().unwrap()) <= 1e-6, "kết quả hiện ra KHÔNG phải của lệnh cuối");
    assert_eq!(u.kho[&TangId::Xuong].the_he, u.do_thi.the_he(), "kết quả cuối không mang thế hệ mới nhất");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

fn tep_hong(ten: &str, noi_dung: &[u8]) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot7/gd_7_1");
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(ten);
    std::fs::write(&p, noi_dung).unwrap();
    p
}

#[test]
fn nguon_tep_hong_khong_sap_va_app_van_chay() {
    let mut ngau = 0x9E3779B9u32;
    let rac: Vec<u8> = (0..4096).map(|_| { ngau ^= ngau << 13; ngau ^= ngau >> 17; ngau ^= ngau << 5; ngau as u8 }).collect();
    let mut zip_cut = b"PK\x03\x04\x14\x00\x00\x00\x00\x00".to_vec();
    zip_cut.extend_from_slice(&rac[..200]);
    let mut zip_cuoi = b"PK\x05\x06".to_vec();
    zip_cuoi.extend_from_slice(&[0u8; 18]);
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot7/gd_7_1");
    let ca: Vec<(&str, PathBuf)> = vec![
        ("không tồn tại", d.join("khong_co_tep_nay.npz")),
        ("rỗng", tep_hong("rong.npz", b"")),
        ("rác 4 KB", tep_hong("rac.npz", &rac)),
        ("zip cụt", tep_hong("zip_cut.npz", &zip_cut)),
        ("zip rỗng (chỉ EOCD)", tep_hong("zip_rong.npz", &zip_cuoi)),
        ("là thư mục", d.clone()),
        ("tên có dấu + khoảng trắng", tep_hong("tệp hỏng có dấu.npz", b"x")),
    ];
    for (ten, p) in ca {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut u = UngDungXuong::moi_tu_nguon(&p, None);
            let mut k = Khung::moi();
            let ok = u.cho_tinh_xong(HAN);
            k.chay(&mut u);
            // app vẫn dùng được: đổi thanh + tính lại
            u.xu_ly(&[dat("dai_tay", 1.1)]);
            let ok2 = u.cho_tinh_xong(HAN);
            (ok, ok2, u.nhat_ky.so_loi(), u.kho.contains_key(&TangId::GanDa))
        }));
        println!("[kiem_7_1] tệp hỏng '{ten}': {r:?}");
        let (ok, ok2, so_loi, co) = r.unwrap_or_else(|_| panic!("'{ten}': PANIC khi mở tệp nguồn hỏng"));
        assert!(ok && ok2 && co, "'{ten}': app không tính được sau khi mở tệp hỏng");
        assert!(so_loi >= 1, "'{ten}': tệp hỏng mà không báo lỗi");
    }
}

/// Máy người báo lỗi / panic / trả dữ liệu xấu khi x > 0,9: app không sập; sau khi kéo về giá trị tốt phải TÍNH LẠI ĐƯỢC.
fn thu_hong(h: Hong) -> (bool, bool, usize) {
    let mut u = app_thu(h);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    u.xu_ly(&[dat("x", 0.95)]);
    let ok_hong = u.cho_tinh_xong(HAN);
    k.chay(&mut u);
    let so_loi_hong = u.nhat_ky.so_loi();
    u.xu_ly(&[dat("x", 0.3), dat("y", 0.5)]);
    let ok_tot = u.cho_tinh_xong(HAN);
    k.chay(&mut u);
    let hoi_phuc = ok_tot && u.do_thi.ban().iter().all(|t| *t == TangId::Ve) && u.kho[&TangId::Xuong].the_he == u.do_thi.the_he();
    (ok_hong, hoi_phuc, so_loi_hong)
}

#[test]
fn may_nguoi_hong_khong_sap_app_va_phuc_hoi() {
    let mut sai = Vec::new();
    for h in [Hong::ErrDung, Hong::PanicDung, Hong::PanicLuoi, Hong::NanLuoi, Hong::LuoiNgan, Hong::NhanVatNgan] {
        let r = catch_unwind(AssertUnwindSafe(|| thu_hong(h)));
        println!("[kiem_7_1] máy hỏng {h:?}: {r:?}  (ok_khi_hỏng, hồi_phục, số lỗi ghi)");
        match r {
            Err(_) => sai.push(format!("{h:?}: PANIC lọt ra app")),
            Ok((_, hoi_phuc, so_loi)) => {
                if matches!(h, Hong::ErrDung | Hong::PanicDung | Hong::PanicLuoi) && so_loi == 0 {
                    sai.push(format!("{h:?}: lỗi không được ghi"));
                }
                if !hoi_phuc {
                    sai.push(format!("{h:?}: kéo về giá trị tốt rồi vẫn KHÔNG tính lại được (app kẹt)"));
                }
            }
        }
    }
    assert!(sai.is_empty(), "{sai:#?}");
}

#[test]
fn nguon_gia_voi_may_nguoi_trong_khong_sap() {
    // máy không thanh nào, lưới rỗng: các tầng phải trả Err/trống, không panic
    let mut nv = xuong_kieu::kieu::gia::nhan_vat_gia(3, 2);
    nv.tam.clear();
    nv.dinh.clear();
    nv.da = None;
    let mut u = app_nv(nv);
    let mut k = Khung::moi();
    let ok = u.cho_tinh_xong(HAN);
    k.chay(&mut u);
    println!("[kiem_7_1] nhân vật 0 đỉnh: xong={ok}, lỗi={:?}", u.nhat_ky.xem());
    assert!(ok);
}
