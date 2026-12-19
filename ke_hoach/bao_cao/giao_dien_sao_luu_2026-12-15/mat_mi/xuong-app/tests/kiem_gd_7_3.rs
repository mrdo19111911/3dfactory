//! GD-7.3 da (LBS/DQS/CoR qua trait lõi `GanDa`) — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả).
//! Chấm: đổi cách gắn = 1 lệnh = 1 bước hoàn tác, tập bẩn đúng, tầng Xuong/Than không tính lại; DQS/CoR khớp bộ DA gọi trực tiếp;
//! interface MỚI `DuAn::cai_dat` + `Lenh::DatCachGanDa` (lưu/mở, áp mẫu không xoá cài đặt, giá trị lạ bị từ chối có kiểu, hoàn tác);
//! nhân vật có da xấu không làm sập app; khung đủ ≤ 20 ms khi CoR tính nền: `cargo test --release -p xuong-app --offline --test kiem_gd_7_3`.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::collections::BTreeSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::{cach_gan_cua, CachGan};
use xuong_app::gia_ghep::CLIP_GIA;
use xuong_app::tep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_da::kieu::{GanCor, GanDqs};
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{GanDa, Hinh, Mat4, Vec3};

fn doi(c: CachGan) -> Lenh {
    Lenh::DatCachGanDa(match c {
        CachGan::Lbs => CachGanDa::Lbs,
        CachGan::Dqs => CachGanDa::Dqs,
        CachGan::Cor => CachGanDa::Cor,
    })
}

fn app_gap() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::DatGiay(0.5)]);
    k.on_dinh(&mut u);
    (u, k)
}

#[test]
fn doi_cach_mot_lenh_mot_buoc_tap_ban_dung_va_khong_tinh_lai_xuong() {
    let (mut u, mut k) = app_gap();
    let (xuong0, than0) = (u.kho[&TangId::Xuong].du_lieu.nhan_vat.clone().unwrap(), u.kho[&TangId::Than].the_he);
    let mong: BTreeSet<_> = [TangId::Da, TangId::Vai, TangId::GanDa, TangId::Ve].into();
    for c in [CachGan::Cor, CachGan::Dqs, CachGan::Lbs] {
        let buoc = u.lich_su.so_buoc_lui();
        u.xu_ly(&[doi(c)]);
        assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1, "{c:?}: không đúng 1 bước");
        assert_eq!(tap(&u), mong, "{c:?}: tập bẩn");
        k.on_dinh(&mut u);
        assert_eq!(cach_gan_cua(&u.du_an), c);
        assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, c, "tầng Da chưa chuẩn bị đúng cách");
    }
    assert!(Arc::ptr_eq(&xuong0, u.kho[&TangId::Xuong].du_lieu.nhan_vat.as_ref().unwrap()), "Xuong bị tính lại khi đổi cách gắn");
    assert_eq!(u.kho[&TangId::Than].the_he, than0, "Than bị tính lại khi đổi cách gắn");
    // đặt lại cùng giá trị: không bước, không bẩn
    let buoc = u.lich_su.so_buoc_lui();
    u.xu_ly(&[doi(CachGan::Lbs)]);
    println!("[kiem_7_3] đặt lại cùng cách: bước {} → {}, bẩn {:?}", buoc, u.lich_su.so_buoc_lui(), u.do_thi.ban());
}

