//! DA-5.2: chốt cấu hình da mặc định — LBS + xương phụ MẶC ĐỊNH = cấu hình #14 (`CauHinhPhu::default()` =
//! `DE_XUAT_14`: K 0,10 · R 2 · V 3 · nới vùng trộn 1; 206 xương), cắt k = 6, thước v4, nền cổng N v5.
//! - Golden Python: `xuong/vang/da/phu14_antonia_f32.npz` (xương phụ #14, `_sinh_da_do_nen_phu14.py` + bản Python của
//!   luật nới `_sinh_da_do_nen_noi.py`) và `nen_antonia_phu14_k6_v5.npz` (`sinh_da_do_nen.py --phu bat14 --k 6`).
//! - Bảng Rust `src/nen_o_k6_v5.rs` CHÉP MÁY (`_sinh_da_do_nen_rs.py nen_antonia_phu14_k6_v5`) = `nen_o::BANG`.
//! ĐỢT 13 (đổi cổng da): mặc định MỚI = `them_mac_dinh` (#14 + #18 + #16; xương/trọng số = #14) + `nam_tay` mới, nền v6
//! (`nen_o_k6_v6.rs` = golden `nen_antonia_phu18_k6_v6`). Các test #14/v5 dưới đây giữ NGHĨA CŨ bằng cách gọi #14 TƯỜNG MINH
//! (`chung_cong::phu14`) và tư thế cũ (`voi_tu_the_cu`: nắm tay + vai 150° cũ); test v6: `bang_v6_trung_golden`, `cong_n_mac_dinh_v6`.
//! Chạy: `cargo test -p xuong-do-da --release --test chot_da -- --include-ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, ch_cong, lbs, lech_o, nap_nen, phu14, vrm_cua_ten, OVang};
use xuong_do_da::cong::tam_cha::voi_thuoc_cu;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{BoNen, NenO, BANG, BANG_PHU14_K6_V5, BANG_PHU18_K6_V6, NEN_CHUNG_O, NEN_CHUNG_PHU14_K6_V5, NEN_K, NGUON};

use xuong_do_da::tu_the_chuan::voi_tu_the_cu;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::{them_mac_dinh, CauHinhPhu};

const NEN_V5: &str = "nen_antonia_phu14_k6_v5";
const NEN_V6: &str = "nen_antonia_phu18_k6_v6";
const PHU14: &str = "phu14_antonia_f32";

fn gan(a: Option<f32>, b: f64) -> bool {
    a.is_some_and(|a| (a as f64 - b).abs() <= 1e-6 * b.abs().max(1e-3))
}

fn nv14() -> NhanVat {
    phu14(&antonia())
}

/// Các hằng đã chốt: cơ sở xương phụ = #14, mặc định = #14 + #18 + #16, k = 6, bảng đang dùng v6.
#[test]
fn hang_so_da_chot() {
    assert_eq!(CauHinhPhu::default(), CauHinhPhu::DE_XUAT_14);
    let m = xuong_phu::cau_hinh_18::MAC_DINH;
    assert!(m.co_so == CauHinhPhu::DE_XUAT_14 && m.k_tran_cao == 0.30 && m.he_khe == 1.0 && m.k_doan_chi);
    assert_eq!((NEN_K, xuong_da::cat_k::K_MAC_DINH), (6, 6));
    assert_eq!(BANG, BANG_PHU18_K6_V6);
    assert_eq!(BoNen::default(), BoNen::V6);
    assert!(NGUON.ends_with(&format!("{NEN_V6}.npz")));
    let n = xuong_phu::ngon::Ngon::default();
    assert!(n.cau_hinh.tat(), "ngón (DA-2.10) mặc định TẮT");
    assert!(!xuong_phu::can_lap::CauHinhLap::default().bat, "cân lặp mặc định TẮT");
}

