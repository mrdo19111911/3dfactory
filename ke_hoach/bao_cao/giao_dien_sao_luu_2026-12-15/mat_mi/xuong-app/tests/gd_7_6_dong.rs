//! GD-7.6 (test tác giả) — tầng động tác + nút xuất.
//! - Clip giả của lõi và 7 động tác THẬT của DONG (trên người giả VRM `xuong_vrm::gia::nhan_vat_a`, không người
//!   thật): tư thế của app = lấy mẫu của lõi (`sang_hoat_anh` + `lay_mau`) ≤ 1e-6.
//! - Xoay tay kéo theo xương con; hoàn tác.
//! - Xuất từ app: glb đọc lại bằng `xuong-glb`; vrm qua bộ kiểm `xuong-kiem-vrm`: 0 lỗi.
mod gd_7_chung;

use gd_7_chung::*;
use xuong_app::ghep::dong_clip::{KhoClipDong, FPS};
use xuong_app::gia_ghep::{MayNguoiCoDinh, CLIP_GIA, SO_KHUNG_CLIP_GIA};
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_dong::kieu::ThamSo;
use xuong_kieu::kieu::gia::{chuyen_dong_gia, nhan_vat_gia};
use xuong_kieu::kieu::{lay_mau, sang_hoat_anh, NhanVat, TuThe};

fn chon(u: &mut UngDungXuong, k: &mut Khung, clip: &str, giay: f32) {
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(clip.into()) }, Lenh::DatGiay(giay)]);
    k.on_dinh(u);
}

/// Lệch lớn nhất (t, r, s, nút gạt) giữa tư thế của app và `mong`.
fn lech_tu_the(u: &UngDungXuong, mong: &TuThe) -> f32 {
    let tt = u.kho[&TangId::Dong].du_lieu.tu_the.clone().expect("tầng Dong phải có tư thế");
    assert_eq!(tt.cuc_bo.len(), mong.cuc_bo.len());
    let mut m = 0.0f32;
    for (a, b) in tt.cuc_bo.iter().zip(&mong.cuc_bo) {
        let r = a.r.dot(b.r).abs();
        m = m.max((a.t - b.t).abs().max_element()).max((a.s - b.s).abs().max_element()).max((1.0 - r).abs());
    }
    tt.hinh.iter().zip(&mong.hinh).fold(m, |m, (a, b)| m.max((a - b).abs()))
}

fn mau_loi(nv: &NhanVat, cd: &xuong_kieu::kieu::ChuyenDong, g: f32) -> TuThe {
    let mut tt = TuThe::default();
    lay_mau(nv, &sang_hoat_anh(nv, cd), g, &mut tt);
    tt
}

#[test]
fn clip_gia_trung_lay_mau_loi() {
    let mut u = UngDungXuong::moi(None);
    let mut k = Khung::moi();
    assert_eq!(u.xem.chuyen_dong.clip[0].ten, CLIP_GIA);
    let nv = nhan_vat_gia(12, 25);
    let cd = chuyen_dong_gia(&nv, SO_KHUNG_CLIP_GIA);
    for g in [0.0, 0.25, 0.5, 0.77, 1.3] {
        chon(&mut u, &mut k, CLIP_GIA, g);
        let l = lech_tu_the(&u, &mau_loi(&nv, &cd, g));
        assert!(l <= 1e-6, "giây {g}: lệch {l}");
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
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

#[test]
fn bay_dong_tac_that_trung_lay_mau_loi() {
    let (mut u, mut k, nv) = app_vrm();
    let ds = xuong_dong_tac::dang_ky::danh_sach();
    assert_eq!(u.xem.chuyen_dong.clip.len(), 7);
    for b in &ds {
        let cd = b.sinh(&nv.khung, &ThamSo::moi(FPS)).unwrap_or_else(|e| panic!("{}: {e}", b.ten())).cd;
        for g in [0.0, 0.37, 1.1] {
            chon(&mut u, &mut k, b.ten(), g);
            let l = lech_tu_the(&u, &mau_loi(&nv, &cd, g));
            println!("GD-7.6 {} @ {g}s: lệch {l:e}", b.ten());
            assert!(l <= 1e-6, "{} giây {g}: lệch {l}", b.ten());
        }
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn xoay_tay_keo_theo_con() {
    let (mut u, mut k, nv) = app_vrm();
    let b = nv.khung.vrm_xuong(xuong_kieu::kieu::TenVrm::LeftUpperArm).unwrap();
    let con = nv.khung.con(b).next().expect("cánh tay phải có xương con");
    let d0 = u.kho[&TangId::Dong].doan.clone();
    let q = Quat::from_rotation_z(0.6);
    u.xu_ly(&[Lenh::XoayXuong { xuong: nv.khung.xuong[b].ten.clone(), cu: None, moi: Some(q) }]);
    k.on_dinh(&mut u);
    let d1 = u.kho[&TangId::Dong].doan.clone();
    assert!((d1[b].0 - d0[b].0).length() < 1e-5, "đầu xương xoay giữ nguyên");
    let mong = d0[b].0 + q * (d0[b].1 - d0[b].0);
    assert!((d1[b].1 - mong).length() < 1e-4, "đuôi xoay quanh đầu theo q (thế giới)");
    assert!((d1[con].1 - d0[con].1).length() > 1e-3, "xương con phải đi theo");
    assert!(u.hoan_tac());
    k.on_dinh(&mut u);
    assert_eq!(u.kho[&TangId::Dong].doan, d0);
}

#[test]
fn xuat_glb_vrm_tu_app() {
    let (mut u, mut k, nv) = app_vrm();
    let ten = xuong_dong_tac::dang_ky::danh_sach()[0].ten();
    chon(&mut u, &mut k, ten, 0.5);
    let thu = std::env::temp_dir().join(format!("xuong_gd_7_6_{}", std::process::id()));
    std::fs::create_dir_all(&thu).unwrap();
    let glb = thu.join("nguoi.glb");
    let kq = u.xuat_tep(&glb).unwrap_or_else(|e| panic!("{e}"));
    let doc = xuong_glb::kieu::doc_tep(&glb).expect("đọc lại GLB");
    assert_eq!((doc.nhan_vat.dinh.len(), doc.nhan_vat.khung.so_xuong()), (nv.dinh.len(), nv.khung.so_xuong()));
    assert_eq!(doc.hoat_anh.len(), 1, "clip đang chọn được xuất");
    println!("GD-7.6 glb {} byte, {} cảnh báo", kq.byte.len(), kq.canh_bao.len());
    let vrm = thu.join("nguoi.vrm");
    let kq = u.xuat_tep(&vrm).unwrap_or_else(|e| panic!("{e}"));
    let loi: Vec<_> = xuong_kiem_vrm::chay::kiem_byte(&kq.byte)
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .collect();
    println!("GD-7.6 vrm {} byte, kiem-vrm lỗi {}", kq.byte.len(), loi.len());
    assert!(loi.is_empty(), "{loi:?}");
    assert!(u.xuat_tep(&thu.join("nguoi.obj")).is_err(), "đuôi lạ phải báo lỗi");
}
