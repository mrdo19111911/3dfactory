//! (N1) Bảng ngưỡng đối chiếu 02_da.md (DA-3.14).

use super::kiem_dot4::bang::*;
use xuong_do_da::kieu::*;
use xuong_do_da::nguong::{nguong, nguong_chung, CHUA_CO_NEN};
use xuong_do_da::tu_the_chuan::TEN_17;

fn so_u(x: Option<u32>) -> i32 { x.map_or(-1, |v| v as i32) }
fn gan_f(a: Option<f32>, b: f32) -> bool {
    if b.is_nan() { a.is_none() } else { a.is_some_and(|x| (x - b).abs() <= 1e-5) }
}

/// (N1) 17 tư thế × {N, P} không panic; 12 tư thế có nền: từng ô P trùng bảng chép tay; từng ô N hợp luật
/// ("không tệ hơn nền quá 5 % / 1 đơn vị đếm": nền tự đạt, không lỏng hơn nền×1,05 + 1 đơn vị).
#[test]
fn n1_bang_nguong_doi_chieu_02_da() {
    let (mut o_p, mut o_n) = (0, 0);
    for t in TEN_17 {
        let _ = (nguong(t, CapCong::N), nguong(t, CapCong::P));
    }
    for (t, tol, d, loi, lom) in P {
        let g = nguong(t, CapCong::P);
        assert!((g.v_min.unwrap() - (1.0 - tol)).abs() < 1e-5 && (g.v_max.unwrap() - (1.0 + tol)).abs() < 1e-5, "P {t} V");
        let dem = [g.lat_max, g.xuyen_max, g.nep_max, g.gian2_max, g.bep05_max].map(so_u);
        assert_eq!(dem, d, "P {t} đếm");
        assert!(gan_f(g.loi_max_mm, loi) && gan_f(g.lom_min_mm, lom), "P {t} lồi/lõm {g:?}");
        o_p += 9;
    }
    for n in &NEN {
        let g = nguong(n.ten, CapCong::N);
        let (vmin, vmax) = (g.v_min.unwrap(), g.v_max.unwrap());
        assert!(vmin <= n.v && n.v <= vmax, "N {} nền V {} ngoài [{vmin},{vmax}]", n.ten, n.v);
        let d = (n.v - 1.0).abs();
        assert!(vmax - 1.0 <= d * 1.05 + 0.002 && 1.0 - vmin <= d * 1.05 + 0.002, "N {} V lỏng quá", n.ten);
        let dem = [g.lat_max, g.xuyen_max, g.nep_max, g.gian2_max, g.bep05_max];
        for (i, (th, &b)) in dem.iter().zip(&n.d).enumerate() {
            match (th, b) {
                (None, -1) => {}
                (Some(m), b) if b >= 0 => assert!(*m as i32 >= b && (*m as f64) <= b as f64 * 1.05 + 1.0 + 1e-9, "N {} đếm[{i}] nền {b} ngưỡng {m}", n.ten),
                _ => panic!("N {} đếm[{i}] nền {b} ngưỡng {th:?}", n.ten),
            }
        }
        match (g.loi_max_mm, n.loi) {
            (None, l) => assert!(l.is_nan(), "N {} thiếu lồi", n.ten),
            (Some(m), l) => assert!(m >= l && m <= l.abs() * 1.05 + 0.2, "N {} lồi nền {l} ngưỡng {m}", n.ten),
        }
        match (g.lom_min_mm, n.lom) {
            (None, l) => assert!(l.is_nan(), "N {} thiếu lõm", n.ten),
            (Some(m), l) => assert!(m <= l && m >= -(l.abs() * 1.05 + 0.2), "N {} lõm nền {l} ngưỡng {m}", n.ten),
        }
        o_n += 9;
    }
    for t in CHUA_CO_NEN {
        assert_eq!(nguong(t, CapCong::N), Nguong::default(), "{t}");
        assert!(TEN_17.contains(&t));
    }
    assert_eq!(nguong("khong_co", CapCong::P), Nguong::default());
    let c = nguong_chung(CapCong::P);
    assert_eq!((c.lech_trai_phai_mm, c.the_tich_than, c.cat_k, c.cat_k_w_max, c.cat_k_lech_mm), (Some(0.05), Some(0.02), Some(4), Some(0.05), Some(1.0))); // w cắt 0,03 -> 0,05: người dùng quyết 2026-12-10 (k=6 đo 3,94 %)
    println!("N1: đối chiếu {o_p} ô P + {o_n} ô N = {} ô; 5/17 tư thế chưa có nền N", o_p + o_n);
}
