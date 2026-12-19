//! TOC-3.1 (chữ 2026-12-11): căn tóc khớp vào ĐẦU THẬT trước khi đẩy (`nguon_toc::can_vao_than`): kc có dấu
//! tới da ≥ 0 ở ≥ 99,5 % đỉnh, min ≥ −2 mm, và ≤ 2 % đỉnh bị bước đẩy dời > 10 mm.
//! - Ca giả (nhanh): đầu ellipsoid lệch tâm/xoay, tóc giả dày bị đổi đơn vị + xoay + dời (hạt giống cố định);
//!   so với chỉ căn hộp đầu; lặp lại từng bit.
//! - Ca thật (NẶNG, `#[ignore]`): thân A thật + đúng 2 tệp tóc đã chốt. Chạy:
//!   `cargo test -p xuong-toc --release --test can_dau -- --ignored --nocapture`

mod chung_than;
use chung_than::*;
use std::time::Instant;
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::do_can::{day_va_do, DoCan};
use xuong_toc::gia::*;
use xuong_toc::kieu::*;
use xuong_toc::nguon_toc::*;
use xuong_va_cham::gia::{luoi_cau_gia, XorShift};
use xuong_va_cham::kc_hop::KcHop;

const TOI: f32 = 1e-3;

fn in_do(ten: &str, d: &DoCan) {
    println!("  {ten:10} trước đẩy ≥0 {:7.3} % (min {:7.2} mm) | sau đẩy ≥0 {:7.3} % (min {:5.2} mm) | dời>10mm {:6.3} % | dời max {:6.2} mm | NaN {}",
        d.ngoai_truoc * 100.0, d.min_truoc * 1e3, d.ngoai_sau * 100.0, d.min_sau * 1e3, d.doi_tren_10mm * 100.0, d.doi_max * 1e3, d.khong_huu_han);
}

fn dat(d: &DoCan) -> bool {
    d.ngoai_sau >= 0.995 && d.min_sau >= -2e-3 && d.doi_tren_10mm <= 0.02 && d.khong_huu_han == 0
}

fn bit(v: &[Vec3]) -> Vec<u32> {
    v.iter().flat_map(|p| p.to_array().map(f32::to_bits)).collect()
}

/// Đầu ellipsoid kín: bán trục `ba` (m), xoay `q`, tâm `tam`.
fn dau_ellipsoid(ba: Vec3, q: Quat, tam: Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (d, t) = luoi_cau_gia(1.0, Vec3::ZERO);
    (d.iter().map(|&p| q * (p * ba) + tam).collect(), t)
}

