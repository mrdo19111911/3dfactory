//! So sánh với golden Python: hàng da, khung, đỉnh LBS, bảng K, thể tích kín (tách từ `chung_b/mod.rs`).

use std::collections::BTreeMap;

use xuong_kieu::kieu::{lbs, tu_the_khung, BoKhung, ChuyenDong, DVec3, Da, NhanVat, TuThe, Vec3};
use xuong_phu::kieu::BangK;
use xuong_vang::kieu::Vang;

use super::khung;

/// Hàng da dạng (xương → w).
pub type Hang = BTreeMap<u32, f64>;

pub fn hang_da(d: &Da) -> Vec<Hang> {
    (0..d.so_dinh()).map(|i| { let (x, w) = d.hang(i); x.iter().zip(w).map(|(&a, &b)| (a, b as f64)).collect() })
        .collect()
}

/// (lệch w lớn nhất, số đỉnh khác tập xương) giữa da Rust và bộ ba `ra.da.*` của golden.
pub fn so_da(d: &Da, v: &Vang) -> (f64, usize) {
    let mut b = vec![Hang::new(); d.so_dinh()];
    let (h, x, w) = (v.i64("ra.da.dinh").unwrap(), v.i64("ra.da.xuong").unwrap(), v.f64("ra.da.w").unwrap());
    (0..h.len()).for_each(|i| { b[h[i] as usize].insert(x[i] as u32, w[i]); });
    let (mut m, mut khac) = (0.0f64, 0);
    for (p, q) in hang_da(d).iter().zip(&b) {
        if p.keys().ne(q.keys()) {
            khac += 1;
            continue;
        }
        m = p.iter().fold(m, |m, (k, x)| m.max((x - q[k]).abs()));
    }
    (m, khac)
}

/// Lệch lớn nhất của khung (nghi f32 vs golden f64, dai); panic nếu tên/cha/lớp khác.
pub fn so_khung(k: &BoKhung, v: &Vang) -> f64 {
    let g = khung(v, "ra.khung_phu");
    assert_eq!(k.so_xuong(), g.so_xuong(), "số xương");
    let nghi = v.f64("ra.khung_phu.nghi").unwrap();
    let mut m = 0.0f64;
    for (i, (a, b)) in k.xuong.iter().zip(&g.xuong).enumerate() {
        assert_eq!((&a.ten, a.cha, a.lop), (&b.ten, b.cha, b.lop), "xương {i}");
        let h = a.nghi.transpose().to_cols_array();
        m = (0..16).fold(m, |m, j| m.max((h[j] as f64 - nghi[i * 16 + j]).abs()));
        m = m.max((a.dai - b.dai).abs() as f64);
    }
    m
}

/// Đỉnh LBS (f32) của `nv` theo khung `f` của `cd` (viết cho `nv`).
pub fn dinh_lbs(nv: &NhanVat, cd: &ChuyenDong, f: usize) -> Vec<Vec3> {
    let mut tt = TuThe::default();
    tu_the_khung(nv, cd, f, &mut tt);
    let mut ra = Vec::new();
    lbs(nv, &tt, &mut ra);
    ra
}

/// Lệch lớn nhất (mét) giữa đỉnh Rust và `ra.dinh.<tt>` (trong `v`).
pub fn lech_dinh(d: &[Vec3], v: &Vang, tt: &str) -> f64 {
    let g = v.f64(&format!("ra.dinh.{tt}")).unwrap();
    d.iter().flat_map(|p| p.to_array()).zip(&g).map(|(a, b)| (a as f64 - b).abs()).fold(0.0, f64::max)
}

/// Lệch lớn nhất giữa hai bảng K.
pub fn lech_bang(a: &BangK, b: &BangK) -> f64 {
    assert_eq!((a.so_phi, a.so_psi), (b.so_phi, b.so_psi));
    a.k.iter().zip(&b.k).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// Thể tích kín như Python `do_da._the_tich_kin`: gốc ở tâm các đỉnh dùng, đóng nắp quạt mọi vòng biên (lưới hở như
/// vai giả — ống hở 2 đầu), |V|/6. (Bản cũ Σdet/6 gốc (0,0,0) không đóng nắp — sai trên ống hở, biên bản DA-2.6.)
pub fn the_tich(d: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    let x: Vec<DVec3> = d.iter().map(|p| p.as_dvec3()).collect();
    let mut dung: Vec<usize> = tam.iter().flatten().map(|&i| i as usize).collect();
    dung.sort_unstable();
    dung.dedup();
    let o = dung.iter().map(|&i| x[i]).sum::<DVec3>() / dung.len().max(1) as f64;
    let mut v: f64 = tam.iter().map(|t| { let [a, b, c] = t.map(|i| x[i as usize] - o); a.dot(b.cross(c)) }).sum();
    let canh: Vec<(u32, u32)> = tam.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
    let co: std::collections::HashSet<_> = canh.iter().copied().collect();
    let bien: Vec<_> = canh.iter().copied().filter(|&(a, b)| !co.contains(&(b, a))).collect();
    fn goc(c: &mut BTreeMap<u32, u32>, a: u32) -> u32 {
        let p = *c.entry(a).or_insert(a);
        if p == a { a } else { let r = goc(c, p); c.insert(a, r); r }
    }
    let mut cha: BTreeMap<u32, u32> = BTreeMap::new();
    for &(a, b) in &bien {
        let (ra, rb) = (goc(&mut cha, a), goc(&mut cha, b));
        cha.insert(ra, rb);
    }
    let mut vong: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for &(a, b) in &bien {
        vong.entry(goc(&mut cha, a)).or_default().push((a, b));
    }
    for e in vong.values() {
        let m = e.iter().map(|&(a, _)| x[a as usize]).sum::<DVec3>() / e.len() as f64 - o;
        v += e.iter().map(|&(a, b)| (x[b as usize] - o).dot((x[a as usize] - o).cross(m))).sum::<f64>();
    }
    v.abs() / 6.0
}

/// So bảng K CHƯA làm tròn (`can::bang_tho`) với golden (đã làm tròn 5 số lẻ). Trả (lệch lớn nhất sau làm tròn
/// trên các ô thường, số ô lật làm tròn — |thô − golden| ≤ 5e-6 + 1e-6 (thô lệch ≤ 1e-6 do đầu vào f32), các ô φ = 180° khác golden (chỉ số)).
/// Ô φ = 180° SUY BIẾN: D quay đúng 180°, dấu w ≈ ±1e-17 quyết hướng slerp D^f → Python cũng không tự lặp lại được
/// khi đổi trục (xem báo cáo DA-2.6).
pub fn so_bang(tho: &[f64], g: &BangK) -> (f64, usize, Vec<usize>) {
    let (mut m, mut lat, mut s180) = (0.0f64, 0, vec![]);
    for (i, (&x, &y)) in tho.iter().zip(&g.k).enumerate() {
        let l = ((x * 1e5).round_ties_even() / 1e5 - y).abs();
        if l <= 1e-6 {
            continue;
        }
        if (x - y).abs() <= 5e-6 + 1e-6 {
            lat += 1;
        } else if i / g.so_psi == g.so_phi - 1 {
            s180.push(i);
        } else {
            println!("   ô {i}: thô {x:.9} golden {y}");
            m = m.max(l);
        }
    }
    (m, lat, s180)
}
