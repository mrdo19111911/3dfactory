//! TOC-1.3: collider cục bộ → thế giới (so với nhân ma trận tay ở f64), tỉ lệ bán kính, nhóm, và `day_ra`.

use xuong_kieu::kieu::bam_f32;
use xuong_va_cham::gia::*;
use xuong_va_cham::kieu::*;
use xuong_va_cham::the_gioi::*;

/// Nhân ma trận tay ở f64: p' = X·px + Y·py + Z·pz + W (cột glam).
fn nhan_tay(m: &Mat4, p: Vec3) -> [f64; 3] {
    let c = m.to_cols_array();
    let (x, y, z) = (p.x as f64, p.y as f64, p.z as f64);
    let mut r = [0.0f64; 3];
    for (k, o) in r.iter_mut().enumerate() {
        *o = c[k] as f64 * x + c[4 + k] as f64 * y + c[8 + k] as f64 * z + c[12 + k] as f64;
    }
    r
}

fn lech(a: Vec3, b: [f64; 3]) -> f64 {
    let d = [a.x as f64 - b[0], a.y as f64 - b[1], a.z as f64 - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// Ma trận dời · xoay · tỉ lệ đều ngẫu nhiên; trả kèm tỉ lệ.
fn ma_tran_ngau(rng: &mut XorShift) -> (Mat4, f32) {
    let truc = rng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or(Vec3::Y);
    let goc = rng.khoang(-3.1, 3.1);
    let s = rng.khoang(0.5, 2.0);
    let t = rng.vec3(Vec3::splat(-1.0), Vec3::new(1.0, 2.0, 1.0));
    (Mat4::from_translation(t) * Mat4::from_axis_angle(truc, goc) * Mat4::from_scale(Vec3::splat(s)), s)
}

#[test]
fn khop_nhan_ma_tran_tay() {
    let mut rng = XorShift::moi(SEED ^ 0x78);
    let (mut lech_max, mut lech_r) = (0.0f64, 0.0f32);
    for _ in 0..2000 {
        let (m, s) = ma_tran_ngau(&mut rng);
        let p = rng.vec3(Vec3::splat(-0.3), Vec3::splat(0.3));
        let b = rng.vec3(Vec3::splat(-0.3), Vec3::splat(0.3));
        let r = rng.khoang(0.01, 0.2);
        lech_r = lech_r.max((ti_le_xuong(&m) - s).abs());
        match hinh_ra_the_gioi(&HinhVaCham::Cau(Cau { xuong: 7, tam: p, r }), &m) {
            HinhVaCham::Cau(c) => {
                assert_eq!(c.xuong, 7);
                lech_max = lech_max.max(lech(c.tam, nhan_tay(&m, p)));
                assert!((c.r - r * s).abs() <= 1e-6 * r * s.max(1.0), "r {} ≠ {}", c.r, r * s);
            }
            _ => panic!("đổi loại hình"),
        }
        match hinh_ra_the_gioi(&HinhVaCham::VienNang(VienNang { xuong: 3, a: p, b, r }), &m) {
            HinhVaCham::VienNang(v) => {
                assert_eq!(v.xuong, 3);
                lech_max = lech_max.max(lech(v.a, nhan_tay(&m, p))).max(lech(v.b, nhan_tay(&m, b)));
                assert!((v.r - r * s).abs() <= 1e-6 * r * s.max(1.0));
            }
            _ => panic!("đổi loại hình"),
        }
    }
    assert!(lech_max < 1e-6, "lệch max {lech_max:e}");
    assert!(lech_r < 1e-5, "tỉ lệ lệch {lech_r:e}");
    println!("TOC-1.3: lệch điểm max = {lech_max:e} m; lệch tỉ lệ max = {lech_r:e}");
}

#[test]
fn ti_le_lay_truc_lon_nhat() {
    assert_eq!(ti_le_xuong(&Mat4::IDENTITY), 1.0);
    let m = Mat4::from_rotation_z(0.7) * Mat4::from_scale(Vec3::new(1.0, 3.0, 0.5));
    assert!((ti_le_xuong(&m) - 3.0).abs() < 1e-6);
}

#[test]
fn bo_ra_the_gioi_giu_nhom_va_xuong() {
    let bo = bo_va_cham_gia();
    let mt = [Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0)) * Mat4::from_scale(Vec3::splat(2.0))];
    let vc = ra_the_gioi(&bo, &mt);
    assert_eq!(vc.nhom, vec![vec![0u32], vec![1u32]]);
    assert_eq!(vc.hinh.len(), 2);
    for (h, g) in vc.hinh.iter().zip(&bo.hinh) {
        assert_eq!(*h, hinh_ra_the_gioi(g, &mt[0]));
    }
    assert_eq!(vc.hinh[0], HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::new(0.0, 1.2, 0.0), r: 0.16 }));
    // Tái dùng bộ nhớ: gọi lại vào cùng `ra` không cấp phát lại vùng hình.
    let mut ra = vc.clone();
    let con_tro = ra.hinh.as_ptr();
    ra_the_gioi_vao(&bo, &mt, &mut ra);
    assert_eq!(ra, vc);
    assert_eq!(ra.hinh.as_ptr(), con_tro);
}

