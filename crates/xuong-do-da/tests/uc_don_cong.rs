//! DA-5.2 đợt 13 "da quanh xương đòn ở vai 150°" — BẢNG CỔNG (chỉ in): tư thế `vai_150` cũ vs nhịp đòn đề xuất (mặc định
//! theo `xuong_don.rs`, 13,5° ở Antonia; `UC_CONG_DON=<độ>` để đổi) × (#18+#16 vs #19 `DE_XUAT_19`; `UC19_RONG`,
//! `UC19_VONG`, `UC19_GOC=1` đổi cờ của hàng #19).
//! Toàn cổng P/N /67 (k = 6, LBS, nền v5): chạy cổng thật (tư thế cũ) rồi THAY hai ô `vai_150` bằng ô đo ở tư thế nhịp
//! (cùng thước + ngưỡng ô); toàn cục (lệch T/P, |V thân − 1|) của riêng tư thế nhịp in kèm. Mức N ở ô vai 150° khi đổi tư
//! thế chỉ để tham khảo (nền v5 đo ở tư thế cũ). So #19 với #18+#16 CÙNG tư thế: ô đạt → trượt (phải 0), (ô, chỉ số) tệ > 5 %.
//! Chạy: `cargo test -p xuong-do-da --release --test uc_don_cong -- --ignored --nocapture --test-threads=1`.
mod chung_cong;
mod chung_uc_don;

use chung_cong::{antonia, lbs};
use chung_uc_don::{do_vai, dong, tu_the_muc};
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong, DUNG_SAI_GUONG};
use xuong_do_da::doi_xung::{bang_doi, lech_trai_phai};
use xuong_do_da::kieu::{CapCong, ChiSo, KetQuaCong};
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::the_tich_than::{tam_than_chinh, TI_LE_BO_MAC_DINH};
use xuong_do_da::tu_the_chuan::vai_nhip::{don_xuong_dong_do, nang_nghi_do};
use xuong_kieu::kieu::*;

/// (hướng xấu: +1 cao tệ, −1 thấp tệ, 0 xa 1 tệ; sàn; giá trị) — cùng luật "tệ hơn > 5 %" với `vai150_cd.rs`.
fn chi_so_so(c: &ChiSo) -> [(i8, f64, f64); 11] {
    [(0, 0.02, c.v_v0 as f64), (-1, 0.1, c.r_r0 as f64), (1, 1.0, c.lat as f64), (1, 1.0, c.xuyen_them as f64),
     (1, 1.0, c.nep_moi as f64), (1, 1.0, c.gian2 as f64), (1, 1.0, c.bep05 as f64), (1, 0.1, c.canh_max as f64),
     (-1, 0.1, c.canh_min as f64), (1, 1.0, c.loi_mm as f64), (-1, 1.0, c.lom_mm as f64)]
}
const TEN_CS: [&str; 11] = ["V", "r", "lat", "xuyen", "nep", "gian2", "bep05", "cmax", "cmin", "loi", "lom"];

fn te_hon(h: i8, san: f64, a: f64, b: f64) -> bool {
    let doi = (b - a).abs() > 0.01 * a.abs().max(b.abs()).max(1e-9) && (b - a).abs() > 1e-6;
    let (xa, xb, r) = if h == 0 { ((a - 1.0).abs(), (b - 1.0).abs(), (a - 1.0).abs().max(san)) } else { (a, b, a.abs().max(san)) };
    doi && (if h == 0 { xb - xa } else { h as f64 * (xb - xa) }) > 0.05 * r
}

/// So `b` với nền `a`: (ô đạt → trượt, (ô, chỉ số) tệ hơn > 5 %).
fn so(a: &KetQuaCong, b: &KetQuaCong) -> (Vec<String>, Vec<String>) {
    let (mut moi, mut te) = (Vec::new(), Vec::new());
    for (x, y) in a.o.iter().zip(&b.o) {
        if x.truot.is_empty() && !y.truot.is_empty() { moi.push(format!("{}/{}{:?}", x.tu_the, x.vung, y.truot)); }
        let (ca, cb) = (chi_so_so(&x.chi_so), chi_so_so(&y.chi_so));
        for j in (0..11).filter(|&j| te_hon(ca[j].0, ca[j].1, ca[j].2, cb[j].2)) {
            te.push(format!("{}/{}:{} {:.3}->{:.3}", x.tu_the, x.vung, TEN_CS[j], ca[j].2, cb[j].2));
        }
    }
    (moi, te)
}

