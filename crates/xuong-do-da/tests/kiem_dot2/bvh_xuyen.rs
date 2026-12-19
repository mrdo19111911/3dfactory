//! DA-3.7 (bvh.rs) và DA-3.8 (xuyen.rs): BVH so vét cạn tự viết; cặp xuyên so phép thử Möller–Trumbore tự viết,
//! ống gập (56/53/44). Đáp án Python, thời gian: `xuyen_vang.rs`.

use super::chung::*;
use xuong_do_da::bvh::*;
use xuong_do_da::gia;
use xuong_do_da::xuyen::*;
use xuong_kieu::kieu::*;

/// Vét cạn hộp bao: so `<=` trên f32, hộp tự dựng (không dùng `Hop`).
fn vet_can(d: &[Vec3], t: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let hop: Vec<(Vec3, Vec3)> = t.iter().map(|x| { let p = x.map(|i| d[i as usize]); (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2])) }).collect();
    let mut kq = Vec::new();
    for i in 0..hop.len() {
        for j in i + 1..hop.len() {
            let (a, b) = (hop[i], hop[j]);
            if (0..3).all(|k| a.0[k] <= b.1[k] && a.1[k] >= b.0[k]) {
                kq.push((i as u32, j as u32));
            }
        }
    }
    kq
}

#[test]
fn bvh_trung_vet_can_10_luoi_ngau_nhien() {
    let ca = [(1, 300, 0, 0.3), (2, 500, 0, 0.05), (3, 800, 1, 0.3), (4, 600, 2, 0.4), (5, 400, 3, 0.3), (6, 2500, 0, 0.1), (7, 2600, 1, 0.2), (8, 3000, 2, 0.1), (9, 150, 3, 0.5), (10, 1, 0, 0.1), (11, 2200, 3, 0.2), (12, 2100, 0, 0.6)];
    let mut tong = 0;
    for (hat, n, kieu, co) in ca {
        let (d, t) = soup(hat, n, kieu, co);
        let (b, mong) = (Bvh::dung(&d, &t), vet_can(&d, &t));
        let ra = b.cap_chong();
        assert_eq!(ra, mong, "lưới {hat} (n={n}, kiểu {kieu})");
        assert_eq!(ra, cap_chong_vet_can(&d, &t), "hàm vét cạn của tác giả lệch bản của tôi");
        assert_eq!(b, Bvh::dung(&d, &t), "dựng không tất định");
        let loc = b.cap_chong_loc(|i, j| (i + j) % 3 == 0);
        assert_eq!(loc, mong.iter().copied().filter(|&(i, j)| (i + j) % 3 == 0).collect::<Vec<_>>());
        assert!(ra.windows(2).all(|w| w[0] < w[1]) && ra.iter().all(|&(i, j)| i < j));
        tong += ra.len();
        println!("lưới {hat:>2}: {n:>4} tam giác, {} cặp (kiểu {kieu}){}", ra.len(), if n >= 2048 { " [đường song song]" } else { "" });
    }
    println!("BVH: 12 lưới trùng vét cạn 100 %, tổng {tong} cặp");
}

#[test]
fn bvh_bien_dac_biet() {
    assert!(Bvh::dung(&[], &[]).cap_chong().is_empty());
    // 60 tam giác giống hệt: mọi cặp
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::Y];
    assert_eq!(Bvh::dung(&d, &vec![[0, 1, 2]; 60]).cap_chong().len(), 60 * 59 / 2);
    // NaN: tam giác có NaN không chồng với ai, không panic
    let (mut d, mut t) = soup(5, 100, 0, 0.5);
    d[3 * 17 + 1] = Vec3::NAN;
    let ra = Bvh::dung(&d, &t).cap_chong();
    assert_eq!(ra, vet_can(&d, &t));
    let dung_dinh_nan: Vec<u32> = (0..t.len() as u32).filter(|&q| t[q as usize].contains(&(3 * 17 + 1))).collect();
    assert!(!dung_dinh_nan.is_empty());
    assert!(ra.iter().all(|&(i, j)| !dung_dinh_nan.contains(&i) && !dung_dinh_nan.contains(&j)));
    t.truncate(50);
    assert_eq!(Bvh::dung(&d, &t).cap_chong(), vet_can(&d, &t));
}

// ---------------- DA-3.8 ----------------

/// Möller–Trumbore tự viết (eps 1e-9, |a| > 1e-18) — theo mã Python `_doan_cat_tam`.
fn doan_cat(p: DVec3, q: DVec3, t: [DVec3; 3]) -> bool {
    let (dd, e1, e2) = (q - p, t[1] - t[0], t[2] - t[0]);
    let h = dd.cross(e2);
    let a = e1.dot(h);
    if !(a.abs() > 1e-18) {
        return false;
    }
    let (f, s) = (1.0 / a, p - t[0]);
    let u = f * s.dot(h);
    let qq = s.cross(e1);
    let (v, tt) = (f * dd.dot(qq), f * e2.dot(qq));
    let e = 1e-9;
    u > e && v > e && u + v < 1.0 - e && tt > e && tt < 1.0 - e
}

