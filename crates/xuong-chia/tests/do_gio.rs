//! Test 11: đo giờ trên lưới ~120.000 tam giác có độ cong. Chạy:
//! `cargo test --offline -p xuong-chia --profile thu --test do_gio -- --ignored --nocapture`
mod chung;
use chung::*;
use glam::Vec3;
use std::time::Instant;
use xuong_chia::{lap_bang, ThamSo};

#[test]
#[ignore]
fn t11_do_gio_120k() {
    // Mặt lượn sóng 245×245 ô (1 m², sóng ngắn ở một nửa) + nhiễu nhỏ tất định.
    let mut l = o_vuong(245, |x, y| {
        let song = 0.06 * (x * 40.0).sin() * (y * 30.0).cos() * (x * 2.0).clamp(0.0, 1.0);
        song + 0.0004 * ((x * 9173.0 + y * 7919.0).sin())
    });
    // Tách đôi 3 cột đỉnh như đường may UV.
    let n = 245;
    let them: Vec<(usize, usize)> = (0..l.1.len())
        .flat_map(|c| (0..3).map(move |k| (c, k)))
        .collect();
    let mut moi = std::collections::HashMap::new();
    for (c, k) in them {
        let v = l.1[c][k] as usize;
        if (c / 2) % n >= 60 && [60, 120, 180].contains(&(v % (n + 1))) && (c / 2) % n >= v % (n + 1) {
            let p = l.0[v];
            l.1[c][k] = *moi.entry(v).or_insert_with(|| {
                l.0.push(p);
                l.0.len() as u32 - 1
            });
        }
    }
    eprintln!("vao: {} tam giac, {} dinh", l.1.len(), l.0.len());
    let phap = vec![Vec3::Z; l.0.len()];
    for (goc_do, luot) in [(15.0, 1u8), (15.0, 2), (15.0, 3), (5.0, 1), (5.0, 2), (5.0, 3)] {
        let ts = ThamSo { so_luot: luot, goc_do, ..ThamSo::default() };
        let mut tot = f64::MAX;
        let mut b = lap_bang(&l.0, &l.1, &ts);
        for _ in 0..3 {
            let t = Instant::now();
            b = lap_bang(&l.0, &l.1, &ts);
            tot = tot.min(t.elapsed().as_secs_f64() * 1e3);
        }
        let (mut p, mut q) = (Vec::new(), Vec::new());
        b.dat_dinh(&l.0, &phap, &mut p, &mut q);
        let mut tot_dat = f64::MAX;
        for _ in 0..5 {
            let t = Instant::now();
            b.dat_dinh(&l.0, &phap, &mut p, &mut q);
            tot_dat = tot_dat.min(t.elapsed().as_secs_f64() * 1e3);
        }
        let (mot, _, ba, lap) = dem_canh(&p, &b.tam);
        eprintln!(
            "goc {goc_do}, {luot} luot: lap_bang {tot:.1} ms, dat_dinh {tot_dat:.2} ms, tam {} -> {}, dinh {} -> {}, canh mep {mot} (mep vuong bi chia them), canh 3+ {ba}, huong lap {lap}",
            l.1.len(), b.tam.len(), l.0.len(), b.so_dinh()
        );
    }
}
