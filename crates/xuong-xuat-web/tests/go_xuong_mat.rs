//! XUAT-5.3 — gỡ xương mặt, dồn trọng số về tổ tiên giữ gần nhất, áp bảng lên chuyển động.

use xuong_kieu::kieu::*;
use xuong_xuat_web::gia::{chuyen_dong_gia, nhan_vat_gia, SO_XUONG_THAN};
use xuong_xuat_web::go_xuong_mat::{ap_bang, go, xuong_mat_theo_lop};
use xuong_xuat_web::kieu::LoiXuat;

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

fn luoi(nv: &NhanVat, tt: &TuThe) -> Vec<Vec3> {
    let mut ra = Vec::new();
    lbs(nv, tt, &mut ra);
    ra
}

/// Đầu giả + "con_ham" (lớp Chinh, con của ham — xương bị gỡ) + "mat_sau" (lớp Mat, con của con_ham);
/// mọi ô da của "ham" chuyển sang "mat_sau" (để kiểm dồn về tổ tiên GẦN NHẤT = con_ham).
fn nhan_vat_chuoi() -> NhanVat {
    let mut nv = nhan_vat_gia();
    let mut ds = nv.khung.xuong.clone();
    let ham = nv.khung.vi_tri("ham").unwrap();
    let x = |ten: &str, cha, p: Vec3, lop| Xuong { ten: ten.into(), cha: Some(cha), nghi: Mat4::from_translation(p), dai: 0.01, lop };
    ds.push(x("con_ham", ham, Vec3::new(0.0, 1.57, 0.08), LopXuong::Chinh));
    ds.push(x("mat_sau", ds.len() - 1, Vec3::new(0.0, 1.56, 0.09), LopXuong::Mat));
    let mat_sau = ds.len() as u32 - 1;
    nv.khung = BoKhung::moi(ds, nv.khung.ten_vrm.clone()).unwrap();
    if let Some(da) = &mut nv.da {
        da.xuong.iter_mut().filter(|b| **b == ham as u32).for_each(|b| *b = mat_sau);
    }
    nv.kiem().unwrap();
    nv
}

/// Cộng trọng số cũ theo bảng dồn (cũ → mới qua tổ tiên giữ gần nhất) và so với hàng mới.
fn kiem_don(cu: &NhanVat, moi: &NhanVat, dich: &[usize]) -> f64 {
    let (dc, dm) = (cu.da.as_ref().unwrap(), moi.da.as_ref().unwrap());
    let mut lech = 0.0f64;
    for i in 0..dc.so_dinh() {
        let mut can = vec![0.0f64; moi.khung.so_xuong()];
        let (x, w) = dc.hang(i);
        x.iter().zip(w).for_each(|(&b, &w)| can[dich[b as usize]] += w as f64);
        let (x2, w2) = dm.hang(i);
        assert!(w2.windows(2).all(|c| c[0] >= c[1]), "hàng không giảm dần");
        x2.iter().zip(w2).for_each(|(&b, &w)| can[b as usize] -= w as f64);
        lech = lech.max(can.iter().map(|v| v.abs()).fold(0.0, f64::max));
    }
    lech
}

#[test]
fn go_xuong_mat_gia() {
    let nv = nhan_vat_gia();
    let mat = xuong_mat_theo_lop(&nv.khung);
    let (moi, bang) = go(&nv, &mat).unwrap();
    moi.kiem().unwrap(); // gồm Σw = 1 ± 1e-5
    assert_eq!(moi.khung.so_xuong(), SO_XUONG_THAN);
    println!("DO so_xuong_sau_go={}", moi.khung.so_xuong());
    assert_eq!(bang.iter().flatten().count(), SO_XUONG_THAN);
    assert!(moi.khung.vrm_xuong(TenVrm::Jaw).is_none());
    assert_eq!(moi.khung.vrm_xuong(TenVrm::Head), Some(1));
    let dich: Vec<usize> = (0..nv.khung.so_xuong()).map(|b| bang[b].unwrap_or(1)).collect();
    let l = kiem_don(&nv, &moi, &dich);
    println!("DO don_trong_so_lech={l:e}");
    assert!(l <= 1e-6);
    let d0 = lech_max(&luoi(&nv, &nv.tu_the_nghi()), &luoi(&moi, &moi.tu_the_nghi()));
    println!("DO nghi_lech_m={d0:e}");
    assert!(d0 <= 1e-6);
    // Chuyển động giả: cổ trượt, đầu gật, xương mặt đứng yên so với cha.
    let cd = chuyen_dong_gia(&nv);
    let cd2 = ap_bang(&cd, &bang).unwrap();
    assert_eq!((cd2.so_khung, cd2.fps, cd2.so_xuong, cd2.lap), (cd.so_khung, cd.fps, SO_XUONG_THAN, cd.lap));
    cd2.kiem(&moi.khung).unwrap();
    let (mut t1, mut t2, mut dmax) = (TuThe::default(), TuThe::default(), 0.0f32);
    for f in 0..cd.so_khung {
        tu_the_khung(&nv, &cd, f, &mut t1);
        tu_the_khung(&moi, &cd2, f, &mut t2);
        dmax = dmax.max(lech_max(&luoi(&nv, &t1), &luoi(&moi, &t2)));
    }
    println!("DO chuyen_dong_lech_m={dmax:e}");
    assert!(dmax <= 1e-5);
}

