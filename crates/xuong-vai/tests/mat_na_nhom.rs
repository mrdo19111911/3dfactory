//! Phân nhóm TỪNG điểm ảnh "da lộ" của VAI-2.6 trên 3 áo thật (cùng đường ống, cùng dải chấm, cùng khung ảnh
//! như `mat_na_that`): mỗi px da lộ = ảnh A (thân đã ẩn + áo) thấy DA mặt trước của tam giác `duoi_ao`, ảnh B (áo
//! một mình) thấy MẶT NGOÀI áo. Tại điểm da P (pháp tuyến n ở tư thế đó) dò áo theo −n và +n (≤ 5 cm):
//! - lat: thước CŨ (mặt ngoài theo chiều quấn) đếm, thước mới (`mat_ngoai::co_lat` ở tư thế đo) không — lỗi thước;
//! - lun: áo nằm DƯỚI da (−n gần hơn +n) → da chồi qua áo — lộ thật;
//! - khe: áo nằm trên da theo pháp tuyến nhưng tia nhìn lọt mép (cổ/gấu/tay) — thấy qua khe;
//! - ho: không có áo quanh P theo ±n ở tư thế này (mép áo đã trượt khỏi chỗ này) — da hở.
//! Chạy: cargo test --release --offline -p xuong-vai --test mat_na_nhom -- --ignored --nocapture
#![allow(dead_code)]
mod chung_that;
mod chung_vua;

use chung_that::bo::ThanThat;
use chung_that::buoc::{buoc_om_n, map_song_song, than_cuoi};
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::tu_the::khung_chuyen;
use chung_vua::mac;
use std::collections::BTreeMap;
use xuong_kieu::kieu::TuThe;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::anh_da_lo::HUONG;
use xuong_vai::kieu::{LoaiManh, LopDo, Manh, ThamSoAn, TuTheAn, Vec3};
use xuong_vai::mat_na_an::{thu_mat_na_an, thu_mat_na_an_nhieu};
use xuong_vai::mat_ngoai::co_lat;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::tia_ao::TiaAo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

const KHUNG: usize = 12;
const CO: usize = 256;
const AO0: i64 = 1_000_000;
const NHOM: [&str; 4] = ["lat", "lun", "khe", "ho"];

fn huong_cao(e: f32) -> Vec<[f32; 3]> {
    [0.0f32, 90.0, 180.0, 270.0]
        .map(|az| { let (e, az) = (e.to_radians(), az.to_radians()); [e.cos() * az.sin(), -e.sin(), e.cos() * az.cos()] })
        .to_vec()
}

fn tai_tu_the(t: &ThanThat, om: &[OmGoc], den: &TuThe, s: f32) -> (Vec<Vec3>, Vec<Vec<Vec3>>) {
    let than0 = mac(&t.nv);
    let mut oc: Vec<OmChay> = om.iter().map(|g| OmChay::moi(g, &than0)).collect();
    let dich = khung_chuyen(&t.nghi, den, (s * KHUNG as f32).round() as usize, KHUNG);
    buoc_om_n(t, &mut t.tk.clone(), &mut oc, &dich, KHUNG, 2);
    (than_cuoi(t, &khung_chuyen(&t.nghi, &dich, KHUNG, KHUNG)), oc.iter().map(|o| o.dinh.clone()).collect())
}

/// Bộ đệm id + độ sâu + mặt trước (luật vẽ trùng `anh_da_lo`).
struct Anh { z: Vec<f32>, id: Vec<i64>, truoc: Vec<bool> }

struct Khung { u: Vec3, v: Vec3, d: Vec3, goc: [f32; 2], co: f32 }

