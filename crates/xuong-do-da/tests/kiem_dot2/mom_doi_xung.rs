//! DA-3.11 (mom.rs: lồi/lõm) và DA-3.12 (doi_xung.rs: lệch trái/phải): đáp số giải tích, tính chất, đáp án Python.

use super::chung::*;
use xuong_do_da::doi_xung::*;
use xuong_do_da::gia;
use xuong_do_da::mom::*;
use xuong_kieu::kieu::*;

fn may(hat: u64, n: usize, ban_kinh: f64) -> Vec<DVec3> {
    let mut r = Ngau(hat | 1);
    (0..n).map(|_| DVec3::new(r.f() - 0.5, r.f() - 0.5, r.f() - 0.5).normalize() * (r.f() * ban_kinh)).collect()
}

#[test]
fn mom_co_gian_quanh_tam_dung_cong_thuc() {
    let tam = DVec3::new(0.3, 1.2, -0.1);
    let nghi: Vec<DVec3> = may(1, 2000, 0.12).iter().map(|p| *p + tam).collect();
    let chon: Vec<u32> = (0..nghi.len() as u32).collect();
    for s in [1.1, 0.9, 1.0] {
        let moi: Vec<DVec3> = nghi.iter().map(|p| tam + (*p - tam) * s).collect();
        let (loi, lom) = loi_lom_mm_f64(&nghi, &moi, &chon, tam, tam, 0.07);
        let r0: Vec<f64> = nghi.iter().map(|p| (*p - tam).length()).filter(|&r| r < 0.07).collect();
        let (rmax, rmin) = (r0.iter().cloned().fold(0.0, f64::max), r0.iter().cloned().fold(f64::INFINITY, f64::min));
        let (mloi, mlom) = if s >= 1.0 { ((s - 1.0) * rmax * 1000.0, (s - 1.0) * rmin * 1000.0) } else { ((s - 1.0) * rmin * 1000.0, (s - 1.0) * rmax * 1000.0) };
        println!("co giãn ×{s}: lồi {loi:.5} lõm {lom:.5} mm (mong {mloi:.5} / {mlom:.5})");
        assert!((loi - mloi).abs() < 1e-9 && (lom - mlom).abs() < 1e-9);
    }
    // dời cả lưới + tâm: không lồi/lõm
    let t = DVec3::new(5.0, -3.0, 2.0);
    let moi: Vec<DVec3> = nghi.iter().map(|p| *p + t).collect();
    let (a, b) = loi_lom_mm_f64(&nghi, &moi, &chon, tam, tam + t, 0.07);
    assert!(a.abs() < 1e-9 && b.abs() < 1e-9, "{a} {b}");
    // tâm khớp mới dời 1 mm theo x, lưới đứng yên: mọi đỉnh gần đổi |r| tối đa ±1 mm
    let (a, b) = loi_lom_mm_f64(&nghi, &nghi, &chon, tam, tam + DVec3::X * 0.001, 0.07);
    assert!(a <= 1.0 + 1e-9 && b >= -1.0 - 1e-9 && a > 0.9 && b < -0.9, "{a} {b}");
}

