//! DA-3.8 (xuyen.rs), phần đối chiếu: đáp án Python (vàng TẮT), thời gian toàn thân Antonia, giải thích số 53 của
//! ống gập. Tách từ `bvh_xuyen.rs` cho file < 200 dòng.

use super::chung::*;
use std::time::Instant;
use xuong_do_da::gia;
use xuong_do_da::xuyen::*;
use xuong_kieu::kieu::*;

#[test]
fn vang_tat_xuyen() {
    let (mut dem, mut sai) = (0, Vec::new());
    for ca in CA {
        let v = mo(&format!("do_{ca}"));
        let (nghi, tam, moi) = (dvec3s(&v, "vao.dinh_nghi"), tam_cua(&v), dvec3s(&v, "vao.tat.dinh_moi"));
        for g in ten_nhom(&v) {
            let tg = tam_nhom(&tam, &v, &g);
            let (c0, c1) = (cap_tu_xuyen_f64(&nghi, &tg), cap_tu_xuyen_f64(&moi, &tg));
            let gt = u32s(&v, &format!("vao.nhom.{g}.tam")); // đáp án lưu chỉ số TOÀN CỤC
            let toan_cuc = |c: &[(u32, u32)]| -> Vec<(u32, u32)> { c.iter().map(|&(i, j)| (gt[i as usize], gt[j as usize])).collect() };
            let ok = toan_cuc(&c0) == cap(&v, &format!("ra.nhom.{g}.xuyen_nghi")) && toan_cuc(&c1) == cap(&v, &format!("ra.tat.nhom.{g}.xuyen_moi"));
            let them = c1.len() as i64 - c0.len() as i64 == v.i64(&format!("ra.tat.nhom.{g}.xuyen_them")).unwrap()[0];
            dem += 1;
            if !(ok && them) {
                sai.push(format!("{ca}/{g}: {} mới, {} nghỉ", c1.len(), c0.len()));
            }
        }
    }
    println!("DA-3.8 vàng TẮT: {dem} nhóm, {} lệch (danh sách cặp + xuyên thêm)", sai.len());
    assert!(dem >= 30 && sai.is_empty(), "{sai:?}");
}

#[test]
fn thoi_gian_toan_than_antonia() {
    let release = !cfg!(debug_assertions);
    let (mut worst, mut ghi) = (0.0f64, Vec::new());
    for ca in ["khuyu_gap_90", "dui_90", "co_cui_40", "tay_cao_150", "khuyu_nghi"] {
        let v = mo(&format!("do_{ca}"));
        let (tam, moi) = (tam_cua(&v), v.vec3("vao.tat.dinh_moi").unwrap());
        let _ = cap_tu_xuyen(&moi, &tam); // một lần làm nóng
        let mut best = f64::INFINITY;
        let mut so_cap = 0;
        for _ in 0..3 {
            let t0 = Instant::now();
            so_cap = cap_tu_xuyen(&moi, &tam).len();
            best = best.min(t0.elapsed().as_secs_f64() * 1000.0);
        }
        worst = worst.max(best);
        ghi.push(format!("{ca}: {best:.1} ms ({} tam giác, {so_cap} cặp)", tam.len()));
    }
    println!("toàn thân Antonia, chế độ {}: {}", if release { "RELEASE" } else { "debug" }, ghi.join("; "));
    assert!(worst <= if release { 50.0 } else { 5000.0 }, "chậm: {worst} ms");
}

/// Giải thích số 53 của `gia::ONG_GAP_90_XUYEN`: hiệu p→q tính ở f32 rồi mới nới f64 (như hàm `cat` trong test của tác giả).
#[test]
fn giai_thich_53_la_do_tru_f32() {
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let cat = |p: Vec3, q: Vec3, t: [Vec3; 3], tru_f32: bool| {
        let d = if tru_f32 { (q - p).as_dvec3() } else { q.as_dvec3() - p.as_dvec3() };
        let (p, a) = (p.as_dvec3(), t[0].as_dvec3());
        let (e1, e2) = ((t[1] - t[0]).as_dvec3(), (t[2] - t[0]).as_dvec3());
        let h = d.cross(e2);
        let det = e1.dot(h);
        if det.abs() < 1e-18 { return false; }
        let (s, e) = (p - a, 1e-9);
        let (u, qq) = (s.dot(h) / det, s.cross(e1));
        let (v, tt) = (d.dot(qq) / det, e2.dot(qq) / det);
        u > e && v > e && u + v < 1.0 - e && tt > e && tt < 1.0 - e
    };
    let mut kq = Vec::new();
    for tru_f32 in [true, false] {
        let mut dem = 0;
        for i in 0..o.tam.len() {
            for j in i + 1..o.tam.len() {
                if o.tam[i].iter().any(|v| o.tam[j].contains(v)) { continue; }
                let (a, b) = (o.tam[i].map(|k| o.gap[k as usize]), o.tam[j].map(|k| o.gap[k as usize]));
                if (0..3).any(|k| cat(a[k], a[(k + 1) % 3], b, tru_f32)) || (0..3).any(|k| cat(b[k], b[(k + 1) % 3], a, tru_f32)) { dem += 1; }
            }
        }
        kq.push((tru_f32, dem));
    }
    println!("ống gập: (hiệu p→q ở f32, số cặp) = {kq:?}; cap_tu_xuyen = {}", cap_tu_xuyen(&o.gap, &o.tam).len());
}
