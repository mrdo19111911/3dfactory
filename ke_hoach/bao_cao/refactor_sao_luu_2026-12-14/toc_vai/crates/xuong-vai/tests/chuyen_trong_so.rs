//! VAI-2.4: chuyển trọng số thân → áo, đo trên thân trụ giả (trọng số giải tích theo chiều cao).

use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, Da, Mat4, Vec3};
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::chuyen_trong_so::{chuyen_trong_so, thu_chuyen_trong_so, SO_XUONG_TOI_DA};
use xuong_vai::gia;
use xuong_vai::kieu::{Manh, ThanMac};

/// Trọng số giải tích của thân trụ giả theo y (như `xuong_va_cham::gia::than_tru_gia`).
const TAM_XUONG: [f32; 3] = [1.05, 1.325, 1.575];
fn w_giai(y: f32) -> [f32; 3] {
    if y <= TAM_XUONG[0] {
        return [1.0, 0.0, 0.0];
    }
    if y >= TAM_XUONG[2] {
        return [0.0, 0.0, 1.0];
    }
    let k = if y < TAM_XUONG[1] { 0 } else { 1 };
    let t = (y - TAM_XUONG[k]) / (TAM_XUONG[k + 1] - TAM_XUONG[k]);
    let mut w = [0.0; 3];
    w[k] = 1.0 - t;
    w[k + 1] = t;
    w
}

