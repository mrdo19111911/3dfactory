//! Độ nhạy của mức B1 với bề rộng đệm w của dải nếp (báo cáo chọn 0,05) + (e) ép bẹp mảng N tam giác (độ chùng của A1).
use super::ctx::{Ca, Ctx, DAI_W};
use super::pha::{chon_hat, ket, mang, tam_c};
use std::fmt::Write;
use std::sync::atomic::Ordering;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

const SAU: [(&str, &str); 6] = [("hang_90", "leftUpperLeg"), ("hang_90", "rightUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("ngoi_xom", "rightUpperLeg"),
    ("vai_150", "leftUpperArm"), ("vai_150", "rightUpperArm")];

pub fn quet_w(ma: &str, nv: &NhanVat, phu: &[Box<dyn XuongPhu>], md: &mut String) {
    let cx = Ctx::moi(nv, &super::lbs, phu);
    let _ = writeln!(md, "\n### {ma}: B1 theo bề rộng w (6 ô: háng 90 T/P, ngồi xổm T/P, vai 150 T/P); mỗi ô `dải% lật/bẹp/xuyên(ngoài dải) → trượt B`\n");
    for w in [0.0f32, 0.02, 0.05, 0.10, 0.15, 0.25] {
        DAI_W.store(w.to_bits(), Ordering::Relaxed);
        let (mut dat_a, mut dat_b, mut row) = (0, 0, String::new());
        for (t, v) in SAU {
            let ca = cx.ca(t, v);
            let d = cx.pose0(&ca);
            let x = cx.cham(&ca, &d);
            dat_a += x[1].is_empty() as u32;
            dat_b += x[2].is_empty() as u32;
            let nd = d.dai.iter().filter(|&&q| q).count();
            let _ = write!(row, " {}:{:.0}%/{}/{}/{}/{} ({}) ", &t[..4], 100.0 * nd as f32 / d.dai.len() as f32, d.lat_ng, d.bep_ng, d.xuyen_ng, if x[2].is_empty() { "đạt" } else { "trượt" }, &v[..1]);
        }
        let _ = writeln!(md, "- w = {w:.2}: đạt A {dat_a}/6, đạt B {dat_b}/6 |{row}");
    }
    DAI_W.store(0.05f32.to_bits(), Ordering::Relaxed);
}

/// (e) Ép (co 0,5 lần cạnh quanh tâm) mảng N tam giác ở đùi ngồi xổm: bẹp tổng a→b; "bẹp ≤ 165 còn lọt" tới N bao nhiêu.
pub fn ep_mang(cx: &Ctx, md: &mut String) {
    let _ = writeln!(md, "\n## (e) Ép mảng N tam giác về 0,5 lần cạnh (diện tích 0,25) — độ chùng của A1 (bẹp ≤ 165)\n\n| ô | N | bẹp a→b | bẹp ngoài dải a→b | cũ | A | B |\n|---|---|---|---|---|---|---|");
    for (t, v) in [("ngoi_xom", "leftUpperLeg"), ("hang_90", "leftUpperLeg"), ("vai_150", "leftUpperArm")] {
        let ca: Ca = cx.ca(t, v);
        let g0 = cx.pose0(&ca);
        let gl = cx.cham(&ca, &g0);
        let tn = &ca.vd.tam_nhom;
        for n in [10usize, 20, 40, 60, 100] {
            let Some((k, _)) = chon_hat(cx, &ca, &g0.dai, false, n) else { continue };
            let c = tam_c(&ca.d, tn[k]);
            let mut dv: Vec<u32> = mang(tn, k, n).iter().flat_map(|&q| tn[q]).collect();
            dv.sort_unstable();
            dv.dedup();
            let mut moi = ca.d.clone();
            dv.iter().for_each(|&i| moi[i as usize] = c + (ca.d[i as usize] - c) * 0.5);
            let d1 = cx.do_ca(&ca, &moi);
            let x = cx.cham(&ca, &d1);
            let _ = writeln!(md, "| {t}/{v} | {n} | {}→{} | {}→{} | {} | {} | {} |", g0.cs.bep05, d1.cs.bep05, g0.bep_ng, d1.bep_ng, ket(&gl[0], &x[0], "bep"), ket(&gl[1], &x[1], "bep"), ket(&gl[2], &x[2], "bep"));
        }
    }
}
