//! Chẩn đoán mặt nạ ẩn trên áo thật (VAI-2.6): chỉ ra tam giác thân gây thủng / da lộ trong dải chấm.
//! `bien_the_mat_na` CHẤM điều nó chứng minh: mặt nạ cuối không gây lộ thêm (theo tập điểm ảnh, so "không ẩn"):
//! 0 px thủng do mặt nạ và da lộ mỗi (tư thế, s) ≤ da lộ khi không ẩn gì.
//! Phần nặng (vừa dáng, 12 lần đẩy áo, mặt nạ cuối, mặt nạ "che mọi tư thế") tính MỘT lần cho cả hai test
//! (`OnceLock`) — trước đây mỗi test tự tính lại (788 s tổng).
//! Chạy: cargo test --release --offline -p xuong-vai --test mat_na_cd -- --ignored --nocapture
#![allow(dead_code)]
mod chung_that;
mod chung_vua;
mod mat_na_px;

use chung_that::bo::ThanThat;
use chung_that::buoc::{buoc_om_n, map_song_song, than_cuoi};
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::tu_the::khung_chuyen;
use chung_vua::mac;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use xuong_kieu::kieu::TuThe;
use xuong_vai::kieu::{BoDo, LoaiManh, LopDo, Manh, ThamSoAn, TuTheAn, Vec3};
use xuong_vai::kin_nhin::ThamSoNhin;
use xuong_vai::mat_na_an::{thu_mat_na_an, thu_mat_na_an_nhieu, thu_mat_na_an_nhin};
use xuong_vai::mat_ngoai::co_lat;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

const KHUNG: usize = 12;
const CO: usize = 256;

/// Bộ đệm id: id = tam giác (thân: chỉ số; áo: 1_000_000 + mảnh*… ), mặt trước hay sau.
struct Anh { z: Vec<f32>, id: Vec<i64>, truoc: Vec<bool> }