/// DQS/CoR của app == bộ DA gọi trực tiếp trên cùng (nhân vật, tư thế, lưới có nút gạt) — kiểm dây nối, có nút gạt khác 0.
#[test]
fn dqs_cor_khop_bo_da_goi_truc_tiep_co_nut_gat() {
    let mut nv = nhan_vat_gia(12, 25);
    nv.hinh.push(Hinh { ten: "jawOpen".into(), chi_so: (0..24).collect(), delta: vec![Vec3::new(0.0, -0.01, 0.003); 24] });
    let mut u = app_nv(nv);
    let mut k = Khung::moi();
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::DatGiay(0.5), Lenh::DatThanh { tang: TangId::Mat, ten: "jawOpen".into(), cu: None, moi: Some(0.6) }]);
    k.on_dinh(&mut u);
    for c in [CachGan::Lbs, CachGan::Dqs, CachGan::Cor] {
        u.xu_ly(&[doi(c)]);
        k.on_dinh(&mut u);
        let nv = u.kho[&TangId::Da].du_lieu.nhan_vat.clone().unwrap();
        let mtd: Arc<Vec<Mat4>> = u.kho[&TangId::Dong].du_lieu.ma_tran_da.clone().unwrap();
        // nút gạt: trọng số theo clip (tư thế) rồi núm jawOpen = 0,6 đè theo tên
        let mut w = u.kho[&TangId::Dong].du_lieu.tu_the.as_ref().unwrap().hinh.clone();
        w.resize(nv.hinh.len(), 0.0);
        w[nv.vi_tri_hinh("jawOpen").unwrap()] = 0.6;
        let mut dinh = nv.dinh.clone();
        for (hh, &g) in nv.hinh.iter().zip(&w) {
            for (&i, &d) in hh.chi_so.iter().zip(&hh.delta) {
                dinh[i as usize] += g * d;
            }
        }
        let mut ra = vec![Vec3::ZERO; dinh.len()];
        match c {
            CachGan::Lbs => {}
            CachGan::Dqs => {
                let mut g = GanDqs::default();
                g.chuan_bi(&nv);
                g.gan(&mtd, &dinh, &mut ra);
            }
            CachGan::Cor => {
                let mut g = GanCor::default();
                g.chuan_bi(&nv);
                g.gan(&mtd, &dinh, &mut ra);
            }
        }
        if c == CachGan::Lbs {
            xuong_kieu::kieu::lbs_dinh(&dinh, nv.da.as_ref().unwrap(), &mtd, &mut ra);
        }
        let l = lech(&ra, &vi_tri(&u, TangId::GanDa));
        println!("[kiem_7_3] {c:?}: app vs bộ DA trực tiếp (có nút gạt 0,6, khuỷu 90°) lệch {l:e} m");
        assert!(l <= 1e-5, "{c:?} lệch {l:e}");
    }
}

#[test]
fn cai_dat_luu_mo_hoan_tac_ap_mau_khong_xoa() {
    let (mut u, mut k) = app_gap();
    // lưu/mở khứ hồi giữ cách gắn
    u.xu_ly(&[doi(CachGan::Cor)]);
    let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot8/gd_7_3");
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(format!("cach_gan_{}.xuong.json", std::process::id()));
    tep::luu(&u.du_an, &p).unwrap();
    let mo = tep::mo(&p).unwrap();
    assert_eq!(mo, u.du_an);
    assert_eq!(cach_gan_cua(&mo), CachGan::Cor);
    let chu = std::fs::read_to_string(&p).unwrap();
    assert!(chu.contains("\"cach_gan\"") && chu.contains("\"cor\""), "tệp không ghi cai_dat.cach_gan = cor");
    // mở tệp vào app đang chạy → tầng Da phải tính lại đúng cách (tang_doi)
    u.xu_ly(&[doi(CachGan::Lbs)]);
    k.on_dinh(&mut u);
    u.mo(&p).unwrap();
    k.on_dinh(&mut u);
    assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, CachGan::Cor, "mở tệp cách Cor mà tầng Da vẫn cách cũ");
    // ÁP MẪU không được xoá cài đặt (mẫu chỉ thay thân/mặt/tóc/đồ/clip...): dù `than` rỗng hay mẫu có tóc
    let tt_rong = DuAnTomTat { than: Some(Default::default()), toc: Some(Some("toc_gia_dai".into())), mat: Some(Default::default()), ..Default::default() };
    u.xu_ly(&[Lenh::ApMau { cu: Box::new(DuAnTomTat::default()), moi: Box::new(tt_rong) }]);
    k.on_dinh(&mut u);
    assert_eq!(cach_gan_cua(&u.du_an), CachGan::Cor, "ApMau xoá cách gắn");
    assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, CachGan::Cor, "tầng Da lệch dự án sau áp mẫu");
    assert_eq!(u.du_an.toc.as_deref(), Some("toc_gia_dai"), "mẫu không áp (phép thử vô nghĩa)");
    assert!(u.hoan_tac());
    k.on_dinh(&mut u);
    assert_eq!(cach_gan_cua(&u.du_an), CachGan::Cor, "hoàn tác áp mẫu làm mất cách gắn");
    // bảng thanh trên UI không có tên bắt đầu bằng '@'
    assert!(u.xem.tao_than.thanh.iter().all(|t| !t.ten.starts_with('@')));
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

/// Tên thanh `@da.cach_gan` KHÔNG còn nghĩa đặc biệt: DatThanh với tên này là một núm thân/mặt bình thường, không đổi cách gắn.
#[test]
fn ten_at_khong_con_nghia_dac_biet() {
    let (mut u, mut k) = app_gap();
    for tang in [TangId::Da, TangId::Than, TangId::Mat, TangId::Vai] {
        for v in [0.0, 1.0, 2.0] {
            u.xu_ly(&[Lenh::DatThanh { tang, ten: "@da.cach_gan".into(), cu: None, moi: Some(v) }, Lenh::DatThanh { tang, ten: "@vai.mo_phong".into(), cu: None, moi: Some(1.0) }]);
        }
    }
    k.on_dinh(&mut u);
    assert_eq!(cach_gan_cua(&u.du_an), CachGan::Lbs, "tên @ đổi được cách gắn");
    assert!(!u.du_an.cai_dat.mo_phong_vai, "tên @ bật được mô phỏng vải");
    assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, CachGan::Lbs);
}

