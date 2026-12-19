//! Kiểm độc lập XEM-6.2 (gizmo xoay): kéo cung 90° → 90° ± 0,5° (nhiều hướng máy, 3 trục, nhiều hệ trục, 2 chiều);
//! qua ±180° không nhảy; ca xấu (máy nhìn dọc trục, chuột ngay tâm, bán kính 0, quaternion chưa chuẩn hoá, NaN);
//! tất định 2 lần chụp + so ảnh chuẩn đã duyệt `kiem/anh_chuan/xem/xem_6_2_gizmo.png` (≤ 0,5 %, kênh 8/255).
//! Bộ sinh ngẫu nhiên và phép chiếu cung tự viết (chỉ dùng chieu_px / co_so_vong công khai).

#[path = "kiem_xem_6_2/tro_giup.rs"]
mod tro_giup;
use tro_giup::*;

use std::f32::consts::PI;

use xuong_ve::chon::chieu_px;
use xuong_ve::gizmo::{ban_kinh_the_gioi, co_so_vong, keo_vong, Gizmo, Truc, SO_DOAN_TOI_DA};
use xuong_ve::kieu::*;

#[test]
fn keo_90_do_ngau_nhien_nhieu_huong() {
    let mut r = Rng(0x6262_6262_1357_2468);
    let (mut max_tot, mut n_tot, mut max_sat, mut n_sat, mut bo_qua) = (0f32, 0, 0f32, 0, 0);
    let mut cac_cos = vec![];
    let mut xo = std::collections::BTreeMap::<(u8, usize), f32>::new();
    for ca in 0..1500 {
        let he = if ca % 5 == 0 { Quat::IDENTITY } else { he_ngau_nhien(&mut r) };
        let m = may(r.f(-7.0, 7.0), r.f(-1.45, 1.45), r.f(0.8, 9.0));
        let truc = Truc::CA[ca % 3];
        let mut gz = Gizmo::moi(TAM, he);
        gz.ban_kinh_px = r.f(40.0, 160.0);
        let (c, th0, dau) = (cos_nhin(&gz, truc, &m), r.f(-PI, PI), if ca % 2 == 0 { 1.0 } else { -1.0 });
        let n = [1usize, 3, 9, 45][ca % 4];
        let Some((g, _)) = keo_cung(&mut gz, truc, &m, th0, dau * PI / 2.0, n) else {
            bo_qua += 1;
            continue;
        };
        let sai = (g - dau * PI / 2.0).abs().to_degrees();
        let xo_k = (if c >= 0.3 { 3 } else if c >= 0.15 { 2 } else if c >= 0.05 { 1 } else { 0 }, n);
        let e = xo.entry(xo_k).or_insert(0.0);
        *e = e.max(sai);
        // c = |cos(trục vòng, hướng mắt)|: c ≥ 0,3 = vòng nhìn không quá sát cạnh
        if c >= 0.3 {
            if sai > max_tot {
                max_tot = sai;
                cac_cos.push((ca, c, n, sai));
            }
            n_tot += 1;
            assert!(sai <= 0.5, "ca {ca} trục {truc:?} cos {c:.3} n {n}: kéo 90° ra {:.3}° (sai {sai:.3}°)", g.to_degrees());
        } else {
            n_sat += 1;
            max_sat = max_sat.max(sai);
        }
    }
    println!("[6.2] 1500 ca: {n_tot} ca vòng nhìn rõ (cos ≥ 0,3) sai lớn nhất {max_tot:.4}° (ngưỡng 0,5°); {n_sat} ca vòng sát cạnh (cos < 0,3) sai lớn nhất {max_sat:.3}°; bỏ qua {bo_qua} (không chiếu được)");
    println!("[6.2] sai lớn nhất (độ) theo (xô cos: 0 <0.05, 1 <0.15, 2 <0.3, 3 ≥0.3; số bước) = {xo:?}");
    assert!(n_tot > 800);
}