fn ve(a: &mut Anh, u: Vec3, v: Vec3, d: Vec3, goc: [f32; 2], co: f32, tri: [Vec3; 3], id: i64) {
    let ch = |p: Vec3| [(p.dot(u) - goc[0]) / co, (p.dot(v) - goc[1]) / co, p.dot(d)];
    let (pa, pb, pc) = (ch(tri[0]), ch(tri[1]), ch(tri[2]));
    let dt = (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pc[0] - pa[0]) * (pb[1] - pa[1]);
    if !(dt.abs() > 0.0) { return; }
    let truoc = (tri[1] - tri[0]).cross(tri[2] - tri[0]).dot(d) < 0.0;
    let lo = |k: usize| pa[k].min(pb[k]).min(pc[k]).floor().max(0.0) as usize;
    let hi = |k: usize| (pa[k].max(pb[k]).max(pc[k]).ceil().max(0.0) as usize).min(CO);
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

fn tai_tu_the(t: &ThanThat, om: &[OmGoc], den: &TuThe, s: f32) -> (Vec<Vec3>, Vec<Vec<Vec3>>) {
    let than0 = mac(&t.nv);
    let mut oc: Vec<OmChay> = om.iter().map(|g| OmChay::moi(g, &than0)).collect();
    let dich = khung_chuyen(&t.nghi, den, (s * KHUNG as f32).round() as usize, KHUNG);
    buoc_om_n(t, &mut t.tk.clone(), &mut oc, &dich, KHUNG, 2);
    (than_cuoi(t, &khung_chuyen(&t.nghi, &dich, KHUNG, KHUNG)), oc.iter().map(|o| o.dinh.clone()).collect())
}

fn kc_doan2(q: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let t = (((q - a).dot(ab)) / ab.length_squared().max(1e-20)).clamp(0.0, 1.0);
    (a + t * ab - q).length_squared()
}

/// Một áo đã qua đường ống: bộ sau vừa dáng, chỉ số mảnh Om/Ngoai, (tư thế, s), dáng mỗi việc, mặt nạ.
struct Ca { glb: String, moi: BoDo, chi: Vec<usize>, viec: Vec<(usize, f32)>, dung: Vec<(Vec<Vec3>, Vec<Vec<Vec3>>)>,
            tt: Vec<TuTheAn>, an: Vec<bool>, duoi: Vec<bool>, che_het: Vec<bool> }

impl Ca {
    fn om(&self) -> Vec<&Manh> { self.chi.iter().map(|&k| &self.moi.manh[k]).collect() }
}

/// Thân A + các áo thử, dựng một lần. Thiếu thân A → đỏ (trừ khi XUONG_CHO_THIEU_THAN_A=1, như `mat_na_that`).
fn chung() -> Option<&'static (ThanThat, Vec<Ca>)> {
    static O: OnceLock<Option<(ThanThat, Vec<Ca>)>> = OnceLock::new();
    let r = O.get_or_init(|| {
        let t = ThanThat::nap()?;
        let kho = KhoThat::mo();
        let than = mac(&t.nv);
        let mut ds = Vec::new();
        for ten in kho.ten() {
            let glb = kho.glb(&ten);
            if !["ao_thun", "jean_ao", "ao_quan_tam"].iter().any(|k| glb.contains(k)) { continue; }
            let Ok((mut bo, cao)) = kho.nap(&ten) else { continue };
            phan_loai_bo(&mut bo, &than, &t.kc, &[]);
            let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
            let chi: Vec<usize> = (0..moi.manh.len()).filter(|&k| moi.manh[k].loai == LoaiManh::Om && moi.manh[k].lop == LopDo::Ngoai).collect();
            if chi.is_empty() { continue; }
            let om: Vec<&Manh> = chi.iter().map(|&k| &moi.manh[k]).collect();
            let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi(m, &than)).collect();
            let viec: Vec<(usize, f32)> = (0..t.tu_the.len()).flat_map(|k| [(k, 1.0f32), (k, 0.5)]).collect();
            let dung = map_song_song(&viec, |&(k, s)| tai_tu_the(&t, &goc, &t.tu_the[k].1, s));
            let tt: Vec<TuTheAn> = dung.iter().step_by(2).map(|(a, m)| TuTheAn { than: a.clone(), manh: m.clone() }).collect();
            let ts = ThamSoAn::default();
            let an = thu_mat_na_an_nhieu(&than, &om, &tt, &ts).expect("mặt nạ");
            let duoi = thu_mat_na_an(&than, &om, &ThamSoAn { le_mep: 0.0, ..ts }).expect("dưới áo");
            let che_het = thu_mat_na_an_nhin(&than, &om, &tt, &ts, None).unwrap();
            ds.push(Ca { glb, moi, chi, viec, dung, tt, an, duoi, che_het });
        }
        Some((t, ds))
    });
    if r.is_none() {
        assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "thiếu tệp nguồn thân A");
        println!("BỎ QUA: thiếu thân A (XUONG_CHO_THIEU_THAN_A=1)");
    }
    r.as_ref()
}

/// 4 phương vị × 6 độ cao (dải chấm) + 12 hướng chuẩn.
fn bo_huong() -> Vec<[f32; 3]> {
    let mut hs: Vec<[f32; 3]> = vec![];
    for az in [0.0f32, 90.0, 180.0, 270.0] { for e in [45.0f32, 30.0, 15.0, 0.0, -15.0, -30.0] { let (e, az) = (e.to_radians(), az.to_radians()); hs.push([e.cos() * az.sin(), -e.sin(), e.cos() * az.cos()]); } }
    hs.extend(xuong_vai::anh_da_lo::HUONG);
    hs
}

