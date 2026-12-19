//! DA-2.1: dữ liệu giả trùng bản Python (golden `xuong/vang/da/gia_*.npz`, sinh bằng
//! `xuong/vang_py/sinh_da_gia.py`) ≤ 1e-9 ở f64, ≤ 1e-6 sau khi ép f32; và hợp lệ (Σw = 1, cha < con, chỉ số đúng).

mod chung;

use xuong_kieu::kieu::{NhanVat, TenVrm};
use xuong_phu::gia::{self, Gia64, ThamSoOng};
use xuong_vang::kieu::BaoCao;

fn so_ca(ca: &str, g: Gia64, co_luoi: bool) {
    let v = chung::nap(ca);
    assert_eq!(v.truc(), "gltf");
    let nv = g.thanh_nhan_vat();
    let mut bc = BaoCao::moi(&format!("da/{ca}"));
    chung::so_khung(&mut bc, &v, &g, &nv);
    if co_luoi {
        chung::so_luoi(&mut bc, &v, &g, &nv);
    }
    chung::ket(bc);
}

#[test]
fn ong_trung_python() {
    so_ca("gia_ong", gia::ong_thu_f64(&ThamSoOng::default()), true);
}

#[test]
fn vai_trung_python() {
    so_ca("gia_vai", gia::vai_gia_f64(), true);
}

#[test]
fn hang_trung_python() {
    so_ca("gia_hang", gia::hang_gia_f64(), true);
}

#[test]
fn khung_tay_trung_python() {
    so_ca("gia_tay", gia::ban_tay_gia_f64(true), false);
}

/// Kiểm bất biến của một nhân vật giả (không gọi hàm `todo!` của lõi).
fn hop_le(nv: &NhanVat) {
    let n = nv.dinh.len();
    let b = nv.khung.so_xuong();
    assert!(n > 0 && b > 0, "{}: rỗng", nv.ten);
    assert!(nv.dinh.iter().all(|p| p.is_finite()), "{}: NaN trong đỉnh", nv.ten);
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        assert!(x.cha.is_none_or(|c| c < i), "{}: xương {i} có cha sau nó", nv.ten);
        assert!(x.dai > 0.0 && x.nghi.is_finite());
        // Ma trận nghỉ trực chuẩn: cột X, Y, Z đơn vị, det = +1.
        let m = glam::Mat3::from_mat4(x.nghi);
        assert!((m.determinant() - 1.0).abs() < 1e-5, "{}: det nghỉ xương {i}", nv.ten);
    }
    assert!(nv.tam.iter().flatten().all(|&i| (i as usize) < n), "{}: tam trỏ ngoài", nv.ten);
    let da = nv.da.as_ref().expect("có da");
    assert_eq!(da.so_dinh(), n);
    assert_eq!(da.con_tro[0], 0);
    assert!(da.con_tro.windows(2).all(|c| c[0] <= c[1]));
    assert_eq!(*da.con_tro.last().unwrap() as usize, da.xuong.len());
    assert_eq!(da.xuong.len(), da.trong_so.len());
    for i in 0..n {
        let (x, w) = da.hang(i);
        assert!(!x.is_empty(), "{}: đỉnh {i} không có xương", nv.ten);
        assert!(x.iter().all(|&j| (j as usize) < b));
        assert!(w.windows(2).all(|c| c[0] >= c[1]), "{}: hàng {i} không giảm dần", nv.ten);
        let s: f32 = w.iter().sum();
        assert!((s - 1.0).abs() <= 1e-5, "{}: Σw đỉnh {i} = {s}", nv.ten);
    }
    for (_, i) in &nv.khung.ten_vrm {
        assert!(*i < b);
    }
}

#[test]
fn moi_bo_gia_hop_le() {
    let ds = [gia::ong_thu(), gia::vai_gia(), gia::hang_gia(), gia::ban_tay_gia(false), gia::ban_tay_gia(true)];
    for nv in &ds {
        hop_le(nv);
    }
    assert_eq!((ds[0].dinh.len(), ds[0].tam.len(), ds[0].khung.so_xuong()), (1220, 2400, 4));
    assert_eq!((ds[1].dinh.len(), ds[1].khung.so_xuong()), (1380, 5));
    assert_eq!((ds[2].dinh.len(), ds[2].khung.so_xuong()), (1380, 5));
    assert_eq!((ds[3].dinh.len(), ds[3].khung.so_xuong()), (700, 17));
    assert_eq!((ds[4].dinh.len(), ds[4].khung.so_xuong()), (1400, 34));
}

#[test]
fn ban_tay_du_15_dot_moi_tay() {
    let nv = gia::ban_tay_gia(true);
    let ngon = ["Thumb", "Index", "Middle", "Ring", "Little"];
    for ben in ["left", "right"] {
        let dem = TenVrm::TAT_CA
            .iter()
            .filter(|t| t.ten().starts_with(ben) && ngon.iter().any(|n| t.ten().contains(n)))
            .filter(|t| nv.khung.vrm_xuong(**t).is_some())
            .count();
        assert_eq!(dem, 15, "{ben}: số đốt ngón");
    }
    // Đốt ngón nhận trọng số thật (không chỉ có tên).
    let da = nv.da.as_ref().unwrap();
    let dot = nv.khung.vrm(TenVrm::LeftIndexDistal.ten()).unwrap() as u32;
    assert!(da.xuong.contains(&dot));
}

#[test]
fn tu_the_gia_dat_dung_xuong() {
    let nv = gia::ong_thu();
    let cd = gia::tu_the_gia(&nv.khung, &[("ong_chan", glam::Vec3::new(1.0, 0.0, 0.0))]).unwrap();
    assert_eq!((cd.so_khung, cd.so_xuong), (1, 4));
    assert!((cd.xoay[2].x - 0.5f32.sin()).abs() < 1e-6);
    assert!(gia::tu_the_gia(&nv.khung, &[("khong_co", glam::Vec3::X)]).is_err());
}
