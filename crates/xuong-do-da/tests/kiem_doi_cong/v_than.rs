//! (7) `the_tich_than` toàn cục: |V thân − 1| mỗi tư thế, mới vs cũ, và quét nâng đòn D; (8) thước lồi/lõm ở `vai_150` mới:
//! lồi 26 mm đến từ đỉnh nào, N lồi của ô còn ý nghĩa không, theo D.

use crate::chung_cong::{antonia, lbs, phu14};
use crate::vai150::do_vung;
use std::collections::BTreeMap;
use xuong_do_da::cong::xuong_chu::bang_chinh;
use xuong_do_da::cong::{cat::cat_nhan_vat, chuan_bi_vung, gan_tu_the};
use xuong_do_da::nen_o::{BANG_PHU14_K6_V5, BANG_PHU18_K6_V6};
use xuong_do_da::nguong::nguong_n;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::the_tich_than::{tam_than_chinh, TI_LE_BO_MAC_DINH};
use xuong_do_da::tu_the_chuan::vai_nhip::vai_nhip_muc;
use xuong_do_da::tu_the_chuan::*;
use xuong_kieu::kieu::*;

/// |V thân / V0 − 1| của từng tư thế trong `tts` trên `nv` (đã cắt k = 6 như cổng).
fn v_than(nvk: &NhanVat, tts: &[TuTheChuan]) -> Vec<(String, f64)> {
    let gan = lbs(nvk);
    let phu = xuong_phu::chuoi::mac_dinh();
    let tam = tam_than_chinh(nvk, TI_LE_BO_MAC_DINH);
    let v0 = the_tich_kin(&nvk.dinh, &tam);
    tts.iter().map(|t| (t.ten.clone(), (the_tich_kin(&gan_tu_the(nvk, gan.as_ref(), &phu, t).unwrap().0, &tam) / v0 - 1.0).abs())).collect()
}

fn max_ten(v: &[(String, f64)]) -> (&str, f64) {
    v.iter().fold(("", 0.0), |m, x| if x.1 > m.1 { (x.0.as_str(), x.1) } else { m })
}

#[test]
fn v_than_toan_cuc_tu_dau_ra_va_quet_nang_don() {
    let goc = antonia();
    let nvm = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap(), 6);
    let nv14 = cat_nhan_vat(&phu14(&goc), 6);
    let moi = v_than(&nvm, &bo_17(&nvm).unwrap());
    let cu = voi_tu_the_cu(|| v_than(&nv14, &bo_17(&nv14).unwrap()));
    let (m_moi, m_cu) = (max_ten(&moi), max_ten(&cu));
    println!("DO v_than_max moi={}:{:.5} cu={}:{:.5} nguong_P=0.02 nen_v5x1.05={:.5}", m_moi.0, m_moi.1, m_cu.0, m_cu.1, 0.00463 * 1.05);
    for ((t, a), (_, b)) in moi.iter().zip(&cu) {
        println!("DO v_than {t:<16} cu {b:.6} moi {a:.6}");
    }
    // tách do xương phụ hay do tư thế: 4 ô (xương phụ #14/mới) × (tư thế cũ/mới) chỉ ở vai_150
    let vai = |nv: &NhanVat, cu: bool| {
        let f = || v_than(nv, &[tu_the(&nv.khung, "vai_150", CachVai::KhongChiaDon).unwrap()])[0].1;
        if cu { voi_vai_150_cu(f) } else { f() }
    };
    println!("DO v_than_vai150 #14+cu={:.5} #14+moi={:.5} macdinh+cu={:.5} macdinh+moi={:.5}", vai(&nv14, true), vai(&nv14, false), vai(&nvm, true), vai(&nvm, false));
    // quét nâng đòn D (độ): 0 = chỉ cánh tay (cũ)
    for d in [0.0, 3.0, 6.0, 9.0, 12.0, 13.5, 20.0, 37.7] {
        let t = vai_nhip_muc(&nvm.khung, 150.0, d).unwrap();
        println!("DO v_than_quet D={d:>5.1} {:.5}", v_than(&nvm, &[t])[0].1);
    }
    assert_eq!(m_moi.0, "vai_150", "tư thế gây |V thân − 1| lớn nhất (mới)");
    // 0,00958 = trục đòn CŨ; 0,010467 = trục đòn ĐÚNG chuyển động của app (xương đòn nâng đúng; điều phối 2026-12-12)
    assert!((m_moi.1 - 0.010467).abs() < 5e-5 && (m_cu.1 - 0.00463).abs() < 5e-5, "{m_moi:?} {m_cu:?}");
    assert!(m_moi.1 < 0.02, "vượt ngưỡng P");
}