#[test]
fn gia_dau_ellipsoid_toc_doi_don_vi_xoay() {
    // Tóc "dựng cho đầu khác": mũ tóc giả dày, kéo dài theo z ×1,12 quanh tâm đầu → mặt trong không phải
    // cầu; chỉ căn hộp thì hai bên (±x) xuyên vào đầu.
    let mut g = toc_gia_voi(200, 5).luoi;
    g.dinh.iter_mut().for_each(|p| *p = TAM_DAU + (*p - TAM_DAU) * Vec3::new(1.0, 1.0, 1.12));
    let mut ng = XorShift::moi(0x70C3_1E);
    let mut tong_tho = 0.0f64;
    for lan in 0..5 {
        // Đầu: ellipsoid gần cầu (bán trục 0,92–1,05 × R_DAU), xoay nhỏ, lệch tâm.
        let ba = Vec3::new(ng.khoang(0.92, 1.05), ng.khoang(0.92, 1.05), ng.khoang(0.92, 1.05)) * R_DAU;
        let qd = Quat::from_axis_angle(ng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or(Vec3::Y), ng.khoang(-0.1, 0.1));
        let tam = TAM_DAU + ng.vec3(Vec3::splat(-0.02), Vec3::splat(0.02));
        let (dd, td) = dau_ellipsoid(ba, qd, tam);
        let kc = KcHop::moi(&dd, &td, 1e-7);
        let hop = xuong_toc::hop_dau::hop_bao(&dd);
        // Tóc: đổi đơn vị + xoay (≤ 0,15 rad: tệp lệch tư thế đầu) + dời.
        let s = [0.01f32, 1.0, 100.0][lan % 3] * ng.khoang(0.9, 1.1);
        let qt = Quat::from_axis_angle(ng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or(Vec3::X), ng.khoang(-0.15, 0.15));
        let m = Mat4::from_scale_rotation_translation(Vec3::splat(s), qt, ng.vec3(Vec3::splat(-3.0), Vec3::splat(3.0)));
        let toc = ap_ma_tran(&g, m);
        let (mut tho, _) = can_theo_hop_dau(&toc, hop);
        let d_tho = day_va_do(&mut tho.dinh, &kc, TOI);
        let t0 = Instant::now();
        let (can, _, kq, d) = can_vao_than(&toc, hop, &kc, TOI, &ThamSoCan::default());
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!("lần {lan}: tỉ lệ đơn vị {s:.3}; căn tinh: {} mốc, {} vòng, {} truy vấn, tỉ lệ {:.4}, xoay {:.2}°, dời {:.1} mm, {ms:.1} ms",
            kq.so_moc, kq.so_vong, kq.so_do, kq.ti_le, kq.goc_xoay.to_degrees(), kq.doi * 1e3);
        in_do("chỉ hộp", &d_tho);
        in_do("căn tinh", &d);
        tong_tho += d_tho.doi_tren_10mm;
        // Tóc méo (kéo z) không khớp hết bằng đồng dạng: chỉ đòi căn tinh không kém chỉ-hộp + tiêu chí sau đẩy.
        assert!(d.ngoai_truoc >= d_tho.ngoai_truoc && d.doi_max <= d_tho.doi_max, "lần {lan}: căn tinh kém hơn chỉ hộp");
        assert!(dat(&d), "lần {lan}: chưa đạt");
        // Lặp lại từng bit.
        let (can2, ..) = can_vao_than(&toc, hop, &kc, TOI, &ThamSoCan::default());
        assert_eq!(bit(&can.dinh), bit(&can2.dinh), "lần {lan}: lặp lại bit");
    }
    println!("tổng % dời>10mm khi chỉ căn hộp: {:.2}", tong_tho * 100.0);
}

#[test]
#[ignore = "nặng: thân A thật + 2 tóc thật; chạy --release -- --ignored"]
fn that_than_a_hai_toc_da_chot() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)") else { return };
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let hop = hop_dau(&nv);
    let mut hong = Vec::new();
    for nguon in &NGUON_TOC_DA_CHOT {
        let duong = goc_du_an().join(nguon.tep);
        if bat_buoc(duong.exists().then_some(()), &format!("thiếu tệp tóc {}", nguon.tep)).is_none() {
            continue;
        }
        assert!(nguon_da_chot(&duong.to_string_lossy()).is_some());
        let goc = tu_nhom(&xuong_glb::kieu::doc_tep(&duong).expect("đọc GLB").nhan_vat, |_| true);
        let (mut tho, m0) = can_theo_hop_dau(&goc, hop);
        let d_tho = day_va_do(&mut tho.dinh, &kc, TOI);
        let t0 = Instant::now();
        let (toc, _, kq, d) = can_vao_than(&goc, hop, &kc, TOI, &ThamSoCan::default());
        let t_can = t0.elapsed().as_secs_f64();
        println!("{}: {} đỉnh; hộp đầu tỉ lệ {:.4}; căn tinh {} mốc, {} vòng, {} truy vấn, tỉ lệ ×{:.4}, xoay {:.2}°, dời {:.1} mm, E {:.3e} → {:.3e}; căn+đẩy {t_can:.3} s",
            nguon.ten, goc.dinh.len(), m0.x_axis.length(), kq.so_moc, kq.so_vong, kq.so_do, kq.ti_le, kq.goc_xoay.to_degrees(), kq.doi * 1e3, kq.e_dau, kq.e_cuoi);
        in_do("chỉ hộp", &d_tho);
        in_do("căn tinh", &d);
        let (toc2, ..) = can_vao_than(&goc, hop, &kc, TOI, &ThamSoCan::default());
        assert_eq!(bit(&toc.dinh), bit(&toc2.dinh), "{}: lặp lại bit", nguon.ten);
        if !dat(&d) {
            hong.push(nguon.ten);
        }
    }
    assert!(hong.is_empty(), "chưa đạt TOC-3.1 bằng phép đồng dạng: {hong:?}");
}