fn ve(a: &mut Anh, k: &Khung, tri: [Vec3; 3], id: i64) {
    let ch = |p: Vec3| [(p.dot(k.u) - k.goc[0]) / k.co, (p.dot(k.v) - k.goc[1]) / k.co, p.dot(k.d)];
    let (pa, pb, pc) = (ch(tri[0]), ch(tri[1]), ch(tri[2]));
    let dt = (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pc[0] - pa[0]) * (pb[1] - pa[1]);
    if !(dt.abs() > 0.0) { return; }
    let truoc = (tri[1] - tri[0]).cross(tri[2] - tri[0]).dot(k.d) < 0.0;
    let lo = |i: usize| pa[i].min(pb[i]).min(pc[i]).floor().max(0.0) as usize;
    let hi = |i: usize| (pa[i].max(pb[i]).max(pc[i]).ceil().max(0.0) as usize).min(CO);
    for y in lo(1)..hi(1) {
        for x in lo(0)..hi(0) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let w = |p: [f32; 3], q: [f32; 3]| ((q[0] - p[0]) * (py - p[1]) - (px - p[0]) * (q[1] - p[1])) / dt;
            let (wa, wb, wc) = (w(pb, pc), w(pc, pa), w(pa, pb));
            if wa < 0.0 || wb < 0.0 || wc < 0.0 { continue; }
            let z = wa * pa[2] + wb * pb[2] + wc * pc[2];
            let i = y * CO + x;
            if z < a.z[i] { a.z[i] = z; a.id[i] = id; a.truoc[i] = truoc; }
        }
    }
}

/// Khoảng tới áo gần nhất theo tia (chia đôi trên `TiaAo::chan`, sai < 0,1 mm); None nếu không chạm trong `dai`.
fn khoang(tia: &[TiaAo], p: Vec3, d: Vec3, dai: f32) -> Option<f32> {
    let cham = |t: f32| tia.iter().any(|x| x.chan(p, d, 0.0, t));
    if !cham(dai) { return None; }
    let (mut lo, mut hi) = (0.0f32, dai);
    while hi - lo > 1e-4 { let m = 0.5 * (lo + hi); if cham(m) { hi = m } else { lo = m } }
    Some(hi)
}

/// Một px da lộ: (nhóm, tam giác thân, khe nhìn zB − zA, sâu áo dưới da, thước cũ có đếm).
type Px = (usize, i64, f32, f32, bool);

fn mot_anh(than_p: &[Vec3], tam: &[[u32; 3]], an: &[bool], duoi: &[bool], dinh: &[Vec<Vec3>], om: &[&Manh],
           lat: &[Vec<bool>], h: [f32; 3]) -> ([u64; 2], Vec<Px>) {
    let d = Vec3::from_array(h).normalize();
    let u = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(d).normalize() };
    let v = d.cross(u);
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for (dm, m) in dinh.iter().zip(om) {
        for p in m.tam.iter().flatten().map(|&i| dm[i as usize]) {
            let q = [p.dot(u), p.dot(v)];
            for k in 0..2 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); }
        }
    }
    let co = (hi[0] - lo[0]).max(hi[1] - lo[1]) * 1.1 / CO as f32;
    let goc = [0.5 * (lo[0] + hi[0]) - 0.5 * CO as f32 * co, 0.5 * (lo[1] + hi[1]) - 0.5 * CO as f32 * co];
    let k = Khung { u, v, d, goc, co };
    let nw = || Anh { z: vec![f32::INFINITY; CO * CO], id: vec![-1; CO * CO], truoc: vec![false; CO * CO] };
    let (mut a, mut b) = (nw(), nw());
    for (ti, tr) in tam.iter().enumerate() {
        if !an[ti] { ve(&mut a, &k, tr.map(|i| than_p[i as usize]), ti as i64); }
    }
    for (mi, (dm, m)) in dinh.iter().zip(om).enumerate() {
        for (ti, tr) in m.tam.iter().enumerate() {
            let p = tr.map(|i| dm[i as usize]);
            let id = AO0 * (mi as i64 + 1) + ti as i64;
            ve(&mut a, &k, p, id);
            ve(&mut b, &k, p, id);
        }
    }
    let tia: Vec<TiaAo> = dinh.iter().zip(om).map(|(dm, m)| TiaAo::dung(dm, &m.tam)).collect();
    let (mut vung, mut ra) = ([0u64; 2], Vec::new());
    for i in 0..CO * CO {
        let ao_b = b.id[i] >= AO0;
        let (mi, gi) = if ao_b { ((b.id[i] / AO0 - 1) as usize, (b.id[i] % AO0) as usize) } else { (0, 0) };
        let (cu, moi) = (ao_b && b.truoc[i], ao_b && b.truoc[i] != lat[mi][gi]);
        vung[0] += cu as u64;
        vung[1] += moi as u64;
        let ti = a.id[i];
        if !((cu || moi) && ti >= 0 && ti < AO0 && a.truoc[i] && duoi[ti as usize]) { continue; }
        let (x, y) = ((i % CO) as f32 + 0.5, (i / CO) as f32 + 0.5);
        let p = u * (goc[0] + x * co) + v * (goc[1] + y * co) + d * a.z[i];
        let [pa, pb, pc] = tam[ti as usize].map(|j| than_p[j as usize]);
        let n = (pb - pa).cross(pc - pa).normalize_or_zero();
        let (duoi_da, tren_da) = (khoang(&tia, p, -n, 0.05), khoang(&tia, p, n, 0.05));
        let nhom = if !moi { 0 } else {
            match (duoi_da, tren_da) {
                (Some(x), Some(y)) if x <= y => 1,
                (Some(_), None) => 1,
                (_, Some(_)) => 2,
                _ => 3,
            }
        };
        ra.push((nhom, ti, b.z[i] - a.z[i], duoi_da.unwrap_or(0.0), cu));
    }
    (vung, ra)
}

