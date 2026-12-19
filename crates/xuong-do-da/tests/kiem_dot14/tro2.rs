//! (2d) phồng 3/5/8 mm theo pháp tuyến ở da gốc nhẫn: tỉ lệ bắt mức P (gốc trỏ đã về thước cũ; đo kẽ `loi_ke_mm` đã gỡ).
use crate::ca::nam_tay;
use crate::tro::{cac_o, O};
use xuong_do_da::nen_o::nguong_ke;
use xuong_kieu::kieu::*;

/// Lồi tối đa sau khi phồng đỉnh `k` (chỉ số trong `o.s`) `a` mm theo pháp tuyến, trên tập chỉ số `tap` (đỉnh ∈ o.s). Dùng top-2.
struct Lo {
    m1: f32,
    k1: usize,
    m2: f32,
}

fn lo_moi(o: &O, tap: &[usize]) -> Lo {
    let (mut m1, mut k1, mut m2) = (f32::NEG_INFINITY, usize::MAX, f32::NEG_INFINITY);
    for &k in tap {
        if o.d[k] > m1 { (m2, m1, k1) = (m1, o.d[k], k) } else if o.d[k] > m2 { m2 = o.d[k] }
    }
    Lo { m1, k1, m2 }
}

fn sau_phong(o: &O, l: &Lo, tap_co: &[bool], k: usize, a: f32, c_p: &[Vec3], i: u32) -> f32 {
    let nen = if k == l.k1 { l.m2 } else { l.m1 };
    if !tap_co[k] { return l.m1; }
    let q = c_p[i as usize] + o.phap[i as usize] * a * 1e-3;
    nen.max((q.distance(o.c1) - o.r0[k]) * 1e3)
}

#[test]
#[ignore = "nặng vừa"]
fn k2d_pha_phong_p() {
    let c = nam_tay();
    for duoi in ["RingProximal"] {
        for o in cac_o(&c, duoi) {
            let th = nguong_ke("nam_tay", &o.ten).unwrap();
            let all: Vec<usize> = (0..o.s.len()).collect();
            let giu: Vec<usize> = all.iter().copied().filter(|&k| o.wk[k] < th).collect();
            let mut co_giu = vec![false; o.s.len()];
            giu.iter().for_each(|&k| co_giu[k] = true);
            let (lc, lm) = (lo_moi(&o, &all), lo_moi(&o, &giu));
            // ngưỡng P lồi của nam_tay = 2 mm (s = 1: Antonia)
            println!("DO 2d {}: θ={th}; đo cũ {} đỉnh lồi {:.2}; đo mới {} đỉnh lồi {:.2}; ngưỡng P 2 mm", o.ten, all.len(), lc.m1, giu.len(), lm.m1);
            // nhóm đỉnh: (a) đo mới (giữ), (b) trội đốt: xương chủ = chuỗi trỏ/nhẫn, (c) đỉnh bị loại
            println!("DO 2d   thước CŨ: lồi nền {:.2} mm đã > 2 mm ⇒ ô trượt sẵn, KHÔNG phân biệt được phồng (bắt = n/a); số dưới chỉ cho thước MỚI", lc.m1);
            for a in [3.0f32, 5.0, 8.0] {
                let nhom = |f: &dyn Fn(usize) -> bool| -> (usize, usize) {
                    let ks: Vec<usize> = all.iter().copied().filter(|&k| f(k)).collect();
                    (ks.len(), ks.iter().filter(|&&k| sau_phong(&o, &lm, &co_giu, k, a, &c.p, o.s[k]) > 2.0).count())
                };
                let (g_giu, g_chu, g_loai, g_tat) = (nhom(&|k| co_giu[k]), nhom(&|k| co_giu[k] && o.nhom[k].starts_with("chuỗi")), nhom(&|k| !co_giu[k]), nhom(&|_| true));
                println!("DO 2d   phồng {a} mm: bắt/đỉnh đo mới {}/{} ; bắt/(đo mới & xương chủ trỏ-nhẫn) {}/{} ; bắt/đỉnh bị loại {}/{} ; bắt/mọi đỉnh {}/{}", g_giu.1, g_giu.0, g_chu.1, g_chu.0, g_loai.1, g_loai.0, g_tat.1, g_tat.0);
            }
        }
    }
}
