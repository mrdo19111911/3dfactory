//! Phá thử (c) xuyên thật: đẩy mảng N tam giác qua da đối diện sâu 5/10/20 mm; (d) phồng/lõm cục bộ theo biên độ.
use super::ctx::{Ca, Ctx};
use super::pha::{chon_hat, ket, mang, co};
use std::fmt::Write;
use xuong_kieu::kieu::*;

fn phap_dinh(cx: &Ctx, d: &[Vec3]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; d.len()];
    let mut vol = 0f32;
    for t in &cx.nvk.tam {
        let (a, b, c) = (d[t[0] as usize], d[t[1] as usize], d[t[2] as usize]);
        let f = (b - a).cross(c - a);
        t.iter().for_each(|&i| n[i as usize] += f);
    }
    for t in &cx.nvk.tam {
        let (a, b, c) = (cx.nvk.dinh[t[0] as usize], cx.nvk.dinh[t[1] as usize], cx.nvk.dinh[t[2] as usize]);
        vol += a.dot(b.cross(c));
    }
    let dau = if vol >= 0.0 { 1.0 } else { -1.0 };
    n.iter().map(|x| x.normalize_or_zero() * dau).collect()
}

/// Cặp (đỉnh v của tam giác hạt giống, đỉnh u mặt đối diện): u xa v lúc nghỉ > 6 cm·s, gần v lúc tư thế < 8 cm, hai pháp tuyến úp nhau, v ngoài u.
fn tim_doi(cx: &Ctx, ca: &Ca, n: &[Vec3], v: usize) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    for u in 0..cx.nvk.dinh.len() {
        let l = ca.d[u].distance(ca.d[v]);
        if l < 0.08 && best.is_none_or(|b| l < b.1) && cx.nvk.dinh[u].distance(cx.nvk.dinh[v]) > 0.06 * cx.s && n[v].dot(n[u]) < -0.3 && (ca.d[v] - ca.d[u]).dot(n[u]) > 0.0 {
            best = Some((u, l));
        }
    }
    best
}

