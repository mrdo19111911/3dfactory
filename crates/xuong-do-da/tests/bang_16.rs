//! BẢNG TRƯỚC/SAU cho đề xuất bật mặc định `DE_XUAT_16` (so với `CauHinhPhu::default()` = #14). Chỉ ĐO, không assert.
//! In: bảng 67 ô mức P (đạt/trượt #14 và #16; ô có chỉ số đổi > 1 % kèm giá trị trước/sau), mức N, chỉ số toàn cục.
//! Nếu có biến môi trường `BANG_16_MD` = đường dẫn tệp thì ghi cùng nội dung markdown vào đó.
//! Chạy: `cargo test -p xuong-do-da --release --test bang_16 -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, so_o_dat};
use std::fmt::Write as _;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_phu::cau_hinh::CauHinhPhu;
use xuong_phu::cau_hinh_16::{them_theo_16, CauHinhPhu16, DE_XUAT_16};

/// (tên, hướng xấu: +1 = cao hơn là tệ, -1 = thấp hơn là tệ, 0 = xa 1 là tệ, sàn tương đối, giá trị).
fn chi_so(c: &ChiSo) -> [(&'static str, i8, f64, f64); 11] {
    [("V/V0", 0, 0.02, c.v_v0 as f64), ("r/r0", -1, 0.1, c.r_r0 as f64), ("lat", 1, 1.0, c.lat as f64),
     ("xuyen_them", 1, 1.0, c.xuyen_them as f64), ("nep_moi", 1, 1.0, c.nep_moi as f64), ("gian2", 1, 1.0, c.gian2 as f64),
     ("bep05", 1, 1.0, c.bep05 as f64), ("canh_max", 1, 0.1, c.canh_max as f64), ("canh_min", -1, 0.1, c.canh_min as f64),
     ("loi_mm", 1, 1.0, c.loi_mm as f64), ("lom_mm", -1, 1.0, c.lom_mm as f64)]
}

fn chay(nv: &xuong_kieu::kieu::NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong::default())
}

fn dat(o: &KetQuaTuThe) -> bool { o.truot.is_empty() }
fn nhan(d: bool) -> &'static str { if d { "ĐẠT" } else { "trượt" } }

/// Tệ hơn > 5 % (tương đối theo giá trị cũ, có sàn để số 0 không chia vô cực).
fn te_hon(huong: i8, san: f64, a: f64, b: f64) -> bool {
    let (xa, xb, ref_) = if huong == 0 { ((a - 1.0).abs(), (b - 1.0).abs(), (a - 1.0).abs().max(san)) } else { (a, b, a.abs().max(san)) };
    let d = if huong == 0 { xb - xa } else { huong as f64 * (xb - xa) };
    d > 0.05 * ref_
}

fn doi_hon_1pt(a: f64, b: f64) -> bool { (b - a).abs() > 0.01 * a.abs().max(b.abs()).max(1e-9) && (b - a).abs() > 1e-6 }

struct Ket { md: String, moi_dat: usize, moi_truot: usize, te_hon: usize }

fn bang_p(a: &KetQuaCong, b: &KetQuaCong) -> Ket {
    let mut k = Ket { md: String::new(), moi_dat: 0, moi_truot: 0, te_hon: 0 };
    let mut chi_tiet = String::new();
    k.md += "| # | tư thế / vùng | #14 | #16 | ghi chú |\n|---|---|---|---|---|\n";
    for (i, (x, y)) in a.o.iter().zip(&b.o).enumerate() {
        assert_eq!((&x.tu_the, &x.vung), (&y.tu_the, &y.vung), "thứ tự ô khác nhau");
        let (dx, dy) = (dat(x), dat(y));
        let (ca, cb) = (chi_so(&x.chi_so), chi_so(&y.chi_so));
        let doi: Vec<usize> = (0..ca.len()).filter(|&j| doi_hon_1pt(ca[j].3, cb[j].3)).collect();
        let te: Vec<usize> = doi.iter().copied().filter(|&j| te_hon(ca[j].1, ca[j].2, ca[j].3, cb[j].3)).collect();
        k.te_hon += te.len();
        let mut gc = String::new();
        if !dx && dy { k.moi_dat += 1; gc += "**ĐẠT MỚI** "; }
        if dx && !dy { k.moi_truot += 1; gc += "**TRƯỢT MỚI** "; }
        if !doi.is_empty() { let _ = write!(gc, "{} chỉ số đổi >1 %", doi.len()); }
        let _ = writeln!(k.md, "| {} | {}/{} | {} | {} | {} |", i + 1, x.tu_the, x.vung, nhan(dx), nhan(dy), gc);
        if !doi.is_empty() {
            let _ = writeln!(chi_tiet, "\n**{}/{}** ({} → {})", x.tu_the, x.vung, nhan(dx), nhan(dy));
            chi_tiet += "\n| chỉ số | #14 | #16 | tệ hơn >5 % |\n|---|---|---|---|\n";
            for j in doi {
                let _ = writeln!(chi_tiet, "| {} | {:.4} | {:.4} | {} |", ca[j].0, ca[j].3, cb[j].3, if te.contains(&j) { "CÓ" } else { "" });
            }
        }
        if !dx && !dy && x.truot != y.truot { let _ = writeln!(chi_tiet, "\n(ghi chú {}/{}: lý do trượt đổi {:?} → {:?})", x.tu_the, x.vung, x.truot, y.truot); }
    }
    k.md += "\n### Chi tiết ô có chỉ số đổi > 1 %\n";
    k.md += &chi_tiet;
    k
}