/// Một ảnh chẩn đoán: (tam giác thân thủng, (tam giác thân da lộ, khe nhìn)) — luật như `anh_da_lo`.
fn anh_cd(tam: &[[u32; 3]], dung: &(Vec<Vec3>, Vec<Vec<Vec3>>), om: &[&Manh], an: &[bool], duoi: &[bool],
          lat: &[Vec<bool>], h: Vec3) -> (Vec<i64>, Vec<(i64, f32)>) {
    let (tm, dinh) = dung;
    let d = h.normalize();
    let u = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(d).normalize() };
    let vv = d.cross(u);
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for (dm, m) in dinh.iter().zip(om) { for p in m.tam.iter().flatten().map(|&i| dm[i as usize]) {
        let q = [p.dot(u), p.dot(vv)];
        for k in 0..2 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); } } }
    let co = (hi[0] - lo[0]).max(hi[1] - lo[1]) * 1.1 / CO as f32;
    let goc = [0.5 * (lo[0] + hi[0]) - 0.5 * CO as f32 * co, 0.5 * (lo[1] + hi[1]) - 0.5 * CO as f32 * co];
    let nw = || Anh { z: vec![f32::INFINITY; CO * CO], id: vec![-1; CO * CO], truoc: vec![false; CO * CO] };
    let (mut a, mut b, mut c) = (nw(), nw(), nw());
    for (ti, tr) in tam.iter().enumerate() {
        let p = tr.map(|i| tm[i as usize]);
        if !an[ti] { ve(&mut a, u, vv, d, goc, co, p, ti as i64); }
        ve(&mut c, u, vv, d, goc, co, p, ti as i64);
    }
    for (mi, (dm, m)) in dinh.iter().zip(om).enumerate() { for (ti, tr) in m.tam.iter().enumerate() {
        let p = tr.map(|i| dm[i as usize]);
        let id = 1_000_000 * (mi as i64 + 1) + ti as i64;
        ve(&mut a, u, vv, d, goc, co, p, id); ve(&mut b, u, vv, d, goc, co, p, id); ve(&mut c, u, vv, d, goc, co, p, id);
    } }
    let (mut thung, mut dalo) = (Vec::new(), Vec::new());
    for i in 0..CO * CO {
        let ao_c = c.id[i] >= 1_000_000;
        if c.id[i] >= 0 && !ao_c && (a.id[i] < 0 || (a.id[i] < 1_000_000 && !a.truoc[i])) { thung.push(c.id[i]); }
        let ao_b = b.id[i] >= 1_000_000;
        let vung = ao_b && b.truoc[i] != lat[(b.id[i] / 1_000_000 - 1) as usize][(b.id[i] % 1_000_000) as usize];
        if vung && a.id[i] >= 0 && a.id[i] < 1_000_000 && a.truoc[i] && duoi[a.id[i] as usize] {
            dalo.push((a.id[i], b.z[i] - a.z[i]));
        }
    }
    (thung, dalo)
}

