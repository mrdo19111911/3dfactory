//! Test DONG-0.3: dữ liệu giả của `xuong-dong-ik`.

use xuong_dong::gia::khung_gia;
use xuong_dong_ik::gia::*;
use xuong_dong_ik::kieu::*;

#[test]
fn ca_hai_doan_dung_loai() {
    let tam = |(g, d, a, b, _): (V3, V3, f64, f64, V3)| ((d - g).length(), a, b);
    let (l, a, b) = tam(ca_hai_doan_gia());
    assert!(l < a + b && l > (a - b).abs());
    let (l, a, b) = tam(ca_hai_doan_ngoai_tam());
    assert!(l > a + b);
    let (l, a, b) = tam(ca_hai_doan_sat_goc());
    assert!(l < (a - b).abs());
}

#[test]
fn dich_co_chan() {
    let k = khung_gia(0, true, &[]);
    let i = k.vrm_xuong(TenVrm::RightFoot).unwrap();
    let d = dich_co_chan_nghi(&k, Ben::Phai, 5);
    assert_eq!(d.len(), 5);
    assert!(d.iter().all(|p| (*p - k.dau(i).as_dvec3()).length() < 1e-12));
    let t = dich_co_chan_truot(&k, Ben::Phai, 5, 0.03);
    assert!((t[4] - t[0] - TRUOC * 0.03).length() < 1e-12 && (t[0] - d[0]).length() < 1e-12);
    let k2 = khung_gia(0, false, &[TenVrm::LeftFoot]);
    assert!(dich_co_chan_nghi(&k2, Ben::Trai, 3).is_empty());
}
