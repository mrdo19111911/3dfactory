//! (d) Phá thử bằng BIẾN DẠNG LƯỚI THẬT (dời đỉnh của `moi`): lật (phản chiếu đỉnh), xuyên (dựng tam giác vuông góc
//! xuyên qua tâm tam giác kia), nếp (gập cạnh), bẹp (co tam giác), giãn2 (kéo đỉnh). Đo lại bằng tập tự viết + luật D
//! tự viết + `dem_mot_o` của tác giả. Yêu cầu: Δ theo ô (tôi) = Δ (tác giả); Σ Δ bật = Δ hợp; ô chủ của phần tử thêm tăng.
use super::co_so::*;
use super::luat_d::{chia, chinh, chu, ung};
use std::collections::HashMap;
use xuong_do_da::cong::gan_lat::dem_mot_o;
use xuong_do_da::{gian, lat, nep, xuyen};
use xuong_kieu::kieu::*;

type Tam = [u32; 3];

fn dv(m: &[Vec3], i: u32) -> DVec3 {
    m[i as usize].as_dvec3()
}

fn foot(p: DVec3, a: DVec3, b: DVec3) -> DVec3 {
    let u = (b - a).normalize();
    a + u * (p - a).dot(u)
}

/// Ô đích: nắm tay `.01.` (4 ngón dài + ngón cái × L/R), 2 ô cổ, 2 ô khác (cẳng ở khuỷu, cẳng chân ở gối).
fn dich(cfg: &Cfg) -> Vec<(usize, usize)> {
    let mut d = Vec::new();
    for (it, t) in cfg.tts.iter().enumerate() {
        for (j, v) in t.vds.iter().enumerate() {
            let s = ten(&cfg.nvk, v.vung.xuong);
            if (t.ten == "nam_tay" && s.contains(".01.")) || (s.to_lowercase().contains("neck") && d.iter().filter(|x: &&(usize, usize)| ten(&cfg.nvk, cfg.tts[x.0].vds[x.1].vung.xuong).to_lowercase().contains("neck")).count() < 2) {
                d.push((it, j));
            }
        }
    }
    for tt in ["khuyu_90", "goi_120"] {
        d.push((cfg.tts.iter().position(|t| t.ten == tt).unwrap(), 0));
    }
    d
}

struct Ctx<'a> {
    cfg: &'a Cfg,
    ch: &'a [usize],
    t: &'a Tt,
    j: usize,
    memb: HashMap<Tam, Vec<usize>>,
}

impl Ctx<'_> {
    /// Tam giác trong ô j có chủ (luật D) = j; ưu tiên tam giác chỉ ô j đếm. Trả (danh sách, số riêng).
    fn vung(&self) -> (Vec<Tam>, usize) {
        let z: Vec<Tam> = self.t.vds[self.j].tam_nhom.iter().copied().filter(|x| chu(&self.cfg.nvk, self.ch, &self.t.vds, &self.memb[x], x) == self.j).collect();
        let (mut r, c): (Vec<Tam>, Vec<Tam>) = z.iter().partition(|x| self.memb[*x].len() == 1);
        let n = r.len();
        r.extend(c);
        (r, n)
    }
}