/// Bảng `nen_o_k6_v5.rs` = golden v5 từng ô (≤ 1e-6 tương đối, đếm trùng) + nền toàn cục.
#[test]
fn bang_v5_trung_golden() {
    kiem_bang(&BANG_PHU14_K6_V5, NEN_V5, &NEN_CHUNG_PHU14_K6_V5);
}

/// Bảng `nen_o_k6_v6.rs` = golden v6 từng ô + nền toàn cục (= v5); ô ngoài danh sách đổi nền = v5 từng bit.
#[test]
fn bang_v6_trung_golden() {
    kiem_bang(&BANG, NEN_V6, &NEN_CHUNG_O);
    let doi = |t: &str, v: &str| t.starts_with("khuyu_") || ["goi_120", "vai_90", "vai_150", "nam_tay"].contains(&t) || (t == "ngoi_xom" && v.ends_with("LowerLeg"));
    let mut so_doi = 0;
    for (a, b) in BANG.iter().zip(&BANG_PHU14_K6_V5) {
        assert_eq!((a.tu_the, a.vung), (b.tu_the, b.vung));
        if doi(a.tu_the, a.vung) { so_doi += 1 } else { assert_eq!(a.nen, b.nen, "{} {} ngoài danh sách mà khác v5", a.tu_the, a.vung) }
    }
    assert_eq!(so_doi, 48);
    // nền toàn cục v6 = v5 trừ |V thân − 1| (đo lại riêng ở lượt 3, điều phối quyết; < 1 %)
    assert_eq!(NguongChung { the_tich_than: NEN_CHUNG_PHU14_K6_V5.the_tich_than, ..NEN_CHUNG_O }, NEN_CHUNG_PHU14_K6_V5);
    assert!(NEN_CHUNG_O.the_tich_than.is_some_and(|v| v < 0.01));
}

fn kiem_bang(bang: &[NenO; 67], ca: &str, c: &NguongChung) {
    let (vang, lech, vthan): (Vec<OVang>, f64, f64) = nap_nen(ca);
    assert_eq!((vang.len(), bang.len()), (67, 67));
    for g in &vang {
        let n = bang.iter().find(|x| x.tu_the == g.tu_the && x.vung == g.vung)
            .unwrap_or_else(|| panic!("thiếu ô {} {}", g.tu_the, g.vung)).nen;
        let dem = [n.lat, n.xuyen, n.nep, n.gian2, n.bep05].map(|x| x.map(|c| c as i64));
        assert_eq!(dem, g.dem.map(Some), "{} {}", g.tu_the, g.vung);
        assert!(gan(n.v, g.v) && gan(n.r, g.r) && gan(n.canh_max, g.canh_max) && gan(n.loi, g.loi) && gan(n.lom, g.lom),
                "{} {}: {n:?}", g.tu_the, g.vung);
    }
    let gv = xuong_vang::nap::nap("da", ca).unwrap().unwrap();
    let (w, l) = (gv.f64("ra.chung.w_bo_max").unwrap()[0], gv.f64("ra.chung.lech_cat_mm").unwrap()[0]);
    assert!(gan(c.lech_trai_phai_mm, lech) && gan(c.the_tich_than, vthan) && c.cat_k == Some(6));
    assert!(gan(c.cat_k_w_max, w) && gan(c.cat_k_lech_mm, l), "{w} {l}");
}

