//! Độ sâu dọc sợi (phần trong của `chan_toc`): trường hướng sợi + vận chuyển ngược dòng. Xem `chan_toc`.

use crate::chan_toc::{canh_bien, so_lop, tam_quanh};
use crate::kieu::LuoiToc;
use std::collections::VecDeque;
use xuong_kieu::kieu::DVec3;

const SO_VONG_LAN: usize = 40;
/// Số lần lặp điểm giữa (hướng tia = trung bình e(v) và e tại điểm cắt).
const SO_LAN_GIUA: usize = 4;

/// Trường hướng sợi (đơn vị hoặc 0): mép bên (cạnh biên nối hai lớp BFS liền nhau) cố định, trong dải = trung bình láng giềng (Jacobi).
pub(crate) fn truong_huong(p: &[DVec3], t: &LuoiToc, ct: &[u32], ke: &[u32], chan: &[bool]) -> Vec<DVec3> {
    let n = p.len();
    let h = so_lop(ct, ke, chan);
    let (mut tong, mut w) = (vec![DVec3::ZERO; n], vec![0f64; n]);
    for (a, b) in canh_bien(t) {
        let (a, b) = (a as usize, b as usize);
        let l = p[a].distance(p[b]);
        if (chan[a] && chan[b]) || !(l > 1e-12) || h[a] == h[b] || h[a].max(h[b]) == u32::MAX {
            continue;
        }
        let (wt, tau) = (1.0, if h[b] > h[a] { (p[b] - p[a]) / l } else { (p[a] - p[b]) / l });
        for v in [a, b] {
            tong[v] += tau * wt;
            w[v] += wt;
        }
    }
    let co_dinh: Vec<bool> = (0..n).map(|v| w[v] >= 0.3 && tong[v].is_finite()).collect();
    let mut e: Vec<DVec3> =
        (0..n).map(|v| if co_dinh[v] { tong[v].normalize_or_zero() } else { DVec3::ZERO }).collect();
    // Pha 1: chỉ láng giềng CÙNG LỚP (cùng mặt cắt) → nội suy giữa hai mép tại đúng mặt cắt đó.
    // Pha 2: đỉnh còn 0 (không có đường cùng lớp tới mép) lấy mọi láng giềng.
    let mut con: Vec<bool> = co_dinh.iter().map(|&c| !c).collect();
    for pha in 0..2 {
        for _ in 0..SO_VONG_LAN {
            let cu = e.clone();
            for v in (0..n).filter(|&v| con[v]) {
                let s: DVec3 = ke[ct[v] as usize..ct[v + 1] as usize].iter()
                    .filter(|&&u| pha == 1 || h[u as usize] == h[v])
                    .map(|&u| cu[u as usize])
                    .sum();
                e[v] = if s.is_finite() { s.normalize_or_zero() } else { DVec3::ZERO };
            }
        }
        (0..n).for_each(|v| con[v] = e[v] == DVec3::ZERO);
    }
    e
}

/// Phụ thuộc của một đỉnh: d(v) = (1−λ)d(a) + λd(b) + them (b = MAX: chỉ a). a = MAX: không có.
#[derive(Clone, Copy)]
struct PhuThuoc { a: u32, b: u32, la: f64, them: f64 }
const KHONG: u32 = u32::MAX;

/// Tìm tam giác ngược dòng của v theo tia −e(v); không có thì đỉnh láng giềng thẳng hàng −e nhất.
fn tim_phu_thuoc(p: &[DVec3], t: &LuoiToc, tv: &[u32], v: usize, e: DVec3) -> PhuThuoc {
    let mut canh = (0.0f64, KHONG, 0.0f64);
    for &j in tv {
        let f = t.tam[j as usize];
        let k = f.iter().position(|&x| x as usize == v).unwrap_or(0);
        let (a, b) = (f[(k + 1) % 3] as usize, f[(k + 2) % 3] as usize);
        if a == v || b == v || a == b {
            continue;
        }
        let (ua, ub) = (p[a] - p[v], p[b] - p[v]);
        let nh = ua.cross(ub).normalize_or_zero();
        let q = -(e - nh * e.dot(nh)).normalize_or_zero();
        if nh == DVec3::ZERO || q == DVec3::ZERO {
            continue;
        }
        if ua.cross(q).dot(nh) >= 0.0 && q.cross(ub).dot(nh) >= 0.0 {
            let mau = (ua - ub).cross(q).dot(nh);
            if mau.abs() > 1e-300 {
                let la = (ua.cross(q).dot(nh) / mau).clamp(0.0, 1.0);
                let them = (ua * (1.0 - la) + ub * la).length();
                if them.is_finite() {
                    return if la < 1e-9 { PhuThuoc { a: a as u32, b: KHONG, la: 0.0, them } }
                    else if la > 1.0 - 1e-9 { PhuThuoc { a: b as u32, b: KHONG, la: 0.0, them } }
                    else { PhuThuoc { a: a as u32, b: b as u32, la, them } };
                }
            }
        }
        for x in [a, b] {
            let r = p[v] - p[x];
            let c = r.normalize_or_zero().dot(e);
            if c > canh.0 {
                canh = (c, x as u32, r.dot(e).max(0.0));
            }
        }
    }
    PhuThuoc { a: canh.1, b: KHONG, la: 0.0, them: canh.2 }
}

