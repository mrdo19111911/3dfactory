//! Chẩn đoán (VAI-3.6, `#[ignore]`): giãn mảnh ôm / mảnh rộng theo từng tư thế trên thân A — tách phần do LBS
//! (da chuyển trọng số) khỏi phần do đẩy áo / mô phỏng, in cạnh tệ nhất (độ dài nghỉ, xương chính hai đầu).
//! Lọc bộ bằng biến môi trường `CHAN_DOAN` (danh sách chuỗi con của tên tệp GLB, phẩy) — chỉ chọn trong danh
//! sách đã qua `nap_kho`. Chạy: `CHAN_DOAN=mai__,topless --release --test chan_doan -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::bo::ThanThat;
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::tu_the::{khung_chuyen, than_va_ma_tran};
use chung_vua::mac;
use xuong_kieu::kieu::{NhanVat, TuThe};
use xuong_kieu::lbs::lbs_dinh;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::gian_vuot::{do_canh, tong_hop, ThamSoVuot, ThanNghi};
use xuong_vai::kieu::{Da, LoaiManh, Manh, ThanMac, Vec3};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{vua_dang_do, ThamSoVua};

/// (giãn max, cạnh (a, b), l0) trên cạnh tam giác dài ≥ 1 mm ở `goc`.
fn gian_tim(dinh: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]]) -> (f32, (usize, usize), f32) {
    let mut m = (0.0f32, (0, 0), 0.0);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if l0 >= 1e-3 {
                let g = (dinh[a].distance(dinh[b]) - l0) / l0;
                if g > m.0 {
                    m = (g, (a, b), l0);
                }
            }
        }
    }
    m
}

fn xuong_chinh(nv: &NhanVat, da: &Da, i: usize) -> String {
    let (xs, ws) = da.hang(i);
    let mut v: Vec<(u32, f32)> = xs.iter().copied().zip(ws.iter().copied()).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    let s: Vec<String> = v.iter().take(3).map(|&(b, w)| format!("{}:{w:.2}", nv.khung.xuong[b as usize].ten)).collect();
    s.join(" ")
}

/// Xương trọng số lớn nhất của đỉnh `i`.
fn xuong_max(da: &Da, i: usize) -> u32 {
    let (xs, ws) = da.hang(i);
    xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map_or(u32::MAX, |(&b, _)| b)
}

fn pv(v: &[f32], q: f32) -> f32 {
    v[((v.len() - 1) as f32 * q).round() as usize]
}

#[test]
#[ignore = "chẩn đoán trên GLB thật: CHAN_DOAN=... --release -- --ignored --nocapture"]
fn chan_doan_gian_om() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let loc: Vec<String> = std::env::var("CHAN_DOAN").unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect();
    let (nv, than) = (&t.nv, mac(&t.nv));
    let kch = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    for bo in kho.ten() {
        let glb = kho.glb(&bo);
        if !loc.iter().any(|l| glb.contains(l.as_str())) {
            continue;
        }
        let (mut b, cao) = kho.nap(&bo).expect("nạp");
        phan_loai_bo(&mut b, &than, &kch, &[]);
        let (moi, _) = vua_dang_do(&b, &than, &kch, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        println!("== {glb}");
        for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Om) {
            let g = OmGoc::moi(m, &than);
            for (ten, den) in &t.tu_the {
                let (mut tm, mut mt, mut l) = (Vec::new(), Vec::new(), Vec::new());
                let mut o = OmChay::moi(&g, &than);
                for f in 1..=12 {
                    than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(10), 10), &mut tm, &mut mt);
                    o.khung(&mt, &tm, &nv.tam);
                }
                lbs_dinh(&m.dinh, &g.da, &mt, &mut l);
                let (gl, el, _) = gian_tim(&l, &m.dinh, &m.tam);
                let (gf, (a, c), l0) = gian_tim(&o.dinh, &m.dinh, &m.tam);
                let gt = gian_tim(&tm, &nv.dinh, &nv.tam).0;
                let day = |i: usize| (o.dinh[i] - l[i]).length() * 1e3;
                println!(
                    "  {} {ten:>16}: giãn LBS {:7.1} % (cạnh {el:?}) | sau đẩy {:7.1} % cạnh ({a},{c}) l0 {:.2} mm, l LBS {:.2} → cuối {:.2} mm, dời đẩy {:.1}/{:.1} mm | thân {:.1} %",
                    m.ten.chars().take(24).collect::<String>(), gl * 100.0, gf * 100.0, l0 * 1e3, l[a].distance(l[c]) * 1e3,
                    o.dinh[a].distance(o.dinh[c]) * 1e3, day(a), day(c), gt * 100.0
                );
                if gf > 0.5 {
                    println!("      a {:?} [{}] | c {:?} [{}]", m.dinh[a], xuong_chinh(nv, &g.da, a), m.dinh[c], xuong_chinh(nv, &g.da, c));
                }
            }
        }
    }
}

