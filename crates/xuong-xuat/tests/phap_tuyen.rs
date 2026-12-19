//! XUAT-2.5: pháp tuyến đỉnh theo diện tích, so với golden `ra.phap_tuyen` (trên `vao.dinh`, `vao.tam`).

use std::time::Instant;
use glam::DVec3;
use xuong_kieu::kieu::Vec3;
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;
use xuong_xuat::gia::DuLieuGia;
use xuong_xuat::phap_tuyen::{tinh, tinh_f64};

const CA: [&str; 11] = [
    "ng_g1_k4_s4",
    "ng_g3_k8_s4",
    "ng_g1_k8_s8_lat",
    "ng_g3_k12_s0",
    "ng_g1_k12_s8_2cd",
    "ng_g3_k4_s8_lat",
    "ng_g1_b300_k4",
    "ng_g3_b260_k8_s0_2cd",
    "gia",
    "nguoi_k8",
    "nguoi_phu",
];

fn luoi(v: &Vang) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let dinh = v.vec3("vao.dinh").unwrap();
    let t = v.i64("vao.tam").unwrap();
    let tam = t.chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    (dinh, tam)
}

fn lech_max(n: impl Iterator<Item = [f64; 3]>, vang: &[f64]) -> f64 {
    n.enumerate().flat_map(|(i, p)| (0..3).map(move |k| (p[k] - vang[i * 3 + k]).abs())).fold(0.0, f64::max)
}

#[test]
fn phap_tuyen_khop_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let Some(v) = nap("xuat", ca).unwrap() else {
            println!("bỏ qua {ca}: thiếu file");
            continue;
        };
        let (dinh, tam) = luoi(&v);
        let vang = v.f64("ra.phap_tuyen").unwrap();
        // (1) Thuật toán, đầu vào f64 đúng như golden: chặt ≤ 1e-6.
        let d64: Vec<DVec3> = v.f64("vao.dinh").unwrap().chunks_exact(3).map(DVec3::from_slice).collect();
        let n64 = tinh_f64(&d64, &tam);
        assert_eq!(n64.len() * 3, vang.len(), "{ca}: số đỉnh");
        let lech = lech_max(n64.iter().map(|p| p.to_array()), &vang);
        // (2) Đường f32 (`tinh` trên `NhanVat.dinh`): lệch golden bị chặn dưới bởi làm tròn đỉnh f32 (Python chạy
        // trên đỉnh f32 cũng ra đúng lệch này: người thật 6,26e-4, gia 1,2e-6) → chỉ đòi ≤ 1e-3 (≈ 0,06°).
        let n = tinh(&dinh, &tam);
        let lech32 = lech_max(n.iter().map(|p| p.as_dvec3().to_array()), &vang);
        let lech_dai = n.iter().map(|p| (p.as_dvec3().length() - 1.0).abs()).fold(0.0, f64::max);
        println!("DO phap_{ca}={lech:.3e} (đường f32: {lech32:.3e}; ‖n‖−1={lech_dai:.3e}; {} đỉnh)", n.len());
        assert!(lech <= 1e-6, "{ca}: pháp tuyến f64 lệch {lech}");
        assert!(lech32 <= 1e-3, "{ca}: pháp tuyến f32 lệch {lech32}");
        assert!(lech_dai <= 1e-5, "{ca}: ‖n‖ lệch {lech_dai}");
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca", CA.len());
}

#[test]
fn dinh_le_suy_bien_va_ngoai_pham_vi() {
    let dinh = vec![Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::new(5.0, 5.0, 5.0), Vec3::X * 2.0];
    // tam 0: phẳng y=0, pháp tuyến (X × Z) = −Y; tam 1: suy biến (thẳng hàng); tam 2: trỏ ngoài phạm vi.
    let tam = [[0, 1, 2], [0, 1, 4], [0, 1, 99]];
    let n = tinh(&dinh, &tam);
    assert_eq!(n.len(), 5);
    for i in 0..3 {
        assert!((n[i] - Vec3::NEG_Y).length() < 1e-6, "đỉnh {i}: {:?}", n[i]);
    }
    assert_eq!(n[3], Vec3::Y); // đỉnh lẻ
    assert_eq!(n[4], Vec3::Y); // chỉ thuộc tam giác suy biến
    assert!(tinh(&[], &[[0, 1, 2]]).is_empty());
}

#[test]
fn trong_so_dien_tich() {
    // Hai tam giác chung đỉnh 0: một lớn (pháp tuyến +Z), một nhỏ (pháp tuyến +X) → nghiêng hẳn về +Z.
    let dinh = vec![Vec3::ZERO, Vec3::X * 10.0, Vec3::Y * 10.0, Vec3::Y * 0.1, Vec3::Z * 0.1];
    let n = tinh(&dinh, &[[0, 1, 2], [0, 3, 4]]);
    let mong = glam::DVec3::new(0.01 / 2.0, 0.0, 100.0 / 2.0).normalize().as_vec3();
    assert!((n[0] - mong).length() < 1e-6, "{:?} vs {:?}", n[0], mong);
}

#[test]
fn nguoi_gia_chuan_hoa() {
    let g = DuLieuGia::moi();
    let n = tinh(&g.nhan_vat.dinh, &g.nhan_vat.tam);
    assert!(n.iter().all(|p| (p.length() - 1.0).abs() <= 1e-5));
}

/// Đo tốc độ trên người thật 36 030 đỉnh (chạy: `cargo test --release ... -- --ignored --nocapture`).
#[test]
#[ignore = "nặng: đo tốc độ người thật, chạy tay bằng --release -- --ignored --nocapture"]
fn do_toc_do_nguoi_that() {
    let Some(v) = nap("xuat", "nguoi_k8").unwrap() else {
        println!("bỏ qua nguoi_k8: thiếu file");
        return;
    };
    let (dinh, tam) = luoi(&v);
    let _ = tinh(&dinh, &tam);
    let mut tot = f64::MAX;
    for _ in 0..20 {
        let t = Instant::now();
        let n = tinh(&dinh, &tam);
        tot = tot.min(t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(n.len(), dinh.len());
    }
    println!("DO phap_tuyen_ms={tot:.3} ({} đỉnh, {} tam giác)", dinh.len(), tam.len());
    assert!(tot <= 20.0, "chậm: {tot} ms");
}