/// Da theo y cho lưới bất kỳ (3 xương, như thân giả).
fn da_theo_y(dinh: &[Vec3]) -> Da {
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for p in dinh {
        let mut h: Vec<(u32, f32)> = w_giai(p.y).iter().enumerate().filter(|e| *e.1 > 0.0).map(|(i, &w)| (i as u32, w)).collect();
        h.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (x, w) in h {
            da.xuong.push(x);
            da.trong_so.push(w);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

fn kiem_hang(da: &Da, n: usize) {
    da.kiem(n, 3).unwrap();
    for i in 0..n {
        let (x, w) = da.hang(i);
        assert!(!x.is_empty() && x.len() <= SO_XUONG_TOI_DA, "đỉnh {i}: {} xương", x.len());
        assert!(w.windows(2).all(|c| c[0] >= c[1]), "đỉnh {i} chưa giảm dần");
        let tong: f64 = w.iter().map(|&v| v as f64).sum();
        assert!((tong - 1.0).abs() <= 1e-5, "đỉnh {i}: tổng {tong}");
    }
}

/// Nghiệm của thân RỜI RẠC: trọng số giải tích tại hai vòng thân kẹp y (64 vòng, y 0.9→1.7), nội suy tuyến tính.
fn w_vong_than(y: f32) -> [f32; 3] {
    let s = (y - gia::Y_DAY) * 63.0 / (gia::Y_DINH - gia::Y_DAY);
    let i0 = (s.floor() as i32).clamp(0, 62);
    let (ya, yb) = [i0, i0 + 1].map(|i| gia::Y_DAY + (gia::Y_DINH - gia::Y_DAY) * i as f32 / 63.0).into();
    let t = (y - ya) / (yb - ya);
    let (a, b) = (w_giai(ya), w_giai(yb));
    [0, 1, 2].map(|k| a[k] * (1.0 - t) + b[k] * t)
}

#[test]
fn ao_tru_khop_trong_so_giai_tich() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let kq = thu_chuyen_trong_so(&ao, &t.mac()).unwrap();
    kiem_hang(&kq.da, ao.dinh.len());
    assert_eq!((kq.so_khop_tot as usize, kq.so_laplace), (ao.dinh.len(), 0));
    let (mut roi, mut xa, mut gan) = (0.0f32, 0.0f32, 0.0f32);
    for (i, p) in ao.dinh.iter().enumerate() {
        let mut w = [0.0f32; 3];
        let (xs, ws) = kq.da.hang(i);
        xs.iter().zip(ws).for_each(|(&x, &v)| w[x as usize] = v);
        let lech = |r: [f32; 3]| (0..3).map(|k| (w[k] - r[k]).abs()).fold(0.0, f32::max);
        roi = roi.max(lech(w_vong_than(p.y)));
        let e = lech(w_giai(p.y));
        let sat_gay = TAM_XUONG.iter().any(|&g| (p.y - g).abs() < 0.013);
        if sat_gay { gan = gan.max(e) } else { xa = xa.max(e) }
    }
    println!("lệch trọng số: so nghiệm thân rời rạc {roi:.2e}; so hàm liên tục xa điểm gãy {xa:.2e}, sát điểm gãy {gan:.2e}");
    assert!(roi < 1e-5 && xa < 1e-5 && gan < 0.03);
}

/// % đỉnh áo (đã gắn da `da_ao`) cách thân (da `da_than`) 5 ± 1.5 mm sau LBS với ma trận `mt`.
fn ti_le_giu(t: &gia::ThanGia, da_than: &Da, ao: &Manh, da_ao: &Da, mt: &[Mat4]) -> (f32, f32) {
    let (mut than_moi, mut ao_moi) = (Vec::new(), Vec::new());
    lbs_dinh(&t.dinh, da_than, mt, &mut than_moi);
    lbs_dinh(&ao.dinh, da_ao, mt, &mut ao_moi);
    let kc = KcLuoi::moi(&than_moi, &t.tam);
    let d: Vec<f32> = ao_moi.iter().map(|&p| (p - kc.diem_gan(p).0).length() * 1000.0).collect();
    let dat = d.iter().filter(|&&x| (3.5..=6.5).contains(&x)).count();
    (dat as f32 / d.len() as f32, d.iter().copied().fold(f32::MAX, f32::min))
}

fn quay_quanh(y: f32, goc: f32) -> Mat4 {
    let truc = Vec3::new(0.0, y, 0.0);
    Mat4::from_translation(truc) * Mat4::from_rotation_x(goc) * Mat4::from_translation(-truc)
}

#[test]
fn than_cong_90_do_giu_khoang_ho() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    // (a) Thân giả gốc: cong 90° tại MỘT khớp (y 1.2), da 2 xương trộn tuyến tính.
    let da = chuyen_trong_so(&ao, &t.mac());
    let m = quay_quanh(1.2, std::f32::consts::FRAC_PI_2);
    let mt = [Mat4::IDENTITY, m, m];
    let (a, a_min) = ti_le_giu(&t, &t.da, &ao, &da, &mt);
    let (ly_tuong, _) = ti_le_giu(&t, &t.da, &ao, &da_theo_y(&ao.dinh), &mt);
    println!("(a) 1 khớp 90°: {:.1}% đỉnh 5±1.5 mm (min {a_min:.2} mm); trọng số giải tích lý tưởng: {:.1}%", a * 100.0, ly_tuong * 100.0);
    assert!(a >= ly_tuong - 0.005, "chuyển trọng số kém hơn lý tưởng");
    // (b) Cùng 90° chia cho chuỗi 6 xương (tâm 1.075 + 0.05j, 5 khớp × 18°) — da thân kiểu cột sống thật.
    let tam_x: Vec<f32> = (0..6).map(|j| 1.075 + 0.05 * j as f32).collect();
    let mut da6 = Da { con_tro: vec![0], ..Default::default() };
    for p in &t.dinh {
        let j = tam_x.iter().filter(|&&c| p.y > c).count();
        let mut h = if j == 0 { vec![(0u32, 1.0f32)] } else if j == 6 { vec![(5, 1.0)] } else {
            let s = (p.y - tam_x[j - 1]) / 0.05;
            vec![(j as u32 - 1, 1.0 - s), (j as u32, s)]
        };
        h.retain(|e| e.1 > 0.0);
        h.sort_by(|a, b| b.1.total_cmp(&a.1));
        h.iter().for_each(|&(x, w)| { da6.xuong.push(x); da6.trong_so.push(w) });
        da6.con_tro.push(da6.xuong.len() as u32);
    }
    let mut mt6 = vec![Mat4::IDENTITY];
    for j in 1..6 {
        let khop = 0.5 * (tam_x[j - 1] + tam_x[j]);
        mt6.push(mt6[j - 1] * quay_quanh(khop, std::f32::consts::FRAC_PI_2 / 5.0));
    }
    let than6 = ThanMac { dinh: &t.dinh, tam: &t.tam, khung: &t.khung, da: &da6, moc: &t.moc };
    let da_ao6 = chuyen_trong_so(&ao, &than6);
    let (b, b_min) = ti_le_giu(&t, &da6, &ao, &da_ao6, &mt6);
    println!("(b) chuỗi 6 xương 90°: {:.1}% đỉnh 5±1.5 mm (min {b_min:.2} mm)", b * 100.0);
    assert!(b >= 0.95);
}

/// Chữ tiêu chí VAI-2.4 (ca chuẩn): thân trụ 3 xương gốc (`t.da`), tổng cong 90° chia cho 2 khớp 45° + 45°
/// (khớp ở giữa hai tâm xương kề: y 1.1875 và 1.45) → ≥ 95 % đỉnh áo cách thân 5 ± 1.5 mm.
#[test]
fn than_3_xuong_cong_45_45_giu_khoang_ho() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let da = chuyen_trong_so(&ao, &t.mac());
    let k = std::f32::consts::FRAC_PI_4;
    let khop = [0.5 * (TAM_XUONG[0] + TAM_XUONG[1]), 0.5 * (TAM_XUONG[1] + TAM_XUONG[2])];
    let m1 = quay_quanh(khop[0], k);
    let mt = [Mat4::IDENTITY, m1, m1 * quay_quanh(khop[1], k)];
    let (r, r_min) = ti_le_giu(&t, &t.da, &ao, &da, &mt);
    println!("3 xương 45°+45°: {:.1}% đỉnh 5±1.5 mm (min {r_min:.2} mm)", r * 100.0);
    assert!(r >= 0.95, "chỉ {:.1}% đỉnh giữ khoảng hở", r * 100.0);
}

