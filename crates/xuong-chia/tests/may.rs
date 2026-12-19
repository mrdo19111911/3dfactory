//! Test 4 (đường may), 5 (chia một phần), 8 (tư thế đổi).
mod chung;
use chung::*;
use glam::Vec3;
use std::collections::HashMap;

/// Lưới ô cong; tách đôi các đỉnh cột `i = n/2` cho các ô bên phải.
fn may(n: usize) -> (Luoi, Luoi) {
    let l = o_vuong(n, |x, y| 0.35 * ((x * 5.0).sin() * (y * 4.0).cos()));
    let (mut p, mut t) = l.clone();
    let mut doi: HashMap<u32, u32> = HashMap::new();
    for (c, m) in t.iter_mut().enumerate() {
        if (c / 2) % n >= n / 2 {
            for v in m.iter_mut().filter(|v| **v as usize % (n + 1) == n / 2) {
                *v = *doi.entry(*v).or_insert_with(|| {
                    p.push(p[*v as usize]);
                    p.len() as u32 - 1
                });
            }
        }
    }
    (l, (p, t))
}

#[test]
fn t4_duong_may() {
    let (l, s) = may(8);
    assert!(s.0.len() == l.0.len() + 9);
    for luot in 1..=3u8 {
        let (b1, p1) = chia(&l, &ts(8.0, luot));
        let (b2, p2) = chia(&s, &ts(8.0, luot));
        assert!(!b1.khong_chia());
        assert_eq!((b1.tam.len(), b1.goc.clone()), (b2.tam.len(), b2.goc.clone()));
        for (m1, m2) in b1.tam.iter().zip(&b2.tam) {
            let bit = |p: &[Vec3], m: &[u32; 3]| m.map(|i| p[i as usize].to_array().map(f32::to_bits));
            assert_eq!(bit(&p1, m1), bit(&p2, m2), "lượt {luot}: vị trí khác bit");
        }
        assert_eq!(dem_canh(&p1, &b1.tam), dem_canh(&p2, &b2.tam), "lượt {luot}: không hở");
        let (_, _, ba, lap) = dem_canh(&p2, &b2.tam);
        assert_eq!((ba, lap), (0, 0));
        // Đường may thật sự có đỉnh mới tách đôi (cùng vị trí, khác chỉ số).
        let n = s.0.len();
        let mut gap: HashMap<[u32; 3], usize> = HashMap::new();
        for v in &p2[n..] {
            *gap.entry(v.to_array().map(f32::to_bits)).or_default() += 1;
        }
        let tach = gap.values().filter(|&&x| x == 2).count();
        eprintln!("luot {luot}: dinh moi tach doi o duong may {tach}");
        assert!(tach > 0);
    }
}

#[test]
fn t5_chia_mot_phan() {
    let mut l = cau(2);
    l.0[0] *= 1.3;
    let (b, p) = chia(&l, &ts(20.0, 1));
    let mut dem = vec![0usize; l.1.len()];
    for &g in &b.goc {
        dem[g as usize] += 1;
    }
    let so = |k: usize| dem.iter().filter(|&&x| x == k).count();
    eprintln!("chia4 {} chia2 {} nguyen {}", so(4), so(2), so(1));
    assert!(so(4) > 0 && so(2) > 0 && so(1) > l.1.len() / 2);
    assert_eq!(so(4) + so(2) + so(1), l.1.len());
    assert!(b.goc.windows(2).all(|w| w[0] <= w[1]));
    // Tam giác nguyên giữ nguyên đỉnh; tam giác con chứa đúng các đỉnh gốc của cha.
    for (i, m) in b.tam.iter().enumerate() {
        let g = b.goc[i] as usize;
        if dem[g] == 1 {
            assert_eq!(*m, l.1[g]);
        }
        assert!(m.iter().filter(|&&v| (v as usize) < l.0.len()).all(|v| l.1[g].contains(v)));
    }
    let dt = |p: &[Vec3], t: &[[u32; 3]]| t.iter().map(|m| phap(p, m).length() * 0.5).sum::<f32>();
    let (a0, a1) = (dt(&l.0, &l.1), dt(&p, &b.tam));
    eprintln!("dien tich {a0:.5} -> {a1:.5} ({:+.3}%)", (a1 / a0 - 1.0) * 100.0);
    assert!((a1 / a0 - 1.0).abs() < 0.01);
}

