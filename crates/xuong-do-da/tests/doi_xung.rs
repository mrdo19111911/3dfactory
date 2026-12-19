//! DA-3.12: lệch trái/phải — giả lệch 1 mm cài sẵn, bảng gương so vét cạn và so cKDTree của Python, đáp án DA-0.3.

mod chung_xuyen;

use chung_xuyen::*;
use xuong_do_da::{doi_xung::*, gia};
use xuong_kieu::kieu::*;

#[test]
fn gia_lech_1mm() {
    let l = gia::luoi_doi_xung_lech();
    let doi = bang_doi(&l.dinh, 0.005);
    assert_eq!(doi, l.doi.iter().map(|&j| Some(j)).collect::<Vec<_>>());
    let tat: Vec<u32> = (0..l.dinh.len() as u32).collect();
    let m = lech_trai_phai(&l.dinh, &doi, &tat) * 1000.0;
    println!("giả lệch cài sẵn: đo {m:.6} mm");
    assert!((m - gia::LECH_CAI_SAN * 1000.0).abs() <= 0.01);
    let mut sach = l.dinh.clone();
    sach[l.dinh_lech as usize].z -= gia::LECH_CAI_SAN;
    assert!(lech_trai_phai(&sach, &doi, &tat) < 1e-6);
    // dung sai nhỏ hơn 1 mm → đỉnh lệch và cặp của nó không có đối xứng
    let doi = bang_doi(&l.dinh, 0.0005);
    assert_eq!(doi.iter().filter(|x| x.is_none()).count(), 2);
}

#[test]
fn bang_doi_trung_vet_can() {
    for (hat, n, kieu, co, ds) in [(21, 3000, 0, 0.3, f64::INFINITY), (22, 2000, 3, 0.2, 0.05), (23, 1000, 2, 0.1, 0.01)] {
        let (d, _) = luoi_ngau(hat, n, kieu, co);
        let d: Vec<DVec3> = d.iter().map(|p| p.as_dvec3() - DVec3::new(0.5, 0.0, 0.0)).collect();
        let kq = bang_doi_f64(&d, ds);
        for (i, p) in d.iter().enumerate() {
            let q = DVec3::new(-p.x, p.y, p.z);
            let mut tot = (f64::INFINITY, u32::MAX);
            for (j, x) in d.iter().enumerate() {
                let k = (*x - q).length_squared();
                if k < tot.0 {
                    tot = (k, j as u32);
                }
            }
            let mong = (tot.0.sqrt() <= ds).then_some(tot.1);
            assert_eq!(kq[i], mong, "hạt {hat} đỉnh {i}");
        }
    }
}

#[test]
fn bang_doi_trung_ckdtree() {
    let ca = &tat_ca()[0];
    let doi = bang_doi_f64(&ca.dinh_nghi, f64::INFINITY);
    let (mut khac_chi_so, mut khac_kc) = (0, 0);
    for (i, p) in ca.dinh_nghi.iter().enumerate() {
        let q = DVec3::new(-p.x, p.y, p.z);
        let (a, b) = (doi[i].expect("∞ → luôn có") as usize, ca.doi_xung[i] as usize);
        if a != b {
            khac_chi_so += 1;
            khac_kc += ((ca.dinh_nghi[a] - q).length() - (ca.dinh_nghi[b] - q).length()).abs().gt(&1e-12) as usize;
        }
    }
    println!("bảng gương {} đỉnh: khác chỉ số {khac_chi_so} (hoà khoảng cách), khác khoảng cách {khac_kc}", doi.len());
    assert_eq!(khac_kc, 0);
}

/// Đối chiếu biến thể `b`; trả số ô lệch.
fn doi_chieu(b: usize) -> usize {
    let (mut lech, mut max_td) = (0, 0.0f64);
    for ca in tat_ca() {
        let doi: Vec<Option<u32>> = ca.doi_xung.iter().map(|&j| Some(j)).collect();
        let m = lech_trai_phai_f64(&ca.dinh_moi[b], &doi, &ca.dinh_lech_tp) * 1000.0;
        let d32: Vec<Vec3> = ca.dinh_moi[b].iter().map(|p| p.as_vec3()).collect();
        let m32 = lech_trai_phai(&d32, &doi, &ca.dinh_lech_tp) as f64 * 1000.0;
        let v = ca.lech_tp_mm[b];
        let d = (m - v).abs();
        let dung = d <= 1e-6 || d <= 1e-4 * v.abs();
        max_td = max_td.max(d / v.abs().max(1e-300));
        println!("{} {}: {m:.9} / {v:.9} mm (f32 {m32:.6}) {}", ca.ten, BIEN[b], if dung { "TRÙNG" } else { "LỆCH" });
        lech += !dung as usize;
    }
    println!("{}: {} tư thế, lệch {lech}, lệch tương đối max {max_td:.2e}", BIEN[b], tat_ca().len());
    lech
}

#[test]
fn vang_tat() {
    assert_eq!(doi_chieu(0), 0);
}

#[test]
fn tam_vang_bat() {
    assert_eq!(doi_chieu(1), 0);
}

/// Đám đỉnh tất định: `n_doi` cặp gương (x > 0 và ảnh −x) + `n_lech` đỉnh dồn một bên (x ∈ [0,3; 0,5], bên gương trống).
/// `luoi` = true → toạ độ làm tròn bước 0,01 (nhiều hoà khoảng cách).
fn dam_lech(n_doi: usize, n_lech: usize, luoi: bool) -> Vec<DVec3> {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    let mut r = move || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let tron = |x: f64| if luoi { (x * 100.0).round() / 100.0 } else { x };
    let mut d = Vec::new();
    for _ in 0..n_doi {
        let p = DVec3::new(tron(0.01 + 0.2 * r()), tron(1.6 * r()), tron(0.3 * r() - 0.15));
        d.extend([p, DVec3::new(-p.x, p.y, p.z)]);
    }
    for _ in 0..n_lech {
        d.push(DVec3::new(tron(0.3 + 0.2 * r()), tron(0.6 + 0.4 * r()), tron(0.2 * r())));
    }
    d
}

#[test]
fn bang_doi_trung_vet_can_khoi_lech_va_hoa() {
    for (luoi, ds) in [(true, f64::INFINITY), (false, f64::INFINITY), (true, 0.02)] {
        let d = dam_lech(600, 300, luoi);
        let kq = bang_doi_f64(&d, ds);
        for (i, p) in d.iter().enumerate() {
            let q = DVec3::new(-p.x, p.y, p.z);
            let mut tot = (f64::INFINITY, u32::MAX);
            for (j, x) in d.iter().enumerate() {
                let k = (*x - q).length_squared();
                if k < tot.0 {
                    tot = (k, j as u32);
                }
            }
            assert_eq!(kq[i], (tot.0.sqrt() <= ds).then_some(tot.1), "lưới {luoi} ds {ds} đỉnh {i}");
        }
    }
}

/// DA-3.12 hiệu năng: 24 000 đỉnh, 4 000 đỉnh lệch bên (bản lưới ô cũ treo > 10 phút). Ngưỡng 2 s cả ở debug.
#[test]
fn bang_doi_24k_4k_lech_nhanh() {
    let d = dam_lech(10_000, 4_000, false);
    let t0 = std::time::Instant::now();
    let kq = bang_doi_f64(&d, f64::INFINITY);
    let s = t0.elapsed().as_secs_f64();
    println!("bảng gương {} đỉnh (4 000 lệch bên): {s:.3} s", d.len());
    assert!(kq.iter().all(|x| x.is_some()));
    assert!(s < 2.0, "chậm: {s} s");
}