#[test]
fn thuoc_loi_lom_vai_150_dinh_nao_gay_26mm() {
    let nvm = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap(), 6);
    let k = &nvm.khung;
    let nen = |b: &[xuong_do_da::nen_o::NenO; 67]| b.iter().find(|x| x.tu_the == "vai_150" && x.vung == "leftUpperArm").unwrap().nen;
    let (n5, n6) = (nen(&BANG_PHU14_K6_V5), nen(&BANG_PHU18_K6_V6));
    let (g5, g6) = (nguong_n(&n5), nguong_n(&n6));
    println!("DO loi_nen v5={:.2} v6={:.2} | tran_N_loi v5={:.2} v6={:.2} | tran_N_lom v5={:.2} v6={:.2} (mm)", n5.loi.unwrap(), n6.loi.unwrap(), g5.loi_max_mm.unwrap(), g6.loi_max_mm.unwrap(), g5.lom_min_mm.unwrap(), g6.lom_min_mm.unwrap());
    for d in [0.0, 3.0, 6.0, 9.0, 13.5] {
        let t = vai_nhip_muc(k, 150.0, d).unwrap();
        let c = do_vung(&nvm, &t, &t.vung[0]);
        println!("DO loi_lom_quet D={d:>5.1} lồi {:+.2} lõm {:+.2} V {:.3}", c.loi_mm, c.lom_mm, c.v_v0);
    }
    // phân rã ở tư thế cổng (D = 13,5): đỉnh trong 7 cm nhóm theo xương chính trội của đỉnh
    let t = tu_the(k, "vai_150", CachVai::KhongChiaDon).unwrap();
    let vd = chuan_bi_vung(&nvm, &t.vung[0]);
    let (dinh, tg, _) = gan_tu_the(&nvm, lbs(&nvm).as_ref(), &xuong_phu::chuoi::mac_dinh(), &t).unwrap();
    let (tam_moi, chinh, da) = (tg[vd.vung.xuong].w_axis.truncate().as_dvec3(), bang_chinh(&nvm), nvm.da.as_ref().unwrap());
    let mut nhom: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    for &v in &vd.dinh_mom {
        let r0 = (nvm.dinh[v as usize] - vd.tam_nghi).length() as f64;
        if r0 >= vd.ban_kinh_mom as f64 {
            continue;
        }
        let d = ((dinh[v as usize].as_dvec3() - tam_moi).length() - r0) * 1000.0;
        let (xs, ws) = da.hang(v as usize);
        let x = (0..xs.len()).fold(0, |m, i| if ws[i] > ws[m] { i } else { m });
        let c = chinh[xs[x] as usize];
        let ten = k.vrm_cua(c).map_or(k.xuong[c].ten.clone(), |t| t.ten().to_string());
        let e = nhom.entry(ten).or_insert((0, f64::NEG_INFINITY, f64::INFINITY));
        *e = (e.0 + 1, e.1.max(d), e.2.min(d));
    }
    for (ten, (n, loi, lom)) in &nhom {
        println!("DO loi_lom_nhom {ten:<14} {n:>4} đỉnh: lồi {loi:+.2} lõm {lom:+.2}");
    }
    let canh = nhom.get("leftUpperArm").copied().unwrap_or((0, f64::NAN, f64::NAN));
    let ngoai = nhom.iter().filter(|(t, _)| t.as_str() != "leftUpperArm").fold(f64::NEG_INFINITY, |m, (_, v)| m.max(v.1));
    println!("DO loi_lom_chi_dinh_cua_canh_tay loi={:.2} lom={:.2} | max loi cac nhom khac={ngoai:.2}", canh.1, canh.2);
}
