//! Kiểm độc lập DONG-3.4 (agent kiểm): `goi_tru` — bật: góc gối tuyệt đối chân trụ ở u ∈ [0,10; 0,30] trong [1°; 6°] (sải ≤ 0,65 m ≈ 0,79 × dài
//! chân; sải dài hơn là TỒN), gia tốc hông ≤ 1,2 × lúc tắt, T-trượt/T-chìm/T-lặp giữ; tắt: gối Python (15–23°) và bằng bản mặc định. Tự đo bằng FK lõi.
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_tac::di_bo::di_bo;
use xuong_dong_tac::kieu::*;

fn goc_goi(k: &BoKhung, cd: &ChuyenDong, f: usize, b: Ben) -> f64 {
    let w = the_gioi_d(k, cd, f);
    let p = |t: TenVrm| w[k.vrm_xuong(theo_ben(b, t)).unwrap()].w_axis.truncate();
    let (u, v) = (p(TenVrm::LeftLowerLeg) - p(TenVrm::LeftUpperLeg), p(TenVrm::LeftFoot) - p(TenVrm::LeftLowerLeg));
    u.cross(v).length().atan2(u.dot(v)).to_degrees()
}
/// (nhỏ nhất, lớn nhất) góc gối chân TRÁI (pha trụ u = f/F) và PHẢI (u = f/F + 0,5) ở u ∈ [0,10; 0,30].
fn cua_so(k: &BoKhung, cd: &ChuyenDong) -> (f64, f64) {
    let n = cd.so_khung;
    let (mut lo, mut hi) = (f64::MAX, 0f64);
    for f in 0..n {
        for (b, lech) in [(Ben::Trai, 0.0), (Ben::Phai, 0.5)] {
            let u = (f as f64 / n as f64 + lech).rem_euclid(1.0);
            if (0.10..=0.30).contains(&u) {
                let g = goc_goi(k, cd, f, b);
                lo = lo.min(g);
                hi = hi.max(g);
            }
        }
    }
    (lo, hi)
}
fn gia_toc_hong(k: &BoKhung, cd: &ChuyenDong) -> f64 {
    let i = k.vrm_xuong(TenVrm::Hips).unwrap();
    let p: Vec<V3> = (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f)[i].w_axis.truncate()).collect();
    let n = p.len();
    let fps = cd.fps as f64;
    (0..n).map(|f| (p[(f + 1) % n] - p[f] * 2.0 + p[(f + n - 1) % n]).length() * fps * fps).fold(0.0, f64::max)
}

#[test]
fn goi_tru_luoi_sai_buoc_va_gia_toc_hong() {
    let k = khung_gia(0, true, &[]);
    let chan = 0.82045;
    println!("sải | gối mặc định (tắt) [lo,hi] | gối BẬT [lo,hi] | gia tốc hông tắt → bật (tỉ số) | T-trượt/T-chìm/T-lặp bật");
    let mut ton = vec![];
    for sb in [0.40, 0.50, 0.55, 0.60, 0.65, 0.70, 0.75, 0.85] {
        for tc in [true, false] {
            let mk = |goi| di_bo(&k, &ThamSoDiBo { toc_do: 1.2, sai_buoc: sb, fps: 30.0, tai_cho: tc, goi_tru: goi }).unwrap();
            let (tat, bat) = (mk(false), mk(true));
            let (g0, g1) = (cua_so(&k, &tat.cd), cua_so(&k, &bat.cd));
            let (a0, a1) = (gia_toc_hong(&k, &tat.cd), gia_toc_hong(&k, &bat.cd));
            let (t, c, l) = (do_truot(&k, &bat), do_chim(&k, &bat.cd), do_lap(&k, &bat.cd));
            if tc { println!("{sb:.2} ({:.2}×chân) | [{:.1}, {:.1}] | [{:.2}, {:.2}] | {a0:.2} → {a1:.2} ({:.2}×) | {t:.3} mm, {c:.3} mm, {l:.3}", sb / chan, g0.0, g0.1, g1.0, g1.1, a1 / a0.max(1e-9)); }
            if sb <= 0.65 + 1e-9 {
                assert!(g1.0 >= 1.0 - 1e-6 && g1.1 <= 6.0 + 1e-6, "sải {sb}: gối bật [{:.2}, {:.2}]", g1.0, g1.1);
                assert!(a1 <= 1.2 * a0 + 1e-9, "sải {sb}: gia tốc hông {a1} > 1,2 × {a0}");
                assert!(t <= 1.0 && c >= -0.5 && l <= 1.5, "sải {sb}: trượt {t} chìm {c} lặp {l}");
                assert!(g0.0 >= 10.0, "tắt: gối Python ≥ 10° ({:.1})", g0.0);
            } else if tc {
                ton.push((sb, g1.0, g1.1, a1 / a0.max(1e-9), t, c, l));
            }
        }
    }
    for x in &ton { println!("TỒN sải {:.2}: gối [{:.2}, {:.2}], hông ×{:.2}, trượt {:.3}, chìm {:.3}, lặp {:.3}", x.0, x.1, x.2, x.3, x.4, x.5, x.6); }
}

#[test]
fn tat_la_mac_dinh_va_ca_xau() {
    let k = khung_gia(0, true, &[]);
    let (a, b) = (di_bo(&k, &ThamSoDiBo::default()).unwrap(), di_bo(&k, &ThamSoDiBo { goi_tru: false, ..Default::default() }).unwrap());
    assert!(a.cd.xoay.iter().zip(&b.cd.xoay).all(|(x, y)| x.to_array().map(f32::to_bits) == y.to_array().map(f32::to_bits)), "tắt = mặc định từng bit");
    // goi_tru qua ThamSo (bộ sinh): bật/tắt khác nhau, tham số ngoài [0,1] → Err.
    let bs = DiBo;
    let bat = bs.sinh(&k, &ThamSo::moi(30.0).dat("goi_tru", 1.0)).unwrap();
    let tat = bs.sinh(&k, &ThamSo::moi(30.0).dat("goi_tru", 0.0)).unwrap();
    assert_ne!(bat.cd.xoay, tat.cd.xoay);
    assert!(bs.sinh(&k, &ThamSo::moi(30.0).dat("goi_tru", 2.0)).is_err());
    // Thiếu Toes/ngón vẫn chạy với goi_tru; ca khung khác.
    for kk in [khung_gia(2, false, &[TenVrm::LeftToes, TenVrm::RightToes]), khung_gia(5, true, &[])] {
        assert!(di_bo(&kk, &ThamSoDiBo { goi_tru: true, ..Default::default() }).is_ok());
    }
}
