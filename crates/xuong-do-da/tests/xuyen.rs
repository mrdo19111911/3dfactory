//! DA-3.8: tự xuyên — dữ liệu giả, đối chiếu vét cạn, đáp án DA-0.3 (tat bắt buộc, bat TẠM), tốc độ toàn thân.

mod chung_xuyen;

use chung_xuyen::*;
use std::time::Instant;
use xuong_do_da::{gia, xuyen::*};
use xuong_kieu::kieu::*;

/// Vét cạn O(n²) chỉ bằng `doan_cat_tam_f64` (không pha rộng, không loại sớm theo mặt phẳng).
fn vet_can(d: &[DVec3], t: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let g = |k: usize| t[k].map(|i| d[i as usize]);
    let mut kq = Vec::new();
    for i in 0..t.len() {
        for j in i + 1..t.len() {
            if t[i].iter().any(|v| t[j].contains(v)) {
                continue;
            }
            let (a, b) = (g(i), g(j));
            let c = (0..3).any(|k| doan_cat_tam_f64(a[k], a[(k + 1) % 3], b))
                || (0..3).any(|k| doan_cat_tam_f64(b[k], b[(k + 1) % 3], a));
            if c {
                kq.push((i as u32, j as u32));
            }
        }
    }
    kq
}

fn f64v(d: &[Vec3]) -> Vec<DVec3> {
    d.iter().map(|p| p.as_dvec3()).collect()
}

#[test]
fn gia_bo_xuyen() {
    let (d, t) = gia::bo_xuyen();
    let c = cap_tu_xuyen(&d, &t);
    assert_eq!(c, vec![(0, 1), (2, 3)]);
    assert_eq!(c.len(), gia::SO_CAP_XUYEN);
    assert_eq!(xuyen_them(&d, &d, &t), 0);
}

#[test]
fn doan_cat_tam_bien() {
    let t = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
    let z = |x: f32, y: f32, a: f32, b: f32| (Vec3::new(x, y, a), Vec3::new(x, y, b));
    let (p, q) = z(0.25, 0.25, -1.0, 1.0);
    assert!(doan_cat_tam(p, q, t), "xuyên giữa");
    let (p, q) = z(0.5, 0.0, -1.0, 1.0);
    assert!(!doan_cat_tam(p, q, t), "đúng trên cạnh v = 0");
    let (p, q) = z(0.5, 0.5, -1.0, 1.0);
    assert!(!doan_cat_tam(p, q, t), "đúng trên cạnh u + v = 1");
    let (p, q) = z(0.25, 0.25, 0.0, 1.0);
    assert!(!doan_cat_tam(p, q, t), "đầu đoạn nằm trên mặt (t = 0)");
    let (p, q) = z(0.25, 0.25, 0.5, 1.0);
    assert!(!doan_cat_tam(p, q, t), "không tới mặt");
    assert!(!doan_cat_tam(Vec3::new(-1.0, 0.2, 0.0), Vec3::new(2.0, 0.2, 0.0), t), "song song trong mặt");
}

#[test]
fn ngau_nhien_va_ong_gap_trung_vet_can() {
    for (hat, n, kieu, co) in [(11, 400, 0, 0.3), (12, 1500, 0, 0.1), (13, 600, 7, 0.3), (14, 3000, 7, 0.08)] {
        let (d, t) = luoi_ngau(hat, n, kieu, co);
        let d = f64v(&d);
        let (a, b) = (cap_tu_xuyen_f64(&d, &t), vet_can(&d, &t));
        println!("ngẫu nhiên hạt {hat}: {} tam giác, {} cặp xuyên (vét cạn {})", t.len(), a.len(), b.len());
        assert!(!b.is_empty());
        assert_eq!(a, b, "hạt {hat}");
    }
    let o = gia::ong_gap_90(0.04, 0.4, 48, 20);
    let (c0, c1) = (cap_tu_xuyen(&o.nghi, &o.tam), cap_tu_xuyen(&o.gap, &o.tam));
    println!("ống gập 90: nghỉ {} cặp, gập {} cặp", c0.len(), c1.len());
    assert!(c0.is_empty());
    assert_eq!(c1, vet_can(&f64v(&o.gap), &o.tam));
    assert_eq!(xuyen_them(&o.nghi, &o.gap, &o.tam) as usize, c1.len());
}

/// Đối chiếu biến thể `b` trên mọi tư thế/nhóm; trả số ô lệch.
fn doi_chieu(b: usize) -> usize {
    let (mut lech, mut so_o, mut lech_f32) = (0, 0, 0usize);
    for ca in tat_ca() {
        for g in &ca.nhom {
            let tam = tam_nhom(ca, g);
            let toan_cuc = |c: Vec<(u32, u32)>| -> Vec<(u32, u32)> {
                c.into_iter().map(|(i, j)| (g.tam[i as usize], g.tam[j as usize])).collect()
            };
            let nghi = toan_cuc(cap_tu_xuyen_f64(&ca.dinh_nghi, &tam));
            let moi = toan_cuc(cap_tu_xuyen_f64(&ca.dinh_moi[b], &tam));
            let them = moi.len() as i64 - nghi.len() as i64;
            let dung = nghi == g.xuyen_nghi && moi == g.xuyen_moi[b] && them == g.xuyen_them[b];
            let d32: Vec<Vec3> = ca.dinh_moi[b].iter().map(|p| p.as_vec3()).collect();
            let m32 = toan_cuc(cap_tu_xuyen(&d32, &tam));
            lech_f32 += m32.iter().filter(|c| moi.binary_search(c).is_err()).count()
                + moi.iter().filter(|c| m32.binary_search(c).is_err()).count();
            println!(
                "{} {} {}: nghỉ {}/{} mới {}/{} thêm {}/{} {}",
                ca.ten, BIEN[b], g.ten, nghi.len(), g.xuyen_nghi.len(), moi.len(), g.xuyen_moi[b].len(), them,
                g.xuyen_them[b], if dung { "TRÙNG" } else { "LỆCH" }
            );
            so_o += 1;
            lech += !dung as usize;
        }
    }
    println!("{}: {so_o} ô (tư thế × nhóm), lệch {lech}; đầu vào ép f32 lệch {lech_f32} cặp (chỉ báo)", BIEN[b]);
    lech
}

#[test]
fn vang_tat() {
    assert_eq!(doi_chieu(0), 0);
}

#[test]
fn tam_vang_bat() {
    assert_eq!(doi_chieu(1), 0);
}

#[test]
#[ignore = "nặng: đo xuyên toàn thân, chạy tay --release -- --ignored"]
fn do_xuyen_toan_than() {
    let v = mo("co_cui_40");
    let tam: Vec<[u32; 3]> = u32s(&v, "co_cui_40", "vao.tam").chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let d = dv3(&v, "co_cui_40", "vao.tat.dinh_moi");
    let d32: Vec<Vec3> = d.iter().map(|p| p.as_vec3()).collect();
    let mut ms = Vec::new();
    let mut so = 0;
    for k in 0..8 {
        let t0 = Instant::now();
        so = if k % 2 == 0 { cap_tu_xuyen_f64(&d, &tam).len() } else { cap_tu_xuyen(&d32, &tam).len() };
        ms.push(t0.elapsed().as_secs_f64() * 1e3);
    }
    let mut f64ms: Vec<f64> = ms.iter().step_by(2).copied().collect();
    f64ms.sort_by(f64::total_cmp);
    println!("toàn thân {} tam giác: {so} cặp; ms từng lần {ms:.1?}; trung vị f64 {:.1} ms", tam.len(), f64ms[2]);
}
