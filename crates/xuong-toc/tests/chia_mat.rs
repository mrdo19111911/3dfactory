//! G-10 R7 bước 2 CHIA (`chia_mat::chia`) trên hình giả phẳng: kín, đường may chia đồng bộ, mảnh kề cắt 1/2/3 cạnh, tất định, không đánh dấu thì không đổi.
use std::collections::HashMap;
use xuong_toc::chia_mat::{chia, nhom_vi_tri, CANH_CHIA, VONG_CHIA};
use xuong_toc::kieu::Vec3;

/// Lưới ô vuông `n`×`n` cạnh `h` trên mặt y = 0; `may` = cột tách đôi bằng đỉnh SAO (cùng vị trí, chỉ số khác: đường may UV).
fn luoi(n: usize, h: f32, may: Option<usize>) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let mut d: Vec<Vec3> = (0..=n).flat_map(|j| (0..=n).map(move |i| Vec3::new(i as f32 * h, 0.0, j as f32 * h))).collect();
    let id = |i: usize, j: usize| (j * (n + 1) + i) as u32;
    let mut sao = HashMap::new();
    if let Some(c) = may {
        for j in 0..=n {
            sao.insert(j, d.len() as u32);
            d.push(d[id(c, j) as usize]);
        }
    }
    let mut t = Vec::new();
    for j in 0..n {
        for i in 0..n {
            // ô bên phải đường may dùng đỉnh sao ở cột `c`
            let g = |ii: usize, jj: usize| if may == Some(ii) && i == ii { sao[&jj] } else { id(ii, jj) };
            t.push([g(i, j), g(i + 1, j), g(i + 1, j + 1)]);
            t.push([g(i, j), g(i + 1, j + 1), g(i, j + 1)]);
        }
    }
    (d, t)
}

/// (số cạnh biên, số cạnh > 2 tam giác, tổng diện tích) theo nhóm vị trí.
fn kin(d: &[Vec3], t: &[[u32; 3]]) -> (usize, usize, f64) {
    let g = nhom_vi_tri(d);
    let mut dem: HashMap<(u32, u32), usize> = HashMap::new();
    let mut s = 0.0;
    for tr in t {
        for k in 0..3 {
            let (a, b) = (g[tr[k] as usize], g[tr[(k + 1) % 3] as usize]);
            *dem.entry((a.min(b), a.max(b))).or_default() += 1;
        }
        let v = tr.map(|i| d[i as usize].as_dvec3());
        s += (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5;
    }
    (dem.values().filter(|&&c| c == 1).count(), dem.values().filter(|&&c| c > 2).count(), s)
}

fn canh_max(d: &[Vec3], t: [u32; 3]) -> f32 {
    (0..3).map(|k| d[t[k] as usize].distance(d[t[(k + 1) % 3] as usize])).fold(0.0, f32::max)
}

#[test]
fn luoi_kin_duong_may_dong_bo_va_manh_danh_dau_du_nho() {
    let (d0, t) = luoi(6, 0.012, Some(3));
    // đánh dấu các tam giác chạm đường may và lân cận (giữa lưới)
    let dd: Vec<bool> = t.iter().map(|tr| tr.iter().all(|&i| (d0[i as usize].x - 0.036).abs() <= 0.0241 && (d0[i as usize].z - 0.036).abs() <= 0.0241)).collect();
    let mut d = d0.clone();
    let (c, dd2, g) = chia(&mut d, &t, dd.clone(), VONG_CHIA);
    let (a0, a1) = (kin(&d0, &t), kin(&d, &c.tam));
    println!("trước {a0:?} sau {a1:?}, +{} đỉnh, {} tam giác", c.cha.len(), c.tam.len());
    assert!(c.cha.len() > 0 && d.len() == d0.len() + c.cha.len() && c.tam.len() == c.goc.len() && dd2.len() == c.tam.len() && g.len() == d.len());
    assert_eq!((a1.0, a1.1), (a0.0, a0.1), "biên / đa tạp theo nhóm vị trí phải giữ (đường may chia cùng chỗ hai phía)");
    assert!((a1.2 - a0.2).abs() <= 1e-4 * a0.2, "diện tích lệch {} vs {}", a1.2, a0.2);
    // mỗi đỉnh mới = trung điểm hai cha; đỉnh sao ⇒ có cặp đỉnh mới cùng vị trí khác chỉ số
    for (k, &[a, b]) in c.cha.iter().enumerate() {
        assert_eq!(d[d0.len() + k].to_array().map(f32::to_bits), ((d[a as usize] + d[b as usize]) * 0.5).to_array().map(f32::to_bits));
    }
    let n_moi = c.cha.len();
    let nhom_moi: std::collections::HashSet<u32> = g[d0.len()..].iter().copied().collect();
    assert!(nhom_moi.len() < n_moi, "đường may phải sinh đỉnh mới trùng vị trí hai phía");
    for (k, tr) in c.tam.iter().enumerate() {
        if dd2[k] {
            assert!(canh_max(&d, *tr) <= CANH_CHIA, "tam giác đánh dấu còn cạnh {:.4}", canh_max(&d, *tr));
        }
    }
    // tất định: chạy lại cho đúng từng bit
    let mut e = d0.clone();
    let (c2, dd3, g2) = chia(&mut e, &t, dd, VONG_CHIA);
    assert!(c2 == c && dd3 == dd2 && g2 == g && e.iter().zip(&d).all(|(p, q)| p.to_array().map(f32::to_bits) == q.to_array().map(f32::to_bits)));
}

#[test]
fn khong_danh_dau_khong_doi() {
    let (d0, t) = luoi(4, 0.012, Some(2));
    let mut d = d0.clone();
    let (c, dd, _) = chia(&mut d, &t, vec![false; t.len()], VONG_CHIA);
    assert!(c.cha.is_empty() && c.tam == t && dd.iter().all(|x| !x) && d == d0);
    assert_eq!(c.goc, (0..t.len() as u32).collect::<Vec<_>>());
}

/// Tam giác giữa T0 (lệch, cạnh 8,5–10,6 mm, không đánh dấu) + ba tam giác dẹt kề ba cạnh (đỉnh cách trung điểm cạnh 2 mm ⇒ cạnh chung dài nhất).
fn sao_ba() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let l = 0.010f32;
    let v = [Vec3::ZERO, Vec3::new(l, 0.0, 0.0), Vec3::new(0.3 * l, 0.0, 0.8 * l)];
    let c = (v[0] + v[1] + v[2]) / 3.0;
    let mut d = v.to_vec();
    let mut t = vec![[0u32, 1, 2]];
    for k in 0..3 {
        let (a, b) = (v[k], v[(k + 1) % 3]);
        let m = (a + b) / 2.0;
        d.push(m + (m - c).normalize() * 0.002);
        t.push([(k + 1) as u32 % 3, k as u32, 3 + k as u32]);
    }
    (d, t)
}