/// Dựng lưới biến dạng + phần tử thiết kế cho chỉ số `c`; None nếu không dựng được.
fn dung_loi(cx: &Ctx, c: usize, zone: &[Tam]) -> Option<(Vec<Vec3>, Pt)> {
    let (nvk, t) = (&cx.cfg.nvk, cx.t);
    let m0 = &t.moi;
    let hop_le = |m2: &[Vec3], x: &[Tam]| -> (bool, bool) {
        (match c {
            0 => lat::mat_na_lat(nvk, &t.m, m2, x).iter().all(|b| *b),
            3 => gian::chi_tiet_gian(&nvk.dinh, m2, x).mat_na_gian.iter().all(|b| *b),
            4 => gian::chi_tiet_gian(&nvk.dinh, m2, x).mat_na_bep.iter().all(|b| *b),
            _ => false,
        }, true)
    };
    for t1 in zone.iter().take(60) {
        let (p0, nhan) = (t1.map(|i| dv(m0, i)), t1.to_vec());
        if c < 5 && c != 1 && c != 2 && hop_le(m0, &[*t1]).0 {
            continue; // đã sẵn có
        }
        match c {
            0 | 3 => {
                for k in 0..3 {
                    let (a, b) = (p0[(k + 1) % 3], p0[(k + 2) % 3]);
                    let f = foot(p0[k], a, b);
                    let moi_p = if c == 0 { 2.0 * f - p0[k] } else { f + (p0[k] - f) * 3.0 };
                    let mut m2 = m0.clone();
                    m2[t1[k] as usize] = moi_p.as_vec3();
                    if hop_le(&m2, &[*t1]).0 {
                        return Some((m2, nhan));
                    }
                }
            }
            4 => {
                let cc = (p0[0] + p0[1] + p0[2]) / 3.0;
                for f in [0.5, 0.35, 0.2] {
                    let mut m2 = m0.clone();
                    (0..3).for_each(|k| m2[t1[k] as usize] = (cc + (p0[k] - cc) * f).as_vec3());
                    if hop_le(&m2, &[*t1]).0 {
                        return Some((m2, nhan));
                    }
                }
            }
            1 => {
                let n1 = (p0[1] - p0[0]).cross(p0[2] - p0[0]).normalize();
                let c1 = (p0[0] + p0[1] + p0[2]) / 3.0;
                let mut ung_v: Vec<&Tam> = zone.iter().filter(|x| !x.iter().any(|v| t1.contains(v))).collect();
                ung_v.sort_by(|a, b| cen(m0, a).distance(c1).total_cmp(&cen(m0, b).distance(c1)));
                for t2 in ung_v.into_iter().take(4) {
                    let q = t2.map(|i| dv(m0, i));
                    let u = (q[1] - q[0]).normalize();
                    let r = DQuat::from_rotation_arc(n1, u);
                    let c2 = cen(m0, t2);
                    let mut m2 = m0.clone();
                    (0..3).for_each(|k| m2[t1[k] as usize] = (c2 + r * (p0[k] - c1)).as_vec3());
                    let bo = xuyen::tam_cham(&nvk.dinh, &[*t1, *t2]);
                    if !bo[0] && !bo[1] && !xuyen::hai_tam_cat(p0, q) && xuyen::hai_tam_cat(t1.map(|i| dv(&m2, i)), q) {
                        let (a, b) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
                        return Some((m2, [a.to_vec(), b.to_vec()].concat()));
                    }
                }
            }
            _ => {
                // nếp: cạnh (a,b) chung với tam giác t2 trong ô; gập đỉnh đối của t2 quanh trục ab
                for k in 0..3 {
                    let (a, b) = (t1[k], t1[(k + 1) % 3]);
                    let Some(t2) = cx.t.vds[cx.j].tam_nhom.iter().find(|x| *x != t1 && x.contains(&a) && x.contains(&b)) else { continue };
                    let p = *t2.iter().find(|v| **v != a && **v != b).unwrap();
                    let key = vec![a.min(b), a.max(b)];
                    let u = (dv(m0, b) - dv(m0, a)).normalize();
                    for ang in [1.6f64, 2.1, 2.6, -1.6, -2.1, -2.6] {
                        let mut m2 = m0.clone();
                        m2[p as usize] = (dv(m0, a) + DQuat::from_axis_angle(u, ang) * (dv(m0, p) - dv(m0, a))).as_vec3();
                        if nep::nep_gat(&nvk.dinh, &m2, &[*t1, *t2]).canh.contains(&(key[0], key[1])) && !nep::nep_gat(&nvk.dinh, m0, &[*t1, *t2]).canh.contains(&(key[0], key[1])) {
                            return Some((m2, key));
                        }
                    }
                }
            }
        }
    }
    None
}

fn cen(m: &[Vec3], t: &Tam) -> DVec3 {
    (dv(m, t[0]) + dv(m, t[1]) + dv(m, t[2])) / 3.0
}

