//! Phá thử độc lập: (b) lật mảng N tam giác (BFS) ở mặt ngoài / TRONG dải nếp; (a) LBS thuần. (c), (d) ở `pha_xuyen.rs`.
use super::ctx::{Ca, Ctx};
use super::lbs;
use std::collections::HashMap;
use std::fmt::Write;
use xuong_do_da::kieu::*;
use xuong_do_da::{gian, lat};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

pub fn co(l: &[String], p: &str) -> bool {
    l.iter().any(|x| x.starts_with(p))
}

pub fn ket(g: &[String], x: &[String], p: &str) -> &'static str {
    match (co(g, p), co(x, p)) {
        (false, true) => "BẮT",
        (true, _) => "sẵn",
        _ => "lọt",
    }
}

pub fn tam_c(d: &[Vec3], t: [u32; 3]) -> Vec3 {
    t.iter().map(|&i| d[i as usize]).sum::<Vec3>() / 3.0
}

/// Mảng `n` tam giác quanh `seed` (BFS theo đỉnh chung, chỉ trong tam giác của vùng).
pub fn mang(tam: &[[u32; 3]], seed: usize, n: usize) -> Vec<usize> {
    let mut vt: HashMap<u32, Vec<usize>> = HashMap::new();
    for (k, t) in tam.iter().enumerate() {
        t.iter().for_each(|&v| vt.entry(v).or_default().push(k));
    }
    let (mut ra, mut hang, mut da) = (vec![seed], vec![seed], std::collections::HashSet::from([seed]));
    let mut i = 0;
    while ra.len() < n && i < hang.len() {
        let k = hang[i];
        i += 1;
        for &v in &tam[k] {
            for &q in &vt[&v] {
                if ra.len() < n && da.insert(q) {
                    ra.push(q);
                    hang.push(q);
                }
            }
        }
    }
    ra
}

/// Tam giác "xấu" sẵn (lật, bẹp) ở tư thế gốc → tâm.
pub fn tam_xau(cx: &Ctx, ca: &Ca, d: &[Vec3]) -> Vec<Vec3> {
    let t = &ca.vd.tam_nhom;
    let l = lat::mat_na_lat(&cx.nvk, &ca.m, d, t);
    let b = gian::chi_tiet_gian(&cx.nvk.dinh, d, t).mat_na_bep;
    (0..t.len()).filter(|&k| l[k] || b[k]).map(|k| tam_c(d, t[k])).collect()
}

/// Ứng viên hạt giống, tốt nhất trước: xa chỗ xấu nhất, mảng `n` nằm hết trong (trong=true) / ngoài dải.
pub fn chon_hat(cx: &Ctx, ca: &Ca, dai: &[bool], trong: bool, n: usize) -> Option<(usize, f32)> {
    let t = &ca.vd.tam_nhom;
    let xau = tam_xau(cx, ca, &ca.d);
    let mut ds: Vec<(usize, f32)> = (0..t.len()).filter(|&k| dai[k] == trong).map(|k| {
        let c = tam_c(&ca.d, t[k]);
        (k, xau.iter().map(|x| x.distance(c)).fold(1.0f32, f32::min))
    }).collect();
    ds.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    ds.into_iter().take(400).find(|&(k, _)| mang(t, k, n).iter().all(|&q| dai[q] == trong))
}

pub fn lat_mang(ca: &Ca, seed: usize, n: usize) -> Vec<Vec3> {
    let t = &ca.vd.tam_nhom;
    let c = tam_c(&ca.d, t[seed]);
    let (a, b, e) = (ca.d[t[seed][0] as usize], ca.d[t[seed][1] as usize], ca.d[t[seed][2] as usize]);
    let u = (b - a).cross(e - a).normalize_or_zero().any_orthonormal_vector();
    let mut dv: Vec<u32> = mang(t, seed, n).iter().flat_map(|&q| t[q]).collect();
    dv.sort_unstable();
    dv.dedup();
    let mut moi = ca.d.clone();
    for i in dv {
        let p = ca.d[i as usize];
        moi[i as usize] = p - u * 2.0 * (p - c).dot(u);
    }
    moi
}

const O_LAT: [(&str, &str); 7] = [("hang_90", "leftUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("vai_150", "leftUpperArm"), ("nam_tay", "leftIndexProximal"),
    ("nam_tay", "leftMiddleProximal"), ("khuyu_140", "leftLowerArm"), ("goi_120", "leftLowerLeg")];

pub fn tat_ca(nv: &NhanVat, phu: &[Box<dyn XuongPhu>]) -> String {
    let cx = Ctx::moi(nv, &lbs, phu);
    let mut s = String::from("## (b) Lật mảng N tam giác (soi gương trong mặt phẳng tiếp); cột ngưỡng cũ/A/B: BẮT = lật VỪA đổi thành trượt; sẵn = trượt sẵn; lọt = không trượt\n\n| ô | chỗ | N | lật tổng a→b | lật ngoài dải a→b | cũ | A | B | dải/vùng |\n|---|---|---|---|---|---|---|---|---|\n");
    for (t, v) in O_LAT {
        let ca = cx.ca(t, v);
        let g0 = cx.pose0(&ca);
        let gl = cx.cham(&ca, &g0);
        for (trong, ten) in [(false, "NGOÀI dải"), (true, "TRONG dải")] {
            for n in [5usize, 10, 20, 40, 80] {
                let Some((k, kc)) = chon_hat(&cx, &ca, &g0.dai, trong, n) else {
                    let _ = writeln!(s, "| {t}/{v} | {ten} | {n} | không có chỗ | | | | | |");
                    continue;
                };
                let d1 = cx.do_ca(&ca, &lat_mang(&ca, k, n));
                let x = cx.cham(&ca, &d1);
                let nd = g0.dai.iter().filter(|&&q| q).count();
                let _ = writeln!(s, "| {t}/{v} | {ten} (cách xấu {:.0} mm) | {n} | {}→{} | {}→{} | {} | {} | {} | {nd}/{} |", kc * 1000.0, g0.cs.lat, d1.cs.lat, g0.lat_ng, d1.lat_ng,
                    ket(&gl[0], &x[0], "lat"), ket(&gl[1], &x[1], "lat"), ket(&gl[2], &x[2], "lat"), g0.dai.len());
            }
        }
    }
    s.push_str(&super::pha_xuyen::tat_ca(&cx));
    s
}

/// (a) LBS thuần không xương phụ: V ở khuỷu 140, gối 120, vai 150 so với ngưỡng cũ/A/B.
pub fn lbs_thuan(goc: &NhanVat, khong: &[Box<dyn XuongPhu>]) -> String {
    let cx = Ctx::moi(goc, &lbs, khong);
    let mut s = String::from("\n## (a) LBS thuần (không xương phụ)\n\n| ô | V/V0 | r/r0 | cũ trượt | A trượt | B trượt |\n|---|---|---|---|---|---|\n");
    for (t, v) in [("khuyu_120", "leftLowerArm"), ("khuyu_140", "leftLowerArm"), ("goi_120", "leftLowerLeg"), ("vai_90", "leftUpperArm"), ("vai_150", "leftUpperArm")] {
        let ca = cx.ca(t, v);
        let d = cx.pose0(&ca);
        let x = cx.cham(&ca, &d);
        let _ = writeln!(s, "| {t}/{v} | {:.3} | {:.3} | {:?} | {:?} | {:?} |", d.cs.v_v0, d.cs.r_r0, x[0], x[1], x[2]);
    }
    s
}
