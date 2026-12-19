//! Khả thi của ngưỡng mức P (đo, không đổi ngưỡng/cổng/tư thế). Hai mốc cùng một lần chạy, cùng thước cổng:
//! A = mặc định (#14+#18+#16) + xương ngón GOC_GON, LBS, k = 6; B = "đốt cứng" (đỉnh đi cứng theo xương nặng nhất, không xương phụ).
//! In kèm số tam giác trong vùng từng ô. Chạy:
//! `cargo test -p xuong-do-da --release --test nguong_kha_thi -- --ignored --nocapture --test-threads=1`
mod chung_cong;
#[path = "nguong_kha_thi/bang.rs"]
mod bang;
#[path = "nguong_kha_thi/dot_cung.rs"]
mod dot_cung;

use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, gan_tu_the, do_mot_o, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::{bo_17, vai_nhip::vai_nhip_nv};
use xuong_phu::ngon::{them_vao2, CauHinhNgon, CauHinhNgon2};

/// 67 ô ở hai mốc: ô nào trượt ở A hoặc B in đủ chỉ số; cuối cùng tóm tắt theo nhóm.
#[test]
#[ignore = "đo: --release -- --ignored --nocapture"]
fn bang_67_hai_moc() {
    let base = chung_cong::antonia();
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&base).unwrap();
    let a_nv = them_vao2(&nvp, &CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }).unwrap();
    let ch = CauHinhCong::default();
    let a = chay_cong_k(&a_nv, &chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &ch);
    let b = chay_cong_k(&base, &|nv| dot_cung::dot_cung(nv), &[], CapCong::P, &ch);
    let t = chay_cong_k(&base, &chung_cong::lbs, &[], CapCong::P, &ch);
    // số tam giác trong vùng từng ô (thước vùng của cổng, trên da gốc)
    let bo = bo_17(&base).unwrap();
    let tri: Vec<usize> = bo.iter().flat_map(|p| p.vung.iter().map(|v| chuan_bi_vung(&base, v).tam_nhom.len())).collect();
    println!("DO tong_tam_giac_luoi={} dinh={}", base.tam.len(), base.dinh.len());
    let dat = |k: &KetQuaCong| k.o.iter().filter(|o| o.truot.is_empty()).count();
    println!("DO A(mac dinh+GOC_GON) {}/{}  B(dot cung) {}/{}  C(LBS thuan, khong phu) {}/{}", dat(&a), a.o.len(), dat(&b), b.o.len(), dat(&t), t.o.len());
    for (i, ((x, y), z)) in a.o.iter().zip(&b.o).zip(&t.o).enumerate() {
        let ten = format!("{}|{}", x.tu_the, x.vung);
        println!("O{i:02} {ten:<40} tri={:<5} A:{} B:{} C:{}", tri[i], if x.truot.is_empty() { "dat" } else { "TRUOT" },
                 if y.truot.is_empty() { "dat" } else { "TRUOT" }, if z.truot.is_empty() { "dat" } else { "TRUOT" });
        if !x.truot.is_empty() || !y.truot.is_empty() {
            println!("    A {}", bang::dong(&ten, tri[i], x));
            println!("    B {}", bang::dong(&ten, tri[i], y));
            println!("    C {}", bang::dong(&ten, tri[i], z));
        }
    }
    println!("DO chung A: lech_tp {:.3} mm vthan {:.4} truot {:?}", a.lech_trai_phai_mm, a.the_tich_than, a.chung.truot);
    println!("DO chung B: lech_tp {:.3} mm vthan {:.4} truot {:?}", b.lech_trai_phai_mm, b.the_tich_than, b.chung.truot);
}

/// Mức sát mép của ô ĐẠT ở A: chỉ số / ngưỡng ≥ 0,8 (đếm), hoặc V cách biên < 0,01.
#[test]
#[ignore = "đo: --release -- --ignored --nocapture"]
fn sat_mep_o_dat() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let a_nv = them_vao2(&nvp, &CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }).unwrap();
    let a = chay_cong_k(&a_nv, &chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
    for o in a.o.iter().filter(|o| o.truot.is_empty()) {
        let (c, g) = (&o.chi_so, &o.nguong);
        let mut s = Vec::new();
        let dem = [("lat", c.lat, g.lat_max), ("xuyen", c.xuyen_them, g.xuyen_max), ("nep", c.nep_moi, g.nep_max), ("gian2", c.gian2, g.gian2_max), ("bep", c.bep05, g.bep05_max)];
        for (n, v, m) in dem {
            if let Some(m) = m.filter(|&m| m > 0 && v as f32 >= 0.8 * m as f32) { s.push(format!("{n} {v}/{m}")) }
        }
        if let Some(m) = g.v_min.filter(|m| c.v_v0 - m < 0.01) { s.push(format!("V {:.3} sat min {m:.2}", c.v_v0)) }
        if let Some(m) = g.v_max.filter(|m| m - c.v_v0 < 0.01) { s.push(format!("V {:.3} sat max {m:.2}", c.v_v0)) }
        if let Some(m) = g.loi_max_mm.filter(|&m| m > 0.0 && c.loi_mm >= 0.8 * m) { s.push(format!("loi {:.1}/{m:.1}", c.loi_mm)) }
        if let Some(m) = g.lom_min_mm.filter(|&m| m < 0.0 && c.lom_mm <= 0.8 * m) { s.push(format!("lom {:.1}/{m:.1}", c.lom_mm)) }
        if !s.is_empty() {
            println!("SAT {}|{}: {}", o.tu_the, o.vung, s.join(" ; "));
        }
    }
}

/// Quét góc vai 60..150 (nhịp vai–đòn, LBS + phụ mặc định + ngón GOC_GON, cắt k = 6 như cổng): bẹp / cạnh min / cạnh max
/// so ngưỡng vai_150 (37 / 0,43 / 3,0). Dòng "cong" = đúng tư thế `vai_150` của cổng để đối chiếu.
#[test]
#[ignore = "đo: --release -- --ignored --nocapture"]
fn quet_vai() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let a_nv = them_vao2(&nvp, &CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }).unwrap();
    let nv = xuong_do_da::cong::cat::cat_nhan_vat(&a_nv, 6);
    let g = chung_cong::lbs(&nv);
    let phu = xuong_phu::chuoi::mac_dinh();
    let mut ds: Vec<(String, _)> = [60.0, 90.0, 110.0, 130.0, 140.0, 150.0].iter().map(|&x| (format!("nhip{x:.0}"), vai_nhip_nv(&nv, x).unwrap())).collect();
    ds.push(("cong150".into(), xuong_do_da::tu_the_chuan::bo_ten(&nv, &["vai_150"], xuong_do_da::tu_the_chuan::CachVai::KhongChiaDon).unwrap().remove(0)));
    for (ten, t) in ds {
        let (dinh, wg, ma) = gan_tu_the(&nv, g.as_ref(), &phu, &t).unwrap();
        for v in &t.vung {
            let vd = chuan_bi_vung(&nv, v);
            let c = do_mot_o(&nv, &vd, &ma, &wg, &dinh);
            println!("VAI {ten:<8} {:<12} tri={} V {:.3} bep {} giãn2 {} canh {:.2}/{:.2} lat {} xuyen {}", nv.khung.xuong[v.xuong].ten, vd.tam_nhom.len(),
                     c.v_v0, c.bep05, c.gian2, c.canh_min, c.canh_max, c.lat, c.xuyen_them);
        }
    }
}
