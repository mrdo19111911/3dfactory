//! XUAT-5.4 — rút khoá: sai số sau rút trên MỌI khung gốc ≤ ngưỡng (kiểm độc lập ở f64), q ≡ −q, hoạt ảnh giả.

use std::time::Instant;
use xuong_kieu::kieu::{Quat, Vec3};
use xuong_xuat_web::gia::{hoat_anh_gia, SO_KHUNG};
use xuong_xuat_web::kieu::{LoiXuat, TuyChonWeb};
use xuong_xuat_web::rut_khoa::{rut_hoat_anh, rut_hop::hop_truc, rut_quat, rut_vec3, rut_vo_huong};

/// Sinh số giả ngẫu nhiên cố định (LCG) trong [-1, 1].
struct Ngau(u64);
impl Ngau {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / (1u64 << 23) as f32) - 1.0
    }
}

fn truc(n: usize) -> Vec<f32> {
    (0..n).map(|f| f as f32 / 30.0).collect()
}

fn duong_xoay(n: usize, nhieu: f32) -> Vec<Quat> {
    let mut r = Ngau(7);
    let mut ra: Vec<Quat> = (0..n)
        .map(|f| {
            let t = f as f32 / 30.0;
            Quat::from_euler(
                glam::EulerRot::XYZ,
                0.6 * (t * 0.8).sin() + nhieu * r.f(),
                0.4 * (t * 0.5).cos() + nhieu * r.f(),
                0.3 * (t * 0.3).sin() + nhieu * r.f(),
            )
        })
        .collect();
    for i in 1..n {
        if ra[i].dot(ra[i - 1]) < 0.0 {
            ra[i] = -ra[i];
        }
    }
    ra
}

fn duong_vi_tri(n: usize, nhieu: f32) -> Vec<Vec3> {
    let mut r = Ngau(11);
    (0..n)
        .map(|f| {
            let t = f as f32 / 30.0;
            Vec3::new(0.05 * (t * 0.5).sin(), 0.02 * (t * 0.3).cos(), 0.01 * t.sin()) + Vec3::new(r.f(), r.f(), r.f()) * nhieu
        })
        .collect()
}

/// Slerp f64 tự viết (độc lập với glam): đi đường ngắn nhất.
fn slerp(a: [f64; 4], b: [f64; 4], u: f64) -> [f64; 4] {
    let mut d: f64 = (0..4).map(|i| a[i] * b[i]).sum();
    let dau = if d < 0.0 { -1.0 } else { 1.0 };
    d = d.abs().min(1.0);
    let th = d.acos();
    let (ka, kb) = if th.sin() < 1e-12 { (1.0 - u, u) } else { (((1.0 - u) * th).sin() / th.sin(), (u * th).sin() / th.sin()) };
    let mut r = [0.0; 4];
    for i in 0..4 {
        r[i] = ka * a[i] + kb * dau * b[i];
    }
    let n = r.iter().map(|x| x * x).sum::<f64>().sqrt();
    r.map(|x| x / n)
}

fn q64(q: Quat) -> [f64; 4] {
    let v = [q.x as f64, q.y as f64, q.z as f64, q.w as f64];
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    v.map(|x| x / n) // chuẩn hoá f64: quaternion f32 lệch chuẩn ~6e-8 làm acos sai cỡ 10 % ở góc 0,1°
}

fn goc_do(a: [f64; 4], b: [f64; 4]) -> f64 {
    let d: f64 = (0..4).map(|i| a[i] * b[i]).sum();
    2.0 * d.abs().min(1.0).acos().to_degrees()
}

/// Sai số lớn nhất (độ) trên mọi khung gốc khi dựng lại từ các khoá giữ.
fn lech_quat(tg: &[f32], q: &[Quat], giu: &[usize]) -> f64 {
    let mut lon = 0.0f64;
    for c in giu.windows(2) {
        for k in c[0]..=c[1] {
            let u = (tg[k] as f64 - tg[c[0]] as f64) / (tg[c[1]] as f64 - tg[c[0]] as f64);
            lon = lon.max(goc_do(slerp(q64(q[c[0]]), q64(q[c[1]]), u), q64(q[k])));
        }
    }
    lon
}

