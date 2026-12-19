//! Da váy theo chuỗi lò xo (VAI-3.4). Đỉnh có góc θ quanh trục váy và độ sâu s (trắc địa từ eo):
//! - theo GÓC: trộn tuyến tính giữa hai chuỗi kề trên vòng (góc tâm chuỗi tăng dần, nối vòng qua ±π) — mép
//!   giữa hai chuỗi không bị xé như chia cứng theo cụm;
//! - theo ĐỘ SÂU (trong mỗi chuỗi, như `xuong_toc::da_toc`): u = s/D·N, "lều" tâm Hips ở u = 0, đốt k ở
//!   u = k + ½; u ≥ N − ½ → đốt cuối.
//!
//! Mỗi hàng ≤ 4 xương, cộng f64, chuẩn hoá, giảm dần (hoà → chỉ số nhỏ); độ sâu không hữu hạn → Hips = 1.
//! O(n log m) (tìm chuỗi kề bằng chia đôi). Tất định.

use crate::kieu::Da;
use std::f64::consts::TAU;

/// Hàng lều theo độ sâu của một chuỗi (`xs` = xương gộp của chuỗi, `d` = độ sâu max), nhân hệ số `he`.
fn leu(s: f64, d: f64, xs: &[usize], hong: usize, he: f64, ra: &mut Vec<(u32, f64)>) {
    let nd = xs.len();
    let u = if d > 0.0 { (s / d).clamp(0.0, 1.0) * nd as f64 } else { 0.0 };
    if u <= 0.5 {
        ra.push((hong as u32, he * (1.0 - 2.0 * u)));
        ra.push((xs[0] as u32, he * 2.0 * u));
    } else if u >= nd as f64 - 0.5 {
        ra.push((xs[nd - 1] as u32, he));
    } else {
        let k = ((u - 0.5).floor() as usize).min(nd - 2);
        let f = u - 0.5 - k as f64;
        ra.push((xs[k] as u32, he * (1.0 - f)));
        ra.push((xs[k + 1] as u32, he * f));
    }
}

/// Da của váy. `goc[v]`, `do_sau[v]` mỗi đỉnh; chuỗi j: góc tâm `goc_chuoi[j]` (TĂNG dần, trong (−π, π]),
/// độ sâu max `d_max[j]`, xương gộp `chuoi[j]` (khác rỗng). `hong` = xương Hips (gộp = chỉ số thân).
pub fn da_vay(goc: &[f32], do_sau: &[f32], goc_chuoi: &[f32], d_max: &[f32], chuoi: &[Vec<usize>], hong: usize) -> Da {
    let m = chuoi.len();
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    let mut hang: Vec<(u32, f64)> = Vec::with_capacity(8);
    for (&t, &s) in goc.iter().zip(do_sau) {
        hang.clear();
        if m == 0 || !s.is_finite() || !t.is_finite() {
            hang.push((hong as u32, 1.0));
        } else {
            // j0 = chuỗi cuối có góc tâm ≤ t (vòng: t nhỏ hơn mọi tâm → chuỗi cuối).
            let p = goc_chuoi.partition_point(|&g| g <= t);
            let j0 = if p == 0 { m - 1 } else { p - 1 };
            let j1 = (j0 + 1) % m;
            let (g0, g1) = (goc_chuoi[j0] as f64, goc_chuoi[j1] as f64);
            let (khoang, tu) = ((g1 - g0).rem_euclid(TAU), (t as f64 - g0).rem_euclid(TAU));
            let f = if m == 1 || khoang <= 0.0 { 0.0 } else { (tu / khoang).clamp(0.0, 1.0) };
            leu(s as f64, d_max[j0] as f64, &chuoi[j0], hong, 1.0 - f, &mut hang);
            if f > 0.0 {
                leu(s as f64, d_max[j1] as f64, &chuoi[j1], hong, f, &mut hang);
            }
        }
        dong_hang(&mut hang, &mut da);
    }
    da
}

/// Gộp theo xương, bỏ ≤ 0, xếp giảm dần (hoà → chỉ số nhỏ), giữ ≤ 4, chuẩn hoá, ghi vào CSR.
fn dong_hang(h: &mut [(u32, f64)], da: &mut Da) {
    h.sort_unstable_by_key(|x| x.0);
    let mut gop: Vec<(u32, f64)> = Vec::with_capacity(h.len());
    for &(b, w) in h.iter() {
        match gop.last_mut() {
            Some(x) if x.0 == b => x.1 += w,
            _ => gop.push((b, w)),
        }
    }
    gop.retain(|x| x.1 > 0.0);
    gop.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    gop.truncate(4);
    let tong: f64 = gop.iter().map(|x| x.1).sum();
    for (b, w) in gop {
        da.xuong.push(b);
        da.trong_so.push((w / tong) as f32);
    }
    da.con_tro.push(da.xuong.len() as u32);
}
