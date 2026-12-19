//! File NHÁP (chẩn đoán giãn lúc viết VAI-1.8) — chờ người dùng cho phép xoá. Test `#[ignore]`.

use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::*;
use xuong_pbd::{dung, gia, so_do};

#[test]
#[ignore = "file nháp chẩn đoán giãn (VAI-1.8), chỉ in số, chờ người dùng cho phép xoá"]
fn chan_doan() {
    let (dinh, tam) = gia::luoi_vuong(20, 0.4, Vec3::new(-0.2, 0.42, -0.2));
    let (mut v, k, u) = dung::dung(&dinh, &tam, 0.2);
    let cau = gia::CauGiai { tam: Vec3::ZERO, r: 0.12 };
    let lay = |s: &str, d: u32| std::env::var(s).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
    let ts = ThamSoVai { buoc_con: lay("BC", 1), vong: lay("VG", 1), ..ThamSoVai::default() };
    let mut bg = BoGiai::default();
    for f in 0..600 {
        let d = bg.buoc(&mut v, &k, &u, &[], &cau, &ts, 1.0 / 60.0).unwrap();
        let s = so_do::do_vai(&v, &k, ts.trong_luc);
        let ym = v.x.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        if f % 15 == 0 || s.gian_max > 2.0 {
            println!("CD f{f}: gian {:.3} tb {:.4} y_min {ym:.3} kep {}", s.gian_max, s.gian_tb, d.kep_uon);
        }
    }
}
