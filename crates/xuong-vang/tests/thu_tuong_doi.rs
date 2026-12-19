//! Test ngưỡng tuyệt đối + tương đối (`Nguong::tuong_doi`, `so_so_tuong_doi`, `so_f32_tuong_doi`).

use xuong_vang::kieu::{BaoCao, Nguong, NguongTuongDoi};
use xuong_vang::so;

#[test]
fn dung_tuong_doi_va_chuoi() {
    let n = Nguong::tuong_doi(1e-12, 1e-9);
    assert_eq!(n, NguongTuongDoi { tuyet_doi: 1e-12, tuong_doi: 1e-9, rms: None });
    assert_eq!(n.co_rms(1e-10).rms, Some(1e-10));
    assert!(n.chuoi().contains("1e-9") && n.chuoi().contains("|v|"), "{}", n.chuoi());
    assert!(n.co_rms(1e-10).chuoi().contains("rms≤1e-10"));
    // Kiểu cũ không đổi.
    assert_eq!(Nguong::tuyet_doi(2.0), Nguong { tuyet_doi: 2.0, rms: None });
}

#[test]
fn nguong_o_ti_le_theo_gia_tri_vang() {
    let n = Nguong::tuong_doi(0.0, 1e-9);
    // Ô lớn: lệch 5e-4 trên 1e6 = 5e-10 tương đối → đạt (tuyệt đối 1e-9 thì trượt).
    let vang = [1e6, 2.0, -3.0];
    let thuc = [1e6 + 5e-4, 2.0 + 1e-9, -3.0 - 2e-9];
    let kq = so::so_so_tuong_doi("ra.x", &thuc, &vang, n);
    assert!(kq.dat, "{kq:?}");
    assert!(!so::so_so("ra.x", &thuc, &vang, Nguong::tuyet_doi(1e-9)).dat);
    // Ô nhỏ vượt: 2.0 lệch 1e-8 → 5e-9 tương đối > 1e-9 → trượt, chỉ đúng ô 1.
    let thuc = [1e6 + 5e-4, 2.0 + 1e-8, -3.0];
    let kq = so::so_so_tuong_doi("ra.x", &thuc, &vang, n);
    assert!(!kq.dat && kq.o_lech_max == 1, "{kq:?}");
    assert!(kq.ghi_chu.contains("ô 1"), "{}", kq.ghi_chu);
    // lech_max vẫn là |Δ| tuyệt đối lớn nhất (ô 0).
    assert!((kq.lech_max - 5e-4).abs() < 1e-9, "{kq:?}");
}

#[test]
fn vang_bang_0_can_tuyet_doi() {
    // Vàng = 0: chỉ phần tuyệt đối cho phép.
    assert!(!so::so_so_tuong_doi("ra.x", &[1e-15], &[0.0], Nguong::tuong_doi(0.0, 1e-9)).dat);
    assert!(so::so_so_tuong_doi("ra.x", &[1e-15], &[0.0], Nguong::tuong_doi(1e-12, 1e-9)).dat);
    assert!(so::so_so_tuong_doi("ra.x", &[0.0], &[0.0], Nguong::tuong_doi(0.0, 0.0)).dat);
    // Mảng rỗng → đạt.
    assert!(so::so_so_tuong_doi("ra.rong", &[], &[], Nguong::tuong_doi(0.0, 0.0)).dat);
}

#[test]
fn nan_va_khac_do_dai_thi_truot() {
    let n = Nguong::tuong_doi(1e9, 1e9);
    let kq = so::so_so_tuong_doi("ra.x", &[1.0, f64::NAN], &[1.0, 2.0], n);
    assert!(!kq.dat && kq.o_lech_max == 1 && kq.ghi_chu.contains("NaN"), "{kq:?}");
    assert!(!so::so_so_tuong_doi("ra.x", &[1.0], &[f64::NAN], n).dat);
    assert!(!so::so_so_tuong_doi("ra.x", &[f64::INFINITY], &[f64::INFINITY], n).dat);
    assert!(!so::so_f32_tuong_doi("ra.f", &[f32::NAN], &[1.0], n).dat);
    let kq = so::so_so_tuong_doi("ra.x", &[1.0, 2.0], &[1.0, 2.0, 3.0], n);
    assert!(!kq.dat && kq.ghi_chu.contains("khác độ dài"), "{kq:?}");
    assert!(!so::so_f32_tuong_doi("ra.f", &[1.0], &[], n).dat);
}

#[test]
fn rms_f32_va_bao_cao() {
    // Mọi ô đạt tương đối nhưng RMS vượt → trượt.
    let n = Nguong::tuong_doi(0.0, 1e-3);
    let (vang, thuc) = ([100.0, 100.0], [100.05, 100.05]);
    assert!(so::so_so_tuong_doi("ra.x", &thuc, &vang, n).dat);
    assert!(!so::so_so_tuong_doi("ra.x", &thuc, &vang, n.co_rms(1e-2)).dat);
    let kq = so::so_f32_tuong_doi("ra.f", &[1000.0, 1.0], &[1000.0001, 1.0], Nguong::tuong_doi(0.0, 1e-6));
    assert!(kq.dat, "{kq:?}");
    let mut bc = BaoCao::moi("nguon/thu");
    bc.them(kq);
    assert!(bc.bang().contains("|v|") && bc.dat());
}