/// Rust #14 (`them_theo(DE_XUAT_14)`) = golden Python `phu14_antonia_f32`: 206 xương (54 + 24 xoắn + 96 sửa + 32
/// vành), cùng tên/cha, da cùng cấu trúc hàng, |Δw| nhỏ.
#[test]
fn antonia_14_trung_python_206_xuong() {
    let nv = nv14();
    assert_eq!(nv.khung.so_xuong(), 206);
    let g = xuong_vang::nap::nap("da", PHU14).unwrap().unwrap_or_else(|| panic!("thiếu xuong/vang/da/{PHU14}"));
    let ten = g.chuoi("ra.khung_phu.ten").unwrap();
    let cha = g.i64("ra.khung_phu.cha").unwrap();
    assert_eq!(ten.len(), 206);
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        assert_eq!((&x.ten, x.cha.map_or(-1, |c| c as i64)), (&ten[i], cha[i]), "xương {i}");
    }
    let da = nv.da.as_ref().unwrap();
    let u = |k: &str| g.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    let (ct, xs, ws) = (u("ra.da_phu.con_tro"), u("ra.da_phu.xuong"), g.f32("ra.da_phu.trong_so").unwrap());
    let mut lech = 0.0f32;
    let mut khac_hang = 0;
    for v in 0..nv.dinh.len() {
        let (a, b) = (da.con_tro[v] as usize..da.con_tro[v + 1] as usize, ct[v] as usize..ct[v + 1] as usize);
        let mut ra: Vec<(u32, f32)> = a.map(|k| (da.xuong[k], da.trong_so[k])).collect();
        let mut py: Vec<(u32, f32)> = b.map(|k| (xs[k], ws[k])).collect();
        ra.sort_by_key(|x| x.0);
        py.sort_by_key(|x| x.0);
        if ra.iter().map(|x| x.0).ne(py.iter().map(|x| x.0)) {
            khac_hang += 1;
            continue;
        }
        lech = ra.iter().zip(&py).fold(lech, |m, (x, y)| m.max((x.1 - y.1).abs()));
    }
    println!("da #14 Rust vs Python: {khac_hang} hàng khác tập xương, |Δw| max {lech:.3e}");
    assert_eq!(khac_hang, 0);
    assert!(lech <= 1e-6, "|Δw| {lech}");
    // mặc định mới (#14 + #18 + #16) chỉ đổi bảng K: cùng xương, cùng da từng bit với #14
    let m = them_mac_dinh(&antonia()).unwrap();
    assert_eq!((&m.khung, &m.da), (&nv.khung, &nv.da), "mặc định mới phải cùng xương + trọng số #14");
}

/// Cổng N (LBS, k = 6) trên Antonia + xương phụ #14 (tường minh) + `nam_tay` CŨ dựng bằng Rust: từng ô = golden v5 (V/r/cạnh ± 1e-4, đếm
/// TRÙNG, lồi/lõm ± 2e-3 mm) ĐỦ 67/67; toàn cục trùng golden ± 1e-4 tương đối; cổng N ĐẠT (67/67 ô + toàn cục). In P.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_n_mac_dinh_dat_trung_golden_v5() {
    let nvp = nv14();
    let ch = CauHinhCong { nen: BoNen::V5, ..CauHinhCong::default() };
    let kq = voi_tu_the_cu(|| voi_thuoc_cu(|| chay_cong_k(&nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::N, &ch)));
    let (vang, lech_tp, vthan) = nap_nen(NEN_V5);
    let mut lech = Vec::new();
    for o in &kq.o {
        let vr = vrm_cua_ten(&nvp.khung, &o.vung);
        let g = vang.iter().find(|g| g.tu_the == o.tu_the && g.vung == vr).unwrap_or_else(|| panic!("{} {vr}", o.tu_the));
        let l = lech_o(&o.chi_so, g);
        if !l.is_empty() {
            lech.push(format!("{} {vr}:{l}", o.tu_the));
        }
    }
    let c = &kq.chung;
    let gv = xuong_vang::nap::nap("da", NEN_V5).unwrap().unwrap();
    let (w, l) = (gv.f64("ra.chung.w_bo_max").unwrap()[0], gv.f64("ra.chung.lech_cat_mm").unwrap()[0]);
    let ck = c.cat_k.as_ref().expect("cắt k");
    println!("#14 ({} xương): {} ô, {} ô lệch golden v5; lệch T/P {:.4} (py {lech_tp:.4}) mm, V thân {:.5} (py {vthan:.5}), \
              cắt k={} w {:.5} (py {w:.5}) lệch {:.4} (py {l:.4}) mm\n{lech:#?}", nvp.khung.so_xuong(), kq.o.len(), lech.len(),
             c.lech_trai_phai_mm, c.the_tich_than, ck.k, ck.w_cat_max, ck.lech_mm);
    assert_eq!(kq.o.len(), 67);
    assert!(lech.is_empty(), "{} / 67 ô lệch golden v5", lech.len());
    let sat = |a: f32, b: f64| (a as f64 - b).abs() <= 1e-4 * b.abs().max(1e-3);
    assert!(sat(c.lech_trai_phai_mm, lech_tp) && sat(c.the_tich_than, vthan), "toàn cục");
    assert!(ck.k == 6 && sat(ck.w_cat_max, w) && sat(ck.lech_mm, l), "cắt k");
    assert!(kq.dat, "cổng N phải ĐẠT: {:?}", kq.chung.truot);
    let kp = voi_tu_the_cu(|| voi_thuoc_cu(|| chay_cong_k(&nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &ch)));
    let tp: Vec<String> = kp.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{} {} {:?}", o.tu_the, o.vung, o.truot)).collect();
    println!("P: {} / 67 ô đạt; toàn cục trượt {:?}\n{tp:#?}", 67 - tp.len(), kp.chung.truot);
}