#[test]
fn mom_bien_nan_va_f32() {
    let tam = DVec3::ZERO;
    let nghi = vec![DVec3::new(0.07, 0.0, 0.0), DVec3::new(0.0699999, 0.0, 0.0), DVec3::new(0.2, 0.0, 0.0)];
    let moi = vec![DVec3::new(0.08, 0.0, 0.0), DVec3::new(0.0799999, 0.0, 0.0), DVec3::new(0.5, 0.0, 0.0)];
    // r0 = 0,07 đúng: loại (so NGẶT <); 0,0699999 vào; 0,2 xa
    let (loi, lom) = loi_lom_mm_f64(&nghi, &moi, &[0, 1, 2], tam, tam, 0.07);
    assert!((loi - 10.0).abs() < 1e-9 && (lom - 10.0).abs() < 1e-9, "{loi} {lom}");
    let (loi, lom) = loi_lom_mm_f64(&nghi, &moi, &[0, 2], tam, tam, 0.07);
    assert!(loi.is_nan() && lom.is_nan(), "không đỉnh nào gần → NaN");
    assert!(loi_lom_mm_f64(&nghi, &moi, &[], tam, tam, 0.07).0.is_nan());
    // đường f32 ≈ f64
    let f: Vec<Vec3> = nghi.iter().map(|p| p.as_vec3()).collect();
    let g: Vec<Vec3> = moi.iter().map(|p| p.as_vec3()).collect();
    let (a, _) = loi_lom_mm(&f, &g, &[0, 1, 2], Vec3::ZERO, Vec3::ZERO, BAN_KINH_MOM);
    assert!((a - 10.0).abs() < 1e-2);
    assert_eq!(dinh_duy_nhat(&[[3, 1, 2], [2, 5, 1]]), vec![1, 2, 3, 5]);
    assert_eq!(BAN_KINH_MOM, 0.07);
}

#[test]
fn vang_tat_mom() {
    let (mut dem, mut lon, mut loi) = (0, 0.0f64, String::new());
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let (nghi, tam, moi) = (dvec3s(&v, "vao.dinh_nghi"), tam_cua(&v), dvec3s(&v, "vao.tat.dinh_moi"));
        let tg_bat = mat4s(&v, "vao.bat.the_gioi");
        for g in ten_nhom(&v) {
            let x = so(&v, &format!("vao.nhom.{g}.xuong")) as usize;
            let tam_nghi = dvec3s(&v, &format!("vao.nhom.{g}.tam_khop_nghi"))[0];
            let tam_moi = tg_bat[x].w_axis.truncate();
            let chon = super::chung::u32s(&v, &format!("vao.nhom.{g}.tam")).iter().flat_map(|&q| tam[q as usize]).collect::<Vec<_>>();
            let chon = dinh_duy_nhat(&chon.chunks(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>());
            let (a, b) = loi_lom_mm_f64(&nghi, &moi, &chon, tam_nghi, tam_moi, 0.07);
            for (ra, vang, ten) in [(a, so(&v, &format!("ra.tat.nhom.{g}.loi_mm")), "lồi"), (b, so(&v, &format!("ra.tat.nhom.{g}.lom_mm")), "lõm")] {
                dem += 1;
                if ra.is_nan() || vang.is_nan() {
                    assert!(ra.is_nan() && vang.is_nan(), "{ca}/{g} {ten}: {ra} vs {vang}");
                    continue;
                }
                if (ra - vang).abs() > lon {
                    (lon, loi) = ((ra - vang).abs(), format!("{ca}/{g} {ten}: {ra:.6} vs {vang:.6}"));
                }
            }
        }
    }
    println!("DA-3.11 vàng TẮT: {dem} số, lệch tuyệt đối lớn nhất {lon:.3e} mm ({loi})");
    assert!(dem >= 60 && lon <= 0.05, "{lon} {loi}");
}

// ---------------- DA-3.12 ----------------

fn gan_nhat_vet_can(d: &[DVec3], q: DVec3, dung_sai: f64) -> Option<u32> {
    let mut tot = (f64::INFINITY, u32::MAX);
    for (j, x) in d.iter().enumerate() {
        let k = (*x - q).length_squared();
        if k < tot.0 {
            tot = (k, j as u32);
        }
    }
    (tot.1 != u32::MAX && tot.0.sqrt() <= dung_sai).then_some(tot.1)
}

