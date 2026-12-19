//! Test nội bộ NGUON-3.2: cộng chênh (1000 dat_thanh/dat_meta ngẫu nhiên) = tính từ đầu ≤ 1e-9; tên lạ giữ
//! trạng thái; dat_kieu ngoài khoảng → lỗi; khứ hồi `tham_so()`; bước 7 s·x + t.

use super::*;
use crate::gia::{ncm_gia, tham_so_gia};
use crate::kieu::ThamSo;
use crate::thanh::vang::{antonia, nap_vang};

/// Bộ sinh số ngẫu nhiên xorshift (không thêm crate).
pub(crate) struct NgauNhien(pub u64);

impl NgauNhien {
    /// Số thực đều trong [0, 1).
    pub(crate) fn so(&mut self) -> f64 {
        let s = &mut self.0;
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(crate) fn chon(&mut self, n: usize) -> usize {
        ((self.so() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

pub(crate) fn lech_max(a: &[DVec3], b: &[DVec3]) -> f64 {
    assert_eq!(a.len(), b.len(), "độ dài lưới");
    a.iter().zip(b).map(|(p, q)| (*p - *q).abs().max_element()).fold(0.0, f64::max)
}

/// `lan` lần dat_thanh (+ dat_meta nếu có meta; + xen kẽ dat_kieu và bật/tắt kẹp nếu có ≥ 2 kiểu thân) ngẫu
/// nhiên, rồi so với máy mới dat_tham_so(tham_so()) cùng cờ kẹp cuối.
fn cong_chenh_bang_tu_dau(nv: Arc<NcmNhanVat>, kep: bool, lan: usize, hat: u64) -> f64 {
    let mut r = NgauNhien(hat);
    let mut may = MayHinh::moi(nv.clone());
    may.dat_kep(kep);
    let (k_so, e_so) = (nv.thanh.so_thanh(), nv.meta.ten.len());
    let tron = nv.kieu_ten.len() > 1;
    for i in 0..lan {
        if tron && i % 97 == 50 {
            may.dat_kieu(r.chon(nv.kieu_ten.len())).unwrap();
        } else if tron && i % 131 == 70 {
            may.dat_kep(!may.kep());
        } else if e_so > 0 && i % 7 == 3 {
            may.dat_meta(r.chon(e_so), r.so() * 3.0 - 1.5);
        } else {
            let k = r.chon(k_so);
            let (lo, hi) = (nv.thanh.nho_nhat[k], nv.thanh.lon_nhat[k]);
            may.dat_thanh(k, lo + (hi - lo) * (r.so() * 2.0 - 0.5));
        }
    }
    let mut moi = MayHinh::moi(nv);
    moi.dat_kep(may.kep());
    moi.dat_tham_so(&may.tham_so()).unwrap();
    assert_eq!(moi.v(), may.v());
    let lw = may.trong_so().iter().zip(moi.trong_so()).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(lw <= 1e-12, "w lệch {lw:e}");
    lech_max(may.luoi_nghi_py_ref(), moi.luoi_nghi_py_ref())
}

#[test]
fn cong_chenh_gia() {
    for (kep, kieu) in [(true, 0), (false, 0), (true, 1), (false, 1)] {
        let mut nv = ncm_gia();
        nv.kieu_mac_dinh = kieu;
        let l = cong_chenh_bang_tu_dau(Arc::new(nv), kep, 1000, 99 + kieu as u64);
        println!("gia kep={kep} kiểu={kieu}: 1000 lần (xen đổi kiểu/kẹp) cộng chênh vs từ đầu lệch {l:.3e}");
        assert!(l <= 1e-9);
    }
}

#[test]
fn cong_chenh_antonia() {
    let Some(v) = nap_vang("trong_so") else { return };
    let nv = antonia(&v);
    for kep in [true, false] {
        let l = cong_chenh_bang_tu_dau(nv.clone(), kep, 1000, 2026);
        println!("antonia kep={kep}: 1000 dat_thanh vs dat_tham_so lệch {l:.3e} (ngưỡng 1e-9)");
        assert!(l <= 1e-9);
    }
}

#[test]
fn loi_giu_trang_thai_va_kieu() {
    let nv = Arc::new(ncm_gia());
    let mut may = MayHinh::moi(nv.clone());
    may.dat_tham_so(&tham_so_gia()).unwrap();
    let truoc = (may.v().to_vec(), may.meta().to_vec(), may.luoi_nghi_py());
    for sua in 0..3 {
        let mut p = tham_so_gia();
        match sua {
            0 => drop(p.gia_tri.insert("la".into(), 1.0)),
            1 => drop(p.tu_the.insert("la".into(), [0.1, 0.0, 0.0])),
            _ => p.kieu = "la".into(),
        }
        assert!(matches!(may.dat_tham_so(&p), Err(LoiNguon::TenLa { .. })));
        assert_eq!((may.v().to_vec(), may.meta().to_vec(), may.luoi_nghi_py()), truoc);
    }
    assert!(may.dat_kieu(2).is_err());
    may.dat_kieu(1).unwrap();
    assert_eq!(may.tham_so().kieu, "Kieu2");
    let mut khong_xuong = ncm_gia();
    khong_xuong.xuong = None;
    let mut p = tham_so_gia();
    p.tu_the.insert("lung".into(), [0.0, 0.2, 0.0]);
    assert!(matches!(MayHinh::moi(Arc::new(khong_xuong)).dat_tham_so(&p), Err(LoiNguon::KhongCoXuong(_))));
}

#[test]
fn tham_so_khu_hoi_va_bien_doi() {
    let nv = Arc::new(ncm_gia());
    let mut p = tham_so_gia();
    p.kieu = "Kieu2".into();
    p.ti_le = 1.5;
    p.tinh_tien = [0.1, -0.2, 0.3];
    p.tu_the.insert("lung".into(), [0.0, 0.3, 0.0]);
    let mut may = MayHinh::moi(nv);
    may.dat_tham_so(&p).unwrap();
    assert_eq!(may.tham_so(), p);
    let nghi = may.luoi_nghi_py();
    let co_tu_the = may.luoi_py(true, false);
    assert!(lech_max(&co_tu_the, &nghi) > 1e-3, "tư thế phải dời lưới");
    let bd = may.luoi_py(false, true);
    let can: Vec<DVec3> = nghi.iter().map(|q| *q * 1.5 + DVec3::new(0.1, -0.2, 0.3)).collect();
    assert!(lech_max(&bd, &can) < 1e-15);
    assert_eq!(may.luoi_py(false, false), nghi);
    assert_eq!(MayHinh::moi(Arc::new(ncm_gia())).tham_so(), ThamSo::default());
}

#[test]
fn thu_dat_ngoai_khoang_tra_loi() {
    let mut may = MayHinh::moi(Arc::new(ncm_gia()));
    let truoc = may.luoi_nghi_py();
    assert!(matches!(may.thu_dat_thanh(4, 0.5), Err(LoiNguon::SaiCo { can: 4, co: 5, .. })));
    assert!(matches!(may.thu_dat_meta(1, 0.5), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(may.thu_dat_goc(4, DVec3::X), Err(LoiNguon::SaiCo { .. })));
    assert_eq!(may.luoi_nghi_py(), truoc);
    may.thu_dat_thanh(0, 0.5).unwrap();
    may.thu_dat_meta(0, 0.5).unwrap();
    may.thu_dat_goc(1, DVec3::X).unwrap();
    assert_ne!(may.luoi_nghi_py(), truoc);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "dat_thanh: thanh 9")]
fn dat_thanh_ngoai_khoang_debug_assert() {
    MayHinh::moi(Arc::new(ncm_gia())).dat_thanh(9, 1.0);
}