#[test]
fn day_ra_nhom_rong_khong_va_cham() {
    let vc = ra_the_gioi(&bo_va_cham_gia(), &[Mat4::IDENTITY]);
    let p = Vec3::new(0.0, 0.1, 0.0); // ở trong cả cầu lẫn viên nang
    assert_eq!(day_ra(p, 0.01, &vc, &[]), p);
    assert_eq!(day_ra(p, 0.01, &vc, &[99]), p, "nhóm ngoài phạm vi bị bỏ qua");
}

/// Ca đơn giản: viên nang NẰM TRONG cầu đồng tâm, đẩy viên nang trước rồi cầu → ngoài cả hai.
/// Hai hình giao nhau một phần cần lặp nhiều lượt — xem `day_ra_giao_nhau_lap_va_ca_bat_kha`, tests/day_ra.rs.
#[test]
fn day_ra_hinh_long_nhau_ra_ngoai_tat_ca() {
    let tam = Vec3::new(0.0, 1.0, 0.0);
    let bo = BoVaCham {
        hinh: vec![
            HinhVaCham::VienNang(VienNang { xuong: 0, a: tam - Vec3::X * 0.05, b: tam + Vec3::X * 0.05, r: 0.05 }),
            HinhVaCham::Cau(Cau { xuong: 0, tam, r: 0.2 }),
        ],
        nhom: vec![("vn".into(), vec![0]), ("cau".into(), vec![1])],
    };
    let vc = ra_the_gioi(&bo, &[Mat4::IDENTITY]);
    let mut rng = XorShift::moi(SEED ^ 0x9A);
    let mut kc_min = f32::MAX;
    for _ in 0..20_000 {
        let p = tam + rng.vec3(Vec3::splat(-0.3), Vec3::splat(0.3));
        let q = day_ra(p, 0.02, &vc, &[0, 1]);
        for h in &vc.hinh {
            let k = kc_hinh(q, h).0 - 0.02;
            assert!(k >= -1e-6, "{p:?} → {q:?} còn trong {h:?}");
            kc_min = kc_min.min(k);
        }
    }
    println!("TOC-1.3 day_ra lồng nhau: min(kc − r_hat) = {kc_min:e}");
}

#[test]
fn day_ra_giao_nhau_lap_va_ca_bat_kha() {
    let bo = BoVaCham {
        hinh: vec![
            HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::ZERO, r: 0.1 }),
            HinhVaCham::Cau(Cau { xuong: 0, tam: Vec3::new(0.15, 0.0, 0.0), r: 0.1 }),
        ],
        nhom: vec![("g".into(), vec![0, 1])],
    };
    let vc = ra_the_gioi(&bo, &[Mat4::IDENTITY]);
    // Điểm ĐÚNG trên trục nối tâm: A đẩy sang +X rơi vào B, B đẩy về −X lại rơi vào A — lặp mấy lượt cũng
    // không thoát (ca bất khả của đẩy tuần tự) → `day_ra_dem` phải báo còn trong.
    let (q, luot, con) = day_ra_dem(Vec3::new(0.07, 0.0, 0.0), 0.0, &vc, &[0]);
    assert!(kc_hinh(q, &vc.hinh[0]).0 < 0.0 && con && luot == SO_LUOT_DAY_TOI_DA, "{q:?}");
    // Lệch trục 1 mm: lặp nhiều lượt thì thoát cả hai.
    let (q, luot, con) = day_ra_dem(Vec3::new(0.07, 1e-3, 0.0), 0.0, &vc, &[0]);
    assert!(!con && luot > 1 && vc.hinh.iter().all(|h| kc_hinh(q, h).0 >= -1e-6), "{q:?} {luot}");
}

#[test]
fn day_ra_lap_lai_tung_bit() {
    let mut rng = XorShift::moi(SEED ^ 0xBC);
    let (m, _) = ma_tran_ngau(&mut rng);
    let vc = ra_the_gioi(&bo_va_cham_gia(), &[m]);
    let chay = || {
        let mut rng = XorShift::moi(SEED ^ 0xDE);
        let mut v = Vec::with_capacity(30_000);
        for _ in 0..10_000 {
            let p = m.transform_point3(rng.vec3(Vec3::new(-0.2, -0.1, -0.2), Vec3::new(0.2, 0.4, 0.2)));
            let q = day_ra(p, 0.015, &vc, &[0, 1]);
            v.extend_from_slice(&[q.x, q.y, q.z]);
        }
        bam_f32(&v)
    };
    assert_eq!(chay(), chay());
    assert_eq!(vc.kc(Vec3::splat(9.0)), {
        let (a, b) = (kc_hinh(Vec3::splat(9.0), &vc.hinh[0]), kc_hinh(Vec3::splat(9.0), &vc.hinh[1]));
        if b.0 < a.0 { b } else { a }
    });
}

#[test]
fn xuong_ngoai_mt_duoc_dem() {
    let bo = bo_va_cham_gia(); // cả hai hình trỏ xương 0
    let mut ra = VaChamTheGioi::default();
    assert_eq!(ra_the_gioi_vao_dem(&bo, &[Mat4::IDENTITY], &mut ra), 0);
    assert!(ra_the_gioi_kiem(&bo, &[Mat4::IDENTITY]).is_ok());
    // mt rỗng: cả 2 hình ngoài phạm vi → đếm 2, Err(2); kết quả hình vẫn như hàm cũ (ma trận đơn vị).
    assert_eq!(ra_the_gioi_vao_dem(&bo, &[], &mut ra), 2);
    assert_eq!(ra, ra_the_gioi(&bo, &[]));
    assert_eq!(ra_the_gioi_kiem(&bo, &[]), Err(2));
}