/// Vận chuyển độ sâu dọc trường e; `cu` = giá trị vòng trước (dự phòng, quyết định ∞).
pub(crate) fn van_chuyen(p: &[DVec3], t: &LuoiToc, chan: &[bool], e: &[DVec3], cu: &[f64]) -> Vec<f64> {
    let n = p.len();
    let (ctt, tv) = tam_quanh(t, n);
    let pt: Vec<PhuThuoc> = (0..n)
        .map(|v| {
            if chan[v] || !cu[v].is_finite() || e[v] == DVec3::ZERO {
                PhuThuoc { a: KHONG, b: KHONG, la: 0.0, them: 0.0 }
            } else {
                // Hai bước (điểm giữa): hướng = trung bình e(v) và e tại điểm cắt → bám đúng sợi cong.
                let vong = &tv[ctt[v] as usize..ctt[v + 1] as usize];
                let mut q = tim_phu_thuoc(p, t, vong, v, e[v]);
                for _ in 0..SO_LAN_GIUA {
                    let e_cat = match (q.a, q.b) {
                        (KHONG, _) => break,
                        (a, KHONG) => e[a as usize],
                        (a, b) => e[a as usize] * (1.0 - q.la) + e[b as usize] * q.la,
                    };
                    let e2 = (e[v] + e_cat).normalize_or_zero();
                    if e2 == DVec3::ZERO {
                        break;
                    }
                    q = tim_phu_thuoc(p, t, vong, v, e2);
                }
                q
            }
        })
        .collect();
    let deps = |v: usize| [pt[v].a, pt[v].b].into_iter().filter(|&x| x != KHONG).map(|x| x as usize);
    let mut bac = vec![0u32; n];
    let mut ct = vec![0u32; n + 1];
    for v in 0..n {
        for x in deps(v) {
            bac[v] += 1;
            ct[x + 1] += 1;
        }
    }
    (0..n).for_each(|i| ct[i + 1] += ct[i]);
    let (mut vt, mut sau) = (ct.clone(), vec![0u32; ct[n] as usize]);
    for v in 0..n {
        for x in deps(v) {
            sau[vt[x] as usize] = v as u32;
            vt[x] += 1;
        }
    }
    let (mut d, mut xong) = (cu.to_vec(), vec![false; n]);
    let tinh = |v: usize, d: &[f64], xong: &[bool]| -> f64 {
        let g = |x: u32| if xong[x as usize] { d[x as usize] } else { cu[x as usize] };
        let q = pt[v];
        let kq = if chan[v] { 0.0 } else if q.a == KHONG { cu[v] }
            else if q.b == KHONG { g(q.a) + q.them }
            else { (1.0 - q.la) * g(q.a) + q.la * g(q.b) + q.them };
        if kq.is_nan() || !cu[v].is_finite() { cu[v] } else { kq }
    };
    let mut hang: VecDeque<usize> = (0..n).filter(|&v| bac[v] == 0).collect();
    let mut con: Vec<usize> = Vec::new();
    loop {
        while let Some(v) = hang.pop_front() {
            if std::mem::replace(&mut xong[v], true) {
                continue;
            }
            d[v] = tinh(v, &d, &xong);
            for &s in &sau[ct[v] as usize..ct[v + 1] as usize] {
                let s = s as usize;
                if !xong[s] && bac[s] > 0 {
                    bac[s] -= 1;
                    if bac[s] == 0 {
                        hang.push_back(s);
                    }
                }
            }
        }
        // Chu trình: lấy đỉnh chưa xong có giá trị cũ nhỏ nhất, phá vòng.
        if con.is_empty() {
            con = (0..n).filter(|&v| !xong[v]).collect();
            con.sort_by(|&x, &y| cu[x].total_cmp(&cu[y]).then(x.cmp(&y)));
            con.reverse();
        }
        match std::iter::from_fn(|| con.pop()).find(|&v| !xong[v]) {
            Some(v) => hang.push_back(v),
            None => break,
        }
    }
    d
}