/// VIỆC 1 (VAI-3.6): kiểm thước giãn cũ trên CHÍNH THÂN: phân bố, 20 cạnh giãn nhất, ngưỡng bỏ cạnh ngắn.
#[test]
#[ignore = "chẩn đoán thân A: --release --test chan_doan chan_doan_thuoc_than -- --ignored --nocapture"]
fn chan_doan_thuoc_than() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let nv = &t.nv;
    let da = nv.da.as_ref().expect("da");
    let mut canh: Vec<(u32, u32)> = nv.tam.iter().flat_map(|f| (0..3).map(move |k| (f[k].min(f[(k + 1) % 3]), f[k].max(f[(k + 1) % 3])))).collect();
    canh.sort_unstable();
    canh.dedup();
    let mut l0s: Vec<f32> = canh.iter().map(|&(a, b)| nv.dinh[a as usize].distance(nv.dinh[b as usize])).collect();
    l0s.sort_by(f32::total_cmp);
    let (cao_y, cao_z) = nv.dinh.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.y), m.1.max(p.y)));
    println!("thân: {} đỉnh, {} cạnh; y∈[{cao_y:.3},{cao_z:.3}]; l0 mm: min {:.3} p1 {:.2} p50 {:.2} p99 {:.2} max {:.2}",
        nv.dinh.len(), canh.len(), l0s[0] * 1e3, pv(&l0s, 0.01) * 1e3, pv(&l0s, 0.5) * 1e3, pv(&l0s, 0.99) * 1e3, l0s[l0s.len() - 1] * 1e3);
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    for (ten, den) in std::iter::once(&("nghi".to_string(), t.nghi.clone())).chain(t.tu_the.iter()) {
        than_va_ma_tran(nv, den, &mut tm, &mut mt);
        let dich = nv.dinh.iter().zip(&tm).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        let mut g: Vec<(f32, u32, u32, f32)> = canh.iter().map(|&(a, b)| {
            let l0 = nv.dinh[a as usize].distance(nv.dinh[b as usize]);
            ((tm[a as usize].distance(tm[b as usize]) - l0) / l0.max(1e-9), a, b, l0)
        }).collect();
        println!("== {ten}: dời đỉnh max so với nghỉ {:.1} mm", dich * 1e3);
        for ng in [0.0f32, 1e-3, 2e-3, 3e-3, 5e-3, 1e-2] {
            let mut v: Vec<f32> = g.iter().filter(|e| e.3 >= ng).map(|e| e.0).collect();
            v.sort_by(f32::total_cmp);
            println!("   l0 ≥ {:4.1} mm: {:6} cạnh, giãn p50 {:6.2} % p90 {:6.2} % p99 {:7.2} % max {:8.2} %", ng * 1e3, v.len(), pv(&v, 0.5) * 100.0, pv(&v, 0.9) * 100.0, pv(&v, 0.99) * 100.0, pv(&v, 1.0) * 100.0);
        }
        g.sort_by(|a, b| b.0.total_cmp(&a.0));
        for e in g.iter().take(20) {
            let (a, b) = (e.1 as usize, e.2 as usize);
            let m = (nv.dinh[a] + nv.dinh[b]) * 0.5;
            println!("   {:8.1} % l0 {:6.2} mm → {:6.2} mm | giữa nghỉ ({:.3},{:.3},{:.3}) | a [{}] | b [{}]", e.0 * 100.0, e.3 * 1e3, tm[a].distance(tm[b]) * 1e3, m.x, m.y, m.z, xuong_chinh(nv, da, a), xuong_chinh(nv, da, b));
        }
    }
}