/// Cấu trúc mặt áo ở nghỉ (sau vừa dáng): số tam giác, số "lật" (pháp tuyến · hướng ra của kc thân < 0), số tam
/// giác trùng vị trí (hai mặt chồng), số cạnh trong lệch chiều (hai tam giác kề duyệt cùng chiều), số thành phần
/// liên thông và số thành phần có > 50 % tam giác lật.
#[test]
#[ignore = "GLB thật + thân A"]
fn cau_truc_mat_ao() {
    let Some(t) = ThanThat::nap() else { panic!("thiếu thân A") };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) { continue; }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Om && m.lop == LopDo::Ngoai) {
            let lat: Vec<bool> = m.tam.iter().map(|tr| {
                let [a, b, c] = tr.map(|i| m.dinh[i as usize]);
                (b - a).cross(c - a).dot(t.kc.kc((a + b + c) / 3.0).1) < 0.0
            }).collect();
            let q = |p: Vec3| [(p.x * 1e5) as i64, (p.y * 1e5) as i64, (p.z * 1e5) as i64];
            let mut trung: BTreeMap<[[i64; 3]; 3], u32> = BTreeMap::new();
            for tr in &m.tam { let mut k = tr.map(|i| q(m.dinh[i as usize])); k.sort(); *trung.entry(k).or_default() += 1; }
            let n_trung: u32 = trung.values().filter(|&&n| n > 1).sum();
            let mut canh: BTreeMap<(u32, u32), Vec<(usize, bool)>> = BTreeMap::new();
            for (k, tr) in m.tam.iter().enumerate() {
                for j in 0..3 { let (a, b) = (tr[j], tr[(j + 1) % 3]); canh.entry((a.min(b), a.max(b))).or_default().push((k, a < b)); }
            }
            let lech = canh.values().filter(|v| v.len() == 2 && v[0].1 == v[1].1).count();
            // Thành phần liên thông qua cạnh chung.
            let mut cha: Vec<usize> = (0..m.tam.len()).collect();
            fn goc(c: &mut [usize], mut x: usize) -> usize { while c[x] != x { c[x] = c[c[x]]; x = c[x]; } x }
            for v in canh.values() { for w in v.windows(2) { let (a, b) = (goc(&mut cha, w[0].0), goc(&mut cha, w[1].0)); cha[a] = b; } }
            let mut tp: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
            for k in 0..m.tam.len() { let r = goc(&mut cha, k); let e = tp.entry(r).or_default(); e.0 += 1; e.1 += lat[k] as u32; }
            let tp_lat = tp.values().filter(|x| 2 * x.1 > x.0).count();
            let tp_lon: Vec<(u32, u32)> = { let mut v: Vec<_> = tp.values().copied().collect(); v.sort_by(|a, b| b.0.cmp(&a.0)); v.truncate(8); v };
            println!("{glb}/{}: {} tam giác, lật {}, trùng vị trí {n_trung}, cạnh lệch chiều {lech}, {} thành phần ({tp_lat} phần đa số lật); lớn nhất (số, lật): {tp_lon:?}",
                     m.ten, m.tam.len(), lat.iter().filter(|&&x| x).count(), tp.len());
        }
    }
}

