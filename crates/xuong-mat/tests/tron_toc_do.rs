//! MAT-7.1 kịch bản (b): tốc độ `BoTron` trên rig tổng hợp đúng cỡ tiêu chuẩn (15 751 đỉnh, 170 xương × 8 ảnh hưởng,
//! 60 hình sửa), 1 luồng, w ngẫu nhiên mỗi khung; in trung vị / p95 / max; ngưỡng ≤ 1,5 ms (trung vị) chỉ chấm ở
//! bản release. Chạy: `cargo test -p xuong-mat --offline --release --test tron_toc_do -- --nocapture`.

use std::time::Instant;
use xuong_kieu::kieu::Vec3;
use xuong_mat::gia_tron::{rig_tong_hop, Lcg, VungTongHop, CO_MAT_71};
use xuong_mat::kieu::{TrongNut, VungMat};
use xuong_mat::tron::tron;
use xuong_mat::BoTron;

const NGUONG_MS: f64 = 1.5;

#[test]
fn toc_do_rig_tong_hop() {
    let (nen, ra) = rig_tong_hop(CO_MAT_71, 2026);
    let ra = vec![ra];
    let vung: [&dyn VungMat; 1] = [&VungTongHop];
    let t = Instant::now();
    let mut bo = BoTron::moi(&vung, &ra, &nen).unwrap();
    let dung_ms = t.elapsed().as_secs_f64() * 1e3;
    let (so_dinh, so_xuong, so_muc, so_sua, so_delta) = bo.co();
    let mut out = vec![Vec3::ZERO; nen.len()];
    let mut g = Lcg(99);
    let ws: Vec<TrongNut> = (0..300).map(|_| std::array::from_fn(|_| g.f())).collect();
    for w in &ws[..20] {
        bo.chay(w, &mut out).unwrap();
    }
    let mut ms: Vec<f64> = ws.iter().map(|w| {
        let t = Instant::now();
        bo.chay(w, &mut out).unwrap();
        t.elapsed().as_secs_f64() * 1e3
    }).collect();
    ms.sort_by(f64::total_cmp);
    let (tv, p95, mx) = (ms[ms.len() / 2], ms[ms.len() * 95 / 100], ms[ms.len() - 1]);
    let mut tc = vec![Vec3::ZERO; nen.len()];
    let t = Instant::now();
    let w0 = xuong_mat::tron_doi::ap_doi_bien(bo.doi_bien(), &ws[0]);
    tron(&vung, &ra, &w0, &nen, &mut tc);
    let tc_ms = t.elapsed().as_secs_f64() * 1e3; // tham chiếu chạy trên w đã đổi biến (núm dẫn xuất `tron_doi`)
    bo.chay(&ws[0], &mut out).unwrap();
    let lech = out.iter().zip(&tc).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    println!("rig tổng hợp: {so_dinh} đỉnh, {so_xuong} xương, {so_muc} mục da, {so_sua} hình sửa ({so_delta} delta); dựng {dung_ms:.2} ms");
    println!("BoTron 1 luồng, {} khung: trung vị {tv:.3} / p95 {p95:.3} / max {mx:.3} ms; tham chiếu tron {tc_ms:.3} ms; lệch {:.2e} m", ms.len(), lech);
    assert!(lech < 1e-6, "lệch tham chiếu {lech}");
    if !cfg!(debug_assertions) {
        assert!(tv <= NGUONG_MS, "trung vị {tv} ms > {NGUONG_MS}");
    }
}
