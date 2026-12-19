//! (d) phá thử ĐỘC LẬP: lún/phồng theo pháp tuyến, dời tiếp tuyến, trượt trên mặt cầu quanh tâm khớp; nhiều cỡ mảng / vị trí.
use super::doi::*;
use super::o::*;
use std::collections::HashMap;
use std::fmt::Write;
use xuong_do_da::cong::ban_kinh_vung::ban_kinh;
use xuong_kieu::kieu::*;

fn ke(n: usize, tam: &[[u32; 3]]) -> Vec<Vec<u32>> {
    let mut k = vec![Vec::new(); n];
    for t in tam {
        for i in 0..3 {
            k[t[i] as usize].push(t[(i + 1) % 3]);
        }
    }
    k.iter_mut().for_each(|l| {
        l.sort_unstable();
        l.dedup();
    });
    k
}

/// ~n đỉnh quanh seed (BFS trong `cho`), trọng số 1 → 0 mượt theo bước BFS.
fn mang(ke: &[Vec<u32>], cho: &[bool], seed: u32, n: usize) -> Vec<(u32, f32)> {
    let (mut ra, mut thay, mut i) = (vec![(seed, 0u32)], std::collections::HashSet::from([seed]), 0);
    while ra.len() < n && i < ra.len() {
        let (v, d) = ra[i];
        i += 1;
        for &q in &ke[v as usize] {
            if ra.len() < n && cho[q as usize] && thay.insert(q) {
                ra.push((q, d + 1));
            }
        }
    }
    let dm = ra.last().map_or(1, |x| x.1).max(1) as f32 + 1.0;
    ra.into_iter().map(|(v, d)| (v, 1.0 - (d as f32 / dm).powi(2))).collect()
}

/// Hạt giống theo hướng `f` (điểm cao nhất) trong tập thân, cách tâm nghỉ trong [lo, hi] (m).
fn hat(o: &O, f: &dyn Fn(Vec3) -> f32, lo: f32, hi: f32) -> Option<u32> {
    let c0 = o.ca.nvk.khung.dau(o.x);
    o.than.iter().copied().filter(|&v| { let d = o.ca.nvk.dinh[v as usize].distance(c0); d >= lo && d <= hi })
        .max_by(|&a, &b| f(o.ca.nvk.dinh[a as usize] - c0).total_cmp(&f(o.ca.nvk.dinh[b as usize] - c0)))
}

fn vi_tri(o: &O) -> Vec<(&'static str, u32)> {
    let (r, rm) = ban_kinh(&o.ca.nvk.khung, o.x, o.ca.s);
    let ben = if o.ca.nvk.khung.dau(o.x).x >= 0.0 { 1.0 } else { -1.0 };
    let chan = o.vrm.ends_with("UpperLeg");
    let mut ds: Vec<(&'static str, Option<u32>)> = if chan {
        vec![("bụng dưới", hat(o, &|p| p.z + p.y, 0.3 * r, 0.8 * r)), ("bẹn trong mỏm", hat(o, &|p| p.z + p.y, 0.3 * r, 0.9 * rm)),
             ("mông", hat(o, &|p| -p.z, 0.3 * r, 0.8 * r)), ("hông ngoài", hat(o, &|p| p.x * ben, 0.3 * r, 0.8 * r))]
    } else {
        vec![("ngực bên", hat(o, &|p| p.z, 0.3 * r, 0.8 * r)), ("ngực trong mỏm", hat(o, &|p| p.z, 0.3 * r, 0.9 * rm)),
             ("lưng dưới nách", hat(o, &|p| -p.z - p.y, 0.3 * r, 0.8 * r)), ("nách", hat(o, &|p| -p.y, 0.3 * r, 0.8 * r))]
    };
    ds.drain(..).filter_map(|(n, v)| v.map(|v| (n, v))).collect()
}

#[derive(Clone, Copy)]
enum Kieu {
    Phap,
    Tiep,
    Cau,
}

