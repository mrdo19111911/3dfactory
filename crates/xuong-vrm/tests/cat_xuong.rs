//! Cảnh báo cắt da xuống 4 xương/đỉnh của bộ VRM: ca giả 6 xương (số đỉnh + phần cắt của phép cắt thật), ca ≤ 4 xương, k > 4.

use xuong_kieu::kieu::Da;
use xuong_vrm::bo_vrm::BoXuatVrm;
use xuong_vrm::cat_xuong::{canh_bao_cat_vrm, cat_da_vrm, kiem_xuong_phu, la_xuong_phu, thong_ke_giua, ThongKeCat};
use xuong_vrm::gia::{chuyen_dong_gia, nhan_vat_t, them_vrm_gia};
use xuong_vrm::kieu::{BoXuat, GoiXuat, LoiXuat, TuyChonXuat};

/// Đỉnh i: `so_xuong(i)` xương (0..), w ∝ m, m-1, …, 1 (Σ = 1).
fn da_gia(n: usize, so_xuong: impl Fn(usize) -> usize) -> Da {
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for i in 0..n {
        let m = so_xuong(i);
        for j in 0..m {
            da.xuong.push(j as u32);
            da.trong_so.push((m - j) as f32 / (m * (m + 1) / 2) as f32); // Σ = 1
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Tự tính phần bỏ khi một đỉnh có m xương w = m, m-1, …, 1 và giữ 4: (Σ 1..m-4) / (Σ 1..m).
fn bo_ty(m: usize) -> f64 {
    ((m - 4) * (m - 3) / 2) as f64 / (m * (m + 1) / 2) as f64
}

fn xuat_canh_bao(da: Da) -> Vec<String> {
    xuat_canh_bao_k(da, 0)
}

fn xuat_canh_bao_k(da: Da, k: u8) -> Vec<String> {
    let mut nv = nhan_vat_t();
    assert_eq!(da.so_dinh(), nv.dinh.len());
    nv.da = Some(da);
    let (them, cd) = (them_vrm_gia(), [chuyen_dong_gia(&nv.khung)]);
    let goi = GoiXuat { ten: "g", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
    let kq = BoXuatVrm.xuat(&goi, &TuyChonXuat { so_xuong_moi_dinh: k, ..Default::default() }).expect("xuất vrm ca giả");
    kq.canh_bao.into_iter().filter(|c| c.contains("VRM chỉ chứa 4 xương")).collect()
}

/// Cắt tay giữ 4 xương đầu (w giảm dần) rồi chuẩn hoá — để so số tự tính với `thong_ke_giua`.
fn cat_4_dau(da: &Da) -> Da {
    let mut ra = Da { con_tro: vec![0], ..Default::default() };
    for c in da.con_tro.windows(2) {
        let (a, b) = (c[0] as usize, (c[1] as usize).min(c[0] as usize + 4));
        let t: f32 = da.trong_so[a..b].iter().sum();
        ra.xuong.extend_from_slice(&da.xuong[a..b]);
        ra.trong_so.extend(da.trong_so[a..b].iter().map(|w| w / t));
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    ra
}

#[test]
fn thong_ke_dung_so_tu_tinh() {
    let da = da_gia(10, |i| match i { 0 => 6, 1 => 5, 2 => 8, _ => 4 });
    let tk = thong_ke_giua(&da, &cat_4_dau(&da));
    let (a, b, c) = (bo_ty(6), bo_ty(5), bo_ty(8));
    assert_eq!(tk.so_dinh_cat, 3);
    assert!((tk.cat_max - a.max(b).max(c)).abs() < 1e-6, "{tk:?}");
    assert!((tk.cat_tb - (a + b + c) / 3.0).abs() < 1e-6, "{tk:?}");
    assert!(canh_bao_cat_vrm(&tk, 0)[0].contains("3 đỉnh bị cắt"));
    let da4 = da_gia(10, |_| 4);
    assert_eq!(thong_ke_giua(&da4, &cat_4_dau(&da4)).so_dinh_cat, 0);
    assert!(canh_bao_cat_vrm(&ThongKeCat::default(), 4).is_empty());
    let cb = canh_bao_cat_vrm(&ThongKeCat::default(), 6);
    assert!(cb.len() == 1 && cb[0].contains("k = 6"), "{cb:?}");
}

#[test]
fn bo_vrm_canh_bao_dung_mot_dong_khi_co_cat() {
    let n = nhan_vat_t().dinh.len();
    let cb = xuat_canh_bao(da_gia(n, |i| if i % 2 == 0 { 6 } else { 3 }));
    assert_eq!(cb.len(), 1, "{cb:?}");
    // Số trong cảnh báo = số của phép cắt thật (cùng luật DA, khung gốc), không phải cắt top-4 theo trọng số.
    let (nv, da) = (nhan_vat_t(), da_gia(n, |i| if i % 2 == 0 { 6 } else { 3 }));
    let (_, tk) = cat_da_vrm(&da, &nv.khung);
    assert_eq!(tk.so_dinh_cat, n.div_ceil(2));
    assert!(tk.cat_max > 0.0 && tk.cat_tb > 0.0 && tk.cat_tb <= tk.cat_max + 1e-9, "{tk:?}");
    assert!(cb[0].contains(&format!("{} đỉnh bị cắt", tk.so_dinh_cat)), "{}", cb[0]);
    assert!(cb[0].contains(&format!("lớn nhất {:.2} %", tk.cat_max * 100.0)), "{}", cb[0]);
    assert!(cb[0].contains(&format!("trung bình {:.2} %", tk.cat_tb * 100.0)), "{}", cb[0]);
    assert!(cb[0].contains("GLB thường"));
    println!("DO canh_bao_mau={}", cb[0]);
}

#[test]
fn bo_vrm_khong_canh_bao_khi_du_4_xuong() {
    let n = nhan_vat_t().dinh.len();
    assert!(xuat_canh_bao(da_gia(n, |i| 1 + i % 4)).is_empty());
}

#[test]
fn bo_vrm_k_lon_hon_4_van_ghi_4_va_canh_bao() {
    let n = nhan_vat_t().dinh.len();
    let cb = xuat_canh_bao_k(da_gia(n, |_| 4), 8);
    assert_eq!(cb.len(), 0, "chỉ lọc dòng 'VRM chỉ chứa': {cb:?}");
    let mut nv = nhan_vat_t();
    nv.da = Some(da_gia(n, |_| 4));
    let (them, cd) = (them_vrm_gia(), [chuyen_dong_gia(&nv.khung)]);
    let goi = GoiXuat { ten: "g", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
    let kq = BoXuatVrm.xuat(&goi, &TuyChonXuat { so_xuong_moi_dinh: 8, ..Default::default() }).expect("xuất vrm k=8");
    assert!(kq.canh_bao.iter().any(|c| c.contains("bỏ qua k = 8")), "{:?}", kq.canh_bao);
}

#[test]
fn kiem_xuong_phu_don_vi() {
    let mut nv = nhan_vat_t();
    assert!(la_xuong_phu("upper_armL_xoan1") && la_xuong_phu("x_sua2") && la_xuong_phu("a_khop1") && !la_xuong_phu("hips") && !la_xuong_phu("forearm_xoan.L"));
    assert!(kiem_xuong_phu(&nv).is_ok(), "người giả không có xương phụ");
    let b = nv.khung.so_xuong() - 1;
    nv.khung.xuong[b].ten = "upper_armL_xoan1".into();
    match kiem_xuong_phu(&nv) {
        Err(LoiXuat::ThieuGhiXuongPhu { so, mau }) => assert!(so == 1 && mau == ["upper_armL_xoan1"], "{so} {mau:?}"),
        r => panic!("mong ThieuGhiXuongPhu, được {r:?}"),
    }
    nv.ghi_chu.insert("xuong_phu".into(), "[]".into());
    assert!(matches!(kiem_xuong_phu(&nv), Err(LoiXuat::GhiXuongPhuHong(_))), "ghi rỗng bỏ sót xương phụ");
}
