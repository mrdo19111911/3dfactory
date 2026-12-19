//! DONG-7.3 (đối xứng): clip đối xứng giả → 0; lệch 5 mm → đo 5 ± 0,01 mm; lệch pha 0,5 với clip đi đối xứng giả;
//! ca xấu không panic.

use xuong_dong::gia::khung_gia;
use xuong_dong_do::gia::{ra_doi_xung_gia, LECH_DOI_XUNG_M};
use xuong_dong_do::kieu::*;
use xuong_dong_do::doi_xung::cap_doi_xung;

#[test]
fn doi_xung_va_lech_5mm() {
    for (hat, ngon) in [(0, true), (3, false), (77, true)] {
        let k = khung_gia(hat, ngon, &[]);
        let (p0, h0) = do_doi_xung(&k, &ra_doi_xung_gia(&k, 40, 0.0).cd, 0.0);
        let (p5, h5) = do_doi_xung(&k, &ra_doi_xung_gia(&k, 40, LECH_DOI_XUNG_M).cd, 0.0);
        println!("hạt {hat}: đối xứng {p0:.2e} mm / {h0:.2e}°; lệch 5 mm đo {p5:.6} mm / {h5:.2e}°");
        assert!(p0 <= 1e-3 && h0 <= 1e-3, "clip đối xứng phải ≈ 0");
        assert!((p5 - 5.0).abs() <= 0.01, "lệch 5 mm đo {p5}");
    }
}

/// Clip "đi" giả: tay trái vung góc a(t), tay phải góc a(t + ½) — đối xứng khi lệch pha 0,5, không khi lệch 0.
#[test]
fn lech_pha_nua_chu_ky() {
    let k = khung_gia(0, false, &[]);
    let n = 30;
    let mut cd = ChuyenDong::nghi(&k, n, 30.0, "di_gia");
    let (l, r) = (k.vrm_xuong(TenVrm::LeftUpperArm).unwrap(), k.vrm_xuong(TenVrm::RightUpperArm).unwrap());
    for f in 0..n {
        for (i, lech) in [(l, 0.0), (r, 0.5)] {
            let a = 0.4 * (std::f64::consts::TAU * (f as f64 / n as f64 + lech)).sin();
            xoay_the_gioi(&k, &mut cd, f, i, q_truc(TRAI, a));
        }
    }
    let (a, _) = do_doi_xung(&k, &cd, 0.5);
    let (b, _) = do_doi_xung(&k, &cd, 0.0);
    println!("lệch pha 0,5: {a:.2e} mm; lệch pha 0: {b:.1} mm");
    assert!(a <= 1e-3 && b > 10.0);
}

#[test]
fn ca_xau_khong_panic() {
    let k = khung_gia(0, false, &[]);
    assert_eq!(cap_doi_xung(&k).len(), 8, "vai, cánh tay, cẳng tay, bàn tay, đùi, ống, bàn chân, ngón chân");
    assert_eq!(do_doi_xung(&k, &ChuyenDong::nghi(&k, 0, 30.0, "x"), 0.5), (0.0, 0.0));
    assert!(do_doi_xung(&k, &ChuyenDong::nghi(&k, 4, 30.0, "x"), f64::NAN).0.is_nan());
    let mut cd = ChuyenDong::nghi(&k, 4, 30.0, "x");
    let o = cd.o(2, 1);
    cd.xoay[o] = q_sang_f(Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0));
    assert!(do_doi_xung(&k, &cd, 0.0).0.is_nan(), "NaN phải lộ ra");
    let kr = BoKhung::rong();
    assert_eq!(do_doi_xung(&kr, &ChuyenDong::nghi(&kr, 3, 30.0, "x"), 0.5), (0.0, 0.0));
}
