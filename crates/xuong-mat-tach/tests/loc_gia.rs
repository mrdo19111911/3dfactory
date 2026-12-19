//! MAT-3.2 trên dữ liệu giả (`gia::tam_gia`): khoảng hở nhỏ thì giữ, lớn thì bỏ; đảo chạm (hàn) thì giữ,
//! đảo xa không nối cạnh thì bỏ; lọc lần hai không bỏ gì thêm; lỗi đầu vào.

use xuong_mat_tach::gia::tam_gia;
use xuong_mat_tach::kieu::{CauHinhLoc, NhomTrongSo};
use xuong_mat_tach::loc::loc_nhom;

#[test]
fn ho_nho_giu_dao_han_giu() {
    let (d, t, g) = tam_gia(12, 10, 0.0002);
    let (ra, bc) = loc_nhom(&d, &t, &g, &CauHinhLoc::default()).unwrap();
    assert_eq!(bc[0].so_thanh_phan, 2, "cột 0–3 | cột 10–11 + đảo hàn");
    assert_eq!(bc[0].so_dinh_bo, 0);
    assert!((bc[0].ty_le_chinh - 1.0).abs() < 1e-6);
    assert!(bc[0].ty_le_chinh_luoi < 0.95);
    assert_eq!(ra, g);
}

#[test]
fn ho_lon_bo_dao_xa_bo() {
    let (d, t, g) = tam_gia(30, 28, 0.0002);
    let (ra, bc) = loc_nhom(&d, &t, &g, &CauHinhLoc::default()).unwrap();
    assert_eq!(bc[0].so_dinh_bo, 12, "cột 28–29 (8) + đảo (4) cách 24 cm > 10 cạnh");
    assert_eq!(ra.dinh.len(), 16);
    assert!((bc[0].ty_le_chinh - 16.0 / 28.0).abs() < 1e-6);
    let (d, t, g) = tam_gia(12, 10, 0.05);
    let (_, bc) = loc_nhom(&d, &t, &g, &CauHinhLoc::default()).unwrap();
    assert_eq!(bc[0].dinh_bo, ((d.len() - 4) as u32..d.len() as u32).collect::<Vec<_>>(), "đảo không nối cạnh, xa 5 cm");
    // Lọc lại kết quả: không bỏ thêm, khối chính 100 %.
    let (ra, _) = loc_nhom(&d, &t, &g, &CauHinhLoc::default()).unwrap();
    let (_, bc2) = loc_nhom(&d, &t, &ra, &CauHinhLoc::default()).unwrap();
    assert_eq!(bc2[0].so_dinh_bo, 0);
    assert!(bc2[0].ty_le_chinh >= 0.95);
}

#[test]
fn he_so_ho_dieu_khien_nguong() {
    let (d, t, g) = tam_gia(12, 10, 0.0002);
    let ch = CauHinhLoc { he_so_ho: 2.0, ..Default::default() };
    let (_, bc) = loc_nhom(&d, &t, &g, &ch).unwrap();
    assert_eq!(bc[0].so_dinh_bo, 12, "hở 6 cm > 2 cạnh → bỏ");
}

#[test]
fn dau_vao_hong() {
    let (d, mut t, g) = tam_gia(12, 10, 0.0002);
    let mut h = g.clone();
    h.dinh[0] = 9_999;
    assert!(loc_nhom(&d, &t, &h, &CauHinhLoc::default()).is_err());
    let mut h = g.clone();
    h.trong_so.pop();
    assert!(loc_nhom(&d, &t, &h, &CauHinhLoc::default()).is_err());
    t.push([0, 1, 9_999]);
    assert!(loc_nhom(&d, &t, &g, &CauHinhLoc::default()).is_err());
    // Nhóm rỗng / một đỉnh: không lỗi, không bỏ.
    let mut h = NhomTrongSo::rong();
    h.them("rong", &[], &[]);
    h.them("mot", &[5], &[1.0]);
    let (_, bc) = loc_nhom(&d, &t[..t.len() - 1], &h, &CauHinhLoc::default()).unwrap();
    assert!(bc.iter().all(|b| b.so_dinh_bo == 0));
}