/// Chữ tiêu chí VAI-2.4: một khớp 90° → tỉ lệ đỉnh giữ 5 ± 1.5 mm không kém trọng số giải tích lý tưởng
/// quá 3 điểm phần trăm.
#[test]
fn mot_khop_90_do_khong_kem_ly_tuong_qua_3_diem() {
    let (t, ao) = (gia::than_tru(), gia::ao_tru());
    let da = chuyen_trong_so(&ao, &t.mac());
    let m = quay_quanh(1.2, std::f32::consts::FRAC_PI_2);
    let mt = [Mat4::IDENTITY, m, m];
    let (a, _) = ti_le_giu(&t, &t.da, &ao, &da, &mt);
    let (ly_tuong, _) = ti_le_giu(&t, &t.da, &ao, &da_theo_y(&ao.dinh), &mt);
    println!("1 khớp 90°: {:.1}% so với lý tưởng {:.1}%", a * 100.0, ly_tuong * 100.0);
    assert!(a >= ly_tuong - 0.03, "kém lý tưởng {:.1} điểm %", (ly_tuong - a) * 100.0);
}

#[test]
fn vay_non_xa_than_noi_suy_laplace() {
    let (t, vay) = (gia::than_tru(), gia::vay_non());
    let kq = thu_chuyen_trong_so(&vay, &t.mac()).unwrap();
    kiem_hang(&kq.da, vay.dinh.len());
    assert!(kq.so_laplace > 0 && kq.so_khop_tot > 0);
    // Gấu váy (vòng 0, y = 0.6) xa thân: mọi thân gần đó nghe Hips → trọng số Hips ≈ 1.
    for i in 0..32 {
        assert_eq!(kq.da.hang(i).0[0], 0);
        assert!(kq.da.hang(i).1[0] > 0.999);
    }
    println!("váy nón: {} khớp tốt, {} nội suy Laplacian", kq.so_khop_tot, kq.so_laplace);
}

#[test]
fn lap_lai_tung_bit() {
    let (t, vay) = (gia::than_tru(), gia::vay_non());
    let a = chuyen_trong_so(&vay, &t.mac());
    let b = chuyen_trong_so(&vay, &t.mac());
    assert_eq!(bam_f32(&a.trong_so), bam_f32(&b.trong_so));
    assert_eq!((a.xuong, a.con_tro), (b.xuong, b.con_tro));
}

#[test]
fn dau_vao_hong_tra_loi() {
    let t = gia::than_tru();
    let mut ao = gia::ao_tru();
    ao.dinh[5].x = f32::NAN;
    assert!(thu_chuyen_trong_so(&ao, &t.mac()).is_err());
    let ao = gia::ao_tru();
    let dinh_suy = vec![Vec3::ZERO; t.dinh.len()];
    let than = ThanMac { dinh: &dinh_suy, tam: &t.tam, khung: &t.khung, da: &t.da, moc: &t.moc };
    assert!(thu_chuyen_trong_so(&ao, &than).is_err());
    let da_thieu = Da { con_tro: vec![0], ..Default::default() };
    let than = ThanMac { dinh: &t.dinh, tam: &t.tam, khung: &t.khung, da: &da_thieu, moc: &t.moc };
    assert!(thu_chuyen_trong_so(&ao, &than).is_err());
}

/// Đo tốc độ bản release: `cargo test -p xuong-vai --release --test chuyen_trong_so -- --ignored --nocapture`.
#[test]
#[ignore]
fn toc_do_release() {
    let (dinh, tam) = xuong_va_cham::gia::luoi_than_kin_gia();
    let da = da_theo_y(&dinh);
    let t = gia::than_tru();
    let than = ThanMac { dinh: &dinh, tam: &tam, khung: &t.khung, da: &da, moc: &t.moc };
    for (vong, tang) in [(250usize, 200usize), (100, 200)] {
        let (d, tg) = gia::ong(0.145, 0.145, 0.95, 1.45, vong, tang);
        let ao = Manh { dinh: d, tam: tg, ..Default::default() };
        let t0 = Instant::now();
        let kq = thu_chuyen_trong_so(&ao, &than).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        println!("chuyển trọng số {} đỉnh áo × {} tam giác thân: {ms:.1} ms (laplace {})", ao.dinh.len(), tam.len(), kq.so_laplace);
    }
}