#[test]
fn t8_tu_the_doi() {
    let mut l = cau(1);
    l.0[3] *= 1.8;
    let (b, p0) = chia(&l, &ts(10.0, 1));
    assert!(!b.khong_chia());
    // Tư thế mới: kéo giãn + xoắn quanh trục z.
    let q: Vec<Vec3> = l.0.iter().map(|v| {
        let (s, c) = (v.z * 0.8).sin_cos();
        Vec3::new(1.5 * (c * v.x - s * v.y), s * v.x + c * v.y, v.z)
    }).collect();
    let (mut p, mut n) = (Vec::new(), Vec::new());
    b.dat_dinh(&q, &q, &mut p, &mut n);
    // Tham chiếu theo luật bản 2 (lưới không có đỉnh trùng nên không cần hàn): phân loại cạnh và lọc vòng
    // tam giác theo tư thế LÚC LẬP BẢNG (đóng băng), pháp tuyến đặt đỉnh theo tư thế mới.
    let don_vi = |p: &[Vec3], m: &[u32; 3]| phap(p, m).normalize();
    let cos = 60f32.to_radians().cos();
    let mut rp = q.clone();
    let mut rn = q.clone();
    let mut so_cung = 0;
    for c in &b.cha {
        let (a, d) = (c[0] as usize, c[1] as usize);
        let ke: Vec<&[u32; 3]> = l.1.iter().filter(|m| m.contains(&c[0]) && m.contains(&c[1])).collect();
        let (pa, pb) = (rp[a], rp[d]);
        let mem = ke.len() == 2 && don_vi(&l.0, ke[0]).dot(don_vi(&l.0, ke[1])) >= cos;
        if !mem {
            so_cung += 1;
            rp.push((pa + pb) * 0.5);
        } else {
            let nc = (don_vi(&l.0, ke[0]) + don_vi(&l.0, ke[1])).normalize();
            let np = |v: u32| {
                let s: Vec3 = l.1.iter().filter(|m| m.contains(&v) && don_vi(&l.0, m).dot(nc) > cos).map(|m| phap(&q, m)).sum();
                s.normalize()
            };
            let (na, nb) = (np(c[0]), np(c[1]));
            rp.push((pa + pb) * 0.5 - ((pb - pa).dot(na) * na + (pa - pb).dot(nb) * nb) / 8.0);
        }
        rn.push((rn[a] + rn[d]).normalize());
    }
    let sai = |x: &[Vec3], y: &[Vec3]| x.iter().zip(y).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    eprintln!("t8: {} dinh moi ({so_cung} tren canh cung/bien); sai lech so voi tham chieu: vi tri {:e}, phap {:e}", b.cha.len(), sai(&p, &rp), sai(&n, &rn));
    assert!(sai(&p, &rp) < 1e-5 && sai(&n, &rn) < 1e-5);
    assert_eq!(&p[..q.len()], &q[..]);
    assert!(sai(&p, &p0) > 0.1, "kết quả phải theo tư thế mới");
    // Hai lượt: đỉnh của lượt 1 trùng từng bit với bảng một lượt (lượt sau dùng đỉnh lượt trước).
    let b2 = xuong_chia::lap_bang(&l.0, &l.1, &ts(10.0, 2));
    assert!(b2.cha.len() > b.cha.len() && b2.cha[..b.cha.len()] == b.cha[..]);
    let (mut p2, mut n2) = (Vec::new(), Vec::new());
    b2.dat_dinh(&q, &q, &mut p2, &mut n2);
    assert_eq!(p2[..p.len()], p[..]);
}