fn chung(a: &KetQuaCong, b: &KetQuaCong, xa: usize, xb: usize, ten: &str) -> String {
    let (ca, cb) = (&a.chung, &b.chung);
    let w = |c: &KetQuaChung| c.cat_k.as_ref().map(|k| (k.w_cat_max, k.lech_mm)).unwrap_or((f32::NAN, f32::NAN));
    let (wa, wb) = (w(ca), w(cb));
    let mut s = format!("\n### Chỉ số toàn cục mức {ten}\n\n| chỉ số | #14 | #16 |\n|---|---|---|\n");
    let _ = writeln!(s, "| lệch T/P (mm) | {:.4} | {:.4} |", ca.lech_trai_phai_mm, cb.lech_trai_phai_mm);
    let _ = writeln!(s, "| \\|V thân − 1\\| | {:.5} | {:.5} |", ca.the_tich_than, cb.the_tich_than);
    let _ = writeln!(s, "| cat_k w_cat_max | {:.5} | {:.5} |", wa.0, wb.0);
    let _ = writeln!(s, "| cat_k lệch (mm) | {:.4} | {:.4} |", wa.1, wb.1);
    let _ = writeln!(s, "| số xương | {xa} | {xb} |");
    let _ = writeln!(s, "| cổng toàn cục trượt | {:?} | {:?} |", ca.truot, cb.truot);
    let _ = writeln!(s, "| `dat` toàn cổng | {} | {} |", a.dat, b.dat);
    s
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn bang_truoc_sau_16() {
    let goc = antonia();
    let nv14 = them_theo_16(&goc, &CauHinhPhu16::tat(CauHinhPhu::default())).expect("dựng #14");
    let nv16 = them_theo_16(&goc, &DE_XUAT_16).expect("dựng #16");
    let (p14, p16) = (chay(&nv14, CapCong::P), chay(&nv16, CapCong::P));
    let (n14, n16) = (chay(&nv14, CapCong::N), chay(&nv16, CapCong::N));
    for (x, y) in n14.o.iter().zip(&n16.o).filter(|(x, y)| dat(x) != dat(y)) {
        println!("N_DOI {}/{} {} → {} {:?} (V {:.4}→{:.4})", x.tu_the, x.vung, nhan(dat(x)), nhan(dat(y)), y.truot, x.chi_so.v_v0, y.chi_so.v_v0);
    }
    let k = bang_p(&p14, &p16);
    let (d14, d16) = (so_o_dat(&p14, None), so_o_dat(&p16, None));
    let mut md = String::from("# Bảng trước/sau DE_XUAT_16 (#14 = CauHinhPhu::default())\n\nLBS, k = 6, CauHinhCong::default(). Mỗi ô: tư thế/vùng.\n\n");
    let _ = writeln!(md, "## Tóm tắt\n\n- Mức P: #14 **{d14}/{}**, #16 **{d16}/{}**", p14.o.len(), p16.o.len());
    let _ = writeln!(md, "- Ô ĐẠT MỚI: {}; ô TRƯỢT MỚI: {}; (ô, chỉ số) tệ hơn > 5 %: {}", k.moi_dat, k.moi_truot, k.te_hon);
    let _ = writeln!(md, "- Mức N: #14 **{}/{}**, #16 **{}/{}**", so_o_dat(&n14, None), n14.o.len(), so_o_dat(&n16, None), n16.o.len());
    md += &chung(&p14, &p16, nv14.khung.so_xuong(), nv16.khung.so_xuong(), "P");
    md += &chung(&n14, &n16, nv14.khung.so_xuong(), nv16.khung.so_xuong(), "N");
    md += "\n## Bảng 67 ô mức P\n\n";
    md += &k.md;
    println!("{md}");
    if let Ok(p) = std::env::var("BANG_16_MD") {
        std::fs::write(&p, &md).expect("ghi tệp bảng");
        println!("ĐÃ GHI {p}");
    }
}
