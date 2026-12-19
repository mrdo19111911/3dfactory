//! DỐC tỉ lệ hai chuỗi kề dọc đoạn nối hai gốc (luật chọn của `ke2`, xem đầu `ke2.rs`): `ap_doc` = `ram_doc` từng
//! đỉnh rồi `khuech_tan` phần thay đổi.

use std::collections::HashMap;

use xuong_kieu::kieu::{NhanVat, Vec3};

use super::ke2::{CauHinhKe2, Phan, SO_CHUOI};
use super::nhan::chuoi_ngon;

/// Áp dốc cho mọi đỉnh dính ngón (`p` đang là đích, `goc` = phần gốc), rồi khuếch tán `ram_muot` vòng.
pub(super) fn ap_doc(p: &mut [Option<Phan>], goc: &[Option<Phan>], nv: &NhanVat, ch: &CauHinhKe2) {
    let kh = &nv.khung;
    let mut dau_cua: HashMap<usize, Vec<(Vec3, Vec3)>> = HashMap::new();
    for (v, q) in p.iter_mut().enumerate() {
        let Some(q) = q else { continue };
        let pd = dau_cua.entry(q.ban).or_insert_with(|| {
            chuoi_ngon(kh, q.ban).iter().map(|c| (kh.dau(c[0]), kh.xuong[c[0]].nghi.y_axis.truncate())).collect()
        });
        ram_doc(q, nv.dinh[v], pd, [ch.ram, ch.ram_goc, ch.ram_mu, ch.ram_tran, ch.ram_lech]);
    }
    khuech_tan(p, goc, &nv.tam, ch.ram_muot);
}

/// Dốc: hai chuỗi trội i, j của đỉnh `p` (vị trí nghỉ) chia lại tổng a_i + a_j theo s = vị trí chiếu của p trên đoạn
/// đầu đốt 1 của i → của j (kẹp [0; 1]), trộn với tỉ lệ cũ r0 theo μ = min(1, β·(4·r0·(1 − r0))^γ) (liên tục ở mép dải).
/// Lý do: hai chuỗi quay quanh hai tâm lệch Δc; LBS thêm d ⊗ ∇w (d = (I − R)Δc) vào gradient biến dạng, tam giác lật khi
/// ∇w · Rᵀd < −1. Dốc dọc Δc trải hết |Δc| cho ∇w · Rᵀd = −(1 − cos θ)·|Δc⊥|²/|Δc|² > −1 (cùng trục quay) ⇒ không lật.
fn ram_doc(q: &mut Phan, p: Vec3, dau: &[(Vec3, Vec3)], [beta, goc_max, gamma, tran, lech]: [f64; 5]) {
    let mut ix: Vec<usize> = (0..SO_CHUOI.min(dau.len())).collect();
    ix.sort_by(|&x, &y| q.a[y].total_cmp(&q.a[x]));
    let (i, j) = (ix[0], ix[1]);
    let tong = q.a[i] + q.a[j];
    if q.a[j] <= 0.0 || tong <= 0.0 {
        return;
    }
    if goc_max > 0.0 && dau[i].1.angle_between(dau[j].1) as f64 > goc_max || !ke_nhau(dau, i, j) {
        return;
    }
    let (ci, cj) = (dau[i].0.as_dvec3(), dau[j].0.as_dvec3());
    let y = (dau[i].1 + dau[j].1).as_dvec3().normalize_or_zero();
    if ((cj - ci).dot(y).abs() / (cj - ci).length().max(1e-30)) < lech {
        return;
    }
    let s = ((p.as_dvec3() - ci).dot(cj - ci) / (cj - ci).length_squared().max(1e-30)).clamp(0.0, 1.0);
    let r0 = q.a[j] / tong;
    let mu = (beta * (4.0 * r0 * (1.0 - r0)).powf(if gamma > 0.0 { gamma } else { 1.0 })).min(1.0);
    let dr = mu * (s - r0);
    let r = r0 + if tran > 0.0 { dr.clamp(-tran, tran) } else { dr };
    q.a[i] = tong * (1.0 - r);
    q.a[j] = tong * r;
}

/// Hai chuỗi KỀ: đầu đốt 1 của j gần đầu đốt 1 của i nhất (trong các chuỗi khác), hoặc ngược lại.
fn ke_nhau(dau: &[(Vec3, Vec3)], i: usize, j: usize) -> bool {
    let gan = |a: usize| (0..dau.len()).filter(|&c| c != a).min_by(|&x, &y| {
        dau[x].0.distance(dau[a].0).total_cmp(&dau[y].0.distance(dau[a].0))
    });
    gan(i) == Some(j) || gan(j) == Some(i)
}

/// Khuếch tán phần thay đổi δ = p − gốc `lap` vòng Jacobi: đỉnh dính ≥ 2 chuỗi lấy trung bình δ của mình + lân cận
/// (đỉnh một chuỗi/không ngón giữ δ = 0, biên Dirichlet) ⇒ phần dốc không tạo bậc ở mép dải. Phần âm kẹp 0, giữ tổng.
fn khuech_tan(p: &mut [Option<Phan>], goc: &[Option<Phan>], tam: &[[u32; 3]], lap: usize) {
    if lap == 0 {
        return;
    }
    let ke = lan_can(tam, p.len());
    let tron = |g: &Option<Phan>| g.is_some_and(|g| g.a.iter().filter(|&&x| x > 0.0).count() >= 2);
    let mut d: Vec<[f64; SO_CHUOI]> = p.iter().zip(goc).map(|(q, g)| match (q, g) {
        (Some(q), Some(g)) => std::array::from_fn(|c| q.a[c] - g.a[c]),
        _ => [0.0; SO_CHUOI],
    }).collect();
    for _ in 0..lap {
        let cu = d.clone();
        for v in (0..p.len()).filter(|&v| tron(&goc[v])) {
            let ban = goc[v].unwrap().ban;
            let ds: Vec<usize> = ke[v].iter().map(|&j| j as usize).filter(|&j| goc[j].is_none_or(|g| g.ban == ban)).collect();
            let n = 1.0 + ds.len() as f64;
            d[v] = std::array::from_fn(|c| (cu[v][c] + ds.iter().map(|&j| cu[j][c]).sum::<f64>()) / n);
        }
    }
    for (v, q) in p.iter_mut().enumerate() {
        let (Some(q), Some(g)) = (q.as_mut(), goc[v]) else { continue };
        let tong: f64 = g.a.iter().sum();
        let a: [f64; SO_CHUOI] = std::array::from_fn(|c| if g.a[c] > 0.0 { (g.a[c] + d[v][c]).max(0.0) } else { 0.0 });
        let s: f64 = a.iter().sum();
        q.a = a.map(|x| x * tong / s.max(1e-300));
    }
}

/// Lân cận đỉnh theo cạnh tam giác.
pub(super) fn lan_can(tam: &[[u32; 3]], n: usize) -> Vec<Vec<u32>> {
    let mut ke: Vec<Vec<u32>> = vec![Vec::new(); n];
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if !ke[a as usize].contains(&b) { ke[a as usize].push(b) }
            if !ke[b as usize].contains(&a) { ke[b as usize].push(a) }
        }
    }
    ke
}

