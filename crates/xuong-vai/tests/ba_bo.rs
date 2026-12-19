//! BỘ TEST CHUẨN 3 BỘ (chốt 2026-12-12, `ke_hoach/bao_cao/toc_vai.md`): váy `vay_xanh_mu`, nhiều mảnh `do_chien`,
//! ôm `bo_cong_so` (gloria). Cùng đường ống và cùng NGƯỠNG như `toan_kho` (`chung_that::phien::chay_nhieu`, mỗi bộ
//! như `chay_bo`: 6 tư thế, đủ khung; đạt = 0 đỉnh xuyên, xuyên max ≤ 5 mm, giãn ≤ 5 %, không lỗi). Ba bộ chạy
//! cùng lúc, dùng chung phần chỉ phụ thuộc thân. Tên bộ CHỈ lấy qua `nap_kho` (`KhoThat::ten`). In bảng số từng
//! bộ, ghi `xuong/_thu/vai/ba_bo.csv`. Mục tiêu < 5 phút. Chạy:
//! `cargo test --release --offline -p xuong-vai --test ba_bo -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::phien::{chay_nhieu, VaoBo};
use chung_that::{than_bat_buoc, thu_muc_ra, SoBo, GIAN_MAX, TIEU_DE, XUYEN_MAX_MM};
use std::fmt::Write as _;
use std::time::Instant;

/// Ba bộ đã chốt (KHÔNG đổi sau khi thấy kết quả).
pub const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];

fn muc(dat: bool) -> &'static str {
    if dat { "đạt" } else { "TRƯỢT" }
}

#[test]
#[ignore = "3 bộ chuẩn GLB thật + thân A: chạy --release -- --ignored --nocapture"]
fn ba_bo_chuan_6_tu_the() {
    let t0 = Instant::now();
    let t = than_bat_buoc();
    let kho = KhoThat::mo();
    let co = kho.ten();
    let mut vao = Vec::new();
    for ten in BA_BO {
        assert!(co.iter().any(|c| c == ten), "bộ {ten} không có trong danh sách nap_kho");
        let glb = kho.glb(ten);
        let (bo, cao) = kho.nap(ten).unwrap_or_else(|e| panic!("nạp {ten}: {e}"));
        println!("GLB dùng: {ten} ← {glb}");
        vao.push(VaoBo { bo, glb, cao });
    }
    println!("nạp thân + 3 bộ: {:.1} s", t0.elapsed().as_secs_f64());
    let kq: Vec<SoBo> = chay_nhieu(&t, vao);
    let (mut bang, mut tt) = (String::from(TIEU_DE), String::from("bo,tu_the,so_dinh_xuyen,xuyen_max_mm,vuot_max_pct,vuot_p99_pct,vuot_b_p99_pct,vuot_b_max_pct,gian_tho_pct,gian_than_pct\n"));
    let mut cung = String::from("bo,tu_the,manh,so_dinh,so_dinh_xuyen,xuyen_max_mm,doi_canh_pct,day_max_mm\n");
    println!("bộ | Om/Rong/Cung | đỉnh | đỉnh xuyên (=0) | xuyên max mm (≤{XUYEN_MAX_MM}) | giãn % (≤{}) | không hữu hạn | ms/khung | kết luận", GIAN_MAX * 100.0);
    for k in &kq {
        println!(
            "{} | {}/{}/{} | {} | {} {} | {:.3} {} | {:.2} {} | {} | {:.1} | {}{}",
            k.ten, k.om, k.rong, k.cung, k.so_dinh, k.dinh_xuyen, muc(k.dinh_xuyen == 0), k.xuyen_max_mm,
            muc(k.xuyen_max_mm <= XUYEN_MAX_MM), k.gian * 100.0, muc(k.gian <= GIAN_MAX), k.khong_huu_han, k.ms_khung,
            if k.dat() { "ĐẠT" } else { "TRƯỢT: " }, k.ly_do.join("; ")
        );
        let ds: Vec<String> = k.manh_hong.iter().map(|(t, d)| format!("{t} ({:.1} cm)", d * 100.0)).collect();
        println!("    chấm trên {}/{} mảnh hợp lệ, {} mảnh đầu vào hỏng{}{}", k.manh_tong - k.manh_hong.len(), k.manh_tong, k.manh_hong.len(), if ds.is_empty() { "" } else { ": " }, ds.join(", "));
        for (tt_ten, m, s) in &k.cung_do {
            println!("    CUNG {:>16} {m}: {} đỉnh, xuyên {} đỉnh, max {:.3} mm, đổi cạnh {:.2e}, đẩy tối đa {:.1} mm{}", tt_ten, s.so_dinh, s.dinh_xuyen, s.xuyen_max_mm, s.gian,
                s.day_mm, s.loi.as_deref().map(|l| format!(", LỖI {l}")).unwrap_or_default());
            let _ = writeln!(cung, "{},{tt_ten},\"{m}\",{},{},{:.3},{:.6},{:.1}", k.ten, s.so_dinh, s.dinh_xuyen, s.xuyen_max_mm, s.gian * 100.0, s.day_mm);
        }
        for s in &k.tu_the {
            let p = &s.phu;
            println!("    {:>16}: xuyên {} đỉnh, max {:.3} mm, vượt/giãn max {:.2} % (p99 {:.2} %; b: p99 {:.2} % max {:.2} %), thô {:.2} %, thân {:.2} %",
                s.ten, s.dinh_xuyen, s.xuyen_max_mm, s.gian * 100.0, p.vuot_p99 * 100.0, p.vuot_b_p99 * 100.0, p.vuot_b_max * 100.0, p.tho * 100.0, p.than * 100.0);
            let _ = writeln!(tt, "{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}", k.ten, s.ten, s.dinh_xuyen, s.xuyen_max_mm, s.gian * 100.0,
                p.vuot_p99 * 100.0, p.vuot_b_p99 * 100.0, p.vuot_b_max * 100.0, p.tho * 100.0, p.than * 100.0);
        }
        let _ = writeln!(bang, "{}", k.dong_csv(None));
    }
    let ra = thu_muc_ra();
    std::fs::write(ra.join("ba_bo.csv"), bang).expect("ghi ba_bo.csv");
    std::fs::write(ra.join("ba_bo_tu_the.csv"), tt).expect("ghi ba_bo_tu_the.csv");
    std::fs::write(ra.join("ba_bo_cung.csv"), cung).expect("ghi ba_bo_cung.csv");
    let dat = kq.iter().filter(|k| k.dat()).count();
    println!("ĐẠT {dat}/3 bộ — tổng {:.1} s → {}", t0.elapsed().as_secs_f64(), ra.join("ba_bo.csv").display());
    assert_eq!(dat, 3, "bộ trượt: {:?}", kq.iter().filter(|k| !k.dat()).map(|k| (&k.ten, &k.ly_do)).collect::<Vec<_>>());
}
