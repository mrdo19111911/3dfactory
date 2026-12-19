//! So `KcHop::kc` (bỏ khối xa) với phép tính không bỏ khối: phải trùng từng bit (khoảng cách + pháp tuyến).
//! Lưới thật = thân A (bỏ qua êm nếu thiếu file nguồn); lưới giả = nhiều khối kín/hở/lồng nhau.

use super::KcHop;
use crate::kieu::{TruongKc, Vec3, KC_XA};
use std::path::Path;
use xuong_kieu::kieu::TuyChonDung;

/// Bản đối chiếu: duyệt mọi thành phần, không bỏ khối nào.
fn kc_day_du(h: &KcHop, p: Vec3) -> (f32, Vec3) {
    let mut tot = (KC_XA, Vec3::Y);
    for k in &h.phan {
        let x = k.kc(p);
        if x.0 < tot.0 || x.0.is_nan() {
            tot = x;
        }
    }
    tot
}

fn ngau(s: &mut u64) -> f32 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*s >> 40) as f32) / (1u64 << 24) as f32
}

/// Điểm thử: rải trong hộp mở rộng (xa), quanh đỉnh (gần, ± vài cm), cộng vài điểm NaN/inf.
fn diem_thu(dinh: &[Vec3], n: usize) -> Vec<Vec3> {
    let (lo, hi) = dinh.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, &v| (a.0.min(v), a.1.max(v)));
    let (mut s, mut kq) = (12345u64, Vec::new());
    for i in 0..n {
        let r = Vec3::new(ngau(&mut s), ngau(&mut s), ngau(&mut s));
        kq.push(match i % 3 {
            0 => lo - (hi - lo) * 0.5 + r * (hi - lo) * 2.0,
            1 => lo + r * (hi - lo),
            _ => dinh[(ngau(&mut s) * dinh.len() as f32) as usize % dinh.len()] + (r - 0.5) * 0.06,
        });
    }
    kq.extend([Vec3::NAN, Vec3::new(f32::NAN, 0.0, 0.0), Vec3::new(0.0, f32::INFINITY, 0.0), Vec3::splat(1e9)]);
    kq
}

fn so(h: &KcHop, pts: &[Vec3]) -> usize {
    let mut lech = 0;
    for &p in pts {
        let (a, b) = (h.kc(p), kc_day_du(h, p));
        let ok = a.0.to_bits() == b.0.to_bits() && [a.1.x, a.1.y, a.1.z].map(f32::to_bits) == [b.1.x, b.1.y, b.1.z].map(f32::to_bits);
        if !ok {
            if lech < 5 {
                println!("lệch tại {p:?}: mới {a:?} cũ {b:?}");
            }
            lech += 1;
        }
    }
    lech
}

/// Hộp lập phương cạnh `c` tâm `o` (12 tam giác); `ho` = bỏ 2 tam giác của một mặt (khối hở).
fn hop_lap(o: Vec3, c: f32, ho: bool, dinh: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>) {
    let b = dinh.len() as u32;
    for i in 0..8u32 {
        dinh.push(o + Vec3::new(if i & 1 > 0 { c } else { -c }, if i & 2 > 0 { c } else { -c }, if i & 4 > 0 { c } else { -c }));
    }
    let q = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    for (m, f) in q.iter().enumerate() {
        if ho && m == 0 {
            continue;
        }
        tam.push([b + f[0], b + f[2], b + f[1]]);
        tam.push([b + f[0], b + f[3], b + f[2]]);
    }
}

#[test]
fn trung_tung_bit_luoi_gia_nhieu_khoi() {
    let (mut d, mut t, mut s) = (Vec::new(), Vec::new(), 7u64);
    for i in 0..40 {
        let o = Vec3::new(ngau(&mut s), ngau(&mut s), ngau(&mut s)) * 4.0;
        hop_lap(o, 0.1 + 0.3 * ngau(&mut s), i % 4 == 0, &mut d, &mut t);
        if i % 5 == 0 {
            hop_lap(o, 0.05, false, &mut d, &mut t); // khối nhỏ lồng bên trong
        }
    }
    let h = KcHop::moi(&d, &t, 1e-5);
    assert!(h.so_thanh_phan() > 20);
    let pts = diem_thu(&d, 6000);
    assert_eq!(so(&h, &pts), 0, "lưới giả: kc lệch với bản không bỏ khối");
    println!("lưới giả: {} thành phần, {} điểm trùng bit", h.so_thanh_phan(), pts.len());
}

#[test]
fn trung_tung_bit_luoi_than_that() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let p = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    let Ok(nv) = xuong_nguon::doc_ncm::nap(&p) else { return println!("bỏ qua: không có {}", p.display()) };
    let Ok(kq) = xuong_nguon::dung::tu_newcharmorph(&nv, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default()) else {
        return println!("bỏ qua: dựng lỗi");
    };
    let h = KcHop::moi(&kq.nv.dinh, &kq.nv.tam, 1e-5);
    let pts = diem_thu(&kq.nv.dinh, 6000);
    assert_eq!(so(&h, &pts), 0, "thân thật: kc lệch với bản không bỏ khối");
    println!("thân thật: {} thành phần, {} điểm trùng bit", h.so_thanh_phan(), pts.len());
}