/// Nhân vật có da xấu: không panic ra ngoài, app còn dùng được, đổi cách gắn tiếp được.
#[test]
fn nhan_vat_da_xau_khong_sap_app() {
    let mut ca: Vec<(&str, xuong_kieu::kieu::NhanVat)> = Vec::new();
    let mut a = nhan_vat_gia(12, 25);
    a.da = None;
    ca.push(("không có da", a));
    let mut b = nhan_vat_gia(12, 25);
    b.da.as_mut().unwrap().xuong.iter_mut().for_each(|x| *x = 999);
    ca.push(("xương vượt chỉ số", b));
    let mut c = nhan_vat_gia(12, 25);
    c.da.as_mut().unwrap().trong_so.iter_mut().for_each(|w| *w = f32::NAN);
    ca.push(("trọng số NaN", c));
    let mut d = nhan_vat_gia(12, 25);
    d.tam.iter_mut().for_each(|t| t[1] = 1_000_000);
    ca.push(("tam giác trỏ ngoài lưới", d));
    let mut e = nhan_vat_gia(12, 25);
    e.dinh.iter_mut().for_each(|p| *p = Vec3::splat(f32::INFINITY));
    ca.push(("đỉnh vô cực", e));
    for (ten, nv) in ca {
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mut u = app_nv(nv);
            let mut k = Khung::moi();
            let mut kq = Vec::new();
            for c in [CachGan::Lbs, CachGan::Dqs, CachGan::Cor, CachGan::Lbs] {
                u.xu_ly(&[doi(c)]);
                let ok = u.cho_tinh_xong(HAN);
                k.chay(&mut u);
                kq.push(ok);
            }
            (kq, u.nhat_ky.so_loi())
        }));
        println!("[kiem_7_3] da xấu '{ten}': {r:?}");
        let (kq, _) = r.unwrap_or_else(|_| panic!("'{ten}': PANIC lọt ra app"));
        assert!(kq.iter().all(|&x| x), "'{ten}': app treo khi tính");
    }
}

/// Tính lại CoR ở nền: khung UI không treo. Chấm khung đủ p99 ≤ 20 ms ở `--release`; ở debug chỉ chấm phần app.
#[test]
fn khung_ui_khong_treo_khi_cor_tinh_nen() {
    let mut u = app_nv(nhan_vat_gia(40, 200)); // 8 000 đỉnh
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    k.ms.clear();
    let t = std::time::Instant::now();
    for c in [CachGan::Cor, CachGan::Dqs, CachGan::Cor] {
        u.xu_ly(&[doi(c)]);
        for _ in 0..3 {
            k.chay(&mut u);
        }
    }
    let mut ms_app = Vec::new();
    while u.dang_tinh() {
        assert!(t.elapsed() < HAN, "không xong");
        k.chay(&mut u);
        let t1 = std::time::Instant::now();
        let _ = xuong_ve::kieu::UngDung::khung(&mut u, 1.0 / 60.0, &mut k.bv);
        ms_app.push(t1.elapsed().as_secs_f64() * 1e3);
    }
    k.on_dinh(&mut u);
    let (p99, p99_app) = (phan_vi(&k.ms, 0.99), if ms_app.is_empty() { 0.0 } else { phan_vi(&ms_app, 0.99) });
    println!("[kiem_7_3] 8000 đỉnh, 3 lệnh đổi cách dồn dập: {:.0} ms tới ổn định, {} khung UI; khung đủ p99 {p99:.2} / max {:.2} ms; phần app p99 {p99_app:.3} ms", t.elapsed().as_secs_f64() * 1e3, k.ms.len(), phan_vi(&k.ms, 1.0));
    assert_eq!(cach_gan_cua(&u.du_an), CachGan::Cor);
    assert_eq!(u.kho[&TangId::Da].du_lieu.gan_da.as_ref().unwrap().cach, CachGan::Cor, "kết quả cuối không phải của lệnh cuối");
    assert!(p99_app <= 20.0);
    if !cfg!(debug_assertions) {
        assert!(p99 <= 20.0, "khung đủ p99 {p99} ms > 20 ms");
    }
}
