//! (6) Nền v6 vs v5: đúng ô nào khác; ô khác = số đo THẬT của mặc định mới ở tư thế mới (tự đo lại); trần lồi; ô ngoài danh sách
//! không tệ hơn > 5 % so với #14 + tư thế cũ; N 67/67; P không có ô đạt → trượt. 67 ô × 11 chỉ số.

use crate::chung_cong::{antonia, ch_cong, lbs, phu14, vrm_cua_ten};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{BoNen, BANG_PHU14_K6_V5, BANG_PHU18_K6_V6, NEN_CHUNG_PHU14_K6_V5, NEN_CHUNG_PHU18_K6_V6};
use xuong_do_da::tu_the_chuan::voi_tu_the_cu;
use xuong_kieu::kieu::NhanVat;

/// Danh sách ô được đổi nền theo điều phối: khuỷu (5 mức), gối 120°, ngồi xổm cẳng chân, vai 90°, vai 150°, nắm tay.
pub fn doi(t: &str, vrm: &str) -> bool {
    t.starts_with("khuyu_") || ["goi_120", "vai_90", "vai_150", "nam_tay"].contains(&t) || (t == "ngoi_xom" && vrm.ends_with("LowerLeg"))
}

const TEN_CS: [&str; 11] = ["V", "r", "lat", "xuyen", "nep", "gian2", "bep05", "cmax", "cmin", "loi", "lom"];

fn cs(c: &ChiSo) -> [f64; 11] {
    [c.v_v0 as f64, c.r_r0 as f64, c.lat as f64, c.xuyen_them as f64, c.nep_moi as f64, c.gian2 as f64, c.bep05 as f64, c.canh_max as f64, c.canh_min as f64, c.loi_mm as f64, c.lom_mm as f64]
}

/// Chỉ số j tệ hơn > 5 % (có sàn tuyệt đối để khỏi bắt nhiễu): đếm tăng; V/r/cạnh xa 1 hơn; lồi tăng; lõm sâu hơn.
fn te_hon(j: usize, cu: f64, moi: f64) -> bool {
    match j {
        0 | 1 => (moi - 1.0).abs() > (cu - 1.0).abs() * 1.05 + 1e-9 && (moi - 1.0).abs() - (cu - 1.0).abs() >= 0.002,
        2..=6 => moi > cu * 1.05,
        7 => moi - 1.0 > (cu - 1.0) * 1.05 && moi - cu >= 0.01,
        8 => false, // cmin: không có trong cổng N/P (chỉ thông tin)
        9 => moi > cu * 1.05 && moi - cu >= 0.05,
        _ => moi < cu * 1.05 - 1e-9 && cu - moi >= 0.05 && moi < 0.0, // lõm: sâu hơn
    }
}

fn gan_nen(a: Option<f32>, b: f32) -> bool {
    a.is_some_and(|a| a == b || (a - b).abs() <= 1e-5 * b.abs().max(1e-3))
}

#[test]
fn bang_v6_khac_v5_chi_o_trong_danh_sach() {
    let (mut khac, mut trong_ds) = (0, 0);
    for (a, b) in BANG_PHU18_K6_V6.iter().zip(&BANG_PHU14_K6_V5) {
        assert_eq!((a.tu_the, a.vung), (b.tu_the, b.vung));
        trong_ds += doi(a.tu_the, a.vung) as usize;
        if a.nen != b.nen {
            khac += 1;
            assert!(doi(a.tu_the, a.vung), "{} {} khác v5 mà ngoài danh sách", a.tu_the, a.vung);
        }
    }
    println!("DO nen_o_trong_danh_sach={trong_ds} nen_o_that_su_khac_v5={khac}");
    assert_eq!(trong_ds, 48);
    assert!(khac <= 48);
    assert_eq!(NEN_CHUNG_PHU18_K6_V6, NEN_CHUNG_PHU14_K6_V5, "nền toàn cục phải = v5");
    // trần lồi ô đổi nền (bảng v6)
    for o in BANG_PHU18_K6_V6.iter().filter(|o| doi(o.tu_the, o.vung)) {
        let l = o.nen.loi.unwrap();
        if o.tu_the.starts_with("khuyu_") || o.tu_the == "goi_120" || o.tu_the == "ngoi_xom" {
            assert!(l <= 7.0, "{} {}: lồi nền {l} > 7", o.tu_the, o.vung);
        }
        if o.tu_the == "vai_90" {
            assert!(l <= 4.0, "{} {}: lồi nền {l} > 4", o.tu_the, o.vung);
        }
    }
}

fn chay(nv: &NhanVat, cap: CapCong, ch: &CauHinhCong, cu: bool) -> KetQuaCong {
    let f = || chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, ch);
    if cu { voi_tu_the_cu(f) } else { f() }
}

