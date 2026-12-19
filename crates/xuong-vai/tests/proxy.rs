//! VAI-3.2: lưới proxy ≤ 5k đỉnh, lưới đẹp bám proxy lệch nghỉ < 1 mm, bộ 531k tam giác dựng < 5 s; tam giác
//! proxy đều (số đo chất lượng). Dữ liệu GIẢ (ống/váy/tấm sinh thủ tục; bộ 531k thật thuộc diện loại trừ nên đo
//! bằng ống cùng cỡ). Ca người kiểm vòng 1 (tấm hở nhiễu có góc, có lỗ, tam giác rời, bộ nhiều hình, lưới bẩn):
//! `tests/proxy_ca_kiem.rs`.

use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, Mat4, Quat, Vec3};
use xuong_va_cham::gia::{XorShift, SEED};
use xuong_vai::gia;
use xuong_vai::kieu::Manh;
use xuong_vai::lam_deu::chat_luong;
use xuong_vai::proxy::{ap_proxy, dung_proxy, lech_nghi, thu_dung_proxy};

fn vay(so_vong: usize, so_tang: usize, gon: f32, seed: u64) -> Manh {
    let (mut dinh, tam) = gia::ong(0.25, 0.105, 0.6, 1.0, so_vong, so_tang);
    let mut r = XorShift::moi(seed);
    let pha = r.khoang(0.0, 6.28);
    for p in dinh.iter_mut() {
        let g = p.x.atan2(p.z);
        let n = Vec3::new(p.x, 0.0, p.z).normalize();
        *p += n * gon * (8.0 * g + pha).sin() * (1.0 - p.y);
    }
    Manh { ten: "vay".into(), dinh, tam, ..Default::default() }
}

#[test]
fn nho_hon_toi_da_la_chinh_no() {
    let m = gia::vay_non();
    let p = dung_proxy(&m, 5000);
    assert_eq!((p.dinh.len(), p.tam.len()), (m.dinh.len(), m.tam.len()));
    assert_eq!(lech_nghi(&m, &p), 0.0);
}

#[test]
fn vay_20k_dinh_proxy_5k_lech_duoi_1mm() {
    let m = vay(200, 100, 0.02, SEED);
    let (p, bc) = thu_dung_proxy(&m, 5000).unwrap();
    let l = lech_nghi(&m, &p);
    let cl = chat_luong(&p.dinh, &p.tam);
    println!("proxy: {} → {} đỉnh, {} tam giác; lệch nghỉ {:.4} mm; {bc:?}; {cl:?}", m.dinh.len(), p.dinh.len(), p.tam.len(), l * 1e3);
    assert!(p.dinh.len() <= 5000 && p.dinh.len() >= 2000);
    assert!(l < 1e-3);
    assert!(cl.goc_min_do >= 20.0 && cl.ti_le_canh_max <= 3.0 && cl.ti_le_canh_tb <= 1.3, "tam giác proxy không đều: {cl:?}");
    assert!(bc.canh_bao().iter().all(|s| s.contains("xấp xỉ")), "lưới sạch không được có cảnh báo đầu vào: {:?}", bc.canh_bao());
    // Proxy xoay cứng → lưới đẹp xoay theo (lệch < 1 mm).
    let q = Mat4::from_rotation_translation(Quat::from_rotation_z(1.2), Vec3::new(0.1, 0.0, -0.2));
    let dp: Vec<Vec3> = p.dinh.iter().map(|&x| q.transform_point3(x)).collect();
    let dep = ap_proxy(&p, &dp);
    let lx = dep.iter().zip(&m.dinh).map(|(a, b)| (*a - q.transform_point3(*b)).length()).fold(0.0, f32::max);
    println!("xoay cứng: lệch {:.4} mm", lx * 1e3);
    assert!(lx < 1e-3);
}

#[test]
fn ngau_nhien_hat_giong_lap_lai_bit() {
    for s in 0..4u64 {
        let m = vay(120, 60, 0.01 + 0.01 * s as f32, SEED + s);
        let a = dung_proxy(&m, 1500);
        let b = dung_proxy(&m, 1500);
        let bit = |p: &xuong_vai::kieu::Proxy| {
            let v: Vec<f32> = p.dinh.iter().chain(&p.lech_dep).flat_map(|x| x.to_array()).chain(p.bam_dep.cao.iter().copied()).collect();
            bam_f32(&v)
        };
        assert_eq!(bit(&a), bit(&b));
        assert_eq!(a.tam, b.tam);
        assert!(a.dinh.len() <= 1500);
        assert!(lech_nghi(&m, &a) < 1e-3, "hạt giống {s}: lệch {}", lech_nghi(&m, &a));
    }
}

#[test]
fn dau_vao_hong_tra_loi() {
    let mut m = vay(100, 60, 0.01, SEED);
    assert!(thu_dung_proxy(&m, 2).is_err());
    m.dinh[3].z = f32::NAN;
    assert!(thu_dung_proxy(&m, 1000).is_err());
}

/// Đo tốc độ: `cargo test -p xuong-vai --release --test proxy -- --ignored --nocapture`.
#[test]
#[ignore = "đo tốc độ: chạy tay --release -- --ignored --nocapture"]
fn bo_531k_tam_giac_duoi_5s() {
    let m = vay(600, 444, 0.02, SEED);
    let t0 = Instant::now();
    let (p, bc) = thu_dung_proxy(&m, 5000).unwrap();
    let s = t0.elapsed().as_secs_f64();
    let l = lech_nghi(&m, &p);
    println!("{} tam giác / {} đỉnh → proxy {} đỉnh: {s:.2} s (đích < 5 s); lệch nghỉ {:.4} mm; {bc:?}; {:?}", m.tam.len(), m.dinh.len(), p.dinh.len(), l * 1e3, chat_luong(&p.dinh, &p.tam));
    assert!(s < 5.0 && l < 1e-3);
}