fn lech_vec3(tg: &[f32], v: &[Vec3], giu: &[usize]) -> f64 {
    let mut lon = 0.0f64;
    for c in giu.windows(2) {
        for k in c[0]..=c[1] {
            let u = (tg[k] as f64 - tg[c[0]] as f64) / (tg[c[1]] as f64 - tg[c[0]] as f64);
            let p = v[c[0]].as_dvec3().lerp(v[c[1]].as_dvec3(), u);
            lon = lon.max(p.distance(v[k].as_dvec3()));
        }
    }
    lon
}

#[test]
fn quat_sai_so_moi_khung() {
    let n = 20000;
    let (tg, q) = (truc(n), duong_xoay(n, 0.0005));
    let t0 = Instant::now();
    let giu = rut_quat(&tg, &q, 0.1).unwrap();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let lech = lech_quat(&tg, &q, &giu);
    println!("DO rut_quat_ti_le_con_lai={:.4} (n={n}, giu={})", giu.len() as f64 / n as f64, giu.len());
    println!("DO rut_quat_lech_max_do={lech:.5}");
    println!("DO rut_quat_ms={ms:.2}");
    assert!(lech <= 0.1 + 1e-4, "lệch {lech}° > 0,1°");
    assert_eq!((giu[0], *giu.last().unwrap()), (0, n - 1));
    assert!(giu.windows(2).all(|c| c[0] < c[1]));
    assert!(giu.len() < n / 2, "chưa rút đáng kể");
}

#[test]
fn vec3_sai_so_moi_khung() {
    let n = 20000;
    let (tg, v) = (truc(n), duong_vi_tri(n, 0.000004));
    let t0 = Instant::now();
    let giu = rut_vec3(&tg, &v, 1e-4).unwrap();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let lech = lech_vec3(&tg, &v, &giu);
    println!("DO rut_vec3_ti_le_con_lai={:.4} (giu={})", giu.len() as f64 / n as f64, giu.len());
    println!("DO rut_vec3_lech_max_mm={:.5}", lech * 1000.0);
    println!("DO rut_vec3_ms={ms:.2}");
    assert!(lech <= 1e-4 + 1e-9, "lệch {} mm > 0,1 mm", lech * 1000.0);
    assert!(giu.len() < n / 2);
}

#[test]
fn quat_dau_doi_khong_anh_huong() {
    let n = 200;
    let (tg, mut q) = (truc(n), vec![Quat::from_rotation_y(0.7); 200]);
    let mut r = Ngau(3);
    q.iter_mut().for_each(|x| {
        if r.f() > 0.0 {
            *x = -*x;
        }
    });
    assert_eq!(rut_quat(&tg, &q, 0.1).unwrap(), vec![0, n - 1], "q ≡ −q phải coi là cùng một xoay");
    // Xoay lật dấu nhưng vẫn lệch thật (đường cong) thì sai số vẫn đúng theo góc.
    let mut q2 = duong_xoay(n, 0.0);
    q2.iter_mut().step_by(3).for_each(|x| *x = -*x);
    let giu = rut_quat(&tg, &q2, 0.1).unwrap();
    println!("DO rut_quat_dau_doi_lech_max_do={:.5}", lech_quat(&tg, &q2, &giu));
    assert!(lech_quat(&tg, &q2, &giu) <= 0.1 + 1e-4);
}

#[test]
fn vo_huong_nhieu_kenh() {
    let n = 5000;
    let tg = truc(n);
    let mut r = Ngau(5);
    let h = 3;
    let w: Vec<f32> = (0..n)
        .flat_map(|f| {
            let t = f as f32 / 30.0;
            [0.5 + 0.5 * (t * 0.9).sin(), (t * 0.3).sin().abs(), 0.2 + 1e-5 * r.f()]
        })
        .collect();
    let giu = rut_vo_huong(&tg, &w, h, 1e-3).unwrap();
    let mut lon = 0.0f64;
    for c in giu.windows(2) {
        for k in c[0]..=c[1] {
            let u = (tg[k] as f64 - tg[c[0]] as f64) / (tg[c[1]] as f64 - tg[c[0]] as f64);
            for j in 0..h {
                let p = (1.0 - u) * w[c[0] * h + j] as f64 + u * w[c[1] * h + j] as f64;
                lon = lon.max((p - w[k * h + j] as f64).abs());
            }
        }
    }
    println!("DO rut_vo_huong_ti_le={:.4} lech_max={lon:.6}", giu.len() as f64 / n as f64);
    assert!(lon <= 1e-3 + 1e-9);
    assert!(giu.len() < n / 2);
}

