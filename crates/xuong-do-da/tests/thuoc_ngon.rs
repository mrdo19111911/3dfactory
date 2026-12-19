//! DA-2.10 vòng 2 — thước lồi khớp NGÓN (thước v4): R_mỏm = `C_MOM_NGON` × dài đốt, bỏ đỉnh của xương xa hơn đốt.
//! Chứng minh: so golden nền v4 với v3, CHỈ 30 ô nắm tay đổi và chỉ ở lồi / lõm (+ Rm, bán kính mỏm lưu kèm); mọi ô,
//! mọi chỉ số khác và toàn cục trùng tuyệt đối. Phần đo (ignored):
//! `cargo test -p xuong-do-da --release --test thuoc_ngon -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, phong};
use xuong_do_da::cong::ban_kinh_vung::{ban_kinh, la_khop_ngon, BAN_KINH_MOM_KHAC, C_MOM_NGON};
use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, dinh_xa_hon, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{NenO, BANG_K6, BANG_K6_V4, NEN_CHUNG_K6, NEN_CHUNG_K6_V4};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

/// Chỉ số được phép đổi (dùng chung bán kính mỏm): lồi, lõm, và Rm lưu kèm trong golden.
const DOI_DUOC: [&str; 3] = ["ra.o.loi", "ra.o.lom", "ra.o.Rm"];

