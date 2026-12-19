//! Nền |V thân − 1| RIÊNG theo tư thế (bộ v6): `vai_150` = 0,010467 (trần cứng 0,011), 16 tư thế còn lại nền chung 0,004634.
//! Test thường, thuần số (không dựng nhân vật): `nen_o::v_than_dat`, `NEN_V_THAN_RIENG_V6`.

use xuong_do_da::kieu::CapCong;
use xuong_do_da::nen_o::{nen_v_than_rieng, nguong_chung_o_voi, v_than_dat, BoNen, NEN_CHUNG_O, NEN_V_THAN_RIENG_V6};

fn ngc(bo: BoNen) -> Option<f32> {
    nguong_chung_o_voi(bo, CapCong::N).the_tich_than
}

#[test]
fn nen_rieng_vai_150_dung_so_va_duoi_tran_cung() {
    assert_eq!(NEN_V_THAN_RIENG_V6.len(), 1);
    let n = nen_v_than_rieng(BoNen::V6, "vai_150").unwrap();
    assert_eq!(n, 0.010467);
    assert!(n <= 0.011, "trần cứng 0,011");
    assert!(nen_v_than_rieng(BoNen::V6, "van_than_45").is_none());
    assert!(nen_v_than_rieng(BoNen::V5, "vai_150").is_none() && nen_v_than_rieng(BoNen::V4, "vai_150").is_none());
}

#[test]
fn nen_chung_khong_doi() {
    assert_eq!(NEN_CHUNG_O.the_tich_than, Some(0.004633863));
    assert_eq!(ngc(BoNen::V6), Some(0.004633863 * 1.05));
}

#[test]
fn pha_thu_tu_the_khac_vuot_nen_chung_truot() {
    let m = ngc(BoNen::V6);
    assert!(!v_than_dat(BoNen::V6, CapCong::N, "van_than_45", 0.0050, m));
    assert!(v_than_dat(BoNen::V6, CapCong::N, "van_than_45", 0.004175, m));
}

#[test]
fn pha_thu_vai_150() {
    let m = ngc(BoNen::V6);
    assert!(!v_than_dat(BoNen::V6, CapCong::N, "vai_150", 0.0112, m), "0,0112 phải trượt");
    assert!(v_than_dat(BoNen::V6, CapCong::N, "vai_150", 0.0105, m), "0,0105 phải đạt");
    assert!(v_than_dat(BoNen::V6, CapCong::N, "vai_150", 0.010467, m));
}

#[test]
fn v5_v4_va_muc_p_khong_ngoai_le() {
    for bo in [BoNen::V5, BoNen::V4] {
        let m = ngc(bo).unwrap();
        assert!(v_than_dat(bo, CapCong::N, "vai_150", m, Some(m)) && !v_than_dat(bo, CapCong::N, "vai_150", m * 1.001, Some(m)), "v5/v4 vẫn nền chung {m}");
    }
    let p = nguong_chung_o_voi(BoNen::V6, CapCong::P).the_tich_than;
    assert_eq!(p, Some(0.02));
    assert!(v_than_dat(BoNen::V6, CapCong::P, "vai_150", 0.0112, p));
    assert!(!v_than_dat(BoNen::V6, CapCong::P, "van_than_45", 0.0201, p));
}
