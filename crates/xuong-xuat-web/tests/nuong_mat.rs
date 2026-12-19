//! XUAT-5.2 — nướng biểu cảm xương mặt thành nút gạt, thử trên dữ liệu giả của crate.

use xuong_kieu::kieu::*;
use xuong_xuat_web::gia::{nhan_vat_gia, BieuCamGia, TEN_BIEU_CAM};
use xuong_xuat_web::kieu::LoiXuat;
use xuong_xuat_web::nuong_mat::nuong;

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

/// Lưới đủ xương ở tư thế nghỉ + các biểu cảm `ds` (áp lần lượt).
fn luoi_xuong(nv: &NhanVat, bc: &BieuCamGia, ds: &[usize]) -> Vec<Vec3> {
    let mut tt = nv.tu_the_nghi();
    ds.iter().for_each(|&i| bc.tu_the(i, &mut tt));
    let mut ra = Vec::new();
    lbs(nv, &tt, &mut ra);
    ra
}

/// Lưới nghỉ (đủ xương) + nút gạt nướng với trọng số 1 cho các biểu cảm `ds`.
fn luoi_hinh(nv: &NhanVat, h: &[Hinh], ds: &[usize]) -> Vec<Vec3> {
    let nv2 = NhanVat { hinh: h.to_vec(), ..nv.clone() };
    let mut tt = nv2.tu_the_nghi();
    ds.iter().for_each(|&i| tt.hinh[i] = 1.0);
    let mut ra = Vec::new();
    lbs(&nv2, &tt, &mut ra);
    ra
}

#[test]
fn mot_bieu_cam_khop_luoi_xuong() {
    let nv = nhan_vat_gia();
    let bc = BieuCamGia::moi(&nv);
    let h = nuong(&nv, &bc, 1e-5).unwrap();
    assert_eq!(h.len(), TEN_BIEU_CAM.len());
    let mut so_ca = 0;
    for (i, ten) in TEN_BIEU_CAM.iter().enumerate() {
        assert_eq!(h[i].ten, *ten);
        assert!(h[i].chi_so.windows(2).all(|c| c[0] < c[1]));
        let d = lech_max(&luoi_hinh(&nv, &h, &[i]), &luoi_xuong(&nv, &bc, &[i]));
        println!("DO nuong_lech_{ten}_m={d:e} (so_dinh={})", h[i].chi_so.len());
        assert!(d <= 1e-4, "{ten}: lệch {d} m > 0,1 mm");
        so_ca += 1;
    }
    assert_eq!(so_ca, 3);
}

#[test]
fn to_hop_hai_bieu_cam() {
    let nv = nhan_vat_gia();
    let bc = BieuCamGia::moi(&nv);
    let h = nuong(&nv, &bc, 1e-5).unwrap();
    // Cặp (jaw, smile) cùng đặt TRS tuyệt đối cho khoe_mieng_trai nên tổ hợp lệch nhiều nhất (đo 0,7225 mm) mà
    // vẫn ≤ 1 mm; hai cặp còn lại không chung xương.
    let cap = [(0, 1), (0, 2), (1, 2)];
    for (a, b) in cap {
        let d = lech_max(&luoi_hinh(&nv, &h, &[a, b]), &luoi_xuong(&nv, &bc, &[a, b]));
        println!("DO to_hop_{}+{}_m={d:e}", TEN_BIEU_CAM[a], TEN_BIEU_CAM[b]);
        assert!(d <= 1e-3, "tổ hợp lệch {d} m > 1 mm");
    }
}

#[test]
fn nguong_bo_dinh_nho() {
    let nv = nhan_vat_gia();
    let bc = BieuCamGia::moi(&nv);
    let du = nuong(&nv, &bc, 0.0).unwrap();
    for nguong in [1e-5f32, 1e-3] {
        let h = nuong(&nv, &bc, nguong).unwrap();
        for (hi, di) in h.iter().zip(&du) {
            assert!(hi.delta.iter().all(|d| d.length() >= nguong));
            let bo = di.chi_so.iter().zip(&di.delta).filter(|(c, _)| !hi.chi_so.contains(c));
            let bo_max = bo.map(|(_, d)| d.length()).fold(0.0, f32::max);
            assert!(bo_max < nguong);
            println!("DO nguong_{nguong:e}_{}: giu={} bo_max_m={bo_max:e}", hi.ten, hi.chi_so.len());
        }
    }
}

#[test]
fn loi_dau_vao() {
    let nv = nhan_vat_gia();
    let bc = BieuCamGia::moi(&nv);
    let khong_da = NhanVat { da: None, ..nv.clone() };
    assert!(matches!(nuong(&khong_da, &bc, 1e-5), Err(LoiXuat::DauVaoSai(_))));
    let mut ngoai = bc.clone();
    ngoai.xuong_mat.push(99);
    assert!(matches!(nuong(&nv, &ngoai, 1e-5), Err(LoiXuat::DauVaoSai(_))));
    let mut trung = nv.clone();
    trung.hinh.push(Hinh { ten: "jawOpen".into(), ..Default::default() });
    assert!(matches!(nuong(&trung, &bc, 1e-5), Err(LoiXuat::DauVaoSai(_))));
    assert!(matches!(nuong(&nv, &bc, f32::NAN), Err(LoiXuat::DauVaoSai(_))));
    assert!(matches!(nuong(&nv, &bc, -1.0), Err(LoiXuat::DauVaoSai(_))));
}