/// Cổng của `nv` (chưa cắt) ở mức đòn `don` (0 = cổng thật): [P, N] với hai ô `vai_150` thay bằng ô tư thế nhịp,
/// + (lệch T/P mm, |V thân − 1|) của tư thế `vai_150` dùng.
fn cong(nv: &NhanVat, don: f64, nhan: &str) -> ([KetQuaCong; 2], (f32, f64)) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut kq = [CapCong::P, CapCong::N].map(|c| chay_cong_k(nv, &lbs, &phu, c, &CauHinhCong::default()));
    let nvk = cat_nhan_vat(nv, 6);
    let ((dinh, _, _), o) = do_vai(&nvk, &phu, &tu_the_muc(&nvk, don));
    for x in &o {
        println!("{}", dong(nhan, x));
        let ten = nvk.khung.xuong[x.vd.vung.xuong].ten.clone();
        for (k, tr) in kq.iter_mut().zip([&x.truot_p, &x.truot_n]) {
            let c = k.o.iter_mut().find(|c| c.tu_the == "vai_150" && c.vung == ten).expect("ô vai_150");
            (c.chi_so, c.truot) = (x.cs.clone(), tr.clone());
        }
    }
    let doi = bang_doi(&nvk.dinh, DUNG_SAI_GUONG);
    let chon: Vec<u32> = (0..nvk.dinh.len() as u32).filter(|&i| doi[i as usize].is_some() && nvk.dinh[i as usize].x > 1e-4).collect();
    let tam = tam_than_chinh(&nvk, TI_LE_BO_MAC_DINH);
    let vt = (the_tich_kin(&dinh, &tam) / the_tich_kin(&nvk.dinh, &tam) - 1.0).abs();
    (kq, (lech_trai_phai(&dinh, &doi, &chon) * 1000.0, vt))
}

fn dat(k: &KetQuaCong) -> usize {
    k.o.iter().filter(|o| o.truot.is_empty()).count()
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn uc_don_bang_cong() {
    use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18, DE_XUAT_18};
    use xuong_phu::cau_hinh_19::{them_theo_19, DE_XUAT_19};
    let goc = antonia();
    let don_nhip = std::env::var("UC_CONG_DON").ok().and_then(|x| x.parse().ok())
        .unwrap_or_else(|| don_xuong_dong_do(150.0, nang_nghi_do(&goc.khung, false).unwrap()));
    println!("MUC nhip don {don_nhip:.2} do (DE_XUAT_19 = {DE_XUAT_19:?})");
    // `UC19_RONG=<x>` / `UC19_GOC=1` đổi dải khớp vai / bật gốc đai của hàng #19 (mặc định `DE_XUAT_19`).
    let mut d19 = DE_XUAT_19;
    if let Some(r) = std::env::var("UC19_RONG").ok().and_then(|x| x.parse::<f64>().ok()) { d19.rong_dai = (r > 0.0).then_some(r) }
    if let Ok(g) = std::env::var("UC19_GOC") { d19.goc_dai = g == "1" }
    if let Some(v) = std::env::var("UC19_VONG").ok().and_then(|x| x.parse().ok()) { d19.vong_dai = Some(v) }
    println!("#19 dung {d19:?}");
    let nv = [("#18+#16", them_theo_18(&goc, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).unwrap()),
              ("#19", them_theo_19(&goc, &d19).unwrap())];
    println!("SO_XUONG #18+#16 {} | #19 {}", nv[0].1.khung.so_xuong(), nv[1].1.khung.so_xuong());
    for (tt, don) in [("cu", 0.0), ("nhip", don_nhip)] {
        let r: Vec<([KetQuaCong; 2], (f32, f64))> = nv.iter().map(|(t, n)| cong(n, don, &format!("{tt:4} {t:8}"))).collect();
        for (i, (t, _)) in nv.iter().enumerate() {
            let (k, (tp, vt)) = &r[i];
            let n_vai = k[1].o.iter().filter(|o| o.tu_the == "vai_150" && o.truot.is_empty()).count();
            println!("Q {tt:4} {t:8} P {}/67 N {}/67 (N o vai_150 dat {n_vai}/2, tham khao) | cong cu: lech_TP {:.3} V_than {:.4} cat_k {:?} truot_chung {:?} | tu the vai_150 dung: lech_TP {tp:.3} V_than {vt:.4}",
                     dat(&k[0]), dat(&k[1]), k[0].chung.lech_trai_phai_mm, k[0].chung.the_tich_than,
                     k[0].chung.cat_k.as_ref().map(|c| (c.w_cat_max, c.lech_mm)), k[0].chung.truot);
        }
        for (j, cap) in ["P", "N"].iter().enumerate() {
            let (moi, te) = so(&r[0].0[j], &r[1].0[j]);
            println!("SO {tt:4} #19 vs #18+#16 {cap}: dat->truot {} {moi:?} | te_hon5 {} {te:?}", moi.len(), te.len());
        }
    }
}
