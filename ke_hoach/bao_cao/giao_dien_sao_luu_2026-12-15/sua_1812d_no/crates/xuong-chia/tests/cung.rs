//! Luật bản 2: cạnh cứng (hộp, trụ có nắp) và cạnh biên (nửa cầu hở).
mod chung;
use chung::*;
use glam::Vec3;
use std::collections::HashMap;
use xuong_chia::lap_bang;

fn hop(tach: bool) -> Luoi {
    let goc: Vec<Vec3> = (0..8).map(|i| Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32) * 2.0 - 1.0).collect();
    let mat = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    let (mut p, mut t) = (Vec::new(), Vec::new());
    for q in mat {
        // tach: mỗi mặt có đỉnh riêng (như đường may UV).
        let id: Vec<u32> = if tach {
            q.iter().map(|&i| { p.push(goc[i]); p.len() as u32 - 1 }).collect()
        } else {
            q.iter().map(|&i| i as u32).collect()
        };
        t.extend([[id[0], id[1], id[2]], [id[0], id[2], id[3]]]);
    }
    (if tach { p } else { goc }, t)
}

#[test]
fn ta_hop_lap_phuong_khong_chia() {
    for tach in [false, true] {
        let l = hop(tach);
        assert!(l.1.iter().all(|m| phap(&l.0, m).dot(l.0[m[0] as usize]) > 0.0));
        let b = lap_bang(&l.0, &l.1, &ts(2.0, 3));
        assert!(b.khong_chia(), "tách {tach}: hộp chỉ có cạnh cứng và mặt phẳng");
        assert_eq!(b.so_tam_goc(), 12);
    }
}

fn tru(n: u32) -> Luoi {
    let mut p: Vec<Vec3> = Vec::new();
    for z in [-1.0, 1.0] {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            p.push(Vec3::new(a.cos(), a.sin(), z));
        }
    }
    p.push(Vec3::new(0.0, 0.0, -1.0));
    p.push(Vec3::new(0.0, 0.0, 1.0));
    let (cd, ct) = (2 * n, 2 * n + 1);
    let mut t = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        t.extend([[i, j, n + j], [i, n + j, n + i], [ct, n + i, n + j], [cd, j, i]]);
    }
    (p, t)
}

#[test]
fn tb_tru_co_nap() {
    let l = tru(16);
    assert!(l.1.iter().all(|m| phap(&l.0, m).dot(l.0[m[0] as usize]) > 0.0 || l.0[m[0] as usize].z.abs() == 1.0));
    for luot in 1..=2u8 {
        let (b, p) = chia(&l, &ts(5.0, luot));
        assert!(!b.khong_chia());
        let (mot, _, ba, lap) = dem_canh(&p, &b.tam);
        assert_eq!((mot, ba, lap), (0, 0, 0), "lượt {luot}: vành nắp kín");
        let mut lech_than = 0f32;
        for v in &p[l.0.len()..] {
            let r = v.truncate().length();
            if v.z.abs() < 1.0 - 1e-6 {
                lech_than = lech_than.max((r - 1.0).abs());
            } else {
                assert!((v.z.abs() - 1.0).abs() <= 1e-6 && r <= 1.0 + 1e-6, "lượt {luot}: nắp phồng {v:?}");
            }
        }
        // Đỉnh trên nắp: cao độ giữ nguyên.
        assert!(p.iter().filter(|v| v.z.abs() > 0.999).all(|v| v.z.abs() == 1.0));
        let than = p[l.0.len()..].iter().filter(|v| v.z.abs() < 1.0 - 1e-6).count();
        eprintln!("tb luot {luot}: so_tam {}, dinh moi tren than {than}, lech ban kinh than max {lech_than:.5}", b.tam.len());
        assert!(than > 0 && lech_than < 0.025);
    }
}

#[test]
fn tc_nua_cau_mep_ho_thang() {
    let (p0, t0) = cau(2);
    let t: Vec<[u32; 3]> = t0.into_iter().filter(|m| m.iter().all(|&i| p0[i as usize].z >= -1e-6)).collect();
    let l = (p0, t);
    for luot in 1..=2u8 {
        let (b, p) = chia(&l, &ts(3.0, luot));
        assert!(!b.khong_chia());
        let (mot, _, ba, lap) = dem_canh(&p, &b.tam);
        assert!(mot > 0 && ba == 0 && lap == 0);
        let mut canh: HashMap<(u32, u32), usize> = HashMap::new();
        for m in &b.tam {
            for k in 0..3 {
                let (a, c) = (m[k], m[(k + 1) % 3]);
                *canh.entry((a.min(c), a.max(c))).or_default() += 1;
            }
        }
        let bien = |a: u32, c: u32| canh.get(&(a.min(c), a.max(c))) == Some(&1);
        let n = b.so_dinh_goc as usize;
        let mut so = 0;
        for (k, c) in b.cha.iter().enumerate() {
            let v = (n + k) as u32;
            if bien(c[0], v) && bien(v, c[1]) {
                so += 1;
                assert_eq!(p[v as usize], (p[c[0] as usize] + p[c[1] as usize]) * 0.5, "lượt {luot}: mép hở phải thẳng");
            } else {
                assert!(p[v as usize].length() > 0.98, "đỉnh trong vẫn cong");
            }
        }
        eprintln!("tc luot {luot}: so_tam {}, dinh moi tren mep ho {so}", b.tam.len());
        assert!(so > 0);
    }
}