#[test]
#[ignore = "GLB thật"]
fn chan_doan_mat_na() {
    let Some((t, ds)) = chung() else { return };
    let than = mac(&t.nv);
    for ca in ds {
        let (glb, om, viec, dung, tt, an, duoi) = (&ca.glb, ca.om(), &ca.viec, &ca.dung, &ca.tt, &ca.an, &ca.duoi);
        let ts = ThamSoAn::default();
        let che_nghi = thu_mat_na_an(&than, &om, &ts).unwrap();
        let nhin_nghi = thu_mat_na_an_nhin(&than, &om, &[], &ts, Some(&ThamSoNhin::default())).unwrap();
        let (che_hết, _) = (&ca.che_het, tt);
        let cd = |id: usize| -> String {
            let tr = t.nv.tam[id];
            let c0 = tr.iter().map(|&i| than.dinh[i as usize]).fold(Vec3::ZERO, |s, p| s + p) / 3.0;
            let (mut db, mut dv) = (f32::INFINITY, f32::INFINITY);
            for m in &om {
                let mut dem: BTreeMap<(u32, u32), u32> = BTreeMap::new();
                for tr in &m.tam { for k in 0..3 { let (a, b) = (tr[k], tr[(k + 1) % 3]); *dem.entry((a.min(b), a.max(b))).or_default() += 1; } }
                for (&(a, b), &n) in &dem { if n == 1 { db = db.min(kc_doan2(c0, m.dinh[a as usize], m.dinh[b as usize]).sqrt()); } }
                for p in &m.dinh { dv = dv.min((*p - c0).length()); }
            }
            format!("cờ[che_nghỉ={} nhìn_nghỉ={} che_mọi_tt={} cuối={}] cách biên {:.0} mm, đỉnh áo gần nhất {:.1} mm", che_nghi[id], nhin_nghi[id], che_hết[id], an[id], db * 1000.0, dv * 1000.0)
        };
        println!("== {glb}: ẩn {} tam giác", an.iter().filter(|&&x| x).count());
        let bo_h: Vec<Vec3> = bo_huong().into_iter().map(Vec3::from_array).collect();
        let anh: Vec<(usize, usize)> = (0..viec.len()).flat_map(|v| (0..bo_h.len()).map(move |h| (v, h))).collect();
        // Mặt ngoài áo theo hình học như thước `anh_da_lo` (cờ lật ở từng tư thế).
        let lat: Vec<Vec<Vec<bool>>> = map_song_song(&(0..viec.len()).collect::<Vec<_>>(), |&v| {
            let ao: Vec<(&[Vec3], &[[u32; 3]])> = dung[v].1.iter().zip(&om).map(|(d, m)| (&d[..], &m.tam[..])).collect();
            co_lat((&dung[v].0, &t.nv.tam), &ao)
        });
        let kq = map_song_song(&anh, |&(v, h)| anh_cd(&t.nv.tam, &dung[v], &om, an, duoi, &lat[v], bo_h[h]));
        // Gom thủng theo tam giác.
        let mut tung: BTreeMap<i64, Vec<String>> = BTreeMap::new();
        let mut gap = [0u64; 6];
        let mut theo_tt: BTreeMap<String, u64> = BTreeMap::new();
        let mut dalo_tri: BTreeMap<i64, (u64, f32)> = BTreeMap::new();
        for (i, (th, dl)) in kq.iter().enumerate() {
            let (v, h) = anh[i];
            if h < 24 { for &id in th { tung.entry(id).or_default().push(format!("{}×{} h{}", t.tu_the[viec[v].0].0, viec[v].1, h)); } }
            if h < 24 {
                for &(id, g) in dl {
                    let k = if g < 0.0 { 0 } else if g < 0.001 { 1 } else if g < 0.003 { 2 } else if g < 0.01 { 3 } else if g < 0.03 { 4 } else { 5 };
                    gap[k] += 1;
                    *theo_tt.entry(format!("{}×{}", t.tu_the[viec[v].0].0, viec[v].1)).or_default() += 1;
                    let e = dalo_tri.entry(id).or_insert((0, 0.0));
                    e.0 += 1; e.1 = e.1.max(g);
                }
            }
        }
        println!("  da lộ theo khe sâu (skin trước áo bao nhiêu m): <0:{} <1mm:{} <3mm:{} <1cm:{} <3cm:{} ≥3cm:{}", gap[0], gap[1], gap[2], gap[3], gap[4], gap[5]);
        println!("  da lộ px theo tư thế: {theo_tt:?}");
        let mut ds: Vec<_> = dalo_tri.iter().collect();
        ds.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        for (id, (n, g)) in ds.iter().take(8) {
            let tr = t.nv.tam[**id as usize];
            let c0 = tr.iter().map(|&i| than.dinh[i as usize]).fold(Vec3::ZERO, |s, p| s + p) / 3.0;
            println!("   da lộ tri {id}: {n} px, khe tối đa {g:.4}, tâm nghỉ {c0:?}, {}", cd(**id as usize));
        }
        let bb = om.iter().flat_map(|m| m.dinh.iter()).fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(l, h), p| (l.min(*p), h.max(*p)));
        println!("  hộp áo nghỉ: {:?} .. {:?}", bb.0, bb.1);
        // Khoảng áo–da dọc pháp tuyến (tư thế A×1): + = áo nằm NGOÀI da, − = áo nằm DƯỚI da (lún).
        {
            let (tm, dinh) = &dung[0];
            let hit = |c: Vec3, d: Vec3| -> f32 {
                let mut best = f32::INFINITY;
                for (dm, m) in dinh.iter().zip(&om) { for tr in &m.tam {
                    let [a, b, cc] = tr.map(|i| dm[i as usize]);
                    let (e1, e2) = (b - a, cc - a);
                    let pv = d.cross(e2); let det = e1.dot(pv);
                    if det.abs() < 1e-12 { continue; }
                    let tv = c - a; let u = tv.dot(pv) / det; let q = tv.cross(e1); let vq = d.dot(q) / det;
                    if u < 0.0 || vq < 0.0 || u + vq > 1.0 { continue; }
                    let tt = e2.dot(q) / det; if tt > 0.0 && tt < best { best = tt; }
                } }
                best
            };
            for (id, _) in ds.iter().take(8) {
                let tr = t.nv.tam[**id as usize].map(|i| tm[i as usize]);
                let n = (tr[1] - tr[0]).cross(tr[2] - tr[0]).normalize();
                let c = (tr[0] + tr[1] + tr[2]) / 3.0;
                println!("   tri {id} (A×1): áo ngoài da {:.1} mm | áo dưới da {:.1} mm", hit(c, n) * 1000.0, hit(c, -n) * 1000.0);
            }
        }
        println!("  tam giác gây thủng: {}", tung.len());
        for (id, ds) in tung.iter().take(12) {
            let tr = t.nv.tam[*id as usize];
            let c0 = tr.iter().map(|&i| than.dinh[i as usize]).fold(Vec3::ZERO, |s, p| s + p) / 3.0;
            println!("   thủng tri {id}: {} px, tâm nghỉ {c0:?}, {}, ví dụ {:?}", ds.len(), cd(*id as usize), &ds[..ds.len().min(3)]);
        }
    }
}

