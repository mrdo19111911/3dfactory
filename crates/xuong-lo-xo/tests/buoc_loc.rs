//! Pha rộng `buoc_loc` (TOC-2.7/3.6): cùng kết quả với `buoc` (ca ngẫu nhiên seed cố định), số hình mỗi khớp
//! giảm, và tốc độ với số collider của thân thật (~84 hình) — `#[ignore]`, chạy bản release:
//! `cargo test --release -p xuong-lo-xo --test buoc_loc -- --ignored --nocapture`.

use std::time::Instant;
use xuong_kieu::kieu::{the_gioi, Cau, HinhVaCham, LopXuong, VienNang, Xuong};
use xuong_lo_xo::buoc::{buoc, khoi_tao};
use xuong_lo_xo::buoc_loc::buoc_loc;
use xuong_lo_xo::gia::*;
use xuong_lo_xo::kieu::*;
use xuong_va_cham::gia::XorShift;

fn xuong(ten: String, cha: Option<usize>, dau: Vec3, huong: Vec3, dai: f32) -> Xuong {
    let nghi = Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, huong.normalize()), dau);
    Xuong { ten, cha, nghi, dai, lop: LopXuong::Mem }
}

/// Đầu + `so_chuoi` chuỗi × `so_khop` đốt `dai` quanh đầu (chân tóc cách tâm 0,14 m, ngoài collider đầu) + `so_hinh` collider:
/// 3 hình đầu–cổ, phần còn lại rải ngẫu nhiên trong hộp thân (y 0,5…1,3) — đa số ngoài tầm với của tóc ngắn.
fn canh(ng: &mut XorShift, so_chuoi: usize, so_khop: usize, dai: f32, so_hinh: usize) -> (BoKhung, Vec<ChuoiLoXo>, VaChamTheGioi) {
    let tam = Vec3::new(0.0, 1.6, 0.0);
    let mut x = vec![xuong("dau".into(), None, tam, Vec3::Y, 0.1)];
    let mut chuoi = Vec::new();
    for c in 0..so_chuoi {
        let az = std::f32::consts::TAU * c as f32 / so_chuoi as f32 + ng.khoang(-0.1, 0.1);
        let ra = Vec3::new(az.cos() * 0.8, ng.khoang(0.0, 0.7), az.sin() * 0.8).normalize();
        let huong = (ra + Vec3::new(0.0, -1.2, 0.0)).normalize();
        let mut khop = Vec::new();
        for k in 0..so_khop {
            let cha = if k == 0 { 0 } else { x.len() - 1 };
            khop.push(KhopLoXo { luc_trong: 1.0, cung: 0.5, r_cham: 0.005, ..khop_mac_dinh(x.len()) });
            x.push(xuong(format!("toc_{c}_{k}"), Some(cha), tam + ra * 0.14 + huong * (dai * k as f32), huong, dai));
        }
        chuoi.push(ChuoiLoXo { khop, nhom_va_cham: vec![0, 1], tam: None });
    }
    let mut hinh = vec![
        HinhVaCham::Cau(Cau { xuong: 0, tam, r: 0.09 }),
        HinhVaCham::Cau(Cau { xuong: 0, tam: tam + Vec3::new(0.0, 0.0, 0.04), r: 0.085 }),
        HinhVaCham::VienNang(VienNang { xuong: 0, a: Vec3::new(0.0, 1.42, 0.0), b: Vec3::new(0.0, 1.52, 0.0), r: 0.05 }),
    ];
    while hinh.len() < so_hinh {
        let a = ng.vec3(Vec3::new(-0.3, 0.5, -0.15), Vec3::new(0.3, 1.3, 0.15));
        let b = a + ng.vec3(Vec3::splat(-0.08), Vec3::splat(0.08));
        hinh.push(HinhVaCham::VienNang(VienNang { xuong: 0, a, b, r: ng.khoang(0.03, 0.08) }));
    }
    let n = hinh.len() as u32;
    let vc = VaChamTheGioi { nhom: vec![(0..3).collect(), (3..n).collect()], hinh };
    (BoKhung::moi(x, Vec::new()).expect("khung"), chuoi, vc)
}