fn trung(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// Golden v3 → v4 (nền cổng bật phụ k = 6, và LBS thuần k = 0 của `tests/cong.rs`): mọi khoá `vao.*`/`ra.*` trùng
/// từng bit, trừ `DOI_DUOC` ở đúng các ô nắm tay.
#[test]
fn golden_chi_o_nam_tay_doi_loi_lom() {
    so_golden("nen_antonia_phu_k6", "nen_antonia_phu_k6_v4");
    so_golden("nen_antonia_lbs_k0_v3", "nen_antonia_lbs_k0_v4");
}

fn so_golden(ca_cu: &str, ca_moi: &str) {
    let nap = |ca: &str| xuong_vang::nap::nap("da", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden {ca}"));
    let (cu, moi) = (nap(ca_cu), nap(ca_moi));
    assert_eq!(cu.khoa(), moi.khoa());
    let tt = cu.chuoi("vao.o.tu_the").unwrap();
    let nam: Vec<bool> = tt.iter().map(|t| t == "nam_tay").collect();
    assert_eq!((nam.len(), nam.iter().filter(|x| **x).count()), (67, 30));
    let mut so_doi = [0usize; 3];
    for k in cu.khoa().iter().filter(|k| k.starts_with("ra.") || k.starts_with("vao.")) {
        let (Ok(a), Ok(b)) = (cu.f64(k), moi.f64(k)) else {
            assert_eq!(cu.chuoi(k).unwrap(), moi.chuoi(k).unwrap(), "{k}");
            continue;
        };
        assert_eq!(a.len(), b.len(), "{k}");
        let doi: Vec<usize> = (0..a.len()).filter(|&i| !trung(a[i], b[i])).collect();
        match DOI_DUOC.iter().position(|d| d == k) {
            Some(j) => {
                assert!(doi.iter().all(|&i| nam[i]), "{k}: ô ngoài nắm tay đổi {doi:?}");
                so_doi[j] = doi.len();
            }
            None => assert!(doi.is_empty(), "{k}: đổi ở {doi:?}"),
        }
    }
    println!("{ca_moi}: ô nắm tay đổi (lồi, lõm, Rm) {so_doi:?} / 30; 37 ô khác trùng tuyệt đối");
    assert_eq!(so_doi[2], 30, "Rm phải đổi ở mọi khớp ngón");
}

/// Bảng Rust v4 so với v3: ô ngoài nắm tay trùng hệt; ô nắm tay chỉ khác lồi/lõm; toàn cục trùng.
#[test]
fn bang_rust_chi_doi_loi_lom_nam_tay() {
    let bo_mom = |x: &NenO| (x.tu_the, x.vung, x.nen.v, x.nen.r, [x.nen.lat, x.nen.xuyen, x.nen.nep, x.nen.gian2, x.nen.bep05], x.nen.canh_max);
    let mut doi = 0;
    for (a, b) in BANG_K6.iter().zip(&BANG_K6_V4) {
        assert_eq!(bo_mom(a), bo_mom(b));
        if a.tu_the != "nam_tay" {
            assert_eq!(a, b);
        } else {
            doi += (a.nen.loi != b.nen.loi || a.nen.lom != b.nen.lom) as usize;
        }
    }
    assert_eq!(NEN_CHUNG_K6, NEN_CHUNG_K6_V4);
    println!("bảng Rust: {doi}/30 ô nắm tay đổi lồi/lõm, 37/37 ô khác trùng");
}

/// Luật bán kính: khớp ngón R_mỏm = 0,5 × dài đốt (< dài đốt: không tới khớp kế sau), theo cỡ; khớp khác giữ thước cũ.
#[test]
fn ban_kinh_mom_ngon_theo_dai_dot() {
    let nv = antonia();
    let k = &nv.khung;
    let ngon: Vec<usize> = (0..k.so_xuong()).filter(|&i| la_khop_ngon(k, i)).collect();
    assert_eq!(ngon.len(), 30);
    for &i in &ngon {
        let rm = ban_kinh(k, i, 1.0).1;
        assert_eq!(rm, C_MOM_NGON * k.xuong[i].dai);
        assert!(rm < k.xuong[i].dai && rm < BAN_KINH_MOM_KHAC, "{}", k.xuong[i].ten);
    }
    for v in [TenVrm::LeftFoot, TenVrm::Spine, TenVrm::Chest, TenVrm::LeftHand] {
        assert_eq!(ban_kinh(k, k.vrm_xuong(v).unwrap(), 1.0).1, BAN_KINH_MOM_KHAC, "{v:?}");
    }
    let to = phong(&nv, 1.2);
    for &i in &ngon {
        assert!((ban_kinh(&to.khung, i, 1.2).1 - 1.2 * ban_kinh(k, i, 1.0).1).abs() < 1e-6);
    }
}

/// Luật loại đỉnh: ô nắm tay không chứa đỉnh của xương xa hơn đốt, vẫn có đỉnh; ô khác không bị loại gì.
#[test]
fn loai_dinh_xa_hon_chi_o_ngon() {
    let nv = antonia();
    let mut so_loai = 0;
    for t in bo_17(&nv).unwrap() {
        for vg in &t.vung {
            let (vd, xa) = (chuan_bi_vung(&nv, vg), dinh_xa_hon(&nv, vg.xuong));
            if t.ten == "nam_tay" {
                so_loai += xa.iter().filter(|x| **x).count();
                assert!(!vd.dinh_mom.is_empty(), "{}", vg.xuong);
                assert!(vd.dinh_mom.iter().all(|&v| !xa[v as usize]));
                assert!(vd.ban_kinh_mom < BAN_KINH_MOM_KHAC);
            } else {
                assert!(xa.iter().all(|x| !x), "{} {}", t.ten, vg.xuong);
            }
        }
    }
    assert!(so_loai > 0);
}

fn nam(kq: &KetQuaCong) -> impl Iterator<Item = &KetQuaTuThe> {
    kq.o.iter().filter(|o| o.tu_the == "nam_tay")
}

/// Đo theo thước mới: da cứng (k = 1) lồi > 2 mm ở ≤ 2/30 ô nắm tay (khẳng định); in số ô P / N nắm tay khi ngón
/// tắt / bật.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn do_nam_tay_thuoc_moi() {
    let ds = xuong_phu::chuoi::mac_dinh();
    let nvp = xuong_phu::chuoi::them_chuoi(&antonia(), &ds).unwrap();
    let chay = |nv: &NhanVat, cap, k| chay_cong_k(nv, &lbs, &ds, cap, &CauHinhCong { k, ..CauHinhCong::v1() });
    let cung = chay(&nvp, CapCong::P, 1);
    let loi: Vec<f32> = nam(&cung).map(|o| o.chi_so.loi_mm).collect();
    let so_loi = loi.iter().filter(|l| **l > 2.0).count();
    println!("da cứng k=1: {so_loi}/30 ô lồi > 2 mm; lồi max {:.2} mm", loi.iter().cloned().fold(f32::MIN, f32::max));
    assert_eq!(loi.len(), 30, "số ô nắm tay");
    assert!(so_loi <= 2, "thước v4: da cứng k=1 lồi > 2 mm ở {so_loi}/30 ô nắm tay (phải ≤ 2)");
    let nvn = xuong_phu::ngon::them_vao(&nvp, &xuong_phu::ngon::CauHinhNgon::KHUYEN_DUNG).unwrap();
    for (ten, nv) in [("ngón tắt", &nvp), ("ngón bật", &nvn)] {
        for cap in [CapCong::P, CapCong::N] {
            let kq = chay(nv, cap, CauHinhCong::default().k);
            let dat = nam(&kq).filter(|o| o.truot.is_empty()).count();
            let loi2 = nam(&kq).filter(|o| o.chi_so.loi_mm > 2.0).count();
            let tong = kq.o.iter().filter(|o| o.truot.is_empty()).count();
            println!("{ten} {cap:?}: nắm tay đạt {dat}/30 (lồi > 2 mm: {loi2}); tổng đạt {tong}/67; toàn cục {:?}", kq.chung.truot);
        }
    }
}
