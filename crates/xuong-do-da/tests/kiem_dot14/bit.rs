//! (2a) Thước vùng kề: đúng 4 ô đổi (chỉ lồi/lõm), 63 ô còn lại trùng TỪNG BIT thước cũ (17 tư thế); cổng = đường đo lại một ô.
use super::cfg::*;
use crate::chung_cong::lbs;
use xuong_do_da::cong::vung_ke::voi_thuoc_ke_cu;
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, chuan_bi_vung_o, do_mot_o_voi, gan_tu_the};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::bo_17;

fn bits(c: &ChiSo) -> Vec<u32> {
    vec![c.v_v0.to_bits(), c.r_r0.to_bits(), c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max.to_bits(), c.canh_min.to_bits(), c.loi_mm.to_bits(), c.lom_mm.to_bits()]
}

#[test]
#[ignore = "nặng (2 lần chạy cổng)"]
fn k2a_bon_o_doi_con_lai_trung_bit() {
    let nv = mac_dinh();
    let moi = chay(&nv, CapCong::N);
    let cu = voi_thuoc_ke_cu(|| chay(&nv, CapCong::N));
    assert_eq!((moi.o.len(), cu.o.len()), (67, 67));
    let (mut doi, mut tp) = (Vec::new(), std::collections::BTreeSet::new());
    for (a, b) in moi.o.iter().zip(&cu.o) {
        assert_eq!((&a.tu_the, &a.vung), (&b.tu_the, &b.vung));
        tp.insert(a.tu_the.clone());
        let (x, y) = (bits(&a.chi_so), bits(&b.chi_so));
        if x != y {
            let ten = ["v", "r", "lat", "xuyen", "nep", "gian2", "bep", "canh_max", "canh_min", "loi", "lom"];
            let f: Vec<&str> = (0..11).filter(|&i| x[i] != y[i]).map(|i| ten[i]).collect();
            doi.push((format!("{}/{}", a.tu_the, a.vung), f, a.chi_so.loi_mm, b.chi_so.loi_mm, a.chi_so.lom_mm, b.chi_so.lom_mm));
        }
        // ngưỡng + kết quả trượt cũng không đổi trừ 4 ô
    }
    println!("DO k2a số tư thế {} ; ô khác (mới vs cũ): {doi:#?}", tp.len());
    assert_eq!(tp.len(), 17);
    assert_eq!(doi.len(), 2, "{doi:?}");
    for d in &doi {
        assert!(d.0.starts_with("nam_tay/") && d.0.to_lowercase().contains("ring") && d.1 == vec!["loi"], "{d:?}");
    }
    // gốc trỏ (và mọi ô khác) dùng thước cũ: trùng bit — nằm ngoài `doi` ở trên
    assert!(!doi.iter().any(|d| d.0.to_lowercase().contains("index")), "gốc trỏ không được khác thước cũ");
    assert!(!xuong_do_da::nen_o::la_vung_ke("nam_tay", "leftIndexProximal") && !xuong_do_da::nen_o::la_vung_ke("nam_tay", "rightIndexProximal"));
    assert_eq!((moi.chung.the_tich_than.to_bits(), moi.chung.lech_trai_phai_mm.to_bits()), (cu.chung.the_tich_than.to_bits(), cu.chung.lech_trai_phai_mm.to_bits()));
    println!("DO k2a N trượt mới {:?} cũ {:?}", moi.chung.truot, cu.chung.truot);
    // cổng = đường đo lại một ô (chuan_bi_vung_o) và khác chuan_bi_vung (thước cũ) ở đúng 4 ô
    let nvk = cat_nhan_vat(&nv, 6);
    let g = lbs(&nvk);
    let t = bo_17(&nvk).unwrap().into_iter().find(|t| t.ten == "nam_tay").unwrap();
    let (p, tg, m) = gan_tu_the(&nvk, g.as_ref(), &xuong_phu::chuoi::mac_dinh(), &t).unwrap();
    let mut n4 = 0;
    for v in &t.vung {
        let ten = nvk.khung.xuong[v.xuong].ten.clone();
        let c = moi.o.iter().find(|o| o.tu_the == "nam_tay" && o.vung == ten).unwrap();
        let dl = do_mot_o_voi(&nvk, &chuan_bi_vung_o(&nvk, v, "nam_tay"), &m, &tg, &p, false);
        let cu1 = do_mot_o_voi(&nvk, &chuan_bi_vung(&nvk, v), &m, &tg, &p, false);
        assert_eq!(bits(&dl), bits(&c.chi_so), "{ten}: đường đo lại ≠ cổng");
        let doi_o = bits(&cu1) != bits(&dl);
        n4 += doi_o as usize;
        assert_eq!(doi_o, doi.iter().any(|d| d.0 == format!("nam_tay/{ten}")), "{ten}");
    }
    assert_eq!(n4, 2);
}
