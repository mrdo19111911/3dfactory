//! Câu 2: mức XƯƠNG (không da). Mỗi xương chính = capsule (bán kính đo từ lưới nghỉ); khoảng cách nhỏ nhất giữa các đoạn.
use super::ctx::{doan_xuong, Ca, CH, TAY};
use xuong_kieu::kieu::*;

fn kc_doan(p1: DVec3, q1: DVec3, p2: DVec3, q2: DVec3) -> f64 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    let c = d1.dot(r);
    let b = d1.dot(d2);
    let den = a * e - b * b;
    let mut s = if den > 1e-14 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let mut t = (b * s + f) / e.max(1e-30);
    if t < 0.0 { t = 0.0; s = (-c / a.max(1e-30)).clamp(0.0, 1.0) } else if t > 1.0 { t = 1.0; s = ((b - c) / a.max(1e-30)).clamp(0.0, 1.0) }
    (p1 + d1 * s).distance(p2 + d2 * t)
}

/// Đoạn của tay `s`: (chuỗi, thứ tự, đầu, cuối, bán kính). Chuỗi 0 = đoạn bàn → đầu ngón (xương lòng bàn).
fn doan(ca: &Ca, tg: Option<&[Mat4]>, s: usize) -> Vec<(usize, usize, DVec3, DVec3, f64)> {
    let k = &ca.nv.khung;
    let dau = |b: usize| tg.map_or(k.xuong[b].nghi, |m| m[b]);
    let mut v = Vec::new();
    for ch in 1..6 {
        for (i, &b) in ca.dai[s][ch].iter().enumerate() {
            let (a, e) = doan_xuong(&dau(b), k.xuong[b].dai);
            v.push((ch, i, a, e, ca.bk[b]));
        }
    }
    let h = dau(ca.dai[s][0][0]).w_axis.truncate().as_dvec3();
    for ch in 2..6 {
        let b = ca.dai[s][ch][0];
        v.push((0, ch, h, dau(b).w_axis.truncate().as_dvec3(), ca.bk[b]));
    }
    v
}

/// Khoảng hở nhỏ nhất (dist − Σr) giữa chuỗi `a` và chuỗi `b`, kèm tên cặp đoạn.
fn min_ho(d: &[(usize, usize, DVec3, DVec3, f64)], a: usize, b: usize) -> (f64, f64, usize, usize) {
    let mut m = (f64::INFINITY, 0.0, 0, 0);
    for x in d.iter().filter(|x| x.0 == a) {
        for y in d.iter().filter(|y| y.0 == b && !(a == 1 && b == 0 && x.1 == 0)) {
            let (kc, rs) = (kc_doan(x.2, x.3, y.2, y.3), x.4 + y.4);
            if kc - rs < m.0 { m = (kc - rs, rs, x.1, y.1) }
        }
    }
    m
}

pub fn bao_xuong(ca: &Ca, ten: &str, tg: &[Mat4]) {
    println!("  [xương] {ten}: hở = khoảng cách trục − (r1+r2), mm; ÂM = hai capsule xuyên nhau (cặp đoạn: cái#i - chuỗi#j)");
    for s in 0..2 {
        let (n, p) = (doan(ca, None, s), doan(ca, Some(tg), s));
        let r: Vec<String> = (1..6).map(|ch| ch as usize).map(|ch| (ch, ca.bk[ca.dai[s][ch][1]] * 1000.0)).map(|(ch, r)| format!("{}:{r:.1}", CH[ch])).collect();
        println!("    tay {} bán kính trung vị (đốt 2) mm {}", TAY[s], r.join(" "));
        let cap: Vec<(usize, usize)> = vec![(1, 2), (1, 3), (1, 4), (1, 5), (1, 0), (2, 3), (3, 4), (4, 5)];
        for (a, b) in cap {
            let (h0, _, _, _) = min_ho(&n, a, b);
            let (h1, rs, i, j) = min_ho(&p, a, b);
            println!("      {:>4}-{:<5} hở nghỉ {:>6.1} → hở tư thế {:>6.1} (Σr {:>5.1}) cặp {}#{i}-{}#{j}{}",
                     CH[a], CH[b], h0 * 1000.0, h1 * 1000.0, rs * 1000.0, CH[a], CH[b], if h1 < 0.0 { "  <== XUYÊN XƯƠNG" } else { "" });
        }
    }
}