fn vet_can_xuyen(d: &[DVec3], t: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let g = |k: usize| t[k].map(|i| d[i as usize]);
    let mut kq = Vec::new();
    for i in 0..t.len() {
        for j in i + 1..t.len() {
            if t[i].iter().any(|v| t[j].contains(v)) {
                continue;
            }
            let (a, b) = (g(i), g(j));
            if (0..3).any(|k| doan_cat(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| doan_cat(b[k], b[(k + 1) % 3], a)) {
                kq.push((i as u32, j as u32));
            }
        }
    }
    kq
}

fn dung_f64(d: &[Vec3]) -> Vec<DVec3> {
    d.iter().map(|p| p.as_dvec3()).collect()
}

#[test]
fn xuyen_trung_vet_can_tu_viet() {
    let (mut tong, mut lech) = (0, Vec::new());
    for (hat, n, kieu, co) in [(1, 250, 0, 0.5), (2, 300, 0, 0.15), (3, 250, 1, 0.5), (4, 200, 2, 0.5), (5, 200, 3, 0.5), (6, 400, 1, 0.3), (7, 400, 2, 0.2)] {
        let (d, t) = soup(hat, n, kieu, co);
        let (ra, mong) = (cap_tu_xuyen(&d, &t), vet_can_xuyen(&dung_f64(&d), &t));
        tong += mong.len();
        if ra != mong {
            lech.push(format!("lưới {hat} kiểu {kieu}: crate {} vs vét cạn {}", ra.len(), mong.len()));
        }
    }
    println!("xuyên: tổng {tong} cặp trên 7 soup; lệch: {lech:?}");
    assert!(tong > 100 && lech.is_empty(), "{lech:?}");
    // bộ giả có đáp số: 2 cặp (chung đỉnh bị loại)
    let (d, t) = gia::bo_xuyen();
    assert_eq!(cap_tu_xuyen(&d, &t), vec![(0, 1), (2, 3)]);
    assert_eq!(vet_can_xuyen(&dung_f64(&d), &t).len(), gia::SO_CAP_XUYEN);
    // bất biến chuyển cứng (hai tam giác vuông góc, cắt rõ ràng)
    let m = cung_ngau(3, 7.0);
    let d2: Vec<DVec3> = dung_f64(&d).iter().map(|&p| m.transform_point3(p)).collect();
    assert_eq!(cap_tu_xuyen_f64(&d2, &t), vec![(0, 1), (2, 3)]);
    // nghỉ → xuyen_them = 0; mới trùng nghỉ → 0
    assert_eq!(xuyen_them(&d, &d, &t), 0);
}

#[test]
fn ong_gap_90_ba_con_so() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let (gap, nghi) = (dung_f64(&o.gap), dung_f64(&o.nghi));
    let n_a = vet_can_xuyen(&gap, &o.tam);
    let n_b = cap_tu_xuyen(&o.gap, &o.tam);
    let ds = |t: &[[u32; 3]], d: &[DVec3]| -> usize {
        let g = |k: usize| t[k].map(|i| d[i as usize]);
        let mut dem = 0;
        for i in 0..t.len() {
            for j in i + 1..t.len() {
                if t[i].iter().any(|v| t[j].contains(v)) { continue; }
                let (a, b) = (g(i), g(j));
                if (0..3).any(|k| doan_cat_f64(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| doan_cat_f64(b[k], b[(k + 1) % 3], a)) { dem += 1; }
            }
        }
        dem
    };
    let n_c = ds(&o.tam, &gap); // phép thử của crate nhưng KHÔNG có loại sớm "một phía mặt phẳng", không BVH
    // dựng lại toạ độ ở f64 hoàn toàn (như numpy): vòng y = 0 đứng yên, nửa trên xoay (x,y,z) → (x,−z,y)
    let n = 48usize;
    let mut d64: Vec<DVec3> = Vec::new();
    for k in 0..=20 {
        let y = -0.2 + 0.4 * k as f64 / 20.0;
        for i in 0..n {
            let g = std::f64::consts::TAU * i as f64 / n as f64;
            d64.push(DVec3::new(0.04 * g.cos(), y, 0.04 * g.sin()));
        }
    }
    d64.push(DVec3::new(0.0, -0.2, 0.0));
    d64.push(DVec3::new(0.0, 0.2, 0.0));
    let g64: Vec<DVec3> = d64.iter().map(|p| if p.y > 1e-7 { DVec3::new(p.x, -p.z, p.y) } else { *p }).collect();
    let n_d = vet_can_xuyen(&g64, &o.tam).len();
    let n_nghi = cap_tu_xuyen(&o.nghi, &o.tam).len();
    println!("ống gập 90° (0,04; 0,4; 48; 20): vét cạn MT eps 1e-9 f32→f64 = {}, cap_tu_xuyen (BVH + một phía) = {}, vét cạn bằng hàm của crate không loại sớm = {n_c}, toạ độ dựng f64 = {n_d}, nghỉ = {n_nghi} (hằng gia.rs = {})", n_a.len(), n_b.len(), gia::ONG_GAP_90_XUYEN);
    let rieng: Vec<_> = n_a.iter().filter(|p| !n_b.contains(p)).take(5).collect();
    println!("  cặp có trong vét cạn mà cap_tu_xuyen bỏ (tối đa 5): {rieng:?}");
    assert_eq!(vet_can_xuyen(&nghi, &o.tam).len(), 0);
    assert_eq!(n_nghi, 0);
    // phép thử Python-trung-thành (f = 1/a rồi nhân): BVH và vét cạn phải trùng nhau tuyệt đối
    assert_eq!(n_b, n_a);
    assert!((44..=56).contains(&gia::ONG_GAP_90_XUYEN));
}

/// Bản của crate (xuyen::doan_cat_tam_f64) dùng cho đối chiếu "không loại sớm".
fn doan_cat_f64(p: DVec3, q: DVec3, t: [DVec3; 3]) -> bool {
    doan_cat_tam_f64(p, q, t)
}
