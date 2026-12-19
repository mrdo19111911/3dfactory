//! GD-7.4 (test tác giả) — tầng mặt: 52 núm ARKit (danh mục THẬT của MAT) hiện trong bảng; kéo núm chỉ làm bẩn
//! Mat → GanDa → Ve, lưới đổi đúng delta nút gạt cùng tên; trễ lệnh → cảnh đổi ≤ 33 ms (dữ liệu GIẢ: ống của lõi
//! thêm nút gạt "jawOpen"). Phần "ảnh chuẩn mặt cười" chờ người thật + rig mặt của MAT.
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeSet;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{Hinh, Vec3};
use xuong_mat::kieu::NutArkit;

fn num(ten: &str, v: Option<f32>) -> Lenh {
    Lenh::DatThanh { tang: TangId::Mat, ten: ten.into(), cu: None, moi: v }
}

/// Ống giả + nút gạt "jawOpen" dời 12 đỉnh đầu 1 cm xuống.
fn app_co_jaw() -> (UngDungXuong, Khung) {
    let mut nv = nhan_vat_gia(12, 25);
    nv.hinh.push(Hinh { ten: "jawOpen".into(), chi_so: (0..12).collect(), delta: vec![Vec3::new(0.0, -0.01, 0.0); 12] });
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), "giả có jawOpen"), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k)
}

#[test]
fn nam_muoi_hai_num_trong_bang() {
    let u = UngDungXuong::moi(None);
    let ten: Vec<_> = u.xem.tao_mat.num.iter().map(|t| t.ten.clone()).collect();
    let mong: Vec<_> = NutArkit::tat_ca().map(|n| n.ten().to_string()).collect();
    assert_eq!(ten, mong);
    assert_eq!(ten.len(), 52);
    assert_eq!(ten.iter().collect::<BTreeSet<_>>().len(), 52, "tên trùng");
    assert!(u.xem.tao_mat.num.iter().all(|t| (t.min, t.max, t.mac_dinh) == (0.0, 1.0, 0.0)));
}

#[test]
fn keo_num_chi_lam_ban_mat() {
    let (mut u, mut k) = app_co_jaw();
    let p0 = vi_tri(&u, TangId::GanDa);
    u.xu_ly(&[num("jawOpen", Some(1.0))]);
    let ban: BTreeSet<_> = u.do_thi.ban().into_iter().collect();
    assert_eq!(ban, BTreeSet::from([TangId::Mat, TangId::GanDa, TangId::Ve]));
    k.on_dinh(&mut u);
    let p1 = vi_tri(&u, TangId::GanDa);
    for i in 0..p0.len() {
        let mong = if i < 12 { p0[i] + Vec3::new(0.0, -0.01, 0.0) } else { p0[i] };
        assert!((p1[i] - mong).length() < 1e-6, "đỉnh {i}: {:?} ≠ {mong:?}", p1[i]);
    }
    // núm không có nút gạt cùng tên: không lỗi, lưới không đổi
    u.xu_ly(&[num("mouthSmileLeft", Some(1.0))]);
    k.on_dinh(&mut u);
    assert!(lech(&p1, &vi_tri(&u, TangId::GanDa)) < 1e-7);
    // chỉnh tay đè giá trị núm
    u.xu_ly(&[Lenh::DatNutGat { ten: "jawOpen".into(), cu: None, moi: Some(0.5) }]);
    k.on_dinh(&mut u);
    assert!((vi_tri(&u, TangId::GanDa)[0].y - (p0[0].y - 0.005)).abs() < 1e-6);
    assert!(u.hoan_tac() && u.hoan_tac() && u.hoan_tac());
    k.on_dinh(&mut u);
    assert!(lech(&p0, &vi_tri(&u, TangId::GanDa)) < 1e-7);
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn tre_keo_num() {
    let (mut u, mut k) = app_co_jaw();
    let mut ms = Vec::new();
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 1..=30 {
        ms.push(k.tre_lenh(&mut u, &[num("jawOpen", Some(i as f32 / 30.0))], TangId::GanDa));
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    let (p50, p95) = (phan_vi(&ms, 0.5), phan_vi(&ms, 0.95));
    println!("GD-7.4 trễ kéo núm → cảnh: p50 {p50:.2} ms, p95 {p95:.2} ms (30 lần, bản debug)");
    assert!(p95 <= 33.0, "p95 {p95} ms > 33 ms");
    assert_eq!(u.lich_su.so_buoc_lui(), 1, "một lần kéo = 1 bước");
}