/// Chạy lại 12 khung đẩy của mảnh ôm `g` ở tư thế `den` rồi in cạnh vượt nhất sau đẩy (dời nguyên văn từ `chan_doan_vuot`).
#[allow(clippy::too_many_arguments)]
fn sau_day(t: &ThanThat, den: &TuThe, g: &OmGoc, m: &Manh, than: &ThanMac, tn: &ThanNghi, tm: &[Vec3], l: &[Vec3], ts: &ThamSoVuot, kch: &KcHop) {
    let nv = &t.nv;
    let mut o = OmChay::moi(g, than);
    for f in 1..=12 {
        let mut tm2 = Vec::new();
        let mut mt2 = Vec::new();
        than_va_ma_tran(nv, &khung_chuyen(&t.nghi, den, f.min(10), 10), &mut tm2, &mut mt2);
        o.khung(&mt2, &tm2, &nv.tam);
    }
    let (mut c2, n2, k2) = do_canh(tn, tm, &m.dinh, &o.dinh, &m.tam, ts);
    let t2 = tong_hop(&c2, n2, k2);
    c2.sort_by(|a, b| b.vuot.total_cmp(&a.vuot));
    for e in c2.iter().take(6) {
        let (a, bb) = (e.a as usize, e.b as usize);
        println!("      sau đẩy vượt {:8.1} % l0 {:5.2} mm | dời đẩy a {:6.1} mm b {:6.1} mm | d(thân) nghỉ a {:.1} b {:.1} mm", e.vuot * 100.0, e.l0 * 1e3,
            (o.dinh[a] - l[a]).length() * 1e3, (o.dinh[bb] - l[bb]).length() * 1e3,
            kch.diem_gan(m.dinh[a]).distance(m.dinh[a]) * 1e3, kch.diem_gan(m.dinh[bb]).distance(m.dinh[bb]) * 1e3);
    }
    println!("    SAU ĐẨY: vượt p99 {:.1} % max {:.1} % | giãn thô p99 {:.1} % max {:.1} %", t2.vuot_p99 * 100.0, t2.vuot_max * 100.0, t2.tho_p99 * 100.0, t2.tho_max * 100.0);
}

