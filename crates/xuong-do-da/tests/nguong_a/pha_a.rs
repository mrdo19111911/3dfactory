//! Phá thử bảng MỚI (mức A3–A7) bằng biến dạng lưới thật (Antonia + app + GOC_GON[+CAI], LBS, thước cổng).
//! Mỗi phép: nhiều vị trí; "BẮT" = chỉ số VỪA chuyển đạt → trượt; "sẵn" = trượt từ trước; "lọt" = không trượt.
use super::ctx::{Ca, Ctx};
use super::pha::{lat_mang, mang, tam_c, tam_xau};
use std::fmt::Write;
use xuong_do_da::kieu::*;
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_kieu::kieu::*;

/// Kết quả 1 phép trên nhiều vị trí: (bắt, sẵn, lọt) theo bảng cũ và mới.
#[derive(Default, Clone, Copy)]
pub struct Dem {
    pub cu: [u32; 3],
    pub moi: [u32; 3],
}

fn ng(cx: &Ctx, ca: &Ca, b: BangP) -> Nguong {
    nhan_mm(&nguong_p_o(b, &ca.ten, &ca.vrm), cx.s)
}

fn co(l: &[String], p: &str) -> bool {
    l.iter().any(|x| x.starts_with(p))
}

/// Ghi nhận một vị trí: `p` = tiền tố chỉ số; g = ChiSo trước, x = sau.
fn ghi(d: &mut Dem, cx: &Ctx, ca: &Ca, g: &ChiSo, x: &ChiSo, p: &str) {
    for (k, b) in [(0, BangP::Cu), (1, BangP::Moi)] {
        let n = ng(cx, ca, b);
        let c = match (co(&kiem(g, &n), p), co(&kiem(x, &n), p)) {
            (false, true) => 0,
            (true, _) => 1,
            _ => 2,
        };
        if k == 0 { d.cu[c] += 1 } else { d.moi[c] += 1 }
    }
}

/// Tối đa `k` hạt giống cách nhau ≥ 20 mm·s, xa tam giác xấu sẵn có, mảng `n` đủ tam giác.
fn hat(cx: &Ctx, ca: &Ca, n: usize, k: usize) -> Vec<usize> {
    let t = &ca.vd.tam_nhom;
    let xau = tam_xau(cx, ca, &ca.d);
    let mut ds: Vec<(usize, f32)> = (0..t.len()).map(|q| (q, xau.iter().map(|x| x.distance(tam_c(&ca.d, t[q]))).fold(1.0f32, f32::min))).collect();
    ds.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut ra: Vec<usize> = Vec::new();
    for (q, _) in ds.into_iter().take(600) {
        let c = tam_c(&ca.d, t[q]);
        if ra.len() < k && (k > 100 || ra.iter().all(|&r| tam_c(&ca.d, t[r]).distance(c) > 0.02 * cx.s)) && mang(t, q, n).len() == n {
            ra.push(q);
        }
    }
    ra
}

/// (b) lật mảng `n` tam giác ở `k` vị trí; chỉ số "lat".
pub fn lat(cx: &Ctx, t: &str, v: &str, n: usize, k: usize) -> (Dem, usize, u32) {
    let ca = cx.ca(t, v);
    let g = cx.pose0(&ca);
    let mut d = Dem::default();
    let hs = hat(cx, &ca, n, k);
    for &h in &hs {
        let x = cx.do_ca(&ca, &lat_mang(&ca, h, n));
        ghi(&mut d, cx, &ca, &g.cs, &x.cs, "lat");
    }
    (d, hs.len(), g.cs.lat)
}

fn phap(cx: &Ctx, d: &[Vec3]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; d.len()];
    for t in &cx.nvk.tam {
        let f = (d[t[1] as usize] - d[t[0] as usize]).cross(d[t[2] as usize] - d[t[0] as usize]);
        t.iter().for_each(|&i| n[i as usize] += f);
    }
    let vol: f32 = cx.nvk.tam.iter().map(|t| cx.nvk.dinh[t[0] as usize].dot(cx.nvk.dinh[t[1] as usize].cross(cx.nvk.dinh[t[2] as usize]))).sum();
    let dau = if vol >= 0.0 { 1.0 } else { -1.0 };
    n.iter().map(|x| x.normalize_or_zero() * dau).collect()
}

