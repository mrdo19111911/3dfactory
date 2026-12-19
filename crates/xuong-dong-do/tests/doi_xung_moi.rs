//! DONG-8.1: thước đối xứng (`do_doi_xung_tuy`); mặc định = `ChuanHoaDai` từ 2026-12-12. Khung giả + clip đối xứng →
//! cả hai thước mới = 0, `Cu` qua tuỳ chọn TRÙNG BIT `do_doi_xung_cu`, mặc định ≤ 1e-3 so với `Cu`; khung lệch dài một tay 6 mm → cũ ≈ 6 mm, (a) ≈ 0; chuyển động lệch thật → bắt được.

use xuong_dong::gia::{delta_tu_xoay_tg_nghi, khung_gia};
use xuong_dong_do::doi_xung::{do_doi_xung, do_doi_xung_cu, do_doi_xung_tuy, KieuDoiXung};
use xuong_dong_do::gia::{ra_doi_xung_gia, LECH_DOI_XUNG_M};
use xuong_dong_do::kieu::*;

const MOI: [KieuDoiXung; 2] = [KieuDoiXung::ChuanHoaDai, KieuDoiXung::SoGocKhop];

fn xuong_vrm(k: &BoKhung, t: TenVrm) -> usize {
    k.vrm_xuong(t).unwrap()
}

#[test]
fn doi_xung_that_su_cho_khong_va_cu_trung_bit() {
    // Cũ → mới, người dùng duyệt 2026-12-12: mặc định = ChuanHoaDai; hàm `do_doi_xung` đi qua mặc định.
    assert_eq!(KieuDoiXung::default(), KieuDoiXung::ChuanHoaDai);
    let mut lech_max = 0.0f64;
    for (hat, ngon) in [(0, true), (3, false), (77, true)] {
        let k = khung_gia(hat, ngon, &[]);
        for lech in [0.0, LECH_DOI_XUNG_M] {
            let cd = ra_doi_xung_gia(&k, 40, lech).cd;
            let cu = do_doi_xung_cu(&k, &cd, 0.0);
            let bit = |p: (f64, f64)| (p.0.to_bits(), p.1.to_bits());
            // Hàm cũ qua tuỳ chọn `Cu` trùng bit công thức gốc.
            assert_eq!(bit(cu), bit(do_doi_xung_tuy(&k, &cd, 0.0, KieuDoiXung::Cu)), "Cu phải trùng bit");
            // `do_doi_xung` (mọi lời gọi cũ) = mặc định mới.
            let mac_dinh = do_doi_xung_tuy(&k, &cd, 0.0, KieuDoiXung::default());
            assert_eq!(bit(do_doi_xung(&k, &cd, 0.0)), bit(mac_dinh), "do_doi_xung phải = mặc định");
            // Khung giả: mới ≈ cũ (lệch lớn nhất in ra).
            lech_max = lech_max.max((mac_dinh.0 - cu.0).abs()).max((mac_dinh.1 - cu.1).abs());
            assert!((mac_dinh.0 - cu.0).abs() <= 1e-3 && (mac_dinh.1 - cu.1).abs() <= 1e-3, "{mac_dinh:?} vs {cu:?}");
        }
        let cd = ra_doi_xung_gia(&k, 40, 0.0).cd;
        for kieu in MOI {
            let (mm, do_) = do_doi_xung_tuy(&k, &cd, 0.0, kieu);
            assert!(mm <= 1e-3 && do_ <= 1e-3, "{kieu:?}: {mm} mm / {do_}°");
        }
    }
    println!("lệch lớn nhất Cu vs ChuanHoaDai trên khung giả: {lech_max:e}");
}

