//! Phân rã V / lồi / giãn2 của một ô theo VỊ TRÍ (dọc trục xương ô, phía quanh trục) và XƯƠNG TRỘI.
//! - ΔV mỗi tam giác = phần góp phân kỳ lấy gốc ở TÂM KHỚP (nghỉ: đầu xương nghỉ; tư thế: đầu xương đã xoay) ⇒ da theo
//!   cứng xương ô hoặc xương cha góp ≈ 0, chỉ da biến dạng góp. Nắp (đóng vòng biên) tính riêng. Tổng = V/V0 − 1.
//! - Phía: khung nghỉ quanh trục xương ô — "long" (pháp tuyến lòng bàn), "lung", "ke" (về đầu đốt 1 ngón trỏ), "ngoai".
//! - Loại xương: ban / cai1..3 / ngon_khac / sua>cai1 (xương sửa khớp gốc CMC) / sua>cai2 (MCP) / sua>cai3 (IP) / phu>….
use crate::ctx::{Ca, Dang};
use std::collections::BTreeMap;
use xuong_do_da::cong::VungDo;
use xuong_do_da::the_tich::{canh_bien, vong_bien};
use xuong_kieu::kieu::*;

/// Loại mỗi xương (tay `s`).
pub fn loai_xuong(ca: &Ca, s: usize) -> Vec<String> {
    let k = &ca.nv.khung;
    let ghi = xuong_phu::kieu::GhiPhu::doc_tu(&ca.nv).unwrap_or_default();
    let chinh = |b: usize| -> String {
        if ca.ben[b] as usize != s {
            return "khac".into();
        }
        match ca.chuoi[b] {
            0 => "ban".into(),
            1 => format!("cai{}", ca.dai[s][1].iter().position(|&x| x == b).map_or(0, |p| p + 1)),
            2..=5 => "ngon_khac".into(),
            _ => "khac".into(),
        }
    };
    (0..k.so_xuong()).map(|b| {
        if k.vrm_cua(b).is_some() {
            return chinh(b);
        }
        let ten = &k.xuong[b].ten;
        if let Some(g) = ghi.iter().find(|g| g.ten.contains(ten)) {
            if let Some(d) = g.duoi.as_deref().and_then(|d| k.vi_tri(d)) {
                return format!("sua>{}", chinh(d));
            }
        }
        ca.chinh[b].map_or("khac".into(), |c| format!("phu>{}", chinh(c)))
    }).collect()
}

/// Loại trội của đỉnh `v` (tổng trọng số theo loại) + 3 xương nặng nhất.
fn troi(ca: &Ca, loai: &[String], v: usize) -> (String, String) {
    let (xs, ws) = ca.nv.da.as_ref().unwrap().hang(v);
    let mut m: BTreeMap<&str, f32> = BTreeMap::new();
    let mut ds: Vec<(u32, f32)> = xs.iter().copied().zip(ws.iter().copied()).collect();
    for &(b, w) in &ds {
        *m.entry(loai[b as usize].as_str()).or_default() += w;
    }
    ds.sort_by(|a, b| b.1.total_cmp(&a.1));
    let ct = ds.iter().take(3).map(|&(b, w)| format!("{}:{w:.2}", loai[b as usize])).collect::<Vec<_>>().join(" ");
    (m.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0.to_string()).unwrap_or_default(), ct)
}

/// (t dọc trục xương ô, phía) của điểm nghỉ `p`.
fn vi_tri(ca: &Ca, s: usize, i: usize, p: DVec3) -> (f64, &'static str) {
    let k = &ca.nv.khung;
    let (c0, y) = (k.dau(i).as_dvec3(), k.xuong[i].nghi.y_axis.truncate().as_dvec3().normalize());
    let t = (p - c0).dot(y) / k.xuong[i].dai as f64;
    let e1 = (ca.n_long[s] - ca.n_long[s].dot(y) * y).normalize();
    let mut e2 = y.cross(e1);
    if (k.dau(ca.dai[s][2][0]).as_dvec3() - c0).dot(e2) < 0.0 {
        e2 = -e2;
    }
    let v = p - c0;
    let g = v.dot(e2).atan2(v.dot(e1)).to_degrees();
    (t, if g.abs() < 45.0 { "long" } else if g.abs() > 135.0 { "lung" } else if g > 0.0 { "ke" } else { "ngoai" })
}

fn bin_t(t: f64) -> &'static str {
    if t < -0.2 { "t<-0.2" } else if t < 0.0 { "t-0.2..0" } else if t < 0.2 { "t0..0.2" } else { "t>0.2" }
}

fn in_bang(nhan: &str, ten: &str, m: &BTreeMap<String, f64>) {
    for (k, v) in m {
        println!("DO {nhan}_{ten}_{k}={v:.4}");
    }
}

