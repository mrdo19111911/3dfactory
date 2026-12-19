//! VAI-3.6 đo toàn kho: mọi bộ còn lại sau loại cứng (danh sách CHỈ qua `nap_kho`) × 6 tư thế trên thân A:
//! ≥ 81 % số bộ đạt (0 đỉnh xuyên thân hiển thị, xuyên max ≤ 5 mm, giãn ≤ 5 %); bộ trượt ghi lý do.
//! In và ghi tên TỪNG GLB đã dùng vào `xuong/_thu/vai/toan_kho.csv`. Đường ống như `dau_cuoi` (`chung_that`).
//! Nặng: `#[ignore]`. Chạy:
//! `cargo test --offline -p xuong-vai --release --test toan_kho -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::chay_bo_bao_ve;
use chung_that::kho::KhoThat;
use chung_that::{thu_muc_ra, TIEU_DE};
use std::fmt::Write as _;
use std::time::Instant;

#[test]
#[ignore = "toàn kho GLB thật + thân A: chạy --release -- --ignored --nocapture"]
fn toan_kho_6_tu_the_81_phan_tram() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let ten = kho.ten();
    println!("kho {}: {} bộ sau loại cứng (đã loại {})", kho.goc.display(), ten.len(), kho.kho.so_bo_loai);
    let mut bang = String::from(TIEU_DE);
    let (mut dat, mut co_so) = (0usize, 0usize);
    for bo in &ten {
        let glb = kho.glb(bo);
        println!("GLB dùng: {bo} ← {glb}");
        let t0 = Instant::now();
        let kq = match kho.nap(bo) {
            Ok((b, cao)) => chay_bo_bao_ve(&t, b, &glb, cao),
            Err(e) => {
                println!("  LỖI nạp: {e}");
                let mut s = chung_that::SoBo { ten: bo.clone(), glb: glb.clone(), ..Default::default() };
                s.ly_do.push(format!("nạp: {e}"));
                s
            }
        };
        co_so += 1;
        dat += kq.dat() as usize;
        println!(
            "  Om {} Rong {} Cung {}: xuyên {} đỉnh (max {:.3} mm), giãn {:.2} %, {:.3} ms/khung, {:.1} s → {}{}",
            kq.om, kq.rong, kq.cung, kq.dinh_xuyen, kq.xuyen_max_mm, kq.gian * 100.0, kq.ms_khung, t0.elapsed().as_secs_f32(),
            if kq.dat() { "ĐẠT" } else { "TRƯỢT: " }, kq.ly_do.join("; ")
        );
        let _ = writeln!(bang, "{}", kq.dong_csv(None));
    }
    let ra = thu_muc_ra();
    std::fs::write(ra.join("toan_kho.csv"), bang).expect("ghi toan_kho.csv");
    println!("ĐẠT {dat}/{co_so} bộ (cần ≥ 81 %) → {}", ra.join("toan_kho.csv").display());
    assert!(co_so > 0 && dat * 100 >= 81 * co_so, "chỉ {dat}/{co_so} bộ đạt (cần ≥ 81 %)");
}
