//! Phân rã ΔV của một ô cổ: theo trước/sau × trên/dưới khớp, và theo xương trội của tam giác.
use super::ca::Ca;
use std::collections::BTreeMap;
use xuong_do_da::vung::tam_doan;
use xuong_kieu::kieu::*;

fn mat(dinh: &[Vec3], t: &[u32; 3], o: DVec3) -> f64 {
    let l = |i: u32| dinh[i as usize].as_dvec3() - o;
    l(t[0]).dot(l(t[1]).cross(l(t[2]))) / 6.0
}

/// In ΔV/V0 theo nhóm. `vrm` = "neck" | "head".
pub fn phan_ra(ca: &Ca, tt: &str, f: f32, vrm: &str, nhan: &str) {
    let nv = &ca.nvk;
    let t = ca.tu_the(tt, f);
    let (dinh, _, _) = ca.dang(&t);
    let Some(v) = t.vung.iter().find(|v| nv.khung.vrm_cua(v.xuong).map(|x| x.ten()) == Some(vrm)) else { return };
    let tri = tam_doan(nv, v.xuong, v.tu, v.den);
    let o = nv.khung.dau(v.xuong).as_dvec3();
    let u = nv.khung.xuong[v.xuong].nghi.y_axis.truncate().as_dvec3();
    let da = nv.da.as_ref().unwrap();
    let v0: f64 = tri.iter().map(|&k| mat(&nv.dinh, &nv.tam[k as usize], o)).sum();
    let s = if v0 < 0.0 { -1.0 } else { 1.0 };
    let mut nhom: BTreeMap<String, f64> = BTreeMap::new();
    let mut xuong: BTreeMap<String, f64> = BTreeMap::new();
    let mut tong = 0.0;
    for &k in &tri {
        let tam = &nv.tam[k as usize];
        let d = s * (mat(&dinh, tam, o) - mat(&nv.dinh, tam, o)) / (s * v0);
        let c = (nv.dinh[tam[0] as usize] + nv.dinh[tam[1] as usize] + nv.dinh[tam[2] as usize]).as_dvec3() / 3.0 - o;
        let khoa = format!("{}-{}", if c.z > 0.0 { "truoc" } else { "sau" }, if c.dot(u) > 0.0 { "tren" } else { "duoi" });
        *nhom.entry(khoa).or_default() += d;
        let (xs, ws) = da.hang(tam[0] as usize);
        let top = xs.iter().zip(ws).max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(x, _)| nv.khung.xuong[*x as usize].ten.clone());
        *xuong.entry(top.unwrap_or_default()).or_default() += d;
        tong += d;
    }
    let vt = ca.do_o(tt, f);
    let vv = super::ca::v_cua(&vt, vrm) as f64;
    println!("PHANRA {nhan} {tt}@{f} {vrm}: V/V0 {vv:.4} (tam giác Σ {:+.4}, nắp+khác {:+.4}) · tam giác {}", tong, vv - 1.0 - tong, tri.len());
    for (k, d) in &nhom {
        println!("  nhom {k}: {d:+.4}");
    }
    let mut x: Vec<_> = xuong.into_iter().collect();
    x.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap());
    for (k, d) in x.iter().take(6) {
        println!("  xuong_troi {k}: {d:+.4}");
    }
}
