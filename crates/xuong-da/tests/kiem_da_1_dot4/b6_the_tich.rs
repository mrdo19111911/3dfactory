//! (B6) DA-1.6: ống 2 xương gập 90/120° — thể tích ống kín tự viết, V/V0 và lồi của CoR / LBS / DQS.

use crate::b_cor::{cor, lbs, ma_khop};
use std::f64::consts::PI;
use xuong_da::gia;
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DQuat, DVec3};

/// Thể tích ống kín: Σ det/6 trên thân + nắp quạt hai đầu (tự viết, gốc tại trọng tâm lưới).
fn v_ong(p: &[Vec3]) -> f64 {
    let o: DVec3 = p.iter().map(|q| q.as_dvec3()).sum::<DVec3>() / p.len() as f64;
    let d = |i: usize| p[i].as_dvec3() - o;
    let mut v = 0.0;
    for t in gia::tam_ong() {
        v += d(t[0] as usize).dot(d(t[1] as usize).cross(d(t[2] as usize)));
    }
    for (tang, ra) in [(0usize, false), (gia::SO_TANG - 1, true)] {
        let id = |j: usize| tang * gia::SO_VONG + j % gia::SO_VONG;
        let c: DVec3 = (0..gia::SO_VONG).map(|j| d(id(j))).sum::<DVec3>() / gia::SO_VONG as f64;
        for j in 0..gia::SO_VONG {
            let (a, b) = if ra { (d(id(j)), d(id(j + 1))) } else { (d(id(j + 1)), d(id(j))) };
            v += c.dot(a.cross(b));
        }
    }
    (v / 6.0).abs()
}

/// (B6) Ống 2 xương gập 90/120° quanh khớp: V/V0 và lồi (khoảng cách tới trục gãy − r) của CoR, LBS, DQS (in) — CoR ≥ 0,97 và lồi ≤ 0,2·r.
#[test]
fn b6_gap_v_va_loi() {
    let nv = gia::ong_2_xuong();
    let v0 = v_ong(&nv.dinh);
    let j = nv.khung.xuong[1].nghi.w_axis.truncate().as_dvec3();
    for g in [90.0f64, 120.0] {
        let q = DQuat::from_rotation_z(g * PI / 180.0);
        let ma = ma_khop(&nv, q);
        let b = j + q * DVec3::new(gia::DAI as f64 / 2.0, 0.0, 0.0);
        let a = DVec3::new(0.0, gia::CAO as f64, 0.0);
        let doan = |p: DVec3, u: DVec3, w: DVec3| { let uw = w - u; let t = ((p - u).dot(uw) / uw.length_squared()).clamp(0.0, 1.0); (p - (u + uw * t)).length() };
        let mut dong = Vec::new();
        for (ten, ra) in [("CoR", cor(&nv, &ma)), ("LBS", lbs(&nv, &ma)), ("DQS", { let mut r = vec![Vec3::ZERO; nv.dinh.len()]; dqs_csr(nv.da.as_ref().unwrap(), &ma, &nv.dinh, &mut r); r })] {
            let loi = ra.iter().map(|p| doan(p.as_dvec3(), a, j).min(doan(p.as_dvec3(), j, b)) - gia::BAN_KINH as f64).fold(f64::MIN, f64::max) / gia::BAN_KINH as f64;
            let vv = v_ong(&ra) / v0;
            dong.push(format!("{ten} V/V0 {vv:.4} lồi {loi:.3}·r"));
            if ten == "CoR" && g == 120.0 {
                assert!(vv >= 0.97 && loi <= 0.2, "CoR gập 120: {vv} {loi}");
            }
        }
        println!("gập {g}°: {}", dong.join("; "));
    }
}
