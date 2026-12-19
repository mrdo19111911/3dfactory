//! V2 (review_chia.txt): đỉnh mới phải đi theo đỉnh cha THẬT, không theo đỉnh đại diện đã hàn.
//! (a) đường may thật ⇒ hai bên trùng từng bit ở mọi tư thế; (b) hai tấm chỉ chạm nhau lúc lập bảng ⇒ không gai.
mod chung;
use chung::*;
use glam::Vec3;
use std::collections::HashMap;
use xuong_chia::lap_bang;

fn h(x: f32, y: f32) -> f32 {
    0.3 * (3.0 * x).sin() * (4.0 * y).cos()
}

/// Hai tấm ô n×n: tấm 1 trên x ∈ [0,1], tấm 2 trên x ∈ [1,2]; cột x = 1 của hai tấm trùng vị trí từng bit
/// nhưng là đỉnh khác nhau (tấm 2 đánh số sau). Trả lưới và số đỉnh tấm 1.
fn hai_tam(n: usize) -> (Luoi, usize) {
    let (mut p, mut t) = o_vuong(n, h);
    let (p2, t2) = o_vuong(n, |x, y| h(x + 1.0, y));
    let n1 = p.len();
    p.extend(p2.iter().map(|v| Vec3::new(v.x + 1.0, v.y, v.z)));
    t.extend(t2.iter().map(|m| m.map(|i| i + n1 as u32)));
    ((p, t), n1)
}

#[test]
fn v2_hai_tam_tach_ra_khong_gai() {
    let n = 8;
    let ((p, t), n1) = hai_tam(n);
    let cot = (0..=n).filter(|j| p[j * (n + 1) + n] == p[n1 + j * (n + 1)]).count();
    assert_eq!(cot, n + 1, "cột chạm phải trùng từng bit lúc lập bảng");
    for luot in 1..=2u8 {
        let b = lap_bang(&p, &t, &ts(8.0, luot));
        assert!(!b.khong_chia());
        let tam: Vec<u8> = (0..p.len()).map(|i| (i >= n1) as u8).collect();
        let tam = b.noi_suy(&tam, |a, c| if a == c { *a } else { 9 });
        for dich in [0.0f32, 0.05] {
            let q: Vec<Vec3> = p.iter().enumerate().map(|(i, v)| if i >= n1 { *v + Vec3::Z * dich } else { *v }).collect();
            let (mut r, mut np) = (Vec::new(), Vec::new());
            b.dat_dinh(&q, &q, &mut r, &mut np);
            let mut te = 0f32;
            for (k, c) in b.cha.iter().enumerate() {
                let v = p.len() + k;
                let (a, d) = (r[c[0] as usize], r[c[1] as usize]);
                assert_ne!(tam[v], 9, "đỉnh mới {v} có hai cha khác tấm");
                // |đỉnh − trung điểm| ≤ (|ab·n̂a| + |ab·n̂b|)/8 ≤ |ab|/4 với n̂ đơn vị (hoặc 0).
                let lech = r[v].distance((a + d) * 0.5) / a.distance(d);
                te = te.max(lech);
                assert!(lech <= 0.25 + 1e-4, "lượt {luot}, dời {dich}: đỉnh {v} lệch {lech} × cạnh cha (gai)");
            }
            eprintln!("luot {luot}, doi {dich}: {} dinh moi, lech lon nhat {te:.4} x canh cha", b.cha.len());
        }
    }
}

/// Lưới ô cong; tách đôi các đỉnh cột `i = n/2` cho các ô bên phải (như may.rs).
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
fn v2_duong_may_trung_bit_moi_tu_the() {
    let (l, s) = may(8);
    // Biến dạng trơn, áp như nhau lên mọi đỉnh (hai bản đỉnh trùng bit ⇒ ảnh trùng bit).
    let bien = |v: &Vec3| {
        let (sn, cs) = (0.7 * v.y).sin_cos();
        Vec3::new(v.x + 0.1 * (3.0 * v.y).sin(), cs * v.y - sn * v.z, sn * v.y + cs * v.z + 0.2 * v.x * v.x)
    };
    for luot in 1..=3u8 {
        let (b1, b2) = (lap_bang(&l.0, &l.1, &ts(8.0, luot)), lap_bang(&s.0, &s.1, &ts(8.0, luot)));
        assert!(!b1.khong_chia() && b1.tam.len() == b2.tam.len());
        for doi in [false, true] {
            let tu = |x: &[Vec3]| -> Vec<Vec3> { if doi { x.iter().map(bien).collect() } else { x.to_vec() } };
            let (q1, q2) = (tu(&l.0), tu(&s.0));
            let (mut p1, mut p2, mut nn) = (Vec::new(), Vec::new(), Vec::new());
            b1.dat_dinh(&q1, &q1, &mut p1, &mut nn);
            b2.dat_dinh(&q2, &q2, &mut p2, &mut nn);
            let bit = |p: &[Vec3], m: &[u32; 3]| m.map(|i| p[i as usize].to_array().map(f32::to_bits));
            for (m1, m2) in b1.tam.iter().zip(&b2.tam) {
                assert_eq!(bit(&p1, m1), bit(&p2, m2), "lượt {luot}, đổi tư thế {doi}: khác bit");
            }
            assert_eq!(dem_canh(&p1, &b1.tam), dem_canh(&p2, &b2.tam), "lượt {luot}, đổi tư thế {doi}: hở");
        }
    }
}
