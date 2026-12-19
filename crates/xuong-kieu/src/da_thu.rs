//! Test đơn vị của `da` (LOI-1.4).

use super::*;

fn mau() -> Da {
    Da { con_tro: vec![0, 1, 3, 3], xuong: vec![0, 1, 2], trong_so: vec![1.0, 0.6, 0.4] }
}

#[test]
fn hang_va_nhieu_nhat() {
    let d = mau();
    assert_eq!(d.so_dinh(), 3);
    assert_eq!(d.nhieu_nhat(), 2);
    assert_eq!(d.hang(1), (&[1u32, 2][..], &[0.6f32, 0.4][..]));
    assert_eq!(d.hang(2).0.len(), 0);
    assert_eq!(Da::default().so_dinh(), 0);
}

/// CSR → bảng K (ô thừa: chỉ số 0, trọng số 0) như Python.
fn sang_bang_k(d: &Da, k: usize) -> (Vec<u32>, Vec<f32>) {
    let (mut c, mut w) = (vec![0u32; d.so_dinh() * k], vec![0f32; d.so_dinh() * k]);
    for i in 0..d.so_dinh() {
        let (x, t) = d.hang(i);
        c[i * k..i * k + x.len()].copy_from_slice(x);
        w[i * k..i * k + t.len()].copy_from_slice(t);
    }
    (c, w)
}

#[test]
fn bang_k_khu_hoi() {
    let d = mau();
    let (c, w) = sang_bang_k(&d, 3);
    assert_eq!(c, vec![0, 0, 0, 1, 2, 0, 0, 0, 0]);
    let lai = Da::tu_bang_k(&c, &w, 3).unwrap();
    assert_eq!(lai, d);
    assert_eq!(sang_bang_k(&lai, 3), (c, w));
}

#[test]
fn bang_k_sai_kich_thuoc() {
    assert!(matches!(Da::tu_bang_k(&[0, 1], &[1.0], 1), Err(LoiKieu::KichThuoc { .. })));
    assert!(matches!(Da::tu_bang_k(&[0, 1, 2], &[1.0, 0.0, 1.0], 2), Err(LoiKieu::KichThuoc { .. })));
    assert!(matches!(Da::tu_bang_k(&[], &[], 0), Err(LoiKieu::KichThuoc { .. })));
}

#[test]
fn kiem_bat_loi() {
    let d = mau();
    assert_eq!(d.kiem(3, 3), Ok(()));
    assert!(matches!(d.kiem(4, 3), Err(LoiKieu::KichThuoc { .. })));
    assert!(matches!(d.kiem(3, 2), Err(LoiKieu::ChiSoNgoai { chi_so: 2, .. })));
    let mut x = d.clone();
    x.trong_so[1] = 0.61;
    assert!(matches!(x.kiem(3, 3), Err(LoiKieu::TongTrongSo { dinh: 1, .. })));
    let mut x = d.clone();
    x.trong_so[1] = 0.6 + 5e-6; // trong ngưỡng 1e-5
    assert_eq!(x.kiem(3, 3), Ok(()));
    let mut x = d.clone();
    x.con_tro = vec![0, 2, 1, 3];
    assert!(x.kiem(3, 3).is_err());
    let mut x = d;
    x.trong_so.pop();
    assert!(matches!(x.kiem(3, 3), Err(LoiKieu::KichThuoc { .. })));
}

#[test]
fn cat_k_on_dinh_va_chuan_hoa() {
    // Hàng 0: hoà 0,25 ×4 → giữ đúng thứ tự CSR. Hàng 1: chưa sắp.
    let d = Da {
        con_tro: vec![0, 4, 7],
        xuong: vec![5, 3, 9, 1, 2, 7, 4],
        trong_so: vec![0.25, 0.25, 0.25, 0.25, 0.1, 0.6, 0.3],
    };
    let (c, cat) = d.cat_k(2);
    assert_eq!(c.con_tro, vec![0, 2, 4]);
    assert_eq!(c.xuong, vec![5, 3, 7, 4]);
    assert!((c.trong_so[0] - 0.5).abs() < 1e-7 && (c.trong_so[2] - 2.0 / 3.0).abs() < 1e-7);
    assert!((cat - 0.5).abs() < 1e-7);
    c.kiem(2, 10).unwrap();
    let (khong, cat0) = d.cat_k(0);
    assert_eq!(cat0, 0.0);
    assert_eq!(khong.xuong, vec![5, 3, 9, 1, 7, 4, 2]);
    let (rong, cat9) = d.cat_k(9);
    assert_eq!((rong, cat9), (khong, 0.0));
}

#[test]
fn chuan_hoa_hang() {
    let mut d = Da { con_tro: vec![0, 2, 2, 3], xuong: vec![0, 1, 2], trong_so: vec![1.0, 3.0, 0.0] };
    d.chuan_hoa();
    assert_eq!(d.trong_so, vec![0.25, 0.75, 0.0]);
}