/// Tâm phồng/lõm: `k` đỉnh của vùng rải xa nhau nhất (lấy mẫu xa nhất).
fn tam_phong(ca: &Ca, k: usize) -> Vec<usize> {
    let mut dinh: Vec<usize> = ca.vd.tam_nhom.iter().flatten().map(|&x| x as usize).collect();
    dinh.sort_unstable();
    dinh.dedup();
    let mut ra = vec![dinh[0]];
    while ra.len() < k {
        let tot = *dinh.iter().max_by(|&&a, &&b| {
            let f = |x: usize| ra.iter().map(|&r| ca.d[x].distance(ca.d[r])).fold(f32::MAX, f32::min);
            f(a).partial_cmp(&f(b)).unwrap()
        }).unwrap();
        ra.push(tot);
    }
    ra
}

/// (d) phồng (a > 0) / lõm (a < 0) `a` mm·s dạng chuông ρ = 30 mm·s ở `k` tâm; chỉ số `p` ("loi"/"lom"/"v_").
pub fn phong(cx: &Ctx, t: &str, v: &str, a: f32, k: usize, p: &str) -> (Dem, usize, f32) {
    let ca = cx.ca(t, v);
    let g = cx.pose0(&ca);
    let (nm, rho) = (phap(cx, &ca.d), 0.03 * cx.s);
    let (mut d, mut cuc) = (Dem::default(), 0.0f32);
    let tams = tam_phong(&ca, k);
    for &tam in &tams {
        let moi: Vec<Vec3> = ca.d.iter().zip(&nm).map(|(&p0, &q)| {
            let r = p0.distance(ca.d[tam]);
            if r < rho { p0 + q * (a * cx.s / 1000.0) * (1.0 - (r / rho).powi(2)).powi(2) } else { p0 }
        }).collect();
        let x = cx.do_ca(&ca, &moi);
        cuc = cuc.max(if p == "v_" { x.cs.v_v0 } else if a > 0.0 { x.cs.loi_mm } else { -x.cs.lom_mm });
        ghi(&mut d, cx, &ca, &g.cs, &x.cs, p);
    }
    (d, tams.len(), cuc)
}

/// (c) cẳng xuyên đùi ở gối 120: tịnh tiến mảng `n` tam giác để đỉnh hạt giống sâu `dep` mm dưới da đối diện (cặp gần nhất).
pub fn xuyen(cx: &Ctx, t: &str, v: &str, n: usize, dep: f32, k: usize) -> (Dem, usize) {
    let ca = cx.ca(t, v);
    let g = cx.pose0(&ca);
    let nm = phap(cx, &ca.d);
    let tn = &ca.vd.tam_nhom;
    let mut d = Dem::default();
    let (mut dung, mut cho) = (0, Vec::<usize>::new());
    for h in hat(cx, &ca, n, 400) {
        let v0 = tn[h][0] as usize;
        let doi = (0..cx.nvk.dinh.len()).filter(|&u| {
            ca.d[u].distance(ca.d[v0]) < 0.08 && cx.nvk.dinh[u].distance(cx.nvk.dinh[v0]) > 0.06 * cx.s && nm[v0].dot(nm[u]) < -0.3 && (ca.d[v0] - ca.d[u]).dot(nm[u]) > 0.0
        }).min_by(|&a, &b| ca.d[a].distance(ca.d[v0]).partial_cmp(&ca.d[b].distance(ca.d[v0])).unwrap());
        let (true, Some(u)) = (dung < k, doi) else { continue };
        if cho.iter().any(|&r: &usize| tam_c(&ca.d, tn[r]).distance(tam_c(&ca.d, tn[h])) < 0.02 * cx.s) {
            continue;
        }
        cho.push(h);
        dung += 1;
        let mut dv: Vec<u32> = mang(tn, h, n).iter().flat_map(|&q| tn[q]).collect();
        dv.sort_unstable();
        dv.dedup();
        let dich = ca.d[u] - nm[u] * (dep * cx.s / 1000.0) - ca.d[v0];
        let mut moi = ca.d.clone();
        dv.iter().for_each(|&i| moi[i as usize] += dich);
        ghi(&mut d, cx, &ca, &g.cs, &cx.do_ca(&ca, &moi).cs, "xuyen");
    }
    (d, dung)
}

pub fn dong(s: &mut String, ten: &str, d: Dem, so: usize, them: &str) {
    let f = |x: [u32; 3]| format!("bắt {} / sẵn {} / lọt {}", x[0], x[1], x[2]);
    let _ = writeln!(s, "| {ten} | {so} | {} | {} | {them} |", f(d.cu), f(d.moi));
}
