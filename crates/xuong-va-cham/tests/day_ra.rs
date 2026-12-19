//! Gói sửa TOC-1.3: `day_ra` lặp nhiều lượt — collider giao nhau một phần, 3 hình chồng, xác định từng bit.

use xuong_kieu::kieu::bam_f32;
use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;
use xuong_va_cham::the_gioi::*;

fn bo(hinh: Vec<HinhVaCham>) -> VaChamTheGioi {
    let n = hinh.len() as u32;
    ra_the_gioi(&BoVaCham { hinh, nhom: vec![("g".into(), (0..n).collect())] }, &[Mat4::IDENTITY])
}

fn cau(x: f32, y: f32, r: f32) -> HinhVaCham {
    HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::new(x, y, 0.0), r })
}

/// Đẩy 10⁴ điểm (seed cố định) trong hộp quanh bộ hình; trả (số thoát, số báo còn trong, bản băm kết quả).
/// Kiểm: `con_trong` khớp đo thật; điểm thoát ở ngoài mọi hình (dung sai 1e-6); điểm ngoài sẵn giữ bit.
fn chay(vc: &VaChamTheGioi, r_hat: f32, seed: u64) -> (usize, usize, u64) {
    let mut rng = XorShift::moi(seed);
    let (mut thoat, mut con_dem, mut v) = (0, 0, Vec::with_capacity(30_000));
    for _ in 0..10_000 {
        let p = rng.vec3(Vec3::new(-0.15, -0.15, -0.15), Vec3::new(0.3, 0.3, 0.15));
        let (q, luot, con) = day_ra_dem(p, r_hat, vc, &[0]);
        let trong = vc.hinh.iter().any(|h| kc_hinh(q, h).0 - r_hat < -1e-6);
        assert_eq!(con, trong, "p = {p:?} → {q:?}");
        if luot == 0 {
            assert_eq!(q.to_array().map(f32::to_bits), p.to_array().map(f32::to_bits));
        }
        assert_eq!(day_ra(p, r_hat, vc, &[0]), q);
        if con { con_dem += 1 } else { thoat += 1 }
        v.extend_from_slice(&[q.x, q.y, q.z]);
    }
    (thoat, con_dem, bam_f32(&v))
}

#[test]
fn hai_cau_giao_nhau_mot_phan() {
    let vc = bo(vec![cau(0.0, 0.0, 0.1), cau(0.15, 0.0, 0.1)]);
    let (thoat, con, b1) = chay(&vc, 0.01, SEED ^ 0x11);
    println!("2 cầu giao nhau: thoát {thoat}/10000, còn trong {con}");
    assert_eq!(thoat, 10_000);
    assert_eq!(chay(&vc, 0.01, SEED ^ 0x11).2, b1, "2 lần chạy khác bit");
}

#[test]
fn ba_hinh_chong_nhau() {
    let vn = HinhVaCham::VienNang(VienNang { xuong: 0, a: Vec3::new(0.0, 0.12, 0.0), b: Vec3::new(0.2, 0.12, 0.0), r: 0.06 });
    let vc = bo(vec![cau(0.0, 0.0, 0.1), cau(0.15, 0.03, 0.09), vn]);
    let (thoat, con, b1) = chay(&vc, 0.015, SEED ^ 0x22);
    println!("3 hình chồng: thoát {thoat}/10000, còn trong {con}");
    assert_eq!(thoat, 10_000);
    assert_eq!(chay(&vc, 0.015, SEED ^ 0x22).2, b1, "2 lần chạy khác bit");
}

#[test]
fn nhom_rong_khong_doi_bit_va_ca_bat_kha() {
    let vc = bo(vec![cau(0.0, 0.0, 0.1), cau(0.15, 0.0, 0.1)]);
    let mut rng = XorShift::moi(SEED ^ 0x33);
    for _ in 0..1000 {
        let p = rng.vec3(Vec3::splat(-0.2), Vec3::splat(0.2));
        let (q, luot, con) = day_ra_dem(p, 0.01, &vc, &[]);
        assert!(q.to_array().map(f32::to_bits) == p.to_array().map(f32::to_bits) && luot == 0 && !con);
    }
    // Ca bất khả: đúng trên trục nối tâm → bị đẩy qua lại, phải báo còn trong.
    let (_, luot, con) = day_ra_dem(Vec3::new(0.07, 0.0, 0.0), 0.0, &vc, &[0]);
    assert!(con && luot == SO_LUOT_DAY_TOI_DA);
}
