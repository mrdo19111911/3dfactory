//! Ngưỡng tối thiểu của gai (quyết định điều phối 2026-12-11): gia tốc max < 0,1 m/s² ⇒ gai = 0; ngay trên
//! ngưỡng gai tính bình thường (gai một khung giữa các khung đứng yên: e = D, thang = sàn 1 mm). thu_bien_do miễn chìm.

use xuong_dong_do::gia_toc::{gia_toc_mang, thong_ke_gia_toc, SAN_GAI_M};
use xuong_dong_do::kieu::V3;
use xuong_dong_do::nguong::nguong_cho;
use xuong_dong_do::nguong::GIA_TOC_TOI_THIEU_GAI;

/// Gai vị trí một khung D = max/2 ở khung 37 (fps 1 ⇒ a = D, 2D, D), gia tốc lớn nhất `max` = 2D.
fn gai_cua(max: f64) -> f64 {
    let mut p = vec![V3::new(0.3, 1.0, -0.2); 100];
    p[37].y += max / 2.0;
    thong_ke_gia_toc(&gia_toc_mang(&p, 1, 1.0, false, V3::ZERO)).gai
}

#[test]
fn hai_phia_nguong_gai() {
    assert_eq!(GIA_TOC_TOI_THIEU_GAI, 0.1);
    let duoi = gai_cua(GIA_TOC_TOI_THIEU_GAI * 0.99);
    let tren = gai_cua(GIA_TOC_TOI_THIEU_GAI * 1.01);
    println!("max 0,099 → gai {duoi}; max 0,101 → gai {tren}");
    assert_eq!(duoi, 0.0);
    let mong = GIA_TOC_TOI_THIEU_GAI * 1.01 / 2.0 / SAN_GAI_M;
    assert!((tren - mong).abs() < 1e-6 && tren > 4.0, "{tren} vs {mong}");
    assert_eq!(gai_cua(0.0), 0.0);
}

#[test]
fn thu_bien_do_mien_chim() {
    let (t, d) = (nguong_cho("thu_bien_do"), nguong_cho("di_bo"));
    assert!(t.chim_mm == f64::NEG_INFINITY && d.chim_mm == -0.5);
    assert_eq!((t.truot_mm, t.gai, t.lap_ti_so), (d.truot_mm, d.gai, d.lap_ti_so));
}
