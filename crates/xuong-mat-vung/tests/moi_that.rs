//! MAT-5.6 trên dữ liệu thật (Antonia, dáng gốc, CẤU HÌNH CÓ RĂNG, lưới nghỉ ĐÃ GỠ cặp môi cài sẵn — `do_moi::ca`):
//! 15 núm môi qua `dung_moi`, trộn đúng đường `tron` (hình sửa), đo độc lập (`do_moi`, `do_cat`), so ngưỡng bảng
//! `xuong_mat::bien_do`. Các test:
//! - `bien_do_va_khe`: biên độ 15 núm ở w = 1, khe Press/Close theo cột 1 mm (`do_cat::khe`; luật bỏ cột không còn
//!   cột nào để bỏ vì lưới nghỉ hết cặp cắt sẵn), Funnel rộng/cao theo hộp bao.
//! - `ro_doi_xung_tuyen_tinh`: rò ngoài vùng ≤ 0,05 mm, đối xứng mọi cặp, `tron` ở w = 0,5 = nửa trường (cuộn:
//!   = dáng mốc 0,5 của đường gãy).
//! - `xuyen_cap_moi`: xuyên TUYỆT ĐỐI (mọi cặp cạnh–tam giác cắt, có nhãn ∪ không nhãn, cả khoé, KHÔNG trừ cặp nghỉ)
//!   sâu ≤ 0,1 mm, mọi núm × {0,25; 0,5; 0,75; 1} và các tổ hợp (jawOpen + Close + Press, Roll hai môi…).
//! - `ham_that_cong_dong`: một lần `tron` vùng hàm thật + vùng môi, jawOpen 1 + Close 1 → khe ≤ ngưỡng Close.
//! - `quet_ham_dong`, `quet_luoi_dong`: Close × jawOpen, xuyên tuyệt đối.
//! - `bat_bien_co_gian`: co giãn đầu ×0,8 / ×1,25 / ×1,5 → biên độ tỉ lệ đúng.
//! Quét w nhỏ, Press × jaw nhỏ, jawLeft/Right/Forward: `moi_xuyen_that`.
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test moi_that -- --nocapture --test-threads 1`.

mod do_cat;
mod do_moi;
mod nap_moi;

use do_cat::DoCat;
use do_moi::ca::{dung, Ca};
use do_moi::BoDo;
use std::collections::HashMap;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::{bang_nguong, dat_tieu_chi, DOI_XUNG_MAX_MM, DOI_XUNG_P95_MM, RO_NGOAI_VUNG_MM, XUYEN_MOI_MM};
use xuong_mat::doi_xung::{cap_guong, p95_max};
use xuong_mat::kieu::NutArkit;
use xuong_mat::tron::tron;
use xuong_mat_vung::ham::VungHam;
use xuong_mat_vung::moi::VungMoi;
use xuong_mat_vung::moi_cuon::cuon_moi;
use xuong_mat_vung::moi_kieu::NUT_MOI;
use NutArkit::*;

/// Bán kính vùng miệng khi đo rò (m, quanh trung điểm hai khoé).
const R_VUNG: f32 = 0.040;
/// Hệ số đo cho mọi núm.
const HE_SO: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
/// Funnel: rộng/cao hộp bao lỗ ≤ mức này (bảng ngưỡng 04_mat.md).
const PHEU_RONG_CAO: f32 = 1.5;

/// Khoá máy đọc ASCII từ tên ca (ký tự ngoài chữ-số ASCII → `_`, gộp liền nhau).
fn khoa(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        let c = if c.is_ascii_alphanumeric() { c } else { '_' };
        if c != '_' || !o.ends_with('_') {
            o.push(c);
        }
    }
    o.trim_matches('_').to_string()
}

fn ca() -> Option<Ca> {
    let ca = dung(1.0, Vec3::ZERO)?;
    let ws: Vec<(NutArkit, f32)> = NUT_MOI.iter().map(|&n| (n, 0.5)).collect();
    let t0 = std::time::Instant::now();
    (0..50).for_each(|_| drop(ca.ap_kieu(&ws, 0.0)));
    let ms_tron = t0.elapsed().as_secs_f64() * 1e3 / 50.0;
    println!("DO moi_ms_tron={ms_tron:.4} ms");
    println!("dựng vùng môi {:.0} ms; {} hình sửa; trộn 15 núm (gồm cấp phát) {ms_tron:.3} ms/lần", ca.ms_dung, ca.ra.sua.len());
    Some(ca)
}

#[test]
fn bien_do_va_khe() {
    let Some(ca) = ca() else { return };
    let bo = BoDo::moi(ca.nen(), &ca.tam_da, &ca.h);
    println!("khe nghỉ cột 1 mm (luật bỏ cột R = {} rộng miệng): {}", do_cat::R_BO, bo.dc.khe_cot(ca.nen(), -0.7, 0.7).dong());
    for (nut, ws, a, b) in [(MouthClose, vec![(JawOpen, 1.0), (MouthClose, 1.0)], -0.7, 0.7), (MouthPressLeft, vec![(MouthPressLeft, 1.0)], 0.15, 0.75), (MouthPressRight, vec![(MouthPressRight, 1.0)], -0.75, -0.15)] {
        println!("khe {} theo cột: {}", nut.ten(), bo.dc.khe_cot(&ca.ap(&ws), a, b).dong());
    }
    let bang = bang_nguong();
    let mut hong = Vec::new();
    for nut in NUT_MOI {
        let so = bo.do_nut(nut, &ca.dang(nut, 1.0));
        let dong = &bang[nut.chi_so()];
        let dat = dat_tieu_chi(&dong.chinh, so.chinh) == Some(true);
        let phu_dat = match (nut, dong.phu.first(), so.phu) {
            (MouthFunnel, _, x) => x.is_some_and(|x| x <= PHEU_RONG_CAO),
            (_, Some(t), Some(x)) => dat_tieu_chi(t, x) != Some(false),
            _ => true,
        };
        let phu = so.phu.map_or("—".to_string(), |x| format!("{x:.2}{}", if phu_dat { "" } else { " HỎNG" }));
        println!("DO moi_bien_do_{}_mm={:.4}", nut.ten(), so.chinh);
        println!("{:<20} {:>16} {:>9.3} {:>5} | phụ {:>10}", nut.ten(), format!("{:?}", dong.chinh.nguong), so.chinh, if dat { "đạt" } else { "HỎNG" }, phu);
        if !dat || !phu_dat {
            hong.push(nut);
        }
    }
    assert!(hong.is_empty(), "núm chưa đạt: {hong:?}");
}

#[test]
fn ro_doi_xung_tuyen_tinh() {
    let Some(ca) = ca() else { return };
    let (nen, h) = (ca.nen(), &ca.h);
    let cap = cap_guong(nen, 1e-4);
    let lat = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
    let mut hong = Vec::new();
    let (mut dx_p95, mut dx_max) = (0.0f32, 0.0f32);
    let delta: HashMap<NutArkit, Vec<Vec3>> = NUT_MOI.iter().map(|&n| (n, ca.delta(n))).collect();
    for nut in NUT_MOI {
        let d = &delta[&nut];
        let dai = |a: f32, b: f32| (0..nen.len()).filter(|&i| (a..b).contains(&nen[i].distance(h.tam))).map(|i| d[i].length() * 1e3).fold(0.0f32, f32::max);
        let ro = dai(R_VUNG, f32::INFINITY);
        let mut lech = 0.0f32;
        if nut != MouthClose {
            // Cuộn là đường gãy qua mốc (nhiều hình sửa): ở w = 0,5 phải ra đúng dáng mốc 0,5, không phải nửa trường.
            let mong: Vec<Vec3> = match nut {
                MouthRollUpper | MouthRollLower => cuon_moi(h, nen, nut == MouthRollUpper, &[0.5]).swap_remove(0),
                _ => d.iter().map(|v| *v * 0.5).collect(),
            };
            let nua = ca.ap_kieu(&[(nut, 0.5)], 0.0);
            lech = (0..nen.len()).map(|i| (nua[i] - nen[i]).distance(mong[i])).fold(0.0, f32::max);
        }
        println!("DO moi_ro_{}_mm={ro:.4} mm", nut.ten());
        println!("{:<20} rò > 40 mm {ro:.4} mm | dời max <15: {:.2}, 15–25: {:.2}, 25–40: {:.2} mm | lệch tron 0,5 {lech:.1e} m", nut.ten(), dai(0.0, 0.015), dai(0.015, 0.025), dai(0.025, R_VUNG));
        if ro > RO_NGOAI_VUNG_MM || lech > 1e-6 {
            hong.push(format!("{} rò/tuyến tính", nut.ten()));
        }
    }
    let cac = [
        (MouthUpperUpLeft, MouthUpperUpRight), (MouthLowerDownLeft, MouthLowerDownRight), (MouthPressLeft, MouthPressRight),
        (MouthLeft, MouthRight), (MouthPucker, MouthPucker), (MouthFunnel, MouthFunnel), (MouthShrugUpper, MouthShrugUpper),
        (MouthShrugLower, MouthShrugLower), (MouthRollUpper, MouthRollUpper), (MouthRollLower, MouthRollLower), (MouthClose, MouthClose),
    ];
    for (l, r) in cac {
        let (dl, dr) = (&delta[&l], &delta[&r]);
        let mut e: Vec<f32> = (0..nen.len())
            .filter_map(|i| {
                let j = cap[i]? as usize;
                (cap[j] == Some(i as u32) && dl[i].length() + dr[j].length() > 1e-6).then(|| dl[i].distance(lat(dr[j])) * 1e3)
            })
            .collect();
        let so = e.len();
        let (p95, max) = p95_max(&mut e);
        (dx_p95, dx_max) = (dx_p95.max(p95), dx_max.max(max));
        println!("đối xứng {}/{}: {so} đỉnh dời, p95 {p95:.4} mm, max {max:.4} mm", l.ten(), r.ten());
        if p95 > DOI_XUNG_P95_MM || max > DOI_XUNG_MAX_MM {
            hong.push(format!("{} đối xứng", l.ten()));
        }
    }
    println!("DO moi_dx_p95_mm={dx_p95:.4} mm");
    println!("DO moi_dx_max_mm={dx_max:.4} mm");
    assert!(hong.is_empty(), "{hong:?}");
}

/// Các ca đo xuyên: mọi núm × `HE_SO` + tổ hợp.
fn ca_xuyen() -> Vec<(String, Vec<(NutArkit, f32)>)> {
    let mut v: Vec<(String, Vec<(NutArkit, f32)>)> = Vec::new();
    for nut in NUT_MOI {
        for w in HE_SO {
            let ws = if nut == MouthClose { vec![(JawOpen, 1.0), (MouthClose, w)] } else { vec![(nut, w)] };
            v.push((format!("{} × {w}", nut.ten()), ws));
        }
    }
    let mut them = |ten: &str, ws: &[(NutArkit, f32)]| v.push((ten.to_string(), ws.to_vec()));
    for j in [0.1, 0.4, 0.6, 0.9] {
        them(&format!("jawOpen {j} + Close 1 (giữa mốc)"), &[(JawOpen, j), (MouthClose, 1.0)]);
    }
    for j in [0.25, 0.5, 0.75] {
        them(&format!("jawOpen {j} + Close 1"), &[(JawOpen, j), (MouthClose, 1.0)]);
        them(&format!("jawOpen {j} + Close {j}"), &[(JawOpen, j), (MouthClose, j)]);
    }
    for (j, p) in [(1.0, 1.0), (1.0, 0.5), (0.5, 1.0), (0.5, 0.5), (0.75, 0.25)] {
        them(&format!("jawOpen {j} + Close 1 + PressL {p}"), &[(JawOpen, j), (MouthClose, 1.0), (MouthPressLeft, p)]);
        them(&format!("jawOpen {j} + Close 1 + PressR {p}"), &[(JawOpen, j), (MouthClose, 1.0), (MouthPressRight, p)]);
    }
    them("jawOpen 1 + Close 1 + Press L + R", &[(JawOpen, 1.0), (MouthClose, 1.0), (MouthPressLeft, 1.0), (MouthPressRight, 1.0)]);
    for w in HE_SO {
        them(&format!("Press L + R × {w}"), &[(MouthPressLeft, w), (MouthPressRight, w)]);
        them(&format!("Roll trên + dưới × {w}"), &[(MouthRollUpper, w), (MouthRollLower, w)]);
    }
    them("Press L + R + ShrugLower", &[(MouthPressLeft, 1.0), (MouthPressRight, 1.0), (MouthShrugLower, 1.0)]);
    them("Funnel + Pucker", &[(MouthFunnel, 1.0), (MouthPucker, 1.0)]);
    them("Shrug trên + dưới", &[(MouthShrugUpper, 1.0), (MouthShrugLower, 1.0)]);
    them("UpperUp + LowerDown (L)", &[(MouthUpperUpLeft, 1.0), (MouthLowerDownLeft, 1.0)]);
    them("Left + Pucker", &[(MouthLeft, 1.0), (MouthPucker, 1.0)]);
    them("ShrugLower + LowerDown (R)", &[(MouthShrugLower, 1.0), (MouthLowerDownRight, 1.0)]);
    for w in HE_SO {
        for (r, rt) in [(MouthRollUpper, "RollUpper"), (MouthRollLower, "RollLower")] {
            them(&format!("{rt} + Funnel × {w}"), &[(r, w), (MouthFunnel, w)]);
            them(&format!("{rt} + Pucker × {w}"), &[(r, w), (MouthPucker, w)]);
        }
    }
    v
}

/// Chấm TUYỆT ĐỐI: lưới nghỉ đã gỡ cài (không còn cặp nghỉ để trừ) → mọi cặp cắt (có nhãn ∪ không nhãn) sâu
/// > `XUYEN_MOI_MM` đều hỏng. In số cặp mọi độ sâu để soát.
#[test]
fn xuyen_cap_moi() {
    let Some(ca) = ca() else { return };
    let (h, nen) = (&ca.h, ca.nen());
    let dc = DoCat::moi(nen, &ca.tam_da, h.khoe, [h.giua_tren, h.giua_duoi]);
    let ng = dc.xuyen(nen, XUYEN_MOI_MM * 1e-3);
    println!("lưới nghỉ (đã gỡ cài): có nhãn {} cặp, không nhãn {} cặp, sâu nhất {:.3} mm", ng.so_nhan, ng.so_khong, ng.sau * 1e3);
    println!("DO moi_nghi_cap_sau_mm={:.4} mm", ng.sau * 1e3);
    let mut hong = Vec::new();
    for (ten, ws) in ca_xuyen() {
        let p = ca.ap(&ws);
        let x = dc.xuyen(&p, XUYEN_MOI_MM * 1e-3);
        let dat = x.so_qua == 0 && p.iter().all(|v| v.is_finite());
        println!("DO moi_xuyen_{}_qua01={}", khoa(&ten), x.so_qua);
        println!("DO moi_xuyen_{}_sau_mm={:.4} mm", khoa(&ten), x.sau * 1e3);
        println!("{ten:<36} có nhãn {:>3} | không nhãn {:>3} cặp; > 0,1 mm: {:>3}; sâu nhất {:.3} mm {}", x.so_nhan, x.so_khong, x.so_qua, x.sau * 1e3, if dat { "đạt" } else { "HỎNG" });
        if !dat {
            hong.push(ten);
        }
    }
    assert!(hong.is_empty(), "xuyên > {XUYEN_MOI_MM} mm: {hong:?}");
}

/// Đích MAT-6.3: MỘT lần `tron` cả hai vùng thật (hàm MAT-5.7 + môi) ở jawOpen = 1 + mouthClose = 1 → khe môi theo
/// cột 1 mm ≤ ngưỡng Close (bảng `bien_do`), và khớp đường đo của `Ca::ap`.
#[test]
fn ham_that_cong_dong() {
    let Some(ca) = ca() else { return };
    let mut w = [0.0f32; 52];
    w[JawOpen.chi_so()] = 1.0;
    w[MouthClose.chi_so()] = 1.0;
    let mut p = vec![Vec3::ZERO; ca.nen().len()];
    tron(&[&VungHam, &VungMoi], &[ca.ra_ham.clone(), ca.ra.clone()], &w, ca.nen(), &mut p);
    let bo = BoDo::moi(ca.nen(), &ca.tam_da, &ca.h);
    let khe = bo.dc.khe_cot(&p, -0.7, 0.7);
    let lech = p.iter().zip(&ca.ap(&[(JawOpen, 1.0), (MouthClose, 1.0)])).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    println!("tron hàm thật + môi, jawOpen 1 + Close 1: {} | lệch so Ca::ap {lech:.1e} m", khe.dong());
    let dat = dat_tieu_chi(&bang_nguong()[MouthClose.chi_so()].chinh, khe.giu() * 1e3) == Some(true);
    assert!(dat && lech < 1e-6, "khe {:.3} mm, lệch {lech:.1e} m", khe.giu() * 1e3);
}

/// Quét jawOpen 0 → 1 bước 0,05 với Close = 1: xuyên TUYỆT ĐỐI ≤ ngưỡng ở MỌI j; khe ≤ ngưỡng Close, hoặc (jaw nhỏ,
/// môi chưa cần khép) không quá khe nghỉ. In bảng: khe Close, khe chỉ hàm, số cặp, sâu nhất.
#[test]
fn quet_ham_dong() {
    let Some(ca) = ca() else { return };
    let (h, nen) = (&ca.h, ca.nen());
    let bo = BoDo::moi(nen, &ca.tam_da, h);
    let khe_nghi = bo.dc.khe(nen, -0.7, 0.7) * 1e3;
    let nguong = &bang_nguong()[MouthClose.chi_so()].chinh;
    let mut hong = Vec::new();
    for k in 0..=20 {
        let j = k as f32 * 0.05;
        let p = ca.ap(&[(JawOpen, j), (MouthClose, 1.0)]);
        let x = bo.dc.xuyen(&p, XUYEN_MOI_MM * 1e-3);
        let (khe, khe_ham) = (bo.dc.khe(&p, -0.7, 0.7) * 1e3, bo.dc.khe(&ca.ap(&[(JawOpen, j)]), -0.7, 0.7) * 1e3);
        let dat = x.so_qua == 0 && (dat_tieu_chi(nguong, khe) == Some(true) || khe <= khe_nghi);
        println!("DO moi_close_jaw{j:.2}_khe_mm={khe:.4} mm");
        println!("DO moi_close_jaw{j:.2}_sau_mm={:.4} mm", x.sau * 1e3);
        println!("jaw {j:.2}: khe Close {khe:.3} mm (chỉ hàm {khe_ham:.3}) | cặp {} + {} / sâu {:.3} mm {}", x.so_nhan, x.so_khong, x.sau * 1e3, if dat { "đạt" } else { "HỎNG" });
        if !dat {
            hong.push(j);
        }
    }
    assert!(hong.is_empty(), "jawOpen hỏng: {hong:?}");
}

/// Lưới Close 0,125…1 (bước 0,125) × jawOpen 0…1 (bước 0,025), cấu hình có răng: xuyên TUYỆT ĐỐI ≤ `XUYEN_MOI_MM`.
#[test]
fn quet_luoi_dong() {
    let Some(ca) = ca() else { return };
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    let dong: Vec<f32> = (1..=8).map(|k| k as f32 * 0.125).collect();
    let ham: Vec<f32> = (0..=40).map(|k| k as f32 * 0.025).collect();
    let o = do_moi::quet::quet(&ca, &dc, &dong, &ham);
    do_moi::quet::in_bang(&o);
    let hong: Vec<(f32, f32)> = o.iter().filter(|x| x.3 > XUYEN_MOI_MM).map(|x| (x.0, x.1)).collect();
    assert!(hong.is_empty(), "(Close, jawOpen) xuyên > {XUYEN_MOI_MM} mm: {hong:?}");
}

#[test]
fn bat_bien_co_gian() {
    let Some(goc) = dung(1.0, Vec3::ZERO) else { return };
    let tam = goc.h.tam + Vec3::new(0.0, 0.02, -0.08);
    let nut = [MouthLeft, MouthPucker, MouthUpperUpLeft, MouthShrugLower, MouthFunnel, MouthPressLeft, MouthRollUpper];
    let bien_do = |ca: &Ca| -> Vec<f32> {
        nut.iter().map(|&n| {
            let p = ca.dang(n, 1.0);
            (0..p.len()).map(|i| p[i].distance(ca.nen()[i])).fold(0.0f32, f32::max)
        }).collect()
    };
    let b0 = bien_do(&goc);
    let mut hong = Vec::new();
    for k in [0.8f32, 1.25, 1.5] {
        let Some(ca) = dung(k, tam) else { return };
        let b = bien_do(&ca);
        let lech = b.iter().zip(&b0).map(|(x, y)| (x / (y * k) - 1.0).abs()).fold(0.0f32, f32::max);
        println!("co giãn ×{k}: rộng miệng {:.2} mm, dời lớn nhất / (×{k} gốc) lệch tỉ lệ max {:.2e}; {:?} mm", ca.h.rong * 1e3, lech, b.iter().map(|x| (x * 1e4).round() / 10.0).collect::<Vec<_>>());
        if lech > 0.01 {
            hong.push(k);
        }
    }
    assert!(hong.is_empty(), "biên độ không tỉ lệ theo co giãn: {hong:?}");
}