#[test]
fn manh_ke_bi_cat_dung_1_2_3_canh() {
    for so in 1..=3usize {
        let (d0, t) = sao_ba();
        let dd: Vec<bool> = (0..4).map(|i| i >= 1 && i <= so).collect();
        let mut d = d0.clone();
        let (c, dd2, _) = chia(&mut d, &t, dd, 1);
        let con: Vec<[u32; 3]> = c.tam.iter().zip(&c.goc).filter(|x| *x.1 == 0).map(|x| *x.0).collect();
        println!("{so} cạnh: T0 → {} con {con:?}", con.len());
        assert_eq!((con.len(), c.cha.len()), (so + 1, so), "{so} cạnh");
        assert!(c.tam.iter().zip(&c.goc).zip(&dd2).all(|((_, &g), &x)| x == (g >= 1 && g as usize <= so)), "con mảnh kề không đánh dấu");
        let a0 = kin(&d0, &t);
        let a1 = kin(&d, &c.tam);
        assert_eq!((a1.0, a1.1), (a0.0, a0.1));
        assert!((a1.2 - a0.2).abs() <= 1e-9);
        if so == 2 {
            // tứ giác (v0, m0, m1, v2) cắt theo đường chéo NGẮN: m0 = giữa cạnh 0–1, m1 = giữa cạnh 1–2
            let (m0, m1) = ((d0[0] + d0[1]) * 0.5, (d0[1] + d0[2]) * 0.5);
            let (dg1, dg2) = (m0.distance(d0[2]), d0[0].distance(m1));
            let co = |p: Vec3, q: Vec3| con.iter().any(|tr| (0..3).any(|k| { let (a, b) = (d[tr[k] as usize], d[tr[(k + 1) % 3] as usize]); (a == p && b == q) || (a == q && b == p) }));
            assert!(dg1 != dg2 && co(m0, d0[2]) == (dg1 <= dg2) && co(d0[0], m1) == (dg1 > dg2), "đường chéo: {dg1} vs {dg2}");
        }
    }
}
