//! TOC-3.1 (phần `hop_dau`): soi tâm + bán kính mặt cầu trong của tóc giả dày (≥ 100 dải phủ đỉnh đầu) —
//! phục hồi đầu cầu thật (tâm `TAM_DAU`, r = `R_DAU`) < 1 mm với nhiều hạt giống; lặp lại bit. Tóc thưa
//! (30 dải) KHÔNG đủ phủ da đầu → không cam kết (ghi rõ trong `hop_dau`).

use xuong_toc::gia::*;
use xuong_toc::hop_dau::cau_trong_toc;

#[test]
fn phuc_hoi_cau_dau() {
    for seed in 1..=8u64 {
        let g = toc_gia_voi(100 + 25 * seed as usize, seed);
        let (c, r) = cau_trong_toc(&g.luoi);
        let (sai_c, sai_r) = (c.distance(TAM_DAU), (r - R_DAU).abs());
        println!("seed {seed}: lệch tâm {:.4} mm, lệch r {:.4} mm", sai_c * 1e3, sai_r * 1e3);
        assert!(sai_c < 1e-3 && sai_r < 1e-3, "seed {seed}: tâm {c} r {r}");
        let (c2, r2) = cau_trong_toc(&g.luoi);
        assert_eq!((c.to_array().map(f32::to_bits), r.to_bits()), (c2.to_array().map(f32::to_bits), r2.to_bits()));
    }
}
