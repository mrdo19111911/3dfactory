//! Núm hàm MỘT MÌNH trên dữ liệu thật (Antonia, da; CẤU HÌNH CÓ RĂNG, lưới nghỉ ĐÃ GỠ cặp môi cài sẵn), trộn qua
//! `tron` vùng hàm thật + vùng môi:
//! - `gian_ham_mot_minh` (A): jawOpen, jawLeft, jawRight, jawForward ở w ∈ {0,25; 0,5; 0,75; 1}: giãn cạnh da: jawOpen ≤ 5× (có há hàm), ba núm còn lại ≤ 2×;
//! - `xuyen_ham_ngang` (B): jawLeft / jawRight / jawForward cùng lưới w: xuyên TUYỆT ĐỐI (đo độc lập `do_cat`, có
//!   nhãn + không nhãn, không trừ cặp nghỉ) sâu ≤ 0,1 mm.
//! `CHAN_DOAN=1` in phân bố cạnh giãn > 2× / cặp mới sâu nhất.
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test ham_gian_that -- --nocapture --test-threads 1`.

mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use do_cat::DoCat;
use do_moi::ca::{dung, Ca};
use std::collections::HashSet;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{CANH_GIAN_TOI_DA as GIAN_KHONG_HA, XUYEN_MOI_MM};
use xuong_mat::kieu::NutArkit::{self, JawForward, JawLeft, JawOpen, JawRight};
use xuong_mat::tron::tron;
use xuong_mat_vung::ham::VungHam;
use xuong_mat_vung::moi::VungMoi;

const W4: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
/// Ngưỡng giãn cạnh ca KHÔNG há hàm (jawLeft/Right/Forward, môi một mình): giữ 2× (`CANH_GIAN_TOI_DA`).
const GIAN_CA_KHONG_HA: f32 = GIAN_KHONG_HA;
/// Ngưỡng giãn cạnh ca CÓ há hàm (jawOpen một mình, tổ hợp có jawOpen): 5× (người dùng 2026-12-11, qua điều phối:
/// "há hàm, thì ngưỡng là 5 lần cơ. vì thực tiễn mà").
const GIAN_CA_HA_HAM: f32 = 5.0;
fn nguong_gian(nut: NutArkit) -> f32 {
    if nut == JawOpen { GIAN_CA_HA_HAM } else { GIAN_CA_KHONG_HA }
}

/// Lưới sau trộn MỌI núm `ws` qua cả hai vùng thật (hàm + môi), đúng như lúc chạy.
fn ap(ca: &Ca, ws: &[(NutArkit, f32)]) -> Vec<Vec3> {
    let mut w = [0.0f32; 52];
    ws.iter().for_each(|(n, v)| w[n.chi_so()] = *v);
    let mut out = vec![Vec3::ZERO; ca.nen().len()];
    tron(&[&VungHam, &VungMoi], &[ca.ra_ham.clone(), ca.ra.clone()], &w, ca.nen(), &mut out);
    out
}

/// Cạnh không trùng của tam giác da.
fn canh(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let s: HashSet<(u32, u32)> = tam.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    let mut v: Vec<_> = s.into_iter().collect();
    v.sort_unstable();
    v
}

/// (giãn lớn nhất, số cạnh > 2×, các cạnh > 2× (a, b, tỉ số)).
fn gian(nen: &[Vec3], p: &[Vec3], ds: &[(u32, u32)], ng: f32) -> (f32, usize, Vec<(u32, u32, f32)>) {
    let mut lon: Vec<(u32, u32, f32)> = Vec::new();
    let mut max = 0.0f32;
    for &(a, b) in ds {
        let r = p[a as usize].distance(p[b as usize]) / nen[a as usize].distance(nen[b as usize]).max(1e-9);
        max = max.max(r);
        if r > ng {
            lon.push((a, b, r));
        }
    }
    (max, lon.len(), lon)
}

/// In phân bố cạnh giãn: theo u (khung miệng), hai đầu khác môi?, L0 (mm).
fn in_gian(ca: &Ca, dc: &DoCat, lon: &[(u32, u32, f32)]) {
    let nen = ca.nen();
    let mut v = lon.to_vec();
    v.sort_by(|a, b| b.2.total_cmp(&a.2));
    let khac = v.iter().filter(|c| ca.h.tren[c.0 as usize] != ca.h.tren[c.1 as usize]).count();
    println!("    {} cạnh > 2×, {} cạnh nối hai môi (nhãn trên/dưới khác nhau)", v.len(), khac);
    for c in v.iter().take(8) {
        let m = (nen[c.0 as usize] + nen[c.1 as usize]) * 0.5 - dc.tam;
        println!(
            "    ×{:.2}: L0 {:.3} mm, u {:+.2}, cao {:+.2}, trước {:+.2} mm, trên/dưới {}/{}, kc khoé {:.2} mm",
            c.2, nen[c.0 as usize].distance(nen[c.1 as usize]) * 1e3, dc.u(c.0 as usize), m.dot(dc.truc[1]) * 1e3, m.dot(dc.truc[2]) * 1e3,
            ca.h.tren[c.0 as usize], ca.h.tren[c.1 as usize], ca.h.khoe.iter().map(|&k| nen[k as usize].distance(nen[c.0 as usize])).fold(f32::MAX, f32::min) * 1e3
        );
    }
}

#[test]
fn gian_ham_mot_minh() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let ds = canh(&ca.tam_da);
    let chan = std::env::var("CHAN_DOAN").is_ok();
    let mut hong = Vec::new();
    for nut in [JawOpen, JawLeft, JawRight, JawForward] {
        for w in W4 {
            let (max, so, lon) = gian(ca.nen(), &ap(&ca, &[(nut, w)]), &ds, nguong_gian(nut));
            println!("DO ham_gian_{}_w{}_x={max:.4} x", nut.ten(), (w * 100.0).round() as u32);
            println!("{:<9} w {w:.2}: giãn max {max:.2}×, {so} cạnh > {}×", nut.ten(), nguong_gian(nut));
            if chan && so > 0 {
                in_gian(&ca, &dc, &lon);
            }
            if so > 0 {
                hong.push(format!("{} {w}: {max:.2}×/{so}", nut.ten()));
            }
        }
    }
    assert!(hong.is_empty(), "giãn cạnh > ngưỡng (há hàm {GIAN_CA_HA_HAM}×, còn lại {GIAN_CA_KHONG_HA}×): {hong:?}");
}

/// jawLeft / jawRight / jawForward × {0,25; 0,5; 0,75; 1}: xuyên TUYỆT ĐỐI (lưới nghỉ đã gỡ cài, không trừ cặp nghỉ).
#[test]
fn xuyen_ham_ngang() {
    let Some(ca) = dung(1.0, Vec3::ZERO) else { return };
    let nen = ca.nen();
    let dc = DoCat::moi(nen, &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let chan = std::env::var("CHAN_DOAN").is_ok();
    let mut hong = Vec::new();
    for nut in [JawLeft, JawRight, JawForward] {
        for w in W4 {
            let p = ap(&ca, &[(nut, w)]);
            let x = dc.xuyen(&p, XUYEN_MOI_MM * 1e-3);
            let sau = if x.so_qua > 0 { x.sau * 1e3 } else { 0.0 };
            println!("{:<10} w {w:.2}: cặp có nhãn {:>3} + không nhãn {:>3}, > 0,1 mm {:>3} / sâu nhất {:.3} mm", nut.ten(), x.so_nhan, x.so_khong, x.so_qua, x.sau * 1e3);
            if chan && sau > XUYEN_MOI_MM {
                let cd = dc.tu_cat(&p);
                let mut v: Vec<_> = cd.iter().collect();
                v.sort_by(|x, y| y.1.total_cmp(x.1));
                for (k, d) in v.iter().take(6) {
                    let m = (nen[k.0 as usize] + nen[k.1 as usize]) * 0.5 - dc.tam;
                    println!("    sâu {:.3}: u {:+.2}, cao {:+.2}, trước {:+.2} mm | nhãn cạnh {}{} tam {:?}", **d * 1e3, dc.u(k.0 as usize), m.dot(dc.truc[1]) * 1e3, m.dot(dc.truc[2]) * 1e3, dc.nhan[k.0 as usize], dc.nhan[k.1 as usize], k.2.map(|i| dc.nhan[i as usize]));
                }
            }
            if sau > XUYEN_MOI_MM {
                hong.push(format!("{} {w}: {sau:.3}", nut.ten()));
            }
        }
    }
    assert!(hong.is_empty(), "xuyên > {XUYEN_MOI_MM} mm: {hong:?}");
}