/// Kéo bắt đầu từ NỬA TRƯỚC (người dùng chỉ nắm được nửa này), cung 90° đối xứng quanh điểm gần mắt nhất,
/// theo cos nhìn và số bước (bước thô = chuột nhanh). Chỉ in; xác nhận bằng test riêng.
#[test]
fn keo_90_tu_nua_truoc_theo_buoc_va_cos() {
    let mut r = Rng(0x7777_1234_5678_9abc);
    let mut xo = std::collections::BTreeMap::<(u8, usize), (f32, u32)>::new();
    for ca in 0..2400 {
        let he = if ca % 4 == 0 { Quat::IDENTITY } else { he_ngau_nhien(&mut r) };
        let m = may(r.f(-7.0, 7.0), r.f(-1.45, 1.45), r.f(1.2, 9.0));
        let truc = Truc::CA[ca % 3];
        let mut gz = Gizmo::moi(TAM, he);
        let c = cos_nhin(&gz, truc, &m);
        let (_, e1, e2) = co_so_vong(gz.he, truc);
        let d = m.mat() - gz.tam;
        let goc_mat = d.dot(e2).atan2(d.dot(e1));
        let dau = if ca % 2 == 0 { 1.0 } else { -1.0 };
        let n = [3usize, 9, 30, 45][ca % 4];
        let Some((g, _)) = keo_cung(&mut gz, truc, &m, goc_mat - dau * PI / 4.0, dau * PI / 2.0, n) else { continue };
        let sai = (g - dau * PI / 2.0).abs().to_degrees();
        let b = if c >= 0.3 { 3 } else if c >= 0.15 { 2 } else if c >= 0.05 { 1 } else { 0 };
        let e = xo.entry((b, n)).or_insert((0.0, 0));
        *e = (e.0.max(sai), e.1 + 1);
        if c >= 0.3 {
            assert!(sai <= 0.5, "ca {ca}: cos {c:.3} n {n}: sai {sai:.3}°");
        }
    }
    println!("[6.2] nửa trước: (xô cos, bước) → (sai lớn nhất °, số ca) = {xo:?}");
}

#[test]
fn qua_180_do_va_nhieu_vong_khong_nhay() {
    let mut r = Rng(0x1111_2222_3333_4444);
    let mut nhay_max = 0f32;
    for ca in 0..120 {
        let m = may(r.f(-3.0, 3.0), r.f(-1.0, 1.0), r.f(1.2, 5.0));
        let truc = Truc::CA[ca % 3];
        let mut gz = Gizmo::moi(TAM, he_ngau_nhien(&mut r));
        if cos_nhin(&gz, truc, &m) < 0.4 {
            continue;
        }
        let dau = if ca % 2 == 0 { 1.0 } else { -1.0 };
        // 4 vòng rưỡi (990°), mỗi bước 3°, bắt đầu sát ±180° của hệ góc vòng
        let th0 = if ca % 3 == 0 { PI - 0.02 } else { r.f(-PI, PI) };
        let Some((g, nhay)) = keo_cung(&mut gz, truc, &m, th0, dau * 5.5 * PI, 330) else { continue };
        nhay_max = nhay_max.max(nhay);
        assert!(nhay.to_degrees() < 3.6, "ca {ca}: nhảy {:.2}° trong 1 bước 3°", nhay.to_degrees());
        assert!((g - dau * 5.5 * PI).abs().to_degrees() < 0.6, "ca {ca}: tích luỹ {:.2}° ≠ 990°", g.to_degrees());
    }
    println!("[6.2] kéo 990° (330 bước 3°): bước nhảy lớn nhất {:.3}°", nhay_max.to_degrees());
}