#[test]
#[ignore = "GLB thật + thân A"]
fn phan_nhom_da_lo() {
    let Some(t) = ThanThat::nap() else { panic!("thiếu thân A") };
    let kho = KhoThat::mo();
    let than = mac(&t.nv);
    let mut bang = Vec::new();
    for ten in kho.ten() {
        let glb = kho.glb(&ten);
        if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) { continue; }
        let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om && m.lop == LopDo::Ngoai).collect();
        if om.is_empty() { continue; }
        let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
        let viec: Vec<(usize, f32)> = (0..t.tu_the.len()).flat_map(|k| [(k, 1.0f32), (k, 0.5)]).collect();
        let dung: Vec<(Vec<Vec3>, Vec<Vec<Vec3>>)> = map_song_song(&viec, |&(k, s)| tai_tu_the(&t, &goc, &t.tu_the[k].1, s));
        let tt: Vec<TuTheAn> = dung.iter().step_by(2).map(|(a, m)| TuTheAn { than: a.clone(), manh: m.clone() }).collect();
        let ts = ThamSoAn::default();
        let an = thu_mat_na_an_nhieu(&than, &om, &tt, &ts).expect("mặt nạ");
        let duoi = thu_mat_na_an(&than, &om, &ThamSoAn { le_mep: 0.0, ..ts }).expect("dưới áo");
        let mut dai: Vec<[f32; 3]> = HUONG.to_vec();
        [45.0f32, 30.0, 15.0, 0.0, -15.0, -30.0].iter().for_each(|&e| dai.extend(huong_cao(e)));
        let anh: Vec<(usize, usize)> = (0..viec.len()).flat_map(|v| (0..dai.len()).map(move |h| (v, h))).collect();
        // Cờ lật của thước mới, ở đúng tư thế đo (như `anh_da_lo`).
        let lat_v: Vec<Vec<Vec<bool>>> = map_song_song(&(0..viec.len()).collect::<Vec<_>>(), |&v| {
            let (tm, dm) = &dung[v];
            let ao: Vec<(&[Vec3], &[[u32; 3]])> = dm.iter().zip(&om).map(|(d, m)| (&d[..], &m.tam[..])).collect();
            co_lat((tm, &t.nv.tam), &ao)
        });
        let kq = map_song_song(&anh, |&(v, h)| {
            let (tm, dm) = &dung[v];
            mot_anh(tm, &t.nv.tam, &an, &duoi, dm, &om, &lat_v[v], dai[h])
        });
        // Gộp theo (tư thế, s) như `mat_na_that`: (vùng cũ, vùng mới, da lộ cũ, nhóm).
        let mut theo: Vec<(u64, u64, u64, [u64; 4])> = vec![(0, 0, 0, [0; 4]); viec.len()];
        let mut tri: BTreeMap<(usize, i64), (u64, f32, f32)> = BTreeMap::new();
        let mut sau_lun = [0u64; 5];
        for (k, (vg, px)) in kq.iter().enumerate() {
            let v = anh[k].0;
            theo[v].0 += vg[0];
            theo[v].1 += vg[1];
            for &(g, ti, khe, sau, cu) in px {
                theo[v].2 += cu as u64;
                theo[v].3[g] += 1;
                let e = tri.entry((g, ti)).or_insert((0, 0.0, 0.0));
                e.0 += 1; e.1 = e.1.max(khe); e.2 = e.2.max(sau);
                if g == 1 { sau_lun[[0.001, 0.003, 0.01, 0.03].iter().position(|&m| sau < m).unwrap_or(4)] += 1; }
            }
        }
        let pt = |x: u64, vg: u64| 100.0 * x as f64 / vg.max(1) as f64;
        let moi_pt = |x: &(u64, u64, u64, [u64; 4])| pt(x.3[1..].iter().sum(), x.1);
        let cu_max = theo.iter().map(|x| pt(x.2, x.0)).fold(0.0, f64::max);
        let vmax = (0..viec.len()).max_by(|&a, &b| moi_pt(&theo[a]).total_cmp(&moi_pt(&theo[b]))).unwrap();
        let (vc, vg, _, nh) = theo[vmax];
        println!("== {glb}: ẩn {}; da lộ lớn nhất: thước cũ {cu_max:.4} %, thước mới {:.4} %", an.iter().filter(|&&x| x).count(), moi_pt(&theo[vmax]));
        println!("  ảnh lớn nhất (thước mới) {}×{}: vùng cũ {vc} / mới {vg} px; nhóm {:?}", t.tu_the[viec[vmax].0].0, viec[vmax].1,
                 NHOM.iter().zip(nh).enumerate().map(|(g, (n, x))| format!("{n} {x} ({:.4} %)", pt(x, if g == 0 { vc } else { vg }))).collect::<Vec<_>>());
        // Cách đếm khác (đề xuất, KHÔNG chấm): chỉ da chồi qua áo (lun); lun + khe.
        let max_theo = |f: &dyn Fn(&[u64; 4]) -> u64| (0..viec.len()).map(|v| (pt(f(&theo[v].3), theo[v].1), v))
            .max_by(|a, b| a.0.total_cmp(&b.0)).map(|(p, v)| format!("{p:.4} % ({}×{})", t.tu_the[viec[v].0].0, viec[v].1)).unwrap();
        println!("  ĐỀ XUẤT: chỉ lun {}; lun+khe {}", max_theo(&|n| n[1]), max_theo(&|n| n[1] + n[2]));
        let tong: [u64; 4] = std::array::from_fn(|g| theo.iter().map(|x| x.3[g]).sum());
        println!("  mọi ảnh: nhóm {:?}; lún sâu <1/<3/<10/<30/≥30 mm: {sau_lun:?}", NHOM.iter().zip(tong).collect::<Vec<_>>());
        for (v, x) in theo.iter().enumerate() {
            println!("   {}×{}: cũ {:.4} %, mới {:.4} % {:?}", t.tu_the[viec[v].0].0, viec[v].1, pt(x.2, x.0), moi_pt(x), x.3);
        }
        for g in 0..4 {
            let mut ds: Vec<_> = tri.iter().filter(|x| x.0 .0 == g).collect();
            ds.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
            for ((_, ti), (n, khe, sau)) in ds.iter().take(5) {
                let c0 = t.nv.tam[*ti as usize].iter().map(|&i| than.dinh[i as usize]).fold(Vec3::ZERO, |s, p| s + p) / 3.0;
                println!("   [{}] tam giác {ti}: {n} px, khe nhìn max {:.1} mm, lún max {:.1} mm, tâm nghỉ ({:.3},{:.3},{:.3})",
                         NHOM[g], khe * 1000.0, sau * 1000.0, c0.x, c0.y, c0.z);
            }
        }
        bang.push((glb, nh, vc, vg, tong));
    }
    println!("BẢNG (ảnh lớn nhất theo thước mới: lat/lun/khe/ho px; vùng cũ/mới; mọi ảnh):");
    for (g, nh, vc, vg, tong) in &bang { println!("  {g}: {nh:?} / {vc}/{vg}; {tong:?}"); }
}