const O_XUYEN: [(&str, &str); 4] = [("hang_90", "leftUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("goi_120", "leftLowerLeg"), ("khuyu_90", "leftLowerArm")];

pub fn tat_ca(cx: &Ctx) -> String {
    let mut s = String::from("\n## (c) Xuyên thật: tịnh tiến mảng N tam giác sao cho đỉnh hạt giống nằm sâu D mm dưới da đối diện\n\n| ô | chỗ | N | D mm | xuyên tổng a→b | xuyên ngoài dải a→b | cũ | A | B |\n|---|---|---|---|---|---|---|---|---|\n");
    for (t, v) in O_XUYEN {
        let ca = cx.ca(t, v);
        let g0 = cx.pose0(&ca);
        let gl = cx.cham(&ca, &g0);
        let nm = phap_dinh(cx, &ca.d);
        for (trong, ten) in [(false, "NGOÀI dải"), (true, "TRONG dải")] {
            // tìm hạt giống có đối diện: duyệt ≤ 400 ứng viên
            let mut ok = None;
            let xau = super::pha::tam_xau(cx, &ca, &ca.d);
            let tn = &ca.vd.tam_nhom;
            let mut ds: Vec<usize> = (0..tn.len()).filter(|&k| g0.dai[k] == trong).collect();
            ds.sort_by(|&a, &b| {
                let f = |k: usize| { let c = super::pha::tam_c(&ca.d, tn[k]); xau.iter().map(|x| x.distance(c)).fold(1.0f32, f32::min) };
                f(b).partial_cmp(&f(a)).unwrap()
            });
            for &k in ds.iter().take(300) {
                if let Some((u, l)) = tim_doi(cx, &ca, &nm, tn[k][0] as usize) {
                    if ok.is_none_or(|(_, _, ll)| l < ll) { ok = Some((k, u, l)); }
                }
            }
            let Some((k, u, l)) = ok else { let _ = writeln!(s, "| {t}/{v} | {ten} | | | không có cặp đối diện | | | | |"); continue };
            let v0 = tn[k][0] as usize;
            for n in [5usize, 10, 20] {
                let mut dv: Vec<u32> = mang(tn, k, n).iter().flat_map(|&q| tn[q]).collect();
                dv.sort_unstable();
                dv.dedup();
                for dep in [5.0f32, 10.0, 20.0] {
                    let dich = ca.d[u] - nm[u] * (dep * cx.s / 1000.0) - ca.d[v0];
                    let mut moi = ca.d.clone();
                    dv.iter().for_each(|&i| moi[i as usize] += dich);
                    let d1 = cx.do_ca(&ca, &moi);
                    let x = cx.cham(&ca, &d1);
                    let _ = writeln!(s, "| {t}/{v} | {ten} (đối diện cách {:.0} mm) | {n} | {dep:.0} | {}→{} | {}→{} | {} | {} | {} |", l * 1000.0, g0.xuyen_tong, d1.xuyen_tong, g0.xuyen_ng, d1.xuyen_ng,
                        ket(&gl[0], &x[0], "xuyen"), ket(&gl[1], &x[1], "xuyen"), ket(&gl[2], &x[2], "xuyen"));
                }
            }
        }
    }
    s.push_str(&phong_lom(cx));
    let _ = chon_hat;
    s
}

/// (d) Phồng/lõm cục bộ bán kính 30 mm·s tại đỉnh gần tâm khớp nhất, biên độ ±{2,5,10,15,25} mm·s dọc pháp tuyến.
fn phong_lom(cx: &Ctx) -> String {
    let mut s = String::from("\n## (d) Phồng/lõm cục bộ (bell, ρ = 30 mm) gần tâm khớp; ΔV theo thước cổng; V/bẹp ở cột cũ|A|B: BẮT/sẵn/lọt\n\n| ô | biên độ mm | V/V0 a→b | bẹp a→b | bẹp ngoài dải a→b | lồi mm a→b | V cũ|A|B | bẹp cũ|A|B | lồi cũ|A|B |\n|---|---|---|---|---|---|---|---|---|\n");
    for (t, v) in [("ngoi_xom", "leftUpperLeg"), ("hang_90", "leftUpperLeg"), ("vai_150", "leftUpperArm"), ("goi_120", "leftLowerLeg"), ("nam_tay", "leftThumbProximal")] {
        let ca = cx.ca(t, v);
        let g0 = cx.pose0(&ca);
        let gl = cx.cham(&ca, &g0);
        let nm = phap_dinh(cx, &ca.d);
        let c1 = ca.tg[ca.vd.vung.xuong].w_axis.truncate();
        let mut dinh: Vec<usize> = ca.vd.tam_nhom.iter().flatten().map(|&x| x as usize).collect();
        dinh.sort_unstable();
        dinh.dedup();
        let tam = *dinh.iter().min_by(|&&a, &&b| ca.d[a].distance(c1).partial_cmp(&ca.d[b].distance(c1)).unwrap()).unwrap();
        let rho = 0.03 * cx.s;
        for a in [-25.0f32, -15.0, -10.0, -5.0, -2.0, 2.0, 5.0, 10.0, 15.0, 25.0] {
            let moi: Vec<Vec3> = ca.d.iter().zip(&nm).map(|(&p, &q)| {
                let r = p.distance(ca.d[tam]);
                if r < rho { p + q * (a * cx.s / 1000.0) * (1.0 - (r / rho).powi(2)).powi(2) } else { p }
            }).collect();
            let d1 = cx.do_ca(&ca, &moi);
            let x = cx.cham(&ca, &d1);
            let f = |p: &str| format!("{}|{}|{}", ket(&gl[0], &x[0], p), ket(&gl[1], &x[1], p), ket(&gl[2], &x[2], p));
            let _ = writeln!(s, "| {t}/{v} | {a:+.0} | {:.3}→{:.3} | {}→{} | {}→{} | {:.2}→{:.2} | {} | {} | {} |", g0.cs.v_v0, d1.cs.v_v0, g0.cs.bep05, d1.cs.bep05, g0.bep_ng, d1.bep_ng,
                g0.cs.loi_mm, d1.cs.loi_mm, f("v_"), f("bep"), f("loi"));
        }
    }
    let _ = co;
    s
}
