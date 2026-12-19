//! DA-4.2 trên ống giả: sinh hình từ 3 tư thế mẫu, áp lại tại mẫu trùng đích ≤ 0,1 mm, ≤ 8 hình/khớp,
//! nướng `ChuyenDong.hinh` = trọng số áp, đường xuất (nút gạt + LBS) trùng `GanHinhSua`.
//! Chạy: `cargo test -p xuong-hinh-sua --test sinh_gia`.

use xuong_hinh_sua::ap::trong_so_hinh;
use xuong_hinh_sua::gia::{lbs_gia, ma_tran_gap, mau_gia, nv_gia, xuong};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::nuong::{nuong, ten_hinh, them_vao_nhan_vat};
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_kieu::kieu::{cong_hinh, lbs_dinh, ChuyenDong, DQuat, DVec3, Quat};

fn gan_hs(nv: &NhanVat, bo: BoHinhSua) -> GanHinhSua {
    GanHinhSua::moi(xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs), bo, nv)
}

fn ap(g: &GanHinhSua, nv: &NhanVat, m: &[Mat4]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    g.gan(m, &nv.dinh, &mut ra);
    ra
}

#[test]
fn ap_lai_tai_mau_trung_dich() {
    let nv = nv_gia();
    let mau = mau_gia(&nv);
    let (bo, bo_qua) = sinh(&nv, &mau).unwrap();
    assert!(bo_qua.is_empty());
    assert_eq!((bo.nhom.len(), bo.so_hinh()), (1, 3));
    assert!(bo.hinh_moi_khop_max() <= TOI_DA_HINH_MOI_KHOP);
    let g = gan_hs(&nv, bo);
    let mut lech = 0.0f32;
    for t in &mau {
        let mut dich = lbs_gia(&nv, &t.ma_tran_da);
        for (_, cs, ds) in &t.sua {
            cs.iter().zip(ds).for_each(|(v, d)| dich[*v as usize] += *d);
        }
        let x = ap(&g, &nv, &t.ma_tran_da);
        lech = lech.max(x.iter().zip(&dich).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max));
    }
    println!("DO ap_lai_mau_gia_mm={}", lech * 1000.0);
    assert!(lech <= 1e-4, "lệch {lech} m");
    // Nghỉ: không đổi gì; chỉ vặn ở mẫu 90°: vẫn trùng đích (kích bỏ phần vặn) — so với LBS cùng tư thế + phình 2 mm.
    let x0 = ap(&g, &nv, &ma_tran_gap(&nv, 0.0, 0.0));
    assert!(x0.iter().zip(&nv.dinh).all(|(a, b)| a.distance(*b) < 1e-6));
    let w90 = {
        let mut w = vec![0.0; 3];
        trong_so_hinh(&g.bo, &ma_tran_gap(&nv, 90.0, 60.0), &mut w);
        w
    };
    assert!((w90[1] - 1.0).abs() < 1e-5 && w90[0].abs() < 1e-5 && w90[2].abs() < 1e-5, "{w90:?}");
}

#[test]
fn qua_8_hinh_bao_loi_mau_trung_bao_loi() {
    let nv = nv_gia();
    let b = xuong(&nv, "cang_tay");
    let mk = |g: f64| {
        let m = ma_tran_gap(&nv, g, 0.0);
        MauSua { ten: format!("g{g}"), ma_tran_da: m, sua: vec![(b, vec![5], vec![Vec3::X * 1e-3])] }
    };
    let chin: Vec<MauSua> = (1..=9).map(|k| mk(k as f64 * 15.0)).collect();
    assert!(matches!(sinh(&nv, &chin), Err(LoiHinhSua::QuaNhieuHinh { so: 9, .. })));
    assert!(matches!(sinh(&nv, &[mk(40.0), mk(40.0)]), Err(LoiHinhSua::MauTrung { .. })));
}

#[test]
fn nuong_va_duong_xuat_trung_gan() {
    let nv = nv_gia();
    let mau = mau_gia(&nv);
    let (bo, _) = sinh(&nv, &mau).unwrap();
    let b = xuong(&nv, "cang_tay");
    let mut cd = ChuyenDong::nghi(&nv.khung, 7, 30.0, "thu");
    for (f, g) in [0.0f64, 45.0, 60.0, 90.0, 120.0, 135.0, 160.0].iter().enumerate() {
        let q = DQuat::from_axis_angle(DVec3::Z, g.to_radians()) * DQuat::from_axis_angle(DVec3::Y, (f as f64 * 0.4).sin());
        let o = cd.o(f, b);
        cd.xoay[o] = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
    }
    let cdn = nuong(&nv, &bo, &cd).unwrap();
    let ten = ten_hinh(&nv, &bo);
    assert_eq!(ten.len(), 3);
    let kenh = |t: &str| &cdn.hinh.iter().find(|h| h.0 == t).unwrap().1;
    assert!((kenh(&ten[0])[1] - 1.0).abs() < 1e-4 && (kenh(&ten[1])[3] - 1.0).abs() < 1e-4 && (kenh(&ten[2])[5] - 1.0).abs() < 1e-4);
    assert!(ten.iter().all(|t| kenh(t)[0].abs() < 1e-6), "nghỉ: trọng số 0");
    // Đường xuất: nhân vật có thêm hình (nút gạt) + LBS = GanHinhSua, mọi khung.
    let nvh = them_vao_nhan_vat(&nv, &bo);
    assert_eq!(nvh.hinh.len(), nv.hinh.len() + 3);
    nvh.kiem().unwrap();
    let g = gan_hs(&nv, bo);
    let (mut tt, mut tg, mut m) = (nv.tu_the_nghi(), Vec::new(), Vec::new());
    let mut lech = 0.0f32;
    for f in 0..cd.so_khung {
        xuong_kieu::kieu::tu_the_khung(&nv, &cd, f, &mut tt);
        xuong_kieu::kieu::the_gioi(&nv.khung, &tt, &mut tg);
        xuong_kieu::kieu::ma_tran_da(&nv.khung, &tg, &mut m);
        let mut gt = vec![0.0f32; nvh.hinh.len()];
        for (i, h) in nvh.hinh.iter().enumerate().skip(nv.hinh.len()) {
            gt[i] = kenh(&h.ten)[f];
        }
        let (mut nghi, mut x) = (Vec::new(), Vec::new());
        cong_hinh(&nvh, &gt, &mut nghi);
        lbs_dinh(&nghi, nvh.da.as_ref().unwrap(), &m, &mut x);
        let y = ap(&g, &nv, &m);
        lech = lech.max(x.iter().zip(&y).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max));
    }
    println!("DO xuat_vs_gan_mm={}", lech * 1000.0);
    assert!(lech <= 1e-5, "{lech}");
}
