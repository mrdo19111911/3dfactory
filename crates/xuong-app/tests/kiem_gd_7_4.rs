//! GD-7.4 mặt (52 núm ARKit) — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả). Dữ liệu GIẢ: ống 3 840 đỉnh có 52 nút gạt mang đúng tên ARKit.
//! Chấm: danh mục 52 tên đối chiếu danh sách ARKit viết tay (không lấy từ MAT); kéo từng núm → chỉ Mat/GanDa/Ve bẩn, các tầng
//! Than/Xuong/Da/Dong KHÔNG tính lại, lưới = tổng độ lệch; một lần kéo = 1 bước; trễ kéo ≤ 33 ms (`--release`); giá trị cực đoan.
//! Phần "mặt cười ≤ 0,5 % ảnh chuẩn" chờ người thật + rig mặt: KHÔNG chấm ở đây.
#[path = "gd_7_chung/mod.rs"]
mod gd_7_chung;
mod kiem_gd7_chung;

use gd_7_chung::*;
use kiem_gd7_chung::*;
use std::collections::BTreeSet;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{Hinh, Vec3};

const ARKIT: [&str; 52] = [
    "eyeBlinkLeft", "eyeLookDownLeft", "eyeLookInLeft", "eyeLookOutLeft", "eyeLookUpLeft", "eyeSquintLeft", "eyeWideLeft",
    "eyeBlinkRight", "eyeLookDownRight", "eyeLookInRight", "eyeLookOutRight", "eyeLookUpRight", "eyeSquintRight", "eyeWideRight",
    "jawForward", "jawLeft", "jawRight", "jawOpen", "mouthClose", "mouthFunnel", "mouthPucker", "mouthLeft", "mouthRight",
    "mouthSmileLeft", "mouthSmileRight", "mouthFrownLeft", "mouthFrownRight", "mouthDimpleLeft", "mouthDimpleRight",
    "mouthStretchLeft", "mouthStretchRight", "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper",
    "mouthPressLeft", "mouthPressRight", "mouthLowerDownLeft", "mouthLowerDownRight", "mouthUpperUpLeft", "mouthUpperUpRight",
    "browDownLeft", "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight", "cheekPuff", "cheekSquintLeft",
    "cheekSquintRight", "noseSneerLeft", "noseSneerRight", "tongueOut",
];

fn num(ten: &str, v: Option<f32>) -> Lenh {
    Lenh::DatThanh { tang: TangId::Mat, ten: ten.into(), cu: None, moi: v }
}

/// Ống 3 840 đỉnh; núm i dời đỉnh (i·70) và (i·70+1) theo +y một đoạn (i+1)·1 mm.
fn app_52() -> (UngDungXuong, Khung, usize) {
    let mut nv = nhan_vat_gia(24, 160);
    let n = nv.dinh.len();
    for (i, t) in ARKIT.iter().enumerate() {
        let (a, b) = ((i * 70) % n, (i * 70 + 1) % n);
        nv.hinh.push(Hinh { ten: (*t).into(), chi_so: vec![a as u32, b as u32], delta: vec![Vec3::new(0.0, 0.001 * (i + 1) as f32, 0.0); 2] });
    }
    let mut u = app_nv(nv);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k, n)
}

#[test]
fn danh_muc_dung_52_ten_arkit_chuan() {
    let u = UngDungXuong::moi(None);
    let ten: BTreeSet<&str> = u.xem.tao_mat.num.iter().map(|t| t.ten.as_str()).collect();
    let mong: BTreeSet<&str> = ARKIT.iter().copied().collect();
    assert_eq!(u.xem.tao_mat.num.len(), 52);
    assert_eq!(mong.len(), 52);
    let thieu: Vec<_> = mong.difference(&ten).collect();
    let thua: Vec<_> = ten.difference(&mong).collect();
    assert!(thieu.is_empty() && thua.is_empty(), "thiếu {thieu:?}, thừa {thua:?}");
    assert!(u.xem.tao_mat.num.iter().all(|t| t.nhom == "ARKit" && (t.min, t.max, t.mac_dinh) == (0.0, 1.0, 0.0)));
}