/// Chạy `so` bước gốc rung; `loc` = Some → `buoc_loc`. Trả (vị trí đuôi cuối, ms/khung, đếm).
fn chay(k: &BoKhung, c: &[ChuoiLoXo], vc: &VaChamTheGioi, so: usize, loc: Option<&mut LocVaCham>) -> (Vec<DVec3>, f64, DemBuoc) {
    let (nghi, mut tt) = (nghi_cuc_bo_gia(k), tu_the_nghi_gia(k));
    let mut mt = the_gioi_gia(k, &tt);
    let mut st = khoi_tao(c, k, &mt);
    let (mut t, mut dem) = (0.0f64, DemBuoc::default());
    let mut loc = loc;
    for b in 0..so {
        dat_goc(&mut tt, &nghi, goc_rung(b as f32 * DT_CHUAN, 0.05, 2.0));
        the_gioi(k, &tt, &mut mt);
        let t0 = Instant::now();
        let d = match loc.as_deref_mut() {
            Some(l) => buoc_loc(c, &mut st, k, &mut tt, &mut mt, vc, l, DT_CHUAN),
            None => buoc(c, &mut st, k, &mut tt, &mut mt, vc, DT_CHUAN),
        };
        t += t0.elapsed().as_secs_f64();
        dem.cong(&d);
    }
    (st.iter().flat_map(|s| s.hien.iter().copied()).collect(), t * 1e3 / so as f64, dem)
}

#[test]
fn trung_buoc_va_giam_hinh() {
    let mut ng = XorShift::moi(0x70C2_7);
    for lan in 0..4 {
        let (k, c, vc) = canh(&mut ng, 12, 6, 0.03, 40 + 20 * lan);
        let (a, _, da) = chay(&k, &c, &vc, 300, None);
        let mut loc = LocVaCham::default();
        let (b, _, db) = chay(&k, &c, &vc, 300, Some(&mut loc));
        let lech = a.iter().zip(&b).map(|(p, q)| p.distance(*q)).fold(0.0f64, f64::max);
        let khac_bit = a.iter().zip(&b).filter(|(p, q)| p != q).count();
        let (thu, goc) = (loc.so_hinh_thu as f64 / loc.so_khop as f64, loc.so_hinh_goc as f64 / loc.so_khop as f64);
        println!("lần {lan}: lệch max {lech:e} m, {khac_bit}/{} đuôi khác bit; hình/khớp {thu:.1} / {goc:.1}", a.len());
        assert!(lech < 1e-9, "lần {lan}: {lech}");
        assert_eq!((da.bat_kha, da.khop), (db.bat_kha, db.khop));
        assert!(thu < 0.5 * goc, "pha rộng phải bỏ phần lớn hình xa");
        // Lặp lại từng bit.
        let (b2, _, _) = chay(&k, &c, &vc, 300, Some(&mut LocVaCham::default()));
        assert_eq!(b, b2);
    }
}

#[test]
fn dt_sai_khong_buoc() {
    let mut ng = XorShift::moi(1);
    let (k, c, vc) = canh(&mut ng, 2, 3, 0.03, 5);
    let (mut tt, mut loc) = (tu_the_nghi_gia(&k), LocVaCham::default());
    let mut mt = the_gioi_gia(&k, &tt);
    let mut st = khoi_tao(&c, &k, &mt);
    let st0 = st.clone();
    for dt in [0.0, -1.0, f32::NAN] {
        assert!(buoc_loc(&c, &mut st, &k, &mut tt, &mut mt, &vc, &mut loc, dt).dt_sai);
    }
    assert_eq!(st, st0);
}

#[test]
#[ignore = "đo tốc độ: chạy bản release"]
fn toc_do_40x8_voi_84_hinh() {
    let mut ng = XorShift::moi(0x70C2_8);
    let (k, c, vc) = canh(&mut ng, 40, 8, 0.03, 84);
    let (p_vet, ms_vet, _) = chay(&k, &c, &vc, 3000, None);
    // cũ: một lượt → mới: min 5 lượt (người dùng quyết 2026-12-12); ngưỡng giữ nguyên.
    let mut loc = LocVaCham::default();
    let (p_loc, ms_loc0, dem) = chay(&k, &c, &vc, 3000, Some(&mut loc));
    // Băm FNV-1a các bit f64 (để đối chiếu từng bit trước/sau khi tối ưu).
    let bam = |ds: &[DVec3]| ds.iter().flat_map(|p| [p.x, p.y, p.z]).fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ x.to_bits()).wrapping_mul(0x100_0000_01b3));
    println!("băm bit đuôi cuối: vét cạn {:016x}, pha rộng {:016x}", bam(&p_vet), bam(&p_loc));
    let mut luot = vec![ms_loc0];
    for _ in 1..5 {
        luot.push(chay(&k, &c, &vc, 3000, Some(&mut LocVaCham::default())).1);
    }
    println!("5 lượt pha rộng (ms/khung): {luot:.4?}");
    let ms_loc = luot.iter().copied().fold(f64::INFINITY, f64::min);
    let thu = loc.so_hinh_thu as f64 / loc.so_khop as f64;
    println!("40×8, 84 hình: vét cạn {ms_vet:.4} ms/khung; pha rộng {ms_loc:.4} ms/khung ({thu:.1} hình/khớp); đếm {dem:?}");
    if !cfg!(debug_assertions) {
        assert!(ms_loc < 0.2, "{ms_loc} ms/khung");
    }
}