/// Đợt 13: cổng N (nền v6) trên mặc định MỚI (`them_mac_dinh` + `nam_tay`, `vai_150` mới): 48 ô đổi nền = golden v6 (số
/// đo của chính cấu hình này) và đạt; ô ngoài danh sách trượt N được LIỆT KÊ (không đổi nền cho chúng — điều phối quyết):
/// 0 ô. Toàn cục: |V thân − 1| mặc định mới 0,0105 (tư thế `vai_150` theo đúng `xuong_don.rs`) ≥ 1,0 % nên theo quyết điều
/// phối KHÔNG ghi vào nền v6 (giữ v5 0,00463) ⇒ toàn cục N TRƯỢT `the_tich_than`. Điều phối quyết sau (2026-12-12): nền RIÊNG `vai_150` = 0,010467 (`nen_o::NEN_V_THAN_RIENG_V6`), 16 tư thế còn lại giữ 0,004634 ⇒ toàn cục N đạt.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_n_mac_dinh_v6() {
    let nvp = them_mac_dinh(&antonia()).unwrap();
    let kq = chay_cong_k(&nvp, &lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::N, &ch_cong());
    let (vang, _, _) = nap_nen(NEN_V6);
    let doi = |t: &str, v: &str| t.starts_with("khuyu_") || ["goi_120", "vai_90", "vai_150", "nam_tay"].contains(&t) || (t == "ngoi_xom" && v.ends_with("LowerLeg"));
    let (mut lech, mut truot) = (Vec::new(), Vec::new());
    for o in &kq.o {
        let vr = vrm_cua_ten(&nvp.khung, &o.vung);
        let g = vang.iter().find(|g| g.tu_the == o.tu_the && g.vung == vr).unwrap();
        if doi(&o.tu_the, &vr) && !lech_o(&o.chi_so, g).is_empty() { lech.push(format!("{} {vr}:{}", o.tu_the, lech_o(&o.chi_so, g))) }
        if !o.truot.is_empty() { truot.push(format!("{} {vr} {:?}", o.tu_the, o.truot)) }
    }
    println!("N v6 mặc định mới: {}/67 ô đạt; toàn cục trượt {:?}; lệch T/P {:.4} mm\nô trượt: {truot:#?}", 67 - truot.len(),
             kq.chung.truot, kq.chung.lech_trai_phai_mm);
    println!("DO n_v6_o_dat={}", 67 - truot.len());
    assert!(lech.is_empty(), "ô đổi nền lệch golden v6: {lech:#?}");
    assert!(kq.chung.truot.is_empty(), "toàn cục N phải đạt (nền |V thân−1| riêng vai_150 = 0,010467): {:?}", kq.chung.truot);
    assert!(truot.is_empty(), "ô trượt N (đã báo: 0): {truot:#?}");
}