#[test]
fn bang_doi_trung_vet_can_ke_ca_hoa() {
    let mut r = Ngau(5);
    for (kieu, n, ds) in [(0, 1500, f64::INFINITY), (1, 1200, f64::INFINITY), (1, 800, 0.03), (0, 600, 0.0)] {
        let d: Vec<DVec3> = (0..n)
            .map(|_| {
                let p = DVec3::new(r.f() - 0.2, r.f(), r.f() * 2.0 - 1.0);
                if kieu == 1 { (p * 10.0).round() / 10.0 } else { p } // lưới 0,1 → nhiều hoà khoảng cách
            })
            .collect();
        let ra = bang_doi_f64(&d, ds);
        for (i, p) in d.iter().enumerate() {
            assert_eq!(ra[i], gan_nhat_vet_can(&d, DVec3::new(-p.x, p.y, p.z), ds), "điểm {i} (kiểu {kieu}, dung sai {ds})");
        }
    }
}

#[test]
fn doi_xung_hoan_hao_va_lech_1mm() {
    // lưới đối xứng tuyệt đối (x ↔ −x chính xác ở f32) 2000 cặp + 50 đỉnh x = 0
    let mut r = Ngau(9);
    let mut d: Vec<Vec3> = Vec::new();
    for _ in 0..2000 {
        let p = Vec3::new(0.01 + r.f() as f32, r.f() as f32 * 1.8, r.f() as f32 - 0.5);
        d.extend([p, Vec3::new(-p.x, p.y, p.z)]);
    }
    d.extend((0..50).map(|_| Vec3::new(0.0, r.f() as f32, r.f() as f32)));
    let tat: Vec<u32> = (0..d.len() as u32).collect();
    let doi = bang_doi(&d, f32::INFINITY);
    assert_eq!(lech_trai_phai(&d, &doi, &tat), 0.0, "đối xứng hoàn hảo phải lệch 0");
    for hat in 0..6 {
        let i = r.duoi(4000);
        let h = DVec3::new(r.f() - 0.5, r.f() - 0.5, r.f() - 0.5).normalize() * 0.001;
        let mut m = d.clone();
        m[i] = (m[i].as_dvec3() + h).as_vec3();
        let l = lech_trai_phai(&m, &doi, &tat) * 1000.0;
        println!("giả lệch cài 1 mm (đỉnh {i}, hạt {hat}): đo {l:.5} mm");
        assert!((l - 1.0).abs() <= 0.01);
    }
    // chỉ xét tập con không chứa đỉnh lệch → 0; đỉnh không có đối xứng bị bỏ
    let g = gia::luoi_doi_xung_lech();
    let doi = bang_doi(&g.dinh, 0.005);
    let ngoai: Vec<u32> = (0..g.dinh.len() as u32).filter(|&i| i != g.dinh_lech && i != g.doi[g.dinh_lech as usize]).collect();
    assert!(lech_trai_phai(&g.dinh, &doi, &ngoai) < 1e-6);
    assert!((lech_trai_phai(&g.dinh, &doi, &(0..g.dinh.len() as u32).collect::<Vec<_>>()) * 1000.0 - 1.0).abs() <= 0.01);
    assert_eq!(lech_trai_phai(&g.dinh, &doi, &[]), 0.0);
    assert_eq!(lech_trai_phai(&g.dinh, &vec![None; g.dinh.len()], &[0, 1, 2]), 0.0);
}

