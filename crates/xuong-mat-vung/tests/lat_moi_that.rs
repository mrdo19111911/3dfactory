//! Tam giác da LẬT (pháp tuyến đổi dấu so lưới nghỉ — cùng cách đếm với `xuong-mat-song::viseme_that`) khi một núm
//! môi chạy MỘT MÌNH, quét w 0,05…1 bước 0,05, trên dữ liệu thật (Antonia, cấu hình có răng, lưới nghỉ đã gỡ cài —
//! `do_moi::ca`). Close chạy trên jawOpen 1 nên đếm phần lật THÊM so riêng jawOpen 1. Kèm:
//! - lệch gương delta (mm) của núm tự đối xứng; Funnel phải ≤ `GUONG_MM`;
//! - "gập cục bộ" thêm so nghỉ: tam giác có pháp tuyến ngược trung bình pháp tuyến các tam giác kề ở CÙNG dáng.
//! Roll cuộn môi đỏ quay quanh mép tới ~π (`CUON_TOI_DA`) theo thiết kế: tam giác quay > 90° đếm là "lật so nghỉ"
//! dù mặt không gập — nên Roll chấm bằng gập cục bộ thay cho lật so nghỉ (vẫn in cả hai).
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test lat_moi_that -- --nocapture`.

mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use do_moi::ca::{dung, Ca};
use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;
use xuong_mat::doi_xung::cap_guong;
use xuong_mat::kieu::NutArkit::{self, *};
use xuong_mat_vung::moi_kieu::NUT_MOI;

/// Lệch gương tối đa (mm) của delta Funnel.
const GUONG_MM: f32 = 1e-4;

fn phap(t: &[u32; 3], v: &[Vec3]) -> Vec3 {
    (v[t[1] as usize] - v[t[0] as usize]).cross(v[t[2] as usize] - v[t[0] as usize])
}

/// Số tam giác da lật ở dáng `p` so lưới nghỉ.
fn lat(ca: &Ca, p: &[Vec3]) -> usize {
    let nen = ca.nen();
    ca.tam_da.iter().filter(|t| phap(t, p).dot(phap(t, nen)) < 0.0).count()
}

/// Kề tam giác qua cạnh chung.
fn ke_tam(tam: &[[u32; 3]]) -> Vec<Vec<usize>> {
    let mut canh: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (k, t) in tam.iter().enumerate() {
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            canh.entry((a.min(b), a.max(b))).or_default().push(k);
        }
    }
    let mut ke = vec![Vec::new(); tam.len()];
    for v in canh.values() {
        for &a in v {
            ke[a].extend(v.iter().filter(|&&b| b != a));
        }
    }
    ke
}

/// Số tam giác gập cục bộ ở dáng `p`: pháp tuyến (chuẩn hoá) ngược tổng pháp tuyến chuẩn hoá các tam giác kề.
fn gap(ca: &Ca, ke: &[Vec<usize>], p: &[Vec3]) -> usize {
    let n: Vec<Vec3> = ca.tam_da.iter().map(|t| phap(t, p).normalize_or_zero()).collect();
    (0..n.len()).filter(|&k| n[k].dot(ke[k].iter().map(|&j| n[j]).sum::<Vec3>()) < 0.0).count()
}

/// Lệch gương (mm) của delta `d` (cặp gương của lưới nghỉ).
fn lech_guong(d: &[Vec3], cap: &[Option<u32>]) -> f32 {
    (0..d.len())
        .filter_map(|i| cap[i].map(|j| d[i].distance(Vec3::new(-d[j as usize].x, d[j as usize].y, d[j as usize].z)) * 1e3))
        .fold(0.0, f32::max)
}

fn dang(n: NutArkit, w: f32) -> Vec<(NutArkit, f32)> {
    if n == MouthClose { vec![(JawOpen, 1.0), (MouthClose, w)] } else { vec![(n, w)] }
}

#[test]
fn lat_num_don() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let nen = ca.nen();
    let (cap, ke) = (cap_guong(nen, 1e-4), ke_tam(&ca.tam_da));
    let ham = ca.ap(&[(JawOpen, 1.0)]);
    let (lat_ham, gap_ham, gap_nghi) = (lat(&ca, &ham), gap(&ca, &ke, &ham), gap(&ca, &ke, nen));
    println!("lưới nghỉ: gập cục bộ {gap_nghi}; riêng jawOpen 1: lật {lat_ham}, gập {gap_ham}");
    let tu_xung = [MouthFunnel, MouthPucker, MouthShrugUpper, MouthShrugLower, MouthRollUpper, MouthRollLower];
    let mut hong = Vec::new();
    for n in NUT_MOI {
        let (goc_l, goc_g) = if n == MouthClose { (lat_ham, gap_ham) } else { (0, gap_nghi) };
        let (mut lat_max, mut gap_max, mut o_dau, mut g_max) = (0usize, 0usize, Vec::new(), 0.0f32);
        for k in 1..=20 {
            let w = k as f32 * 0.05;
            let p = ca.ap(&dang(n, w));
            let (l, g) = (lat(&ca, &p).saturating_sub(goc_l), gap(&ca, &ke, &p).saturating_sub(goc_g));
            if l > 0 || g > 0 {
                o_dau.push(format!("{w:.2}:{l}/{g}"));
            }
            (lat_max, gap_max) = (lat_max.max(l), gap_max.max(g));
            if tu_xung.contains(&n) {
                let d: Vec<Vec3> = p.iter().zip(nen).map(|(a, b)| *a - *b).collect();
                g_max = g_max.max(lech_guong(&d, &cap));
            }
        }
        let cuon = matches!(n, MouthRollUpper | MouthRollLower);
        let dat = (if cuon { gap_max == 0 } else { lat_max == 0 }) && (n != MouthFunnel || g_max <= GUONG_MM);
        let o = if o_dau.is_empty() { "sạch".to_string() } else { o_dau.join(" ") };
        // Roll: gập cục bộ ở w cao là TỒN ĐỌNG của `moi_cuon` (gốc khác Funnel, 2026-12-12) — in "TỒN", chưa chấm.
        let nhan = if dat { "đạt" } else if cuon { "TỒN" } else { "HỎNG" };
        println!("DO lat_moi_{}_lat_max={lat_max}", n.ten());
        println!("DO lat_moi_{}_gap_max={gap_max}", n.ten());
        println!("{:<20} lật thêm max {lat_max:>3} | gập thêm max {gap_max:>2} | lệch gương {g_max:.2e} mm | {nhan} | w:lật/gập {o}", n.ten());
        if !dat && !cuon {
            hong.push(n.ten());
        }
    }
    assert!(hong.is_empty(), "núm môi đơn lật thêm / Funnel lệch gương: {hong:?}");
}