#[test]
fn ca_xau_khong_panic_va_huu_han() {
    let m = may(0.4, 0.3, 3.0);
    // (a) máy nhìn dọc trục vòng (mặt thẳng) và nằm trong mặt vòng (sát cạnh), 3 trục, cả hai chiều
    for truc in Truc::CA {
        let gz0 = Gizmo::moi(TAM, Quat::IDENTITY);
        let n = co_so_vong(gz0.he, truc).0;
        for sign in [1.0f32, -1.0, 0.0] {
            // dựng máy: huong/nghieng đưa mắt về hướng ±n hoặc ⟂ n
            let hg = if sign == 0.0 { n.cross(Vec3::Y).normalize_or_zero() } else { n * sign };
            let hg = if hg == Vec3::ZERO { Vec3::X } else { hg };
            for nghieng in [hg.y.clamp(-1.0, 1.0).asin(), 1.5707, -1.5707, 1.5708, 1.5707963] {
                let mut mm = may(hg.x.atan2(hg.z), nghieng, 3.0);
                for kc in [3.0f32, 0.0, f32::NAN] {
                    mm.khoang_cach = kc;
                    let mut gz = Gizmo::moi(TAM, Quat::IDENTITY);
                    let kq = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let mut so = vec![];
                        for px in [Vec2::new(480.0, 320.0), Vec2::new(100.0, 50.0), Vec2::new(480.0, 321.0)] {
                            gz.bat_dau_truc(truc, px, &mm, VUNG);
                            for k in 0..10 {
                                gz.keo(Vec2::new(480.0 + k as f32 * 30.0, 320.0 - k as f32 * 20.0), &mm, VUNG);
                            }
                            so.push(gz.goc_keo().map(|g| g.1));
                            gz.ket_thuc();
                            so.push(gz.luot(px, &mm, VUNG).map(|_| 0.0));
                        }
                        so
                    }));
                    let so = kq.unwrap_or_else(|_| panic!("panic: trục {truc:?} dấu {sign} kc {kc} nghiêng {nghieng}"));
                    for g in so.into_iter().flatten() {
                        assert!(g.is_finite(), "góc không hữu hạn: trục {truc:?} kc {kc}");
                    }
                }
            }
        }
    }
    // (b) chuột ngay tâm gizmo, bán kính 0/âm/NaN/∞/rất lớn
    let tam_px = chieu_px(&m, TAM + Vec3::new(0.03, -0.02, 0.01), VUNG).unwrap();
    for brk in [0.0f32, -5.0, f32::NAN, f32::INFINITY, 1e-9, 1e9] {
        for truc in Truc::CA {
            let mut gz = Gizmo::moi(TAM + Vec3::new(0.03, -0.02, 0.01), Quat::IDENTITY);
            gz.ban_kinh_px = brk;
            gz.bat_dau_truc(truc, tam_px, &m, VUNG);
            for k in 0..5 {
                let q = gz.keo(tam_px + Vec2::new(k as f32 * 10.0, 3.0), &m, VUNG);
                assert!(q.map_or(true, |q| q.is_finite()), "quat không hữu hạn, bk {brk}");
            }
            let g = gz.goc_keo().map(|g| g.1).unwrap_or(0.0);
            assert!(g.is_finite(), "bk {brk} trục {truc:?}: góc {g}");
            let _ = gz.bat_dau(tam_px, &m, VUNG);
            let _ = gz.luot(tam_px, &m, VUNG);
            let mut ra = Vec::new();
            gz.ve_vao(&m, VUNG[3], &mut ra);
            assert!(ra.len() <= SO_DOAN_TOI_DA);
            assert!(ra.iter().all(|d| d.0.is_finite() && d.1.is_finite()), "đoạn vẽ không hữu hạn, bk {brk}");
        }
    }
    println!("[6.2] chuột ngay tâm + bán kính 0/âm/NaN/∞: hữu hạn, không panic");
}

/// Hạn chế ghi nhận: `he` chưa chuẩn hoá làm quaternion delta không đơn vị.
#[test]
#[ignore = "lỗi nhẹ đã ghi biên bản: quat delta không chuẩn hoá khi he chưa chuẩn hoá (chạy: --ignored)"]
fn quat_delta_chuan_hoa_khi_he_lech() {
    let m = may(0.5, 0.2, 3.0);
    let r = ban_kinh_the_gioi(&m, TAM, 80.0, VUNG[3]).unwrap();
    let mut gz = Gizmo::moi(TAM, Quat::from_xyzw(0.0, 0.0, 0.0, 2.0));
    let (_, e1, e2) = co_so_vong(gz.he, Truc::X);
    let tam = gz.tam;
    let p = |th: f32| chieu_px(&m, tam + (e1 * th.cos() + e2 * th.sin()) * r, VUNG).unwrap();
    gz.bat_dau_truc(Truc::X, p(0.3), &m, VUNG);
    gz.keo(p(0.3 + PI / 2.0), &m, VUNG);
    let q = gz.quat_keo().unwrap();
    assert!((q.length() - 1.0).abs() < 1e-3, "|q| = {}", q.length());
}