#[test]
fn keo_tung_num_chi_ban_mat_va_luoi_dung_tung_dinh() {
    let (mut u, mut k, n) = app_52();
    let goc = vi_tri(&u, TangId::GanDa);
    assert_eq!(goc.len(), n);
    let (xuong0, da0, dong0, than0) = (u.kho[&TangId::Xuong].the_he, u.kho[&TangId::Da].the_he, u.kho[&TangId::Dong].the_he, u.kho[&TangId::Than].the_he);
    let mong: BTreeSet<_> = [TangId::Mat, TangId::GanDa, TangId::Ve].into();
    for (i, t) in ARKIT.iter().enumerate() {
        u.xu_ly(&[num(t, Some(0.5))]);
        assert_eq!(tap(&u), mong, "{t}: tập bẩn");
        k.on_dinh(&mut u);
        let p = vi_tri(&u, TangId::GanDa);
        let d = 0.0005 * (i + 1) as f32;
        let (a, b) = ((i * 70) % n, (i * 70 + 1) % n);
        for j in 0..n {
            let m = if j == a || j == b { goc[j] + Vec3::new(0.0, d, 0.0) } else { goc[j] };
            assert!((p[j] - m).length() < 1e-6, "núm {t}, đỉnh {j} lệch");
        }
        u.xu_ly(&[num(t, None)]); // xoá khoá = về 0
        k.on_dinh(&mut u);
        assert!(lech(&goc, &vi_tri(&u, TangId::GanDa)) < 1e-7, "{t}: xoá núm không về lưới gốc");
    }
    assert_eq!((u.kho[&TangId::Xuong].the_he, u.kho[&TangId::Da].the_he, u.kho[&TangId::Dong].the_he, u.kho[&TangId::Than].the_he), (xuong0, da0, dong0, than0), "kéo núm làm Than/Xuong/Da/Dong tính lại");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}

#[test]
fn ca_52_num_cung_luc_cong_tuyen_tinh_va_mot_lan_keo_mot_buoc() {
    let (mut u, mut k, n) = app_52();
    let goc = vi_tri(&u, TangId::GanDa);
    let buoc = u.lich_su.so_buoc_lui();
    u.xu_ly(&[Lenh::BatDauKeo]);
    for t in ARKIT {
        for v in [0.25, 0.5, 1.0] {
            u.xu_ly(&[num(t, Some(v))]);
        }
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    assert_eq!(u.lich_su.so_buoc_lui(), buoc + 1, "kéo 156 lệnh trong một lần = 1 bước");
    k.on_dinh(&mut u);
    let p = vi_tri(&u, TangId::GanDa);
    let mut mong = goc.clone();
    for i in 0..52 {
        for j in [(i * 70) % n, (i * 70 + 1) % n] {
            mong[j].y += 0.001 * (i + 1) as f32;
        }
    }
    assert!(lech(&mong, &p) < 1e-5, "52 núm đồng thời lệch {}", lech(&mong, &p));
    assert!(u.hoan_tac());
    k.on_dinh(&mut u);
    assert_eq!(u.du_an, DuAn::default());
    assert!(lech(&goc, &vi_tri(&u, TangId::GanDa)) < 1e-7, "hoàn tác 1 bước phải về lưới gốc");
}

#[test]
fn tre_keo_num_p95_tren_100_lan() {
    let (mut u, mut k, _) = app_52();
    let mut ms = Vec::new();
    u.xu_ly(&[Lenh::BatDauKeo]);
    for i in 0..100 {
        ms.push(k.tre_lenh(&mut u, &[num(ARKIT[(i * 7) % 52], Some((i % 10) as f32 / 10.0 + 0.05))], TangId::GanDa));
    }
    u.xu_ly(&[Lenh::KetThucKeo]);
    let (p50, p95, max) = (phan_vi(&ms, 0.5), phan_vi(&ms, 0.95), phan_vi(&ms, 1.0));
    println!("[kiem_7_4] trễ kéo núm → cảnh (3 840 đỉnh, 52 nút gạt, 100 lần): p50 {p50:.2} p95 {p95:.2} max {max:.2} ms ({})", if cfg!(debug_assertions) { "debug" } else { "tối ưu" });
    assert!(p95 <= 33.0, "p95 {p95} ms > 33 ms");
}

/// Giá trị cực đoan (hữu hạn): lệnh nhận mọi số hữu hạn → lưới không được thành NaN/∞ (vỡ pháp tuyến / bộ vẽ).
#[test]
fn gia_tri_cuc_doan_khong_lam_hong_luoi() {
    let (mut u, mut k, _) = app_52();
    let mut xau = Vec::new();
    for v in [-5.0f32, 50.0, 1e6, 1e15, 1e30, f32::MAX] {
        u.xu_ly(&[num("jawOpen", Some(v))]);
        k.on_dinh(&mut u);
        let l = &u.kho[&TangId::GanDa].luoi[0];
        let hu = l.vi_tri.iter().any(|p| !p.is_finite());
        let hp = l.phap.iter().any(|p| !p.is_finite());
        println!("[kiem_7_4] núm jawOpen = {v:e} → đỉnh hữu hạn: {}, pháp tuyến hữu hạn: {}", !hu, !hp);
        if hu || hp {
            xau.push(format!("jawOpen={v:e}: đỉnh NaN/∞ = {hu}, pháp tuyến NaN/∞ = {hp}"));
        }
    }
    // tên lạ / rỗng / dài
    for t in ["", "  ", "JAWOPEN", "jaw open", &"x".repeat(10_000)] {
        u.xu_ly(&[num(t, Some(1.0))]);
        k.on_dinh(&mut u);
    }
    assert!(xau.is_empty(), "{xau:#?}");
    assert_eq!(u.nhat_ky.so_loi(), 0, "{:?}", u.nhat_ky.xem());
}