pub fn chay_tat_ca() {
    let (mut tong, mut dung_o, mut khong_dung, mut sai_ve) = ([0u32; 5], [0u32; 5], [0u32; 5], Vec::new());
    let mut tat_vs_bat = [(0i64, 0i64); 5];
    for cfg in cac_cfg().iter().take(3) {
        let ch = chinh(&cfg.nvk).0;
        for (it, j) in dich(cfg) {
            let t = &cfg.tts[it];
            let memb: HashMap<Tam, Vec<usize>> = {
                let mut m: HashMap<Tam, Vec<usize>> = HashMap::new();
                t.vds.iter().enumerate().for_each(|(q, v)| v.tam_nhom.iter().for_each(|x| m.entry(*x).or_default().push(q)));
                m
            };
            let cx = Ctx { cfg, ch: &ch, t, j, memb };
            let (zone, n_rieng) = cx.vung();
            let nhan = format!("{} {}/{}", cfg.ten, t.ten, ten(&cfg.nvk, t.vds[j].vung.xuong));
            let tap0 = tap_cu(&cfg.nvk, &t.m, &t.vds, &t.moi);
            for c in 0..5 {
                let Some((m2, e)) = dung_loi(&cx, c, &zone) else {
                    khong_dung[c] += 1;
                    println!("  PHA {nhan} {}: không dựng được biến dạng (vùng {} tam giác, riêng {n_rieng})", TEN[c], zone.len());
                    continue;
                };
                tong[c] += 1;
                let tap1 = tap_cu(&cfg.nvk, &t.m, &t.vds, &m2);
                let cot = |tp: &[[Vec<Pt>; 5]]| tp.iter().map(|r| r[c].clone()).collect::<Vec<_>>();
                let (c0, c1) = (cot(&tap0), cot(&tap1));
                let (d0, _) = chia(&cfg.nvk, &ch, &t.vds, &c0);
                let (d1, map1) = chia(&cfg.nvk, &ch, &t.vds, &c1);
                let hop = |x: &[Vec<Pt>]| { let mut h: Vec<&Pt> = x.iter().flatten().collect(); h.sort_unstable(); h.dedup(); h.len() as i64 };
                let (h0, h1) = (hop(&c0), hop(&c1));
                let dm: Vec<i64> = d1.iter().zip(&d0).map(|(a, b)| *a as i64 - *b as i64).collect();
                let all = [true; 5];
                let (a0, a1) = (dem_mot_o(&cfg.nvk, &xuong_do_da::cong::xuong_chu::bang_chinh(&cfg.nvk), &t.vds, &t.m, &t.moi, all), dem_mot_o(&cfg.nvk, &xuong_do_da::cong::xuong_chu::bang_chinh(&cfg.nvk), &t.vds, &t.m, &m2, all));
                let da: Vec<i64> = a1.iter().zip(&a0).map(|(a, b)| a[c] as i64 - b[c] as i64).collect();
                let tat: i64 = c1.iter().zip(&c0).map(|(a, b)| a.len() as i64 - b.len() as i64).sum();
                tat_vs_bat[c].0 += tat;
                tat_vs_bat[c].1 += h1 - h0;
                let u = ung(&c1).remove(&e);
                let (jc, nu) = match (&u, map1.get(&e)) {
                    (Some(u), Some(j)) => (*j, u.len()),
                    _ => panic!("{nhan} {}: phần tử thiết kế không có trong ô nào", TEN[c]),
                };
                assert_eq!(dm, da, "{nhan} {}: Δ tôi ≠ Δ tác giả", TEN[c]);
                assert_eq!(da.iter().sum::<i64>(), h1 - h0, "{nhan} {}: Σ Δ bật ≠ Δ hợp", TEN[c]);
                assert!(da[jc] >= 1, "{nhan} {}: ô chủ không tăng", TEN[c]);
                dung_o[c] += (jc == j) as u32;
                let ghi = if jc == j { "đúng ô".to_string() } else { format!("VỀ Ô KHÁC: {} (ứng viên {nu})", ten(&cfg.nvk, t.vds[jc].vung.xuong)) };
                if jc != j {
                    sai_ve.push(format!("{nhan} {} → {}", TEN[c], ten(&cfg.nvk, t.vds[jc].vung.xuong)));
                }
                println!("  PHA {nhan} {:<5} Δhợp {:+} Σ Δ bật {:+} (tắt {:+}) Δô[j] {:+} · {ghi}", TEN[c], h1 - h0, da.iter().sum::<i64>(), tat, da[j]);
            }
        }
    }
    println!("DO d: dựng được {tong:?}; đúng ô đích {dung_o:?}; không dựng được {khong_dung:?}");
    println!("DO d: Σ tắt vs Δ hợp theo chỉ số (tắt, hợp) = {tat_vs_bat:?}");
    sai_ve.iter().for_each(|s| println!("  về ô khác: {s}"));
}