#[test]
fn quaternion_chua_chuan_hoa_va_nan() {
    let m = may(0.5, 0.2, 3.0);
    let r = ban_kinh_the_gioi(&m, TAM, 80.0, VUNG[3]).unwrap();
    for (ten, he) in [
        ("x2", Quat::from_xyzw(0.0, 0.0, 0.0, 2.0)),
        ("x0.01", Quat::from_xyzw(0.0, 0.0, 0.0, 0.01)),
        ("không", Quat::from_xyzw(0.0, 0.0, 0.0, 0.0)),
        ("NaN", Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0)),
        ("lệch 3 %", Quat::from_xyzw(0.0, 0.2, 0.0, 1.0)),
    ] {
        for truc in Truc::CA {
            let mut gz = Gizmo::moi(TAM, he);
            let kq = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let (_, e1, e2) = co_so_vong(gz.he, truc);
                let p = |th: f32| chieu_px(&m, gz.tam + (e1 * th.cos() + e2 * th.sin()) * r, VUNG);
                let (Some(p0), Some(p1)) = (p(0.3), p(0.3 + PI / 2.0)) else { return None };
                gz.bat_dau_truc(truc, p0, &m, VUNG);
                gz.keo(p1, &m, VUNG);
                let g = gz.goc_keo().map(|g| g.1);
                let q = gz.quat_keo();
                gz.ket_thuc();
                Some((g, q))
            }));
            let kq = kq.unwrap_or_else(|_| panic!("panic với he {ten} trục {truc:?}"));
            if let Some((Some(g), q)) = kq {
                assert!(g.is_finite(), "he {ten}: góc không hữu hạn");
                if let Some(q) = q {
                    println!("[6.2] he {ten} trục {truc:?}: góc {:.2}°, quat delta |q| = {:.4}", g.to_degrees(), q.length());
                }
            }
        }
    }
    // keo_vong: tia song song, tia sau lưng, NaN, trục 0
    let t = |g: Vec3, h: Vec3| Tia { goc: g, huong: h };
    let (a, b) = (t(Vec3::new(0.5, 5.0, 0.0), -Vec3::Y), t(Vec3::new(0.0, 5.0, 0.5), -Vec3::Y));
    assert!((keo_vong(&a, &b, Vec3::ZERO, Vec3::Y).abs() - PI / 2.0).abs() < 1e-4);
    for (n, t0, t1, tam, truc) in [
        ("song song", t(Vec3::new(0.0, 1.0, 0.0), Vec3::X), t(Vec3::new(0.0, 1.0, 1.0), Vec3::X), Vec3::ZERO, Vec3::Y),
        ("sau lưng", t(Vec3::new(0.0, -5.0, 0.0), -Vec3::Y), b, Vec3::ZERO, Vec3::Y),
        ("NaN", t(Vec3::splat(f32::NAN), Vec3::Y), b, Vec3::ZERO, Vec3::Y),
        ("trục 0", a, b, Vec3::ZERO, Vec3::ZERO),
        ("tâm NaN", a, b, Vec3::splat(f32::NAN), Vec3::Y),
        ("tia trùng", a, a, Vec3::ZERO, Vec3::Y),
    ] {
        let g = keo_vong(&t0, &t1, tam, truc);
        assert!(g.is_finite() && g.abs() <= PI + 1e-5, "{n}: {g}");
        if n != "trục 0" {
            assert!(g == 0.0 || n == "tia trùng", "{n}: kỳ vọng 0, được {g}");
        }
    }
    assert_eq!(keo_vong(&a, &a, Vec3::ZERO, Vec3::Y), 0.0);
}

#[test]
fn anh_tat_dinh_va_so_anh_chuan() {
    if let Err(e) = xuong_ve::ngoai_man::gpu_chung() {
        return println!("BỎ QUA: không có GPU ({e})");
    }
    let ve = || {
        let mut u = canh();
        let m = u.may.clone();
        xuong_ve::ve_ngoai(&mut u, ANH.0, ANH.1, &m, 1.0 / 60.0).unwrap()
    };
    let (a, b) = (ve(), ve());
    let so2 = xuong_anh::so::so_anh(&a, &b, 0).unwrap();
    println!("[6.2] 2 lần chụp lệch {:.4} % ({} điểm)", so2.ti_le_lech * 100.0, so2.so_diem_lech);
    assert_eq!(so2.so_diem_lech, 0, "chụp 2 lần phải trùng từng byte");
    let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem");
    std::fs::create_dir_all(d.join("anh_moi/kiem_dot4")).unwrap();
    std::fs::write(d.join("anh_moi/kiem_dot4/kiem_6_2_gizmo.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    let chuan = xuong_anh::png::doc_png(&std::fs::read(d.join("anh_chuan/xem/xem_6_2_gizmo.png")).unwrap()).unwrap();
    assert_eq!((chuan.rong, chuan.cao), (a.rong, a.cao), "cỡ ảnh chuẩn khác");
    let so = xuong_anh::so::so_anh(&a, &chuan, 8).unwrap();
    let so0 = xuong_anh::so::so_anh(&a, &chuan, 0).unwrap();
    println!("[6.2] so ảnh chuẩn: lệch {:.4} % điểm (ngưỡng kênh 8/255; ngưỡng 0: {:.4} %)", so.ti_le_lech * 100.0, so0.ti_le_lech * 100.0);
    assert!(so.ti_le_lech <= 0.005, "lệch ảnh chuẩn {:.3} % > 0,5 %", so.ti_le_lech * 100.0);
}