#[test]
fn bien_va_loi() {
    let tg = truc(4);
    let q = vec![Quat::IDENTITY; 4];
    assert!(matches!(rut_quat(&tg, &q[..3], 0.1), Err(LoiXuat::DauVaoSai(_))));
    assert!(rut_vec3(&[0.0, 0.0, 1.0], &[Vec3::ZERO; 3], 1e-4).is_err(), "thời gian không tăng ngặt");
    assert!(rut_vec3(&[0.0, f32::NAN, 1.0], &[Vec3::ZERO; 3], 1e-4).is_err());
    assert!(rut_vec3(&tg, &[Vec3::ZERO; 4], f32::NAN).is_err());
    assert!(rut_vec3(&tg, &[Vec3::ZERO; 4], -1.0).is_err());
    assert!(rut_vo_huong(&tg, &[0.0; 7], 2, 1e-3).is_err());
    // 0, 1, 2 khoá: giữ hết.
    assert_eq!(rut_quat(&[], &[], 0.1).unwrap(), Vec::<usize>::new());
    assert_eq!(rut_vec3(&[0.5], &[Vec3::ONE], 1e-4).unwrap(), vec![0]);
    assert_eq!(rut_vec3(&[0.0, 1.0], &[Vec3::ZERO, Vec3::X], 1e-4).unwrap(), vec![0, 1]);
    // Ngưỡng 0 vẫn đúng: mọi khung lệch 0 (so bằng lệch thực đo).
    let v = duong_vi_tri(300, 0.001);
    let giu = rut_vec3(&truc(300), &v, 0.0).unwrap();
    assert!(lech_vec3(&truc(300), &v, &giu) <= 1e-9);
}

/// Giá trị tại thời điểm t của kênh (tg, gt) (lerp/slerp) — để kiểm bản gộp trục chung.
fn lay_vec3(tg: &[f32], v: &[Vec3], t: f32) -> Vec3 {
    let j = tg.partition_point(|&x| x <= t).saturating_sub(1).min(tg.len() - 2);
    let u = (t - tg[j]) / (tg[j + 1] - tg[j]);
    v[j].lerp(v[j + 1], u)
}

fn lay_quat(tg: &[f32], v: &[Quat], t: f32) -> Quat {
    let j = tg.partition_point(|&x| x <= t).saturating_sub(1).min(tg.len() - 2);
    v[j].slerp(v[j + 1], (t - tg[j]) / (tg[j + 1] - tg[j]))
}

#[test]
fn hoat_anh_gia_rut_va_hop_truc() {
    let ha = hoat_anh_gia();
    let tc = TuyChonWeb::default();
    let r = rut_hoat_anh(&ha, &tc).unwrap();
    // 2 kênh xoay (10 khoá), 2 tịnh tiến (10 khoá): cổ đứng yên xoay, đầu đứng yên tịnh tiến → rút còn 2.
    assert_eq!((r.xoay.len(), r.tinh_tien.len(), r.hinh.is_none()), (2, 2, true));
    assert_eq!(r.so_khoa_truoc, 4 * SO_KHUNG as u64);
    println!("DO rut_hoat_anh_gia_ti_le={:.3} ({} -> {})", r.so_khoa_sau as f64 / r.so_khoa_truoc as f64, r.so_khoa_truoc, r.so_khoa_sau);
    assert!(r.so_khoa_sau < r.so_khoa_truoc / 2);
    let g = hop_truc(&ha, &r).unwrap();
    assert!(g.thoi_gian.windows(2).all(|c| c[0] < c[1]));
    assert_eq!(g.thong_ke.so_khung as usize, g.thoi_gian.len());
    let (mut lq, mut lt) = (0.0f64, 0.0f64);
    for (i, &t) in ha.thoi_gian.iter().enumerate() {
        for (c, (_, q)) in g.xoay.iter().enumerate() {
            let (goc, ban) = (&ha.xoay[c].1[i], lay_quat(&g.thoi_gian, q, t));
            lq = lq.max(goc_do(q64(*goc), q64(ban)));
        }
        for (c, (_, v)) in g.tinh_tien.iter().enumerate() {
            lt = lt.max(lay_vec3(&g.thoi_gian, v, t).as_dvec3().distance(ha.tinh_tien[c].1[i].as_dvec3()));
        }
    }
    println!("DO hop_truc_lech_max_do={lq:.5} mm={:.5}", lt * 1000.0);
    assert!(lq <= 0.1 + 1e-3 && lt <= 1e-4 + 1e-7);
}
