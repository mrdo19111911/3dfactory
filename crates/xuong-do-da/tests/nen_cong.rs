//! DA-3.15: nền N theo từng ô (golden Python, cắt k = 6, thước v4 — cùng thước với cổng), cổng N phân biệt được bật/tắt
//! xương phụ, ngưỡng mm theo cỡ người (phóng 1,2× giữ kết luận). DA-5.2: bảng đang dùng = v5 (`nen_antonia_phu14_k6_v5`,
//! xương phụ mặc định #14); "bật phụ" = `cau_hinh::them_mac_dinh`. Bảng v4 (V1) vẫn kiểm chép đúng.
//! ĐỢT 13: bảng đang dùng = v6 (`nen_antonia_phu18_k6_v6`, mặc định mới #14 + #18 + #16, `nam_tay` mới) — kiểm chép ở
//! `bang_nen_o_trung_golden_python`; các test cổng NẶNG dưới đây giữ NGHĨA v5 (golden Python đo trên #14 + `nam_tay` cũ) nên
//! "bật phụ" = #14 tường minh (`chung_cong::phu14`) + `voi_tu_the_cu` + nền v5. Cổng N v6 trên mặc định mới: `chot_da.rs`.
//! Chạy phần nặng:
//! `cargo test -p xuong-do-da --release --test nen_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, lech_o, nap_nen, phong, phu14, vrm_cua_ten, OVang};
use std::collections::BTreeSet;
use xuong_do_da::cong::tam_cha::voi_thuoc_cu;
use xuong_do_da::cong::ban_kinh_vung::{ban_kinh, ti_le_co, CAO_THAM_CHIEU};
use xuong_do_da::cong::cat::w_bo_max;
use xuong_do_da::cong::{chuan_bi_vung, chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{nen_o, BoNen, NenO, BANG, BANG_K0, BANG_K6, BANG_K6_V4, BANG_PHU14_K6_V5, CHO_KIEM, NEN_CHUNG_K0, NEN_CHUNG_K6_V4, NEN_CHUNG_O,
                         NEN_CHUNG_PHU14_K6_V5, NEN_K};
use xuong_do_da::tu_the_chuan::{bo_17, voi_tu_the_cu, TEN_17};
use xuong_kieu::kieu::*;

/// Golden nền của bảng cổng (`nen_o::NGUON`, v6, đợt 13); v5 (#14, `nam_tay` cũ) và v4 (cấu hình V1) giữ để tra cứu.
const NEN: &str = "nen_antonia_phu18_k6_v6";
const NEN_V5: &str = "nen_antonia_phu14_k6_v5";
const NEN_V4: &str = "nen_antonia_phu_k6_v4";

fn gan(a: Option<f32>, b: f64) -> bool {
    a.is_some_and(|a| (a as f64 - b).abs() <= 1e-6 * b.abs().max(1e-3))
}

/// Bảng `bang` = golden `vang` từng ô (≤ 1e-6 tương đối; đếm trùng), đủ 17 tư thế, trái/phải riêng.
fn kiem_bang(bang: &[NenO], vang: &[OVang]) {
    assert_eq!((vang.len(), bang.len()), (67, 67));
    for g in vang {
        let n = bang.iter().find(|x| x.tu_the == g.tu_the && x.vung == g.vung).unwrap_or_else(|| panic!("thiếu ô {} {}", g.tu_the, g.vung)).nen;
        let dem = [n.lat, n.xuyen, n.nep, n.gian2, n.bep05].map(|x| x.map(|c| c as i64));
        assert_eq!(dem, g.dem.map(Some), "{} {}", g.tu_the, g.vung);
        assert!(gan(n.v, g.v) && gan(n.r, g.r) && gan(n.canh_max, g.canh_max), "{} {}: {n:?}", g.tu_the, g.vung);
        assert!(gan(n.loi, g.loi) && gan(n.lom, g.lom), "{} {}: {n:?} vs {}/{}", g.tu_the, g.vung, g.loi, g.lom);
    }
    let tt: BTreeSet<&str> = bang.iter().map(|o| o.tu_the).collect();
    assert_eq!(tt, TEN_17.iter().copied().collect());
    assert!(bang.iter().filter(|o| o.vung.starts_with("left")).count() == bang.iter().filter(|o| o.vung.starts_with("right")).count());
    assert!(CHO_KIEM.iter().all(|t| tt.contains(t)));
}

/// Bảng cổng (v5: k = 6, thước v4, phụ #14), bảng v4 (phụ V1), bảng thước v3 và bảng vòng 2 (k = 0) (tra cứu) = golden
/// Python tương ứng; nền toàn cục k = 6 kể cả cắt k (v5 và v4).
#[test]
fn bang_nen_o_trung_golden_python() {
    assert_eq!(NEN_K, 6);
    let (vang, lech, vthan) = nap_nen(NEN);
    kiem_bang(&BANG, &vang);
    kiem_bang(&BANG_K6, &nap_nen("nen_antonia_phu_k6").0);
    let (v5, l5, t5) = nap_nen(NEN_V5);
    kiem_bang(&BANG_PHU14_K6_V5, &v5);
    assert!(gan(NEN_CHUNG_PHU14_K6_V5.lech_trai_phai_mm, l5) && gan(NEN_CHUNG_PHU14_K6_V5.the_tich_than, t5));
    let (v4, l4, t4) = nap_nen(NEN_V4);
    kiem_bang(&BANG_K6_V4, &v4);
    assert!(gan(NEN_CHUNG_K6_V4.lech_trai_phai_mm, l4) && gan(NEN_CHUNG_K6_V4.the_tich_than, t4) && NEN_CHUNG_K6_V4.cat_k == Some(6));
    assert!(BANG.iter().all(|x| nen_o(x.tu_the, x.vung) == Some(x.nen)));
    assert!(gan(NEN_CHUNG_O.lech_trai_phai_mm, lech) && gan(NEN_CHUNG_O.the_tich_than, vthan));
    let g = xuong_vang::nap::nap("da", NEN).unwrap().unwrap();
    let (w, l) = (g.f64("ra.chung.w_bo_max").unwrap()[0], g.f64("ra.chung.lech_cat_mm").unwrap()[0]);
    assert_eq!(NEN_CHUNG_O.cat_k, Some(6));
    assert!(gan(NEN_CHUNG_O.cat_k_w_max, w) && gan(NEN_CHUNG_O.cat_k_lech_mm, l), "{w} {l}");
    let (v0, l0, t0) = nap_nen("nen_antonia_phu_k0");
    kiem_bang(&BANG_K0, &v0);
    assert!(gan(NEN_CHUNG_K0.lech_trai_phai_mm, l0) && gan(NEN_CHUNG_K0.the_tich_than, t0) && NEN_CHUNG_K0.cat_k.is_none());
}

/// Bán kính vùng/mỏm tỉ lệ theo cỡ người: Antonia s = 1 đúng từng bit (R cũ), phóng 1,1× → R × 1,1 và cùng nhóm tam giác.
#[test]
fn ban_kinh_ti_le_theo_co_nguoi() {
    let nv = antonia();
    assert_eq!(ti_le_co(&nv.dinh), 1.0);
    let i = nv.khung.vrm_xuong(TenVrm::LeftLowerArm).unwrap();
    let j = nv.khung.vrm_xuong(TenVrm::LeftLowerLeg).unwrap();
    assert_eq!((ban_kinh(&nv.khung, i, 1.0), ban_kinh(&nv.khung, j, 1.0)), ((0.12, 0.07), (0.16, 0.10)));
    let to = phong(&nv, 1.1);
    let s = ti_le_co(&to.dinh);
    assert!((s - 1.1).abs() < 1e-5 && (CAO_THAM_CHIEU * s - 1.1 * CAO_THAM_CHIEU).abs() < 1e-5);
    let bo = bo_17(&nv).unwrap();
    for t in bo.iter().filter(|t| ["khuyu_90", "goi_120", "hang_90", "vai_90"].contains(&t.ten.as_str())) {
        let (a, b) = (chuan_bi_vung(&nv, &t.vung[0]), chuan_bi_vung(&to, &t.vung[0]));
        assert!((b.ban_kinh - a.ban_kinh * 1.1).abs() < 1e-5 && (b.ban_kinh_mom - a.ban_kinh_mom * 1.1).abs() < 1e-5, "{}", t.ten);
        let d = (a.tam_nhom.len() as i64 - b.tam_nhom.len() as i64).abs();
        assert!(d <= 2, "{}: {} vs {} tam giác", t.ten, a.tam_nhom.len(), b.tam_nhom.len());
    }
}

/// "w cắt" = phần trọng số bỏ khỏi hàng (kể cả phần dồn sang họ hàng).
#[test]
fn w_bo_nghia_goc() {
    let goc = Da { con_tro: vec![0, 3, 4], xuong: vec![0, 1, 2, 1], trong_so: vec![0.5, 0.3, 0.2, 1.0] };
    let cat = Da { con_tro: vec![0, 2, 3], xuong: vec![0, 1, 1], trong_so: vec![0.6, 0.4, 1.0] };
    assert!((w_bo_max(&goc, &cat) - 0.2).abs() < 1e-7);
    assert_eq!(w_bo_max(&goc, &goc), 0.0);
}

/// (kết quả cổng, danh sách ô trượt) của `nv` (+ xương phụ nếu `bat_phu`) ở cấp `cap`, k = NEN_K.
fn chay(nv: &NhanVat, bat_phu: bool, cap: CapCong) -> (NhanVat, KetQuaCong, Vec<String>) {
    let phu = if bat_phu { xuong_phu::chuoi::mac_dinh() } else { Vec::new() };
    let nvp = if bat_phu { phu14(nv) } else { nv.clone() };
    let ch = CauHinhCong { nen: BoNen::V5, ..CauHinhCong::default() };
    let kq = voi_tu_the_cu(|| voi_thuoc_cu(|| chay_cong_k(&nvp, &lbs, &phu, cap, &ch)));
    let t = kq.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{} {} {:?}", o.tu_the, o.vung, o.truot)).collect();
    (nvp, kq, t)
}

/// Cổng N trên Antonia + xương phụ mặc định Rust (#14, 206 xương), cắt k = 6: từng ô = golden Python (V/r/cạnh ± 1e-4, đếm TRÙNG,
/// lồi/lõm ± 2e-3 mm), ĐẠT 67/67; tắt phụ (LBS thuần): TRƯỢT. In kết quả cổng P.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_n_dat_bat_phu_truot_tat_phu() {
    let nv = antonia();
    let (nvp, kq, truot) = chay(&nv, true, CapCong::N);
    let (vang, _, _) = nap_nen(NEN_V5);
    let mut lech = Vec::new();
    for o in &kq.o {
        let vr = vrm_cua_ten(&nvp.khung, &o.vung);
        let g = vang.iter().find(|g| g.tu_the == o.tu_the && g.vung == vr).unwrap_or_else(|| panic!("{} {vr}", o.tu_the));
        let l = lech_o(&o.chi_so, g);
        if !l.is_empty() {
            lech.push(format!("{} {vr}:{l}", o.tu_the));
        }
    }
    let co_nen = kq.o.iter().filter(|o| o.nguong != Nguong::default()).count();
    println!("BẬT phụ ({} xương), k = {NEN_K}: {} ô, {co_nen} ô có nền, {} ô lệch golden, {} ô trượt N; toàn cục {:?} lệch T/P {:.4} mm, V thân {:.5}, cắt {:?}", nvp.khung.so_xuong(), kq.o.len(), lech.len(), truot.len(), kq.chung.truot, kq.chung.lech_trai_phai_mm, kq.chung.the_tich_than, kq.chung.cat_k);
    assert!(lech.is_empty(), "{lech:#?}");
    assert_eq!((kq.o.len(), co_nen), (67, 67));
    assert!(kq.dat, "cổng N phải ĐẠT trên nhân vật làm nền: {truot:#?} {:?}", kq.chung.truot);
    let (_, k0, t0) = chay(&nv, false, CapCong::N);
    println!("TẮT phụ (LBS thuần): {} / {} ô trượt N; toàn cục {:?}", t0.len(), k0.o.len(), k0.chung.truot);
    assert!(!k0.dat && !t0.is_empty(), "cổng N phải TRƯỢT khi tắt xương phụ");
    let (_, kp, tp) = chay(&nv, true, CapCong::P);
    println!("P bật phụ: {} / {} ô trượt; toàn cục {:?} {:?} lệch T/P {:.4} mm V thân {:.5}", tp.len(), kp.o.len(), kp.chung.truot, kp.chung.cat_k, kp.chung.lech_trai_phai_mm, kp.chung.the_tich_than);
}

/// Luật chung theo cỡ người: Antonia phóng 1,2× (đỉnh, khớp, dài xương; xương phụ dựng lại) cho CÙNG số ô đạt như
/// Antonia (bật phụ: ĐẠT 67/67 + toàn cục; tắt phụ: trượt cùng số ô).
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn phong_1_2_cung_so_o_dat() {
    let nv = antonia();
    let to = phong(&nv, 1.2);
    for bat in [true, false] {
        let (_, a, ta) = chay(&nv, bat, CapCong::N);
        let (_, b, tb) = chay(&to, bat, CapCong::N);
        println!("phụ {bat}: 1,0× trượt {} ô {:?}; 1,2× trượt {} ô {:?}\n{tb:#?}", ta.len(), a.chung.truot, tb.len(), b.chung.truot);
        assert_eq!((ta.len(), a.dat, a.chung.truot.len()), (tb.len(), b.dat, b.chung.truot.len()), "phóng 1,2× đổi kết luận");
    }
}
