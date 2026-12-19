//! XUAT-3.7 — `ve_chu_t` / `do_lech_chu_t` trên khung giả: tay ngang ≤3° (từng đoạn ≤1°), mặt +Z ±2°, lưới T =
//! LBS ≤0,05 mm, LƯỚI hoạt ảnh mọi khung trước/sau ≤0,05 mm (cả đỉnh trộn trọng số). Người thật: `tu_the_t_nguoi.rs`.

mod chung_t;

use chung_t::{lech_hoat_anh_mm, lech_luoi_nghi_mm};
use glam::Mat4;
use xuong_kieu::dong_hoc::the_gioi_chuyen_dong;
use xuong_kieu::kieu::{Da, NhanVat};
use xuong_vrm::gia::{chuyen_dong_gia, khung_gia, khung_gia_a, nhan_vat_a, nhan_vat_t, nhan_vat_tren};
use xuong_vrm::kieu::{BoKhung, LoiXuat, TenVrm};
use xuong_vrm::tu_the_t::{do_lech_chu_t, ve_chu_t};

/// Khung giả xoay quanh trục đứng `do_` độ (mặt không còn hướng +z).
fn khung_quay(goc: BoKhung, do_: f32) -> BoKhung {
    let mut k = goc;
    let r = Mat4::from_rotation_y(do_.to_radians());
    k.xuong.iter_mut().for_each(|x| x.nghi = r * x.nghi);
    k
}

/// Biến mỗi đỉnh thành pha trộn 0,6 xương gốc + 0,4 xương cha (nếu có): thử công thức pha trộn của LBS.
fn pha_tron(mut nv: NhanVat) -> NhanVat {
    let (mut con_tro, mut xs, mut ws) = (vec![0u32], Vec::new(), Vec::new());
    for d in 0..nv.dinh.len() {
        let b = nv.da.as_ref().unwrap().xuong[d] as usize;
        match nv.khung.xuong[b].cha {
            Some(c) => {
                xs.extend([b as u32, c as u32]);
                ws.extend([0.6f32, 0.4]);
            }
            None => {
                xs.push(b as u32);
                ws.push(1.0);
            }
        }
        con_tro.push(xs.len() as u32);
    }
    nv.da = Some(Da { con_tro, xuong: xs, trong_so: ws });
    nv.kiem().expect("pha trộn hợp lệ");
    nv
}

/// Số đo một ca giả: tay° (cả trục và từng đoạn), mặt°, lưới, delta nút gạt, thế giới, lưới hoạt ảnh.
struct Do {
    tay: f32,
    doan: f32,
    mat: f32,
    luoi: f32,
    hinh: f32,
    tg: f32,
    hoat_anh: f32,
}

impl Do {
    fn dat(&self) -> bool {
        self.tay <= 3.0 && self.doan <= 1.0 && self.mat <= 2.0 && self.luoi <= 0.05 && self.hinh <= 0.05 && self.tg <= 0.05
            && self.hoat_anh <= 0.05
    }
}

fn do_ca(nv: &NhanVat) -> Do {
    let cd = [chuyen_dong_gia(&nv.khung)];
    let (moi, cd_moi) = ve_chu_t(nv, &cd).expect("dựng chữ T");
    moi.kiem().unwrap();
    let l = do_lech_chu_t(&moi.khung).unwrap();
    // Hoạt ảnh: ma trận thế giới mọi khung trước/sau trùng.
    let (mut w0, mut w1) = (Vec::new(), Vec::new());
    the_gioi_chuyen_dong(&nv.khung, &cd[0], &mut w0);
    the_gioi_chuyen_dong(&moi.khung, &cd_moi[0], &mut w1);
    let lech_tg = w0
        .iter()
        .zip(&w1)
        .map(|(p, q)| p.to_cols_array().iter().zip(q.to_cols_array()).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max))
        .fold(0.0, f32::max);
    Do {
        tay: l.tay_ngang_do,
        doan: l.doan_tay_do,
        mat: l.mat_z_do,
        luoi: lech_luoi_nghi_mm(nv, &moi, 0.0),
        hinh: lech_luoi_nghi_mm(nv, &moi, 1.0),
        tg: lech_tg * 1e3,
        hoat_anh: lech_hoat_anh_mm(nv, &cd, &moi, &cd_moi),
    }
}