/// Dời cánh tay dưới PHẢI (và cả cây con) `mm` theo đúng hướng liên kết cánh tay trên → lệch dài, hướng giữ nguyên.
fn keo_dai_tay_phai(k: &mut BoKhung, mm: f32) {
    let (up, lo) = (xuong_vrm(k, TenVrm::RightUpperArm), xuong_vrm(k, TenVrm::RightLowerArm));
    let v = (k.dau(lo) - k.dau(up)).normalize() * (mm / 1000.0);
    let n = k.so_xuong();
    let mut trong = vec![false; n];
    for b in 0..n {
        trong[b] = b == lo || k.xuong[b].cha.is_some_and(|c| trong[c]);
        if trong[b] {
            k.xuong[b].nghi.w_axis += v.extend(0.0);
        }
    }
    k.xuong[up].dai += mm / 1000.0;
}

#[test]
fn lech_dai_6mm_cu_bao_6_moi_a_bang_0() {
    let mut k = khung_gia(0, true, &[]);
    keo_dai_tay_phai(&mut k, 6.0);
    let cd = ra_doi_xung_gia(&k, 40, 0.0).cd; // góc đối xứng hoàn toàn
    let cu = do_doi_xung_cu(&k, &cd, 0.0).0;
    let a =do_doi_xung_tuy(&k, &cd, 0.0, KieuDoiXung::ChuanHoaDai);
    let b = do_doi_xung_tuy(&k, &cd, 0.0, KieuDoiXung::SoGocKhop);
    println!("cũ {cu:.4} mm; (a) {:.5} mm {:.5}°; (b) {:.5} mm {:.5}°", a.0, a.1, b.0, b.1);
    assert!((5.9..=6.1).contains(&cu), "cũ phải ≈ 6 mm, được {cu}");
    assert!(a.0 <= 0.01 && a.1 <= 0.01, "(a) phải ≈ 0, được {a:?}");
    assert!(b.0 <= 0.01 && b.1 <= 0.01, "(b) phải ≈ 0, được {b:?}");
}

#[test]
fn chuyen_dong_lech_that_su_van_bi_bat() {
    let k = khung_gia(0, true, &[]);
    let mut cd = ra_doi_xung_gia(&k, 40, 0.0).cd;
    let phai = xuong_vrm(&k, TenVrm::RightUpperArm);
    for f in 0..40 {
        // tay phải vung biên độ 0,3 rad thay vì 0,5 và lệch pha 0,1 chu kỳ
        let g = 0.3 * (std::f64::consts::TAU * (f as f64 / 40.0 + 0.1)).sin();
        let o = cd.o(f, phai);
        cd.xoay[o] = delta_tu_xoay_tg_nghi(&k, phai, Q::from_axis_angle(TRAI, g));
    }
    let cu = do_doi_xung_cu(&k, &cd, 0.0);
    let a =do_doi_xung_tuy(&k, &cd, 0.0, KieuDoiXung::ChuanHoaDai);
    let b = do_doi_xung_tuy(&k, &cd, 0.0, KieuDoiXung::SoGocKhop);
    println!("cũ {cu:?}; (a) {a:?}; (b) {b:?}");
    assert!(a.0 > 1.0 && a.1 > 0.5, "(a) phải bắt được: {a:?}");
    assert!(b.1 > 0.5, "(b) phải bắt được độ: {b:?}");
}

#[test]
fn ca_xau_khong_panic() {
    let k = khung_gia(0, false, &[]);
    for kieu in MOI {
        assert_eq!(do_doi_xung_tuy(&k, &ChuyenDong::nghi(&k, 0, 30.0, "x"), 0.5, kieu), (0.0, 0.0));
        assert!(do_doi_xung_tuy(&k, &ChuyenDong::nghi(&k, 4, 30.0, "x"), f64::NAN, kieu).0.is_nan());
        let mut cd = ChuyenDong::nghi(&k, 4, 30.0, "x");
        let o = cd.o(2, 1);
        cd.xoay[o] = q_sang_f(Q::from_xyzw(f64::NAN, 0.0, 0.0, 1.0));
        let (mm, do_) = do_doi_xung_tuy(&k, &cd, 0.0, kieu);
        assert!(mm.is_nan() || do_.is_nan(), "{kieu:?}: NaN phải lộ ra");
    }
}