/// VIỆC 3 (VAI-3.6): gốc giãn vượt thân của mảnh ôm sau LBS. `CHAN_DOAN=mai__` `CHAN_TU_THE=squat`.
#[test]
#[ignore = "chẩn đoán: CHAN_DOAN=mai__ CHAN_TU_THE=squat --release --test chan_doan chan_doan_vuot -- --ignored --nocapture"]
fn chan_doan_vuot() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let kho = KhoThat::mo();
    let loc: Vec<String> = std::env::var("CHAN_DOAN").unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect();
    let tt = std::env::var("CHAN_TU_THE").unwrap_or_else(|_| "squat".into());
    let (nv, than) = (&t.nv, mac(&t.nv));
    let da_than = nv.da.as_ref().expect("da");
    let kch = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let tn = ThanNghi::moi(&nv.dinh, &nv.tam);
    let den = &t.tu_the.iter().find(|(n, _)| *n == tt).expect("tư thế").1;
    let (mut tm, mut mt) = (Vec::new(), Vec::new());
    than_va_ma_tran(nv, den, &mut tm, &mut mt);
    let ten_x = |b: u32| nv.khung.xuong[b as usize].ten.clone();
    for bo in kho.ten() {
        let glb = kho.glb(&bo);
        if !loc.iter().any(|l| glb.contains(l.as_str())) {
            continue;
        }
        let (mut b, cao) = kho.nap(&bo).expect("nạp");
        phan_loai_bo(&mut b, &than, &kch, &[]);
        let (moi, _) = vua_dang_do(&b, &than, &kch, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        println!("== {glb} tư thế {tt}");
        for m in moi.manh.iter().filter(|m| m.loai == LoaiManh::Om) {
            let g = OmGoc::moi(m, &than);
            let mut l = Vec::new();
            lbs_dinh(&m.dinh, &g.da, &mt, &mut l);
            let ts = ThamSoVuot::default();
            let (mut c, ng, kt) = do_canh(&tn, &tm, &m.dinh, &l, &m.tam, &ts);
            let tong = tong_hop(&c, ng, kt);
            // Đỉnh áo bám xương chính khác đỉnh thân gần nhất.
            let gan_dinh = |i: usize| -> Option<usize> {
                let ti = tn.gan_nhat(m.dinh[i], 0.2)?;
                nv.tam[ti as usize].iter().map(|&v| v as usize).min_by(|&x, &y| nv.dinh[x].distance(m.dinh[i]).total_cmp(&nv.dinh[y].distance(m.dinh[i])))
            };
            let lech = (0..m.dinh.len()).filter(|&i| gan_dinh(i).is_some_and(|v| xuong_max(&g.da, i) != xuong_max(da_than, v))).count();
            println!("  {} ({} đỉnh, {} cạnh): vượt p50 {:.1} % p90 {:.1} % p99 {:.1} % max {:.1} % | giãn thô p99 {:.1} % max {:.1} % | da thân p99 {:.1} % max {:.1} % | bỏ {} không tìm {} | đỉnh lệch xương chính so thân gần nhất {}",
                m.ten.chars().take(24).collect::<String>(), m.dinh.len(), tong.so_canh, tong.vuot_p50 * 100.0, tong.vuot_p90 * 100.0, tong.vuot_p99 * 100.0, tong.vuot_max * 100.0,
                tong.tho_p99 * 100.0, tong.tho_max * 100.0, tong.da_p99 * 100.0, tong.da_max * 100.0, ng, kt, lech);
            println!("    cạnh vượt > 5 %: {} ; > 50 %: {}", c.iter().filter(|e| e.vuot > 0.05).count(), c.iter().filter(|e| e.vuot > 0.5).count());
            let nhieu = c.iter().filter(|e| e.vuot > 0.5).count();
            let khac = c.iter().filter(|e| e.vuot > 0.5 && xuong_max(&g.da, e.a as usize) != xuong_max(&g.da, e.b as usize)).count();
            println!("    cạnh vượt > 50 %: {nhieu} (hai đầu khác xương chính: {khac}); dài nghỉ trung vị {:.2} mm", {
                let mut v: Vec<f32> = c.iter().map(|e| e.l0).collect();
                v.sort_by(f32::total_cmp);
                if v.is_empty() { 0.0 } else { pv(&v, 0.5) * 1e3 }
            });
            // Phân loại nguyên nhân trên cạnh vượt > 50 %: cạnh ngắn, chênh trọng số L1, nhiễm chân bên kia.
            let ben = |da: &Da, i: usize| -> (f32, f32) {
                let (xs, ws) = da.hang(i);
                xs.iter().zip(ws).fold((0.0, 0.0), |(l, r), (&b, &w)| {
                    let n = &nv.khung.xuong[b as usize].ten;
                    if n.ends_with(".L") { (l + w, r) } else if n.ends_with(".R") { (l, r + w) } else { (l, r) }
                })
            };
            let nhiem = |i: usize| -> bool {
                let Some(v) = gan_dinh(i) else { return false };
                let (l, r) = ben(&g.da, i);
                let (lt, rt) = ben(da_than, v);
                (l.min(r) > 0.1 && lt.min(rt) < 0.02) || false
            };
            let l1 = |i: usize, j: usize| -> f32 {
                let (mut mp, mut s) = (std::collections::HashMap::<u32, f32>::new(), 0.0f32);
                let (x, w) = g.da.hang(i);
                x.iter().zip(w).for_each(|(&b, &w)| *mp.entry(b).or_default() += w);
                let (x, w) = g.da.hang(j);
                x.iter().zip(w).for_each(|(&b, &w)| *mp.entry(b).or_default() -= w);
                mp.values().for_each(|d| s += d.abs());
                s
            };
            let xau: Vec<&_> = c.iter().filter(|e| e.vuot > 0.5).collect();
            let (ngan2, lech_tr, nh) = (xau.iter().filter(|e| e.l0 < 2e-3).count(),
                xau.iter().filter(|e| l1(e.a as usize, e.b as usize) > 0.1).count(),
                xau.iter().filter(|e| nhiem(e.a as usize) || nhiem(e.b as usize)).count());
            let nh_dinh = (0..m.dinh.len()).filter(|&i| nhiem(i)).count();
            println!("    trong {} cạnh vượt>50 %: l0<2mm {ngan2}; hai đầu lệch trọng số L1>0,1: {lech_tr}; có đầu nhiễm chân bên kia (≥0,1 trọng số bên đối diện trong khi đỉnh thân gần nhất <0,02): {nh}; đỉnh áo nhiễm toàn mảnh: {nh_dinh}/{}", xau.len(), m.dinh.len());
            c.sort_by(|a, b| b.vuot.total_cmp(&a.vuot));
            for e in c.iter().take(20) {
                let (a, bb) = (e.a as usize, e.b as usize);
                let tg = nv.tam[e.tam_than as usize];
                let tv = |i: usize| gan_dinh(i).map_or(String::from("-"), |v| format!("#{v} [{}]", xuong_chinh(nv, da_than, v)));
                println!("    vượt {:8.1} % (thô {:8.1} %, da {:6.1} %) l0 {:5.2} mm | a#{a} [{}] ~ thân {} | b#{bb} [{}] ~ thân {} | tam giác thân {:?} xương {}", e.vuot * 100.0, e.gian_tho * 100.0, e.gian_da * 100.0, e.l0 * 1e3,
                    xuong_chinh(nv, &g.da, a), tv(a), xuong_chinh(nv, &g.da, bb), tv(bb), tg, ten_x(xuong_max(da_than, tg[0] as usize)));
            }
            sau_day(&t, den, &g, m, &than, &tn, &tm, &l, &ts, &kch);
        }
    }
}