#[test]
fn vang_tat_lech_trai_phai() {
    const DOI_XUNG: [&str; 10] = ["khuyu_nghi", "khuyu_gap_45", "khuyu_gap_90", "khuyu_gap_120", "khuyu_gap_140", "khuyu_tn_tong70", "khuyu_tn_tong110", "khuyu_tn_tong135", "khuyu_tn_tong148", "goi_120"];
    let (mut khac, mut lon, mut doi_max) = (0usize, 0.0f64, 0.0f64);
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let (nghi, moi) = (dvec3s(&v, "vao.dinh_nghi"), dvec3s(&v, "vao.tat.dinh_moi"));
        let (vang_doi, chon) = (u32s(&v, "vao.doi_xung"), u32s(&v, "vao.dinh_lech_tp"));
        let doi = bang_doi_f64(&nghi, f64::INFINITY);
        // hoà khoảng cách: chỉ chấp nhận khác chỉ số khi khoảng cách tới ảnh gương bằng nhau
        for i in 0..nghi.len() {
            let (a, b) = (doi[i].unwrap(), vang_doi[i]);
            if a != b {
                let q = DVec3::new(-nghi[i].x, nghi[i].y, nghi[i].z);
                let (da, db) = ((nghi[a as usize] - q).length(), (nghi[b as usize] - q).length());
                assert!((da - db).abs() < 1e-9, "{ca}: đỉnh {i} bảng khác không do hoà ({da} vs {db})");
                khac += 1;
            }
        }
        let l = lech_trai_phai_f64(&moi, &doi, &chon) * 1000.0;
        let vang = so(&v, "ra.tat.lech_tp_mm");
        lon = lon.max((l - vang).abs());
        if DOI_XUNG.contains(&ca) {
            doi_max = doi_max.max(l);
            assert!(l <= 0.05, "{ca}: lệch T/P {l} mm");
        }
        println!("{ca:<18} lệch T/P đo {l:>10.5} mm, đáp án {vang:>10.5} mm");
    }
    println!("DA-3.12: {khac} đỉnh bảng đối xứng khác cKDTree (đều do hoà), lệch so đáp án lớn nhất {lon:.2e} mm, tư thế đối xứng max {doi_max:.5} mm");
    assert!(lon <= 0.01);
}

/// Chạy `bang_doi_f64` trong luồng riêng với hạn `giay` giây; None = quá hạn (luồng bị bỏ lại).
fn bang_co_han(d: Vec<DVec3>, giay: u64) -> Option<(f64, Vec<Option<u32>>)> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let r = bang_doi_f64(&d, f64::INFINITY);
        let _ = tx.send((t0.elapsed().as_secs_f64() * 1e3, r));
    });
    rx.recv_timeout(std::time::Duration::from_secs(giay)).ok()
}

#[test]
fn bang_doi_dinh_nan_khong_treo() {
    let mut r = Ngau(21);
    let mut d: Vec<DVec3> = (0..2000).map(|_| DVec3::new(r.f() - 0.5, r.f(), r.f() - 0.5)).collect();
    d.push(DVec3::new(f64::NAN, 0.0, 0.0));
    let kq = bang_co_han(d, 30);
    println!("1 đỉnh NaN trong 2001 đỉnh: {:?}", kq.as_ref().map(|k| k.0));
    assert!(kq.is_some(), "treo > 30 s với đỉnh NaN");
}

#[test]
fn bang_doi_dinh_ngoai_lai_xa_khong_treo() {
    let mut r = Ngau(22);
    let mut d: Vec<DVec3> = (0..2000).map(|_| DVec3::new(r.f() - 0.5, r.f(), r.f() - 0.5)).collect();
    d.push(DVec3::new(1e6, 0.0, 0.0));
    let kq = bang_co_han(d, 30);
    println!("1 đỉnh ngoại lai cách 1e6 m trong 2001 đỉnh: {:?} ms", kq.as_ref().map(|k| k.0));
    assert!(kq.is_some(), "treo > 30 s với một đỉnh ngoại lai xa");
}

#[test]
fn bang_doi_khoi_lech_ben_thoi_gian() {
    let mut r = Ngau(23);
    let mut d: Vec<DVec3> = Vec::new();
    for _ in 0..3000 {
        let p = DVec3::new(r.f() * 0.3, r.f() * 1.7, r.f() * 0.3 - 0.15);
        d.extend([p, DVec3::new(-p.x, p.y, p.z)]);
    }
    for _ in 0..500 {
        d.push(DVec3::new(0.8 + r.f() * 0.1, r.f() * 1.7, r.f() * 0.3 - 0.15)); // khối lệch +x, ảnh gương trống
    }
    let kq = bang_co_han(d, 60);
    println!("6500 đỉnh, 500 đỉnh không có ảnh gương gần: {:?} ms (debug)", kq.as_ref().map(|k| k.0));
    assert!(kq.is_some(), "treo > 60 s khi mesh có khối lệch bên");
}