/// Phân rã một ô (tên `ten`, tay `s`, vùng `vd`) ở dáng `d`. `nhan` = tiền tố DO.
pub fn phan_ra(ca: &Ca, d: &Dang, s: usize, ten: &str, vd: &VungDo, nhan: &str) {
    let (nv, k) = (&ca.nv, &ca.nv.khung);
    let loai = loai_xuong(ca, s);
    let i = vd.vung.xuong;
    let chon = xuong_do_da::vung::tam_doan(nv, i, vd.vung.tu, vd.vung.den);
    let tam: Vec<[u32; 3]> = chon.iter().map(|&t| nv.tam[t as usize]).collect();
    let p0: Vec<DVec3> = nv.dinh.iter().map(|p| p.as_dvec3()).collect();
    let p1: Vec<DVec3> = d.dinh.iter().map(|p| p.as_dvec3()).collect();
    let (o0, o1) = (k.dau(i).as_dvec3(), d.tg[i].w_axis.truncate().as_dvec3());
    let gop = |p: &[DVec3], o: DVec3, t: &[u32; 3]| (p[t[0] as usize] - o).dot((p[t[1] as usize] - o).cross(p[t[2] as usize] - o));
    let nap = |p: &[DVec3], o: DVec3| -> f64 {
        vong_bien(&canh_bien(&tam)).iter().map(|vg| {
            let m = vg.iter().map(|e| p[e.0 as usize]).sum::<DVec3>() / vg.len() as f64;
            vg.iter().map(|&(a, b)| (p[b as usize] - o).dot((p[a as usize] - o).cross(m - o))).sum::<f64>()
        }).sum()
    };
    let (n0, n1) = (nap(&p0, o0), nap(&p1, o1));
    let v0s: f64 = tam.iter().map(|t| gop(&p0, o0, t)).sum::<f64>() + n0;
    let (dau, v0) = (v0s.signum(), v0s.abs());
    let (mut bt, mut bp, mut bl) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut tong = dau * (n1 - n0) / v0;
    for t in &tam {
        let dv = dau * (gop(&p1, o1, t) - gop(&p0, o0, t)) / v0;
        tong += dv;
        let c = (p0[t[0] as usize] + p0[t[1] as usize] + p0[t[2] as usize]) / 3.0;
        let (tt, phia) = vi_tri(ca, s, i, c);
        *bt.entry(bin_t(tt).to_string()).or_insert(0.0) += dv;
        *bp.entry(phia.to_string()).or_insert(0.0) += dv;
        *bl.entry(troi(ca, &loai, t[0] as usize).0).or_insert(0.0) += dv;
    }
    println!("--- {nhan} ô {ten}: {} tam giác V, ΔV/V0 tổng {tong:+.4} (nắp {:+.4})", tam.len(), dau * (n1 - n0) / v0);
    println!("DO {nhan}_dV={tong:.4}");
    println!("DO {nhan}_dV_nap={:.4}", dau * (n1 - n0) / v0);
    in_bang(nhan, "dV", &bt);
    in_bang(nhan, "dV", &bp);
    in_bang(nhan, "dV", &bl);
    // lồi: đỉnh của thước (dinh_mom, r0 < R_mềm), d = |p1 − c1| − |p0 − c0|
    let (c0, c1) = (vd.tam_nghi.as_dvec3(), o1);
    let mut l: Vec<(f64, u32)> = vd.dinh_mom.iter().filter(|&&v| (p0[v as usize] - c0).length() < vd.ban_kinh_mom as f64)
        .map(|&v| (((p1[v as usize] - c1).length() - (p0[v as usize] - c0).length()) * 1e3, v)).collect();
    l.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut ml: BTreeMap<String, f64> = BTreeMap::new();
    for &(x, v) in &l {
        let e = ml.entry(troi(ca, &loai, v as usize).0).or_insert(f64::NEG_INFINITY);
        *e = e.max(x);
    }
    in_bang(nhan, "loi_max", &ml);
    for (j, &(x, v)) in l.iter().take(5).enumerate() {
        let (tt, phia) = vi_tri(ca, s, i, p0[v as usize]);
        println!("DO {nhan}_loi_top{j}={x:.2}");
        println!("    đỉnh {v}: t {tt:+.2} {phia} r0 {:.1} mm · {}", (p0[v as usize] - c0).length() * 1e3, troi(ca, &loai, v as usize).1);
    }
    // giãn2: tam giác nhóm có tỉ lệ diện tích > 2
    let g = xuong_do_da::gian::chi_tiet_gian(&nv.dinh, &d.dinh, &vd.tam_nhom);
    let mut mg: BTreeMap<String, f64> = BTreeMap::new();
    for (t, &x) in vd.tam_nhom.iter().zip(&g.mat_na_gian) {
        if x {
            let c = (p0[t[0] as usize] + p0[t[1] as usize] + p0[t[2] as usize]) / 3.0;
            let (tt, phia) = vi_tri(ca, s, i, c);
            *mg.entry(format!("{}_{phia}_{}", bin_t(tt), troi(ca, &loai, t[0] as usize).0)).or_insert(0.0) += 1.0;
        }
    }
    in_bang(nhan, "gian2", &mg);
}