fn cay(o: &O, ma: &[(u32, f32)], k: Kieu, mm: f32) -> Vec<Vec3> {
    let mut r = o.tu.dinh.clone();
    let s = o.ca.s;
    let c1 = o.tu.tg[o.x].w_axis.truncate();
    for &(v, w) in ma {
        let (v, p) = (v as usize, o.tu.dinh[v as usize]);
        let n = o.nb[v];
        r[v] = match k {
            Kieu::Phap => p + n * (mm * s / 1000.0 * w),
            Kieu::Tiep => {
                let y = Vec3::Y - n * Vec3::Y.dot(n);
                let t = if y.length() > 0.3 { y.normalize() } else { n.cross(Vec3::X).normalize_or_zero() };
                p + t * (mm * s / 1000.0 * w)
            }
            Kieu::Cau => {
                let rel = p - c1;
                let ang = mm * s / 1000.0 * w / rel.length().max(1e-4);
                c1 + glam::Quat::from_axis_angle(Vec3::X, ang) * rel
            }
        };
    }
    r
}

/// 8 thước: P hiện, N hiện, N lồi/lõm, P+(i), (ii) snapshot 1,5/0, (ii) bao 1,5/0, (ii) quay cứng hiệu chỉnh, (ii) 1 phía lún<−1,5.
fn cot(b: &Bat, o: &O) -> [bool; 8] {
    [b.p, b.n, b.nll, b.i, b.snap.max_abs > 1.5 || b.snap.dem > 0, b.env.0 > 1.5 || b.env.1 > 0,
     b.rig.max_abs > o.rigid_thr.0 || b.rig.dem > o.rigid_thr.1, b.snap.lun < -1.5]
}

pub fn chay() -> String {
    let doi = cac_doi(true);
    let ca: HashMap<&str, Ca> = doi.iter().map(|d| (d.ma, dung(d))).collect();
    let app = &ca["APP"];
    let tot: Vec<&Ca> = ["G19", "G20", "A14", "AV1", "APP_E", "GOC4", "CO"].iter().map(|m| &ca[m]).collect();
    let mut md = String::from("# (d) phá thử độc lập (APP). Số = bị bắt / số vị trí. Cột: P hiện · N hiện(mọi chỉ số) · N lồi/lõm riêng · P+(i) · (ii)snapshot 1,5/0 · (ii)bao ứng viên 1,5/0 · (ii)quay cứng(N hiệu chỉnh) · (ii)1 phía lún<−1,5\n");
    let ke_d = ke(app.nvk.dinh.len(), &app.nvk.tam);
    for (tt, vrm) in [("hang_90", "leftUpperLeg"), ("ngoi_xom", "leftUpperLeg"), ("vai_150", "leftUpperArm")] {
        let khac: Vec<&Tu> = tot.iter().map(|c| c.tu(tt)).collect();
        let o = O::moi(app, tt, vrm, &khac);
        let vt = vi_tri(&o);
        let cho = { let mut m = vec![false; app.nvk.dinh.len()]; o.than.iter().for_each(|&v| m[v as usize] = true); m };
        let _ = writeln!(md, "\n## {tt}/{vrm}: thân {} đỉnh; quay cứng ngưỡng {:.2}/{}; vị trí {:?}\n", o.than.len(), o.rigid_thr.0, o.rigid_thr.1, vt.iter().map(|x| x.0).collect::<Vec<_>>());
        let _ = writeln!(md, "| kiểu | mảng | mm | dấu − (lún/−t/−cầu) | dấu + (phồng/+t/+cầu) |\n|---|---|---|---|---|");
        let ghi = |ten: &str, k: Kieu, mms: &[f32], md: &mut String| {
            for n in [500usize, 100, 30, 8] {
                for &mm in mms {
                    let mut c = [[0u32; 8]; 2];
                    for (_, sd) in &vt {
                        let ma = mang(&ke_d, &cho, *sd, n);
                        for (j, dau) in [-1.0f32, 1.0].iter().enumerate() {
                            let b = o.thu(&cay(&o, &ma, k, dau * mm));
                            cot(&b, &o).iter().enumerate().for_each(|(i, x)| c[j][i] += *x as u32);
                        }
                    }
                    let f = |a: &[u32; 8]| a.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" ");
                    let _ = writeln!(md, "| {ten} | {n} | {mm} | {} | {} |", f(&c[0]), f(&c[1]));
                }
            }
        };
        ghi("pháp tuyến", Kieu::Phap, &[3.0, 5.0, 10.0, 20.0, 35.0], &mut md);
        ghi("tiếp tuyến", Kieu::Tiep, &[10.0, 20.0], &mut md);
        ghi("trượt cầu", Kieu::Cau, &[20.0, 35.0], &mut md);
        let _ = writeln!(md, "\n(mỗi ô bảng: {} vị trí; thước theo thứ tự cột trên)", vt.len());
    }
    md
}