#[test]
#[ignore = "GLB thật"]
fn bien_the_mat_na() {
    use xuong_vai::anh_da_lo::do_da_lo_huong;
    use xuong_vai::kieu::SoDoDaLo;
    let Some((t, ds)) = chung() else { return };
    let hs = bo_huong();
    let mut loi = Vec::new();
    for ca in ds {
        let (glb, om, viec, dung) = (&ca.glb, ca.om(), &ca.viec, &ca.dung);
        let khong = vec![false; t.nv.tam.len()];
        let mut theo: Vec<Vec<f64>> = Vec::new();
        for (nhan, m) in [("không ẩn", &khong), ("che mọi tt", &ca.che_het), ("cuối", &ca.an)] {
            let so: Vec<SoDoDaLo> = map_song_song(viec, |&(k, s)| {
                let v = viec.iter().position(|x| *x == (k, s)).unwrap();
                let (tm, dinh) = &dung[v];
                let ao: Vec<(&[Vec3], &[[u32; 3]])> = dinh.iter().zip(&om).map(|(d, mm)| (&d[..], &mm.tam[..])).collect();
                do_da_lo_huong((tm, &t.nv.tam), m, &ca.duoi, &ao, 256, &hs)
            });
            let thung: u64 = so.iter().map(|x| x.thung).sum();
            let dl = so.iter().map(|x| x.phan_tram_da_lo()).fold(0.0, f64::max);
            println!("{glb} [{nhan}]: ẩn {} thủng {thung} px, da lộ max/tư thế {dl:.4} %", m.iter().filter(|&&x| x).count());
            theo.push(so.iter().map(|x| x.phan_tram_da_lo()).collect());
        }
        // Mặt nạ cuối không làm lộ thêm da ở (tư thế, s) nào so với không ẩn gì.
        for (v, (&khong_an, &cuoi)) in theo[0].iter().zip(&theo[2]).enumerate() {
            if cuoi > khong_an { loi.push(format!("{glb} {:?}: da lộ cuối {cuoi:.4} % > không ẩn {khong_an:.4} %", viec[v])); }
        }
        // Thủng DO MẶT NẠ (tập px, như `mat_na_that`) trên cùng bộ hướng.
        let viec_px: Vec<(usize, usize)> = (0..viec.len()).flat_map(|v| (0..hs.len()).map(move |h| (v, h))).collect();
        let do_mn: usize = map_song_song(&viec_px, |&(v, h)| {
            let (tm, dinh) = &dung[v];
            let ao: Vec<(&[Vec3], &[[u32; 3]])> = dinh.iter().zip(&om).map(|(d, m)| (&d[..], &m.tam[..])).collect();
            let co = mat_na_px::thung_tap((tm, &t.nv.tam), &ca.an, &ao, 256, hs[h]);
            let nen = mat_na_px::thung_tap((tm, &t.nv.tam), &[], &ao, 256, hs[h]);
            co.iter().filter(|x| nen.binary_search_by_key(&x.0, |y| y.0).is_err()).count()
        }).into_iter().sum();
        println!("{glb}: thủng do mặt nạ {do_mn} px");
        if do_mn != 0 { loi.push(format!("{glb}: thủng do mặt nạ {do_mn} px")); }
    }
    assert!(!ds.is_empty(), "không có áo thật nào để thử");
    assert!(loi.is_empty(), "mặt nạ gây lộ: {loi:?}");
}
