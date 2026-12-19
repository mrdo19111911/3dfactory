//! VAI-3.5 đầu-cuối 3 bộ THẬT (gloria, tifa sườn xám, capheny kimono) trên thân A: phân loại → vừa dáng →
//! da/ghim → mô phỏng (váy/vải rộng qua proxy XPBD) / đẩy áo (mảnh ôm) → đo, 6 tư thế DA-3.13.
//! Ghi `xuong/_thu/vai/bang.csv` (mỗi bộ: số đỉnh xuyên, xuyên max mm, giãn %, ms/khung, lặp lại bit — chạy 2
//! lần so băm bit) và `bang_tu_the.csv` (số theo từng tư thế). Tên bộ CHỈ tìm trong `liet_ke` của `nap_kho`.
//! Nặng, cần GLB thật + thân A: `#[ignore]`. Chạy:
//! `cargo test --offline -p xuong-vai --release --test dau_cuoi -- --ignored --nocapture`.
//! Đo xuyên: mảnh ôm = đỉnh có kc < 0 ở vùng thân hiển thị (mặt nạ ẩn rest) theo KcHop; mảnh rộng = đỉnh lưới
//! đẹp sâu > 1 mm; mảnh cứng (`cung_theo`) = như mảnh ôm. ms/khung = tổng thời gian xử lý mảnh (không gồm LBS thân, dựng kc) trung bình mỗi khung.

mod chung_that;
mod chung_vua;

use chung_that::bo::chay_bo_bao_ve;
use chung_that::kho::{tim_bo, KhoThat};
use chung_that::{than_bat_buoc, thu_muc_ra, SoBo, TIEU_DE};
use std::fmt::Write as _;

/// (nhãn, từ bắt buộc trong tên, từ ưu tiên thêm).
const BA_BO: [(&str, &[&str], &[&str]); 3] = [
    ("gloria", &["gloria"], &[]),
    ("tifa sườn xám", &["tifa"], &["suon", "sườn", "xam", "xám", "cheongsam", "qipao"]),
    ("capheny kimono", &["capheny"], &["kimono"]),
];

#[test]
#[ignore = "GLB thật + thân A + mô phỏng: chạy --release -- --ignored --nocapture"]
fn ba_bo_that_dau_cuoi() {
    let t = than_bat_buoc();
    let kho = KhoThat::mo();
    let ten: Vec<(String, String)> = kho.ten().into_iter().map(|t| { let g = kho.glb(&t); (t, g) }).collect();
    let ra = thu_muc_ra();
    let (mut bang, mut tt) = (String::from(TIEU_DE), String::from("bo,tu_the,so_dinh_xuyen,xuyen_max_mm,gian_pct\n"));
    let (mut thieu, mut hong, mut truot, mut khong_do) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (nhan, can, them) in BA_BO {
        let Some(bo) = tim_bo(&ten, can, them) else {
            println!("THIẾU bộ \"{nhan}\" trong kho (sau loại cứng)");
            thieu.push(nhan);
            continue;
        };
        let glb = kho.glb(&bo);
        println!("[{nhan}] bộ {bo} ← GLB {glb}");
        let chay = || -> Result<SoBo, String> {
            let (b, cao) = kho.nap(&bo)?;
            Ok(chay_bo_bao_ve(&t, b, &glb, cao))
        };
        let (a, b) = match (chay(), chay()) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(e), _) | (_, Err(e)) => {
                println!("  LỖI nạp: {e}");
                hong.push(format!("{bo}: {e}"));
                continue;
            }
        };
        let lap = a.bam == b.bam && a.dinh_xuyen == b.dinh_xuyen && a.xuyen_max_mm.to_bits() == b.xuyen_max_mm.to_bits();
        println!(
            "  Om {} Rong {} Cung {}, {} đỉnh: xuyên {} đỉnh (max {:.3} mm), giãn {:.2} %, {:.3} ms/khung, lặp lại bit {} → {}{}",
            a.om, a.rong, a.cung, a.so_dinh, a.dinh_xuyen, a.xuyen_max_mm, a.gian * 100.0, a.ms_khung, lap,
            if a.dat() { "ĐẠT" } else { "TRƯỢT: " }, a.ly_do.join("; ")
        );
        for (tt_ten, m, s) in &a.cung_do {
            println!("  CUNG {:>16} {m}: {} đỉnh, xuyên {} đỉnh, max {:.3} mm, đổi cạnh {:.2e}, đẩy tối đa {:.1} mm{}", tt_ten, s.so_dinh, s.dinh_xuyen, s.xuyen_max_mm, s.gian,
                s.day_mm, s.loi.as_deref().map(|l| format!(", LỖI {l}")).unwrap_or_default());
        }
        if !a.dat() {
            truot.push(format!("{bo}: {}", a.ly_do.join("; ")));
        }
        if ![a.xuyen_max_mm as f64, a.gian as f64, a.ms_khung].iter().all(|x| x.is_finite()) {
            khong_do.push(bo.clone());
        }
        let _ = writeln!(bang, "{}", a.dong_csv(Some(lap)));
        for s in &a.tu_the {
            let _ = writeln!(tt, "{},{},{},{:.3},{:.3}", a.ten, s.ten, s.dinh_xuyen, s.xuyen_max_mm, s.gian * 100.0);
        }
        if !lap {
            hong.push(format!("{bo}: không lặp lại bit"));
        }
        if a.ly_do.iter().any(|l| l.contains("panic") || l.contains(": bộ giải") || l.contains("NaN") || l.contains("không hữu hạn")) {
            hong.push(format!("{bo}: {}", a.ly_do.join("; ")));
        }
    }
    std::fs::write(ra.join("bang.csv"), bang).expect("ghi bang.csv");
    std::fs::write(ra.join("bang_tu_the.csv"), tt).expect("ghi bang_tu_the.csv");
    println!("ghi {}", ra.display());
    assert!(thieu.is_empty(), "thiếu bộ trong kho: {thieu:?}");
    assert!(hong.is_empty(), "bộ hỏng/không lặp lại bit: {hong:?}");
    assert!(khong_do.is_empty(), "số đo không hữu hạn (xuyên max/giãn/ms): {khong_do:?}");
    // Ngưỡng VAI-3.5/3.6 (`SoBo::chot`): 0 đỉnh xuyên, xuyên max ≤ XUYEN_MAX_MM, giãn ≤ GIAN_MAX. Không nới: đỏ là sự thật.
    assert!(truot.is_empty(), "bộ trượt ngưỡng VAI-3.5: {truot:#?}");
}

