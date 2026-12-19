//! GD-7.3 (test tác giả) — tầng da qua trait lõi `GanDa`, cài THẬT của DA (LBS/DQS/CoR), trên dữ liệu GIẢ của lõi.
//! Đổi cách gắn = MỘT lệnh (một bước hoàn tác, chỉ bẩn Da → Vai, GanDa, Ve); LBS trùng tham chiếu lõi
//! `xuong_kieu::lbs`; tính lại nền (CoR trên lưới 3 840 đỉnh) không treo khung UI (p99 ≤ 20 ms).
//! Phần "khuỷu 120° người thật: ảnh chuẩn" chờ nguồn NGUON thật + ảnh duyệt.
mod gd_7_chung;

use gd_7_chung::*;
use std::collections::BTreeSet;
use xuong_app::gia_ghep::{MayNguoiCoDinh, CLIP_GIA, SO_KHUNG_CLIP_GIA};
use xuong_app::kieu::*;
use xuong_app::kieu_ghep::{cach_gan_cua, CachGan, NguonGhep};
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::gia::{chuyen_dong_gia, nhan_vat_gia};
use xuong_kieu::kieu::{lay_mau, lbs, sang_hoat_anh, TuThe};

fn doi_cach(c: CachGanDa) -> Lenh {
    Lenh::DatCachGanDa(c)
}

/// App trên ống giả, clip gập khuỷu ở giây `g`.
fn app_gap(g: f32) -> (UngDungXuong, Khung) {
    let mut k = Khung::moi();
    let mut u = UngDungXuong::moi(None);
    u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(CLIP_GIA.into()) }, Lenh::DatGiay(g)]);
    k.on_dinh(&mut u);
    (u, k)
}

#[test]
fn lbs_trung_tham_chieu_loi() {
    let (u, _k) = app_gap(0.5);
    let nv = nhan_vat_gia(12, 25);
    let ha = sang_hoat_anh(&nv, &chuyen_dong_gia(&nv, SO_KHUNG_CLIP_GIA));
    let mut tt = TuThe::default();
    lay_mau(&nv, &ha, 0.5, &mut tt);
    let mut ref_ = Vec::new();
    lbs(&nv, &tt, &mut ref_);
    let l = lech(&ref_, &vi_tri(&u, TangId::GanDa));
    println!("GD-7.3 LBS app vs lõi lệch {l:e} m");
    assert!(l <= 1e-5, "lệch {l}");
}

#[test]
fn doi_cach_gan_mot_lenh() {
    let (mut u, mut k) = app_gap(0.5); // khuỷu ≈ 90°
    let p_lbs = vi_tri(&u, TangId::GanDa);
    let buoc = u.lich_su.so_buoc_lui();
    u.xu_ly(&[doi_cach(CachGanDa::Cor)]);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1, "đổi cách gắn = 1 bước");
    assert_eq!(cach_gan_cua(&u.du_an), CachGan::Cor);
    let ban: BTreeSet<_> = u.do_thi.ban().into_iter().collect();
    assert_eq!(ban, BTreeSet::from([TangId::Da, TangId::Vai, TangId::GanDa, TangId::Ve]));
    k.on_dinh(&mut u);
    let p_cor = vi_tri(&u, TangId::GanDa);
    let l = lech(&p_lbs, &p_cor);
    println!("GD-7.3 LBS vs CoR ở khuỷu 90°: lệch lớn nhất {l:.5} m");
    assert!(l > 1e-4, "CoR phải khác LBS ở khớp gập");
    u.xu_ly(&[doi_cach(CachGanDa::Dqs)]);
    k.on_dinh(&mut u);
    assert!(lech(&p_lbs, &vi_tri(&u, TangId::GanDa)) > 1e-5, "DQS phải khác LBS");
    assert!(u.hoan_tac() && u.hoan_tac());
    k.on_dinh(&mut u);
    assert_eq!(cach_gan_cua(&u.du_an), CachGan::Lbs);
    assert!(lech(&p_lbs, &vi_tri(&u, TangId::GanDa)) < 1e-6, "hoàn tác về LBS phải ra đúng lưới cũ");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn tinh_lai_nen_khong_treo_ui() {
    // lưới lớn hơn (24 × 160 = 3 840 đỉnh; CoR bản debug đã tốn hàng giây) để chuẩn bị CoR tốn thời gian thật sự ở luồng nền
    let n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nhan_vat_gia(24, 160))), "giả lớn");
    let mut u = UngDungXuong::moi_ghep(n, None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    k.ms.clear();
    for _ in 0..60 {
        k.chay(&mut u); // nền: khung khi không có gì tính
    }
    println!("GD-7.3 khung rảnh: p50 {:.2} / p99 {:.2} ms", phan_vi(&k.ms, 0.5), phan_vi(&k.ms, 0.99));
    k.ms.clear();
    let t = std::time::Instant::now();
    u.xu_ly(&[doi_cach(CachGanDa::Cor)]);
    let mut so_khung_dang_tinh = 0;
    let mut ms_app = Vec::new(); // riêng phần của app (`khung`: nhận kết quả, đưa lưới lên bộ vẽ), không gồm egui
    while u.dang_tinh() {
        assert!(t.elapsed() < HAN, "không xong; lỗi {:?}", u.nhat_ky.xem());
        k.chay(&mut u);
        let t1 = std::time::Instant::now();
        let _ = xuong_ve::kieu::UngDung::khung(&mut u, 1.0 / 60.0, &mut k.bv);
        ms_app.push(t1.elapsed().as_secs_f64() * 1e3);
        so_khung_dang_tinh += 1;
    }
    let tong = t.elapsed().as_secs_f64() * 1e3;
    let p99 = phan_vi(&k.ms, 0.99);
    let p99_app = phan_vi(&ms_app, 0.99);
    println!(
        "GD-7.3 tính lại CoR nền {tong:.0} ms, {so_khung_dang_tinh} khung UI trong lúc tính, khung đủ p50 {:.2} p99 {p99:.2} max {:.2} ms; phần app p99 {p99_app:.3} ms",
        phan_vi(&k.ms, 0.5),
        phan_vi(&k.ms, 1.0)
    );
    assert!(so_khung_dang_tinh >= 2, "UI phải chạy nhiều khung trong lúc nền tính");
    assert!(p99_app <= 20.0, "phần app của khung p99 {p99_app} ms > 20 ms");
    // Khung ĐỦ (gồm vẽ bảng egui) chỉ chấm ở bản tối ưu (quyết định D.10 của miền): bản debug khung RẢNH đã ~17 ms.
    if !cfg!(debug_assertions) {
        assert!(p99 <= 20.0, "khung UI p99 {p99} ms > 20 ms");
    }
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
