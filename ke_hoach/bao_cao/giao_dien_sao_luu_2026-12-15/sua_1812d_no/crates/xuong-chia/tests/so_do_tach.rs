//! T-2 (dot_1812d): `so_do_tach(..).vuot(ts)` khớp lượt 1 của `lap_bang`; "tới hết" trên lưới cong.
mod chung;
use chung::*;
use glam::Vec3;
use xuong_chia::{lap_bang, so_do_tach, ThamSo};

fn tru(n: usize) -> Luoi {
    let m = 2 * n;
    let mut p = Vec::new();
    for j in 0..=n {
        for i in 0..m {
            let a = i as f32 / m as f32 * std::f32::consts::TAU;
            p.push(Vec3::new(a.cos() * (1.0 + 0.2 * (j as f32).sin()), a.sin(), j as f32 / n as f32));
        }
    }
    let id = |i: usize, j: usize| (j * m + i % m) as u32;
    let mut f = Vec::new();
    for j in 0..n {
        for i in 0..m {
            f.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
            f.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
        }
    }
    (p, f)
}

fn luoi_thu() -> Vec<(&'static str, Luoi)> {
    vec![
        ("cau3", cau(3)),
        ("tru", tru(12)),
        ("song", o_vuong(16, |x, y| 0.3 * (4.0 * x).sin() * (5.0 * y).cos())),
    ]
}

fn tham_so(goc: f32, canh: f32, luot: u8) -> ThamSo {
    ThamSo { goc_do: goc, canh_nho_nhat: canh, so_luot: luot, ..ThamSo::default() }
}

#[test]
fn a_b_khop_luot_mot() {
    for (ten, l) in luoi_thu() {
        for (g, c) in [(5.0, 0.005), (10.0, 0.02), (20.0, 0.001), (1.0, 0.1)] {
            let t = tham_so(g, c, 1);
            let v = so_do_tach(&l.0, &l.1, &t).vuot(&t);
            assert_eq!(v.len(), l.1.len());
            let b = lap_bang(&l.0, &l.1, &t);
            assert_eq!(v.iter().any(|&x| x), !b.khong_chia(), "{ten} g={g} c={c}");
            let mut chia = vec![false; l.1.len()];
            b.goc.iter().enumerate().for_each(|(i, &g)| chia[g as usize] |= b.tam[i] != l.1[g as usize]);
            let co_chia = (0..l.1.len()).filter(|&t| chia[t]).count();
            for (t, &x) in v.iter().enumerate() {
                assert!(!x || chia[t], "{ten} g={g} c={c}: tam giac {t} vuot nhung khong bi chia");
            }
            eprintln!("{ten} g={g} c={c}: vuot {} / bi chia {co_chia}", v.iter().filter(|&&x| x).count());
        }
    }
}

#[test]
fn c_toi_het() {
    for (ten, l) in luoi_thu() {
        for (g, c) in [(8.0, 0.01), (15.0, 0.02), (5.0, 0.005)] {
            let t = tham_so(g, c, 12);
            let b = lap_bang(&l.0, &l.1, &t);
            let (mut p, mut n) = (Vec::new(), Vec::new());
            b.dat_dinh(&l.0, &vec![Vec3::ZERO; l.0.len()], &mut p, &mut n);
            let con = so_do_tach(&p, &b.tam, &t).vuot(&t);
            let con_lai = con.iter().filter(|&&x| x).count();
            eprintln!("{ten} g={g} c={c}: {} -> {} tam giac, con vuot {con_lai}", l.1.len(), b.tam.len());
            assert!(b.tam.len() < t.tam_toi_da);
            assert_eq!(con_lai, 0, "{ten} g={g} c={c}");
        }
    }
}

#[test]
fn d_tat_dinh_va_doc_lap() {
    let l = cau(3);
    let t = tham_so(5.0, 0.005, 1);
    let (s1, s2) = (so_do_tach(&l.0, &l.1, &t), so_do_tach(&l.0, &l.1, &t));
    assert_eq!(s1, s2);
    let v = s1.vuot(&t);
    assert_eq!(v, s1.vuot(&t));
    let khac = ThamSo { so_luot: 12, tam_toi_da: 10, ..t };
    assert_eq!(v, s1.vuot(&khac));
    assert!(v.iter().any(|&x| x));
    assert!(so_do_tach(&[], &[], &t).vuot(&t).is_empty());
}

#[test]
fn e_tran_nho_cham_tran() {
    let l = cau(3);
    let t = tham_so(5.0, 0.005, 12);
    let n = l.1.len();
    let nho = ThamSo { tam_toi_da: n * 3, ..t };
    let b = lap_bang(&l.0, &l.1, &nho);
    assert!(b.cham_tran);
    assert!(b.tam.len() <= nho.tam_toi_da);
    let (mut p, mut nn) = (Vec::new(), Vec::new());
    b.dat_dinh(&l.0, &vec![Vec3::ZERO; l.0.len()], &mut p, &mut nn);
    assert!(so_do_tach(&p, &b.tam, &t).vuot(&t).iter().any(|&x| x), "chạm trần mà không còn tam giác vượt");
    // trần mặc định: không chạm trần
    let t8 = tham_so(8.0, 0.01, 12);
    assert!(!lap_bang(&l.0, &l.1, &t8).cham_tran);
    // không có gì để chia (ngưỡng góc lớn): không bật cờ dù trần nhỏ
    let khong = ThamSo { goc_do: 179.0, tam_toi_da: 1, ..t };
    assert!(!lap_bang(&l.0, &l.1, &khong).cham_tran);
}

#[test]
fn f_tam_gap_nep_toi_het_tat_dinh() {
    let zig = |x: f32, y: f32| 0.6 * (2.0 * ((3.0 * x).fract() - 0.5).abs()) + 0.2 * (7.0 * x).sin() * (6.0 * y).cos();
    let l = o_vuong(18, zig); // cạnh gãy > 60° + mép mở
    let t = tham_so(20.0, 0.03, 12);
    let (b1, b2) = (lap_bang(&l.0, &l.1, &t), lap_bang(&l.0, &l.1, &t));
    assert_eq!((&b1.tam, &b1.goc, &b1.cha), (&b2.tam, &b2.goc, &b2.cha));
    assert!(!b1.cham_tran);
    assert!(b1.tam.len() > l.1.len() && b1.tam.len() < t.tam_toi_da);
    let (mut p, mut n) = (Vec::new(), Vec::new());
    b1.dat_dinh(&l.0, &vec![Vec3::ZERO; l.0.len()], &mut p, &mut n);
    let con = so_do_tach(&p, &b1.tam, &t).vuot(&t).iter().filter(|&&x| x).count();
    eprintln!("tam gap: {} -> {} tam giac, con vuot {con}", l.1.len(), b1.tam.len());
    assert_eq!(con, 0);
}