#[test]
fn nen_v6_la_so_do_that_ngoai_danh_sach_khong_te_hon_n_67() {
    let goc = antonia();
    let nvm = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let nv14 = phu14(&goc);
    let ch5 = CauHinhCong { nen: BoNen::V5, ..CauHinhCong::default() };
    let (nm, pm) = (chay(&nvm, CapCong::N, &ch_cong(), false), chay(&nvm, CapCong::P, &ch_cong(), false));
    let (n0, p0) = (chay(&nv14, CapCong::N, &ch5, true), chay(&nv14, CapCong::P, &ch5, true));
    assert_eq!((nm.o.len(), pm.o.len(), n0.o.len()), (67, 67, 67));
    let (mut max_rel, mut te, mut so_doi) = (0f64, Vec::new(), 0);
    for (i, o) in nm.o.iter().enumerate() {
        let vr = vrm_cua_ten(&nvm.khung, &o.vung);
        let v6 = BANG_PHU18_K6_V6.iter().find(|x| x.tu_the == o.tu_the && x.vung == vr).unwrap();
        let v5 = BANG_PHU14_K6_V5.iter().find(|x| x.tu_the == o.tu_the && x.vung == vr).unwrap();
        let c = &o.chi_so;
        if doi(&o.tu_the, &vr) {
            so_doi += 1;
            let n = &v6.nen;
            let dem = [c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05];
            let bang = [n.lat, n.xuyen, n.nep, n.gian2, n.bep05];
            assert_eq!(bang.map(|x| x.unwrap()), dem, "{} {vr}: số đếm nền v6 ≠ số đo thật", o.tu_the);
            for (a, b) in [(n.v, c.v_v0), (n.r, c.r_r0), (n.canh_max, c.canh_max), (n.loi, c.loi_mm), (n.lom, c.lom_mm)] {
                assert!(gan_nen(a, b) || (a.is_some_and(f32::is_nan) && b.is_nan()), "{} {vr}: nền v6 {a:?} ≠ đo {b}", o.tu_the);
                max_rel = max_rel.max(a.map_or(0.0, |a| ((a - b).abs() / b.abs().max(1e-3)) as f64));
            }
        } else {
            assert_eq!(v6.nen, v5.nen, "{} {vr}: ngoài danh sách mà đổi nền", o.tu_the);
            let (a, b) = (cs(&n0.o[i].chi_so), cs(c));
            assert_eq!((&n0.o[i].tu_the, &n0.o[i].vung), (&o.tu_the, &o.vung));
            for j in 0..11 {
                if te_hon(j, a[j], b[j]) {
                    te.push(format!("{}/{vr} {}: cũ {:.4} → mới {:.4}", o.tu_the, TEN_CS[j], a[j], b[j]));
                }
            }
        }
    }
    println!("DO nen_o_doi_so_do_that={so_doi} max_lech_tuong_doi={max_rel:.2e}");
    println!("DO ngoai_ds_te_hon_5pct={} {te:?}", te.len());
    // N: 67/67 ô đạt; toàn cục đạt (nền |V thân−1| riêng vai_150 = 0,010467, điều phối 2026-12-12)
    let n_dat = nm.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("DO n_o_dat={n_dat}/67 n_chung_truot={:?} n_cu_o_dat={}/67", nm.chung.truot, n0.o.iter().filter(|o| o.truot.is_empty()).count());
    assert_eq!(n_dat, 67);
    assert!(nm.chung.truot.is_empty(), "toàn cục N phải đạt: {:?}", nm.chung.truot);
    // P: so cũ (24) / mới (32) và ô đổi trạng thái
    let dat = |k: &KetQuaCong| k.o.iter().map(|o| o.truot.is_empty()).collect::<Vec<bool>>();
    let (dm, d0) = (dat(&pm), dat(&p0));
    let mat: Vec<String> = (0..67).filter(|&i| d0[i] && !dm[i]).map(|i| format!("{}/{}", pm.o[i].tu_the, pm.o[i].vung)).collect();
    let moi: Vec<String> = (0..67).filter(|&i| !d0[i] && dm[i]).map(|i| format!("{}/{}", pm.o[i].tu_the, pm.o[i].vung)).collect();
    println!("DO p_cu={} p_moi={} dat_thanh_truot={mat:?} truot_thanh_dat={moi:?}", d0.iter().filter(|x| **x).count(), dm.iter().filter(|x| **x).count());
    println!("DO p_chung_truot_moi={:?} cu={:?} lech_tp {:.3} → {:.3}", pm.chung.truot, p0.chung.truot, p0.lech_trai_phai_mm, pm.lech_trai_phai_mm);
    assert!(mat.is_empty(), "ô đạt → trượt: {mat:?}");
    assert_eq!((d0.iter().filter(|x| **x).count(), dm.iter().filter(|x| **x).count()), (24, 32));
    assert!(te.is_empty(), "ô ngoài danh sách tệ hơn > 5 %: {te:#?}");
}