#[test]
fn tu_the_a_ve_chu_t() {
    let nv = nhan_vat_a();
    let truoc = do_lech_chu_t(&nv.khung).unwrap();
    let d = do_ca(&nv);
    println!("DO tay_ngang_truoc_do={:.3}", truoc.tay_ngang_do);
    println!("DO tay_ngang_sau_do={:e}", d.tay);
    println!("DO doan_tay_sau_do={:e}", d.doan);
    println!("DO mat_z_sau_do={:e}", d.mat);
    println!("DO luoi_T_lech_mm={:e}", d.luoi);
    println!("DO delta_hinh_lech_mm={:e}", d.hinh);
    println!("DO hoat_anh_the_gioi_lech_mm={:e}", d.tg);
    println!("DO hoat_anh_luoi_lech_mm={:e}", d.hoat_anh);
    assert!(truoc.tay_ngang_do > 45.0, "bản A phải đang hạ tay");
    assert!(d.dat());
}

#[test]
fn luoi_pha_tron_trong_so() {
    let d = do_ca(&pha_tron(nhan_vat_a()));
    println!("DO pha_tron_luoi_lech_mm={:e}", d.luoi);
    println!("DO pha_tron_delta_hinh_lech_mm={:e}", d.hinh);
    println!("DO pha_tron_hoat_anh_luoi_lech_mm={:e}", d.hoat_anh);
    assert!(d.dat());
}

#[test]
fn mat_lech_huong_duoc_xoay_ve_z() {
    let nv = nhan_vat_tren(khung_quay(khung_gia_a(), 25.0), "quay");
    let truoc = do_lech_chu_t(&nv.khung).unwrap();
    let d = do_ca(&pha_tron(nv));
    println!("DO mat_z_truoc_do={:.3}", truoc.mat_z_do);
    println!("DO quay_mat_z_sau_do={:e}", d.mat);
    println!("DO quay_luoi_lech_mm={:e}", d.luoi);
    println!("DO quay_hoat_anh_luoi_lech_mm={:e}", d.hoat_anh);
    assert!((truoc.mat_z_do - 25.0).abs() < 0.01);
    assert!(d.dat());
}

#[test]
fn da_la_chu_t_thi_khong_doi() {
    let nv = nhan_vat_t();
    let cd = chuyen_dong_gia(&nv.khung);
    let (moi, cd_moi) = ve_chu_t(&nv, std::slice::from_ref(&cd)).unwrap();
    let khung_dung = moi.khung == nv.khung;
    println!("DO chu_t_san_co_doi_khung={}", !khung_dung);
    assert!(khung_dung && moi.dinh == nv.dinh && moi.hinh == nv.hinh && cd_moi[0] == cd);
    let l = do_lech_chu_t(&khung_gia()).unwrap();
    assert!(l.tay_ngang_do < 1e-3 && l.doan_tay_do < 1e-3 && l.mat_z_do < 1e-3);
}

#[test]
fn loi_dau_vao() {
    let nv = nhan_vat_a();
    let mut thieu = nv.clone();
    thieu.khung.ten_vrm.retain(|(t, _)| *t != TenVrm::LeftHand && *t != TenVrm::Head);
    let Err(LoiXuat::ThieuXuongVrm(v)) = ve_chu_t(&thieu, &[]) else { panic!("phải ThieuXuongVrm") };
    assert_eq!(v, ["head", "leftHand"]);
    assert!(matches!(do_lech_chu_t(&thieu.khung), Err(LoiXuat::ThieuXuongVrm(_))));
    let mut cd = chuyen_dong_gia(&nv.khung);
    cd.so_xuong -= 1; // không khớp khung
    assert!(matches!(ve_chu_t(&nv, &[cd]), Err(LoiXuat::DauVaoSai(_))));
    println!("DO so_ca_loi=3");
}

/// Khung mang `nghich_gan` riêng: được giữ nguyên làm IBM, lưới không đổi, đỉnh không bị nướng lại.
#[test]
fn giu_nghich_gan_va_luoi() {
    let mut nv = pha_tron(nhan_vat_a());
    nv.khung.nghich_gan = Some(nv.khung.xuong.iter().map(|x| x.nghi.inverse()).collect());
    let (moi, _) = ve_chu_t(&nv, &[]).unwrap();
    assert_eq!(moi.khung.nghich_gan, nv.khung.nghich_gan);
    assert!(moi.dinh == nv.dinh && moi.hinh == nv.hinh && moi.da == nv.da);
    let d = do_ca(&nv);
    println!("DO nghich_gan_hoat_anh_luoi_lech_mm={:e}", d.hoat_anh);
    assert!(d.dat());
}
