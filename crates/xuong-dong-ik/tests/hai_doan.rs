//! Test DONG-2.1: `ik_hai_doan` so 1000 ca golden (`vang/dong/ik_hai_doan.npz`, hệ glTF) + tính chất hình học
//! + đo tốc độ (`do_toc_do_ik`, `#[ignore]`, chạy bản release).

use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

use xuong_dong_ik::kieu::*;
use xuong_vang::kieu::{nguong, Vang};

/// Một ca golden đã giải mã.
struct Ca {
    goc: V3,
    dich: V3,
    dai1: f64,
    dai2: f64,
    huong_gap: V3,
    loai: String,
    ra: [V3; 4],
    cach_dich: f64,
}

fn vec3s(v: &Vang, k: &str) -> Vec<V3> {
    v.f64(k).unwrap().chunks(3).map(|c| V3::new(c[0], c[1], c[2])).collect()
}

fn nap_ca() -> Vec<Ca> {
    let v = xuong_vang::nap::nap("dong", "ik_hai_doan").unwrap().expect("thiếu golden dong/ik_hai_doan.npz");
    assert_eq!(v.truc(), "gltf");
    assert!((v.f64("vao.du").unwrap()[0] - DU).abs() == 0.0, "du golden khác DU");
    let (goc, dich, hg) = (vec3s(&v, "vao.goc"), vec3s(&v, "vao.dich"), vec3s(&v, "vao.huong_gap"));
    let (dai1, dai2) = (v.f64("vao.dai1").unwrap(), v.f64("vao.dai2").unwrap());
    let ten = v.chuoi("vao.ten_loai").unwrap();
    let loai = v.i64("vao.loai").unwrap();
    let ra: Vec<Vec<V3>> = ["ra.d1", "ra.d2", "ra.giua", "ra.mut"].iter().map(|k| vec3s(&v, k)).collect();
    let cach = v.f64("ra.cach_dich").unwrap();
    (0..goc.len())
        .map(|i| Ca {
            goc: goc[i],
            dich: dich[i],
            dai1: dai1[i],
            dai2: dai2[i],
            huong_gap: hg[i],
            loai: ten[loai[i] as usize].clone(),
            ra: [ra[0][i], ra[1][i], ra[2][i], ra[3][i]],
            cach_dich: cach[i],
        })
        .collect()
}

/// (d1, d2, giữa, mút, thiếu) của Rust cho một ca.
fn giai(c: &Ca) -> ([V3; 4], f64) {
    let (d1, d2, thieu) = ik_hai_doan(c.goc, c.dich, c.dai1, c.dai2, c.huong_gap);
    let giua = c.goc + c.dai1 * d1;
    ([d1, d2, giua, giua + c.dai2 * d2], thieu)
}

#[test]
fn golden_1000_ca() {
    let ds = nap_ca();
    assert_eq!(ds.len(), 1000);
    // loại → (số ca, lệch lớn nhất)
    let mut bang: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    for c in &ds {
        let (ra, thieu) = giai(c);
        let mut lech = (thieu - c.cach_dich).abs();
        for j in 0..4 {
            lech = lech.max((ra[j] - c.ra[j]).abs().max_element());
        }
        let o = bang.entry(c.loai.clone()).or_insert((0, 0.0));
        o.0 += 1;
        o.1 = if lech.is_nan() { f64::INFINITY } else { o.1.max(lech) };
    }
    let mut hong = Vec::new();
    for (ten, (n, l)) in &bang {
        println!("loại {ten:<14} {n:>4} ca  lệch max {l:.3e}");
        if !(*l < nguong::F64_CHAT) {
            hong.push(format!("{ten}: {n} ca, lệch max {l:e}"));
        }
    }
    assert!(hong.is_empty(), "vượt 1e-9: {hong:?}");
}

#[test]
fn tinh_chat_hinh_hoc() {
    let (mut n_trong, mut n_xa, mut n_gap) = (0, 0, 0);
    for c in &nap_ca() {
        let (ra, thieu) = giai(c);
        let v = c.dich - c.goc;
        let kc = v.length();
        let thap = (c.dai1 - c.dai2).abs() + DU * (c.dai1 + c.dai2);
        let cao = (c.dai1 + c.dai2) * (1.0 - DU);
        // Độ dài hai đoạn luôn đúng.
        assert!(((ra[2] - c.goc).length() - c.dai1).abs() <= 1e-12, "đoạn 1 sai dài ({})", c.loai);
        assert!(((ra[3] - ra[2]).length() - c.dai2).abs() <= 1e-12, "đoạn 2 sai dài ({})", c.loai);
        if kc <= 1e-9 {
            continue;
        }
        let e = v / kc;
        if kc >= thap && kc <= cao {
            n_trong += 1;
            assert!((ra[3] - c.dich).length() <= 1e-6, "trong tầm: mút cách đích ({})", c.loai);
        } else {
            let kep = kc.max(thap).min(cao);
            assert!((thieu - (kc - kep).abs()).abs() <= 1e-9, "thiếu sai ({})", c.loai);
            // Đầu mút nằm trên tia gốc→đích.
            assert!((ra[3] - c.goc - e * kep).length() <= 1e-9, "mút lệch tia ({})", c.loai);
            if kc > cao {
                n_xa += 1;
                assert!(ra[0].dot(e) > 1.0 - 1e-5 && ra[1].dot(e) > 1.0 - 1e-5, "không duỗi thẳng ({})", c.loai);
            }
        }
        // Khuỷu về phía huong_gap khi không suy biến.
        let p = c.huong_gap - c.huong_gap.dot(e) * e;
        if p.length() > 1e-6 * c.huong_gap.length().max(1e-300) && p.length() > 1e-9 {
            n_gap += 1;
            assert!((ra[2] - c.goc).dot(p) > 0.0, "khuỷu ngược phía gập ({})", c.loai);
        }
    }
    println!("trong tầm {n_trong}, xa {n_xa}, kiểm phía gập {n_gap}");
    assert!(n_trong > 0 && n_xa > 0 && n_gap > 0);
}

#[test]
#[ignore]
fn do_toc_do_ik() {
    let n = 100_000;
    let ca: Vec<(V3, V3, V3)> = (0..n)
        .map(|i| {
            let t = i as f64 * 0.001;
            (V3::new(0.1, 0.9, 0.0), V3::new(t.sin() * 0.3, 0.2 + 0.1 * t.cos(), (t * 1.7).sin() * 0.4), V3::Z)
        })
        .collect();
    let bat_dau = Instant::now();
    let mut tong = 0.0;
    for &(g, d, h) in &ca {
        let (d1, d2, thieu) = ik_hai_doan(black_box(g), black_box(d), black_box(0.42), black_box(0.40), black_box(h));
        tong += d1.x + d2.y + thieu;
    }
    let ms = bat_dau.elapsed().as_secs_f64() * 1e3;
    black_box(tong);
    println!("10^5 lần ik_hai_doan: {ms:.3} ms");
    assert!(ms < 20.0, "chậm: {ms} ms");
}
