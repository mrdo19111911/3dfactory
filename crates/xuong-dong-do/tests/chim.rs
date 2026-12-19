//! Test DONG-7.1 — đo chìm sàn (T-chim).

use xuong_dong::gia::khung_gia;
use xuong_dong_do::chim::{chim_mang, diem_ti};
use xuong_dong_do::gia::{ra_chim_gia, ra_nghi_gia, ra_truot_gia, CHIM_M};
use xuong_dong_do::kieu::*;

fn cac_khung() -> Vec<BoKhung> {
    vec![khung_gia(0, true, &[]), khung_gia(3, false, &[]), khung_gia(4, true, &[TenVrm::LeftToes, TenVrm::RightToes])]
}

#[test]
fn chim_5mm_do_tru_5() {
    for k in cac_khung() {
        let r = ra_chim_gia(&k, 12);
        let c = do_chim(&k, &r.cd);
        println!("chìm 5 mm: đo {c:.9} mm");
        assert!((c - (-CHIM_M * 1000.0)).abs() <= 0.01, "đo {c}");
    }
}

#[test]
fn dung_nghi_va_truot_khong_chim() {
    for k in cac_khung() {
        let c = do_chim(&k, &ra_nghi_gia(&k, 10).cd);
        println!("đứng nghỉ: chìm {c:e} mm");
        assert!(c >= -0.01 && c.abs() <= 0.01, "đứng nghỉ {c}");
        // trượt ngang thuần không làm chìm
        let c = do_chim(&k, &ra_truot_gia(&k, 31).cd);
        assert!(c >= -0.01, "trượt {c}");
    }
}

#[test]
fn diem_ti_du_va_dung_xuong() {
    for k in cac_khung() {
        for ben in [Ben::Trai, Ben::Phai] {
            let d = diem_ti(&k, ben);
            let co_toes = k.vrm_xuong(theo_ben(ben, TenVrm::LeftToes)).is_some();
            assert_eq!(d.len(), 2 + co_toes as usize);
            assert!(d.iter().all(|x| x.cuc_bo.is_finite() && x.xuong < k.so_xuong()));
        }
    }
}

#[test]
fn bien_khong_panic() {
    let k = khung_gia(0, true, &[]);
    assert_eq!(do_chim(&k, &ra_nghi_gia(&k, 0).cd), 0.0);
    let c = do_chim(&k, &ra_nghi_gia(&k, 1).cd);
    assert!(c.is_finite() && c.abs() <= 0.01);
    // thiếu hẳn bàn chân → 0
    let k2 = khung_gia(0, false, &[TenVrm::LeftFoot, TenVrm::RightFoot]);
    assert_eq!(do_chim(&k2, &ra_nghi_gia(&k2, 5).cd), 0.0);
    // lõi: rỗng, NaN
    assert_eq!(chim_mang(&[]), 0.0);
    assert_eq!(chim_mang(&[vec![V3::new(0.0, f64::NAN, 0.0)]]), 0.0);
    assert!((chim_mang(&[vec![V3::new(0.0, -0.002, 0.0), V3::new(1.0, 0.5, 0.0)]]) + 0.002).abs() < 1e-15);
}
