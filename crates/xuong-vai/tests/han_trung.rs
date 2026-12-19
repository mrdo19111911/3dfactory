//! Test nhanh (dữ liệu giả) của `han_trung`: mảnh có đỉnh trùng chỗ (đường may) bị dời lệch từng đỉnh → sau đồng bộ
//! không còn cặp nào tách, mỗi nhóm về trung bình; da cả nhóm theo đỉnh đầu; số đỉnh/tam giác không đổi.

use xuong_kieu::kieu::Da;
use xuong_vai::han_trung::{chi_so_sot, dem_tach, dong_bo_da, dong_bo_vi_tri, nhom_trung};
use xuong_vai::kieu::{Manh, Vec3};

/// Hai tam giác dính nhau qua cạnh may: đỉnh 1≡3, 2≡4 (cùng chỗ, khác chỉ số).
fn luoi() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::X, Vec3::Y, Vec3::new(1.0, 1.0, 0.0)];
    (d, vec![[0, 1, 2], [3, 5, 4]])
}

#[test]
fn dinh_trung_bi_doi_lech_thi_duoc_dong_bo_ve_trung_binh() {
    let (goc, tam) = luoi();
    let nh = nhom_trung(&goc);
    assert_eq!(nh, vec![vec![1, 3], vec![2, 4]]);
    let mut d = goc.clone();
    d[1] += Vec3::new(0.0, 0.0, 0.004);
    d[3] += Vec3::new(0.0, 0.0, 0.010);
    assert_eq!(dem_tach(&d, &nh), 1, "trước đồng bộ: cặp 1–3 tách 6 mm");
    dong_bo_vi_tri(&mut d, &nh);
    assert_eq!(dem_tach(&d, &nh), 0);
    assert!((d[1].z - 0.007).abs() < 1e-6 && d[1] == d[3], "về trung bình");
    assert_eq!((d.len(), tam.len()), (6, 2));
}

#[test]
fn da_ca_nhom_theo_dinh_dau() {
    let (goc, _) = luoi();
    let nh = nhom_trung(&goc);
    // Đỉnh i có một xương i, trọng số 1.
    let mut da = Da { con_tro: (0..=6).collect(), xuong: (0..6).collect(), trong_so: vec![1.0; 6], ..Default::default() };
    dong_bo_da(&mut da, &nh, 6);
    assert_eq!(da.xuong, vec![0, 1, 2, 1, 2, 5]);
    assert_eq!(da.con_tro.len(), 7);
}

/// Hai mảnh TRÙNG TÊN ở giữa bộ, mảnh đầu bị loại: mảnh còn lại phải ghép với mảnh vào thứ 2 chứ không phải thứ 0.
#[test]
fn hai_manh_trung_ten_ghep_theo_chi_so() {
    let m = |ten: &str, x: f32| Manh { ten: ten.into(), dinh: vec![Vec3::new(x, 0.0, 0.0); 3], ..Default::default() };
    let truoc = vec![m("a", 0.0), m("ao", 1.0), m("ao", 2.0), m("b", 3.0)];
    let sau = vec![truoc[2].clone(), truoc[3].clone()];
    assert_eq!(chi_so_sot(&truoc, &sau), vec![2, 3], "mảnh 'ao' còn lại là bản thứ 2");
    assert_eq!(chi_so_sot(&truoc, &truoc), vec![0, 1, 2, 3]);
    assert!(chi_so_sot(&truoc, &[]).is_empty());
}