#[test]
fn don_ve_to_tien_gan_nhat_va_noi_lai_con() {
    let mut nv = nhan_vat_chuoi();
    let ibm: Vec<Mat4> = nv.khung.xuong.iter().map(|x| x.nghi.inverse()).collect();
    nv.khung.dat_nghich_gan(Some(ibm.clone())).unwrap();
    let mat = xuong_mat_theo_lop(&nv.khung);
    let (moi, bang) = go(&nv, &mat).unwrap();
    moi.kiem().unwrap();
    let (con_ham, mat_sau) = (nv.khung.vi_tri("con_ham").unwrap(), nv.khung.vi_tri("mat_sau").unwrap());
    assert_eq!(bang[mat_sau], None);
    let j = bang[con_ham].unwrap();
    assert_eq!(moi.khung.xuong[j].cha, Some(1), "con_ham phải nối lại vào đầu");
    assert_eq!(moi.khung.xuong[j].nghi, nv.khung.xuong[con_ham].nghi);
    let ng = moi.khung.nghich_gan.as_ref().unwrap();
    assert!(bang.iter().enumerate().all(|(b, m)| m.is_none_or(|m| ng[m] == ibm[b])));
    // Dồn: xương mặt con của đầu → đầu; mat_sau → con_ham (tổ tiên giữ gần nhất).
    let dich: Vec<usize> = (0..nv.khung.so_xuong()).map(|b| bang[b].unwrap_or(if b == mat_sau { j } else { 1 })).collect();
    let l = kiem_don(&nv, &moi, &dich);
    println!("DO don_chuoi_lech={l:e}");
    assert!(l <= 1e-6);
    let d0 = lech_max(&luoi(&nv, &nv.tu_the_nghi()), &luoi(&moi, &moi.tu_the_nghi()));
    println!("DO nghi_chuoi_lech_m={d0:e}");
    assert!(d0 <= 1e-6);
    // Tư thế: đầu gật, con_ham xoay; xương mặt (kể cả ham, mat_sau) đứng yên so với cha.
    let mut cd = ChuyenDong::nghi(&nv.khung, 3, 30.0, "thu");
    for f in 0..3 {
        let o = cd.o(f, 1);
        cd.xoay[o] = Quat::from_rotation_x(0.2 * f as f32);
        let o = cd.o(f, con_ham);
        cd.xoay[o] = Quat::from_rotation_y(0.3 * f as f32);
    }
    let cd2 = ap_bang(&cd, &bang).unwrap();
    let (mut t1, mut t2, mut dmax) = (TuThe::default(), TuThe::default(), 0.0f32);
    for f in 0..3 {
        tu_the_khung(&nv, &cd, f, &mut t1);
        tu_the_khung(&moi, &cd2, f, &mut t2);
        dmax = dmax.max(lech_max(&luoi(&nv, &t1), &luoi(&moi, &t2)));
    }
    println!("DO chuoi_chuyen_dong_lech_m={dmax:e}");
    assert!(dmax <= 1e-5);
}

#[test]
fn loi_dau_vao() {
    let nv = nhan_vat_gia();
    assert!(matches!(go(&nv, &[0]), Err(LoiXuat::DauVaoSai(_))), "gỡ xương gốc");
    assert!(matches!(go(&nv, &[99]), Err(LoiXuat::DauVaoSai(_))), "ngoài khung");
    let cd = chuyen_dong_gia(&nv);
    let (_, bang) = go(&nv, &xuong_mat_theo_lop(&nv.khung)).unwrap();
    assert!(matches!(ap_bang(&cd, &bang[..3]), Err(LoiXuat::DauVaoSai(_))));
    let mut hong = bang.clone();
    hong[1] = Some(0);
    assert!(matches!(ap_bang(&cd, &hong), Err(LoiXuat::DauVaoSai(_))));
    hong[1] = Some(5);
    assert!(matches!(ap_bang(&cd, &hong), Err(LoiXuat::DauVaoSai(_))));
}
