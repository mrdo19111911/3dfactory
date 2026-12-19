//! Xuyên môi ở các vùng quét mà lưới 4 mức w không thấy (kiểm đợt 12), CẤU HÌNH CÓ RĂNG, lưới nghỉ ĐÃ GỠ cặp môi cài
//! sẵn (`do_moi::ca`), chấm TUYỆT ĐỐI (mọi cặp cắt có nhãn ∪ không nhãn sâu > 0,1 mm, không trừ cặp nghỉ):
//! - `quet_w_nho`: 15 núm môi một mình (Close: jawOpen 1 + Close w) + Roll hai môi, w 0,002 → 0,15;
//! - `press_ham_nho`: Press (trái, phải, cả hai) × jawOpen 0,001 → 0,03 × Close {0; 0,906; 1};
//! - `bang_tom_tat`: bảng một dòng mỗi nhóm (xuyên, khe Close = 1, khe Press, giãn cạnh jawOpen) — chỉ in.
//! jawLeft/Right/Forward: `ham_gian_that::xuyen_ham_ngang`; Close × jaw: `moi_that::quet_luoi_dong`.
//!
//! Bảng: `cargo test -p xuong-mat-vung --release --test moi_xuyen_that -- --nocapture --test-threads 1`.

mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use do_cat::DoCat;
use do_moi::ca::{dung, Ca};
use do_moi::BoDo;
use xuong_kieu::kieu::Vec3;
use xuong_mat::bien_do::XUYEN_MOI_MM;
use xuong_mat::kieu::NutArkit::{self, *};
use xuong_mat_vung::moi_kieu::NUT_MOI;

const W_NHO: [f32; 13] = [0.002, 0.005, 0.01, 0.015, 0.02, 0.03, 0.04, 0.05, 0.06, 0.08, 0.1, 0.12, 0.15];
const JAW_NHO: [f32; 13] = [0.001, 0.002, 0.003, 0.005, 0.0075, 0.01, 0.0125, 0.015, 0.0182, 0.02, 0.025, 0.0257, 0.03];
const PRESS: [f32; 4] = [0.5, 0.75, 0.964, 1.0];

type Nhom = Vec<(String, Vec<(NutArkit, f32)>)>;

fn ca_w_nho() -> Nhom {
    let mut v = Nhom::new();
    for w in W_NHO {
        for n in NUT_MOI {
            let ws = if n == MouthClose { vec![(JawOpen, 1.0), (MouthClose, w)] } else { vec![(n, w)] };
            v.push((format!("{} {w}", n.ten()), ws));
        }
        v.push((format!("Roll trên + dưới {w}"), vec![(MouthRollUpper, w), (MouthRollLower, w)]));
    }
    v
}

fn ca_press_ham() -> Nhom {
    let mut v = Nhom::new();
    for j in JAW_NHO {
        for c in [0.0, 0.906, 1.0] {
            for p in PRESS {
                for (ten, ws) in [("L", vec![(MouthPressLeft, p)]), ("R", vec![(MouthPressRight, p)]), ("L+R", vec![(MouthPressLeft, p), (MouthPressRight, p)])] {
                    let mut ws = ws;
                    ws.push((JawOpen, j));
                    if c > 0.0 {
                        ws.push((MouthClose, c));
                    }
                    v.push((format!("jaw {j} Close {c} Press {ten} {p}"), ws));
                }
            }
        }
    }
    v
}

/// Chấm một nhóm: (số ca hỏng, sâu nhất mm, ca sâu nhất); in ca hỏng.
fn cham(ca: &Ca, dc: &DoCat, nhom: &Nhom) -> (usize, f32, String) {
    let (mut hong, mut max, mut ten_max) = (0, 0.0f32, String::new());
    for (ten, ws) in nhom {
        let x = dc.xuyen(&ca.ap(ws), XUYEN_MOI_MM * 1e-3);
        if x.sau * 1e3 > max {
            (max, ten_max) = (x.sau * 1e3, ten.clone());
        }
        if x.so_qua > 0 {
            hong += 1;
            println!("  HỎNG {ten}: {} cặp > 0,1 mm, sâu {:.3} mm", x.so_qua, x.sau * 1e3);
        }
    }
    (hong, max, ten_max)
}

fn chuan_bi() -> Option<(Ca, DoCat)> {
    let ca = dung(1.0, Vec3::ZERO)?;
    let dc = DoCat::moi(ca.nen(), &ca.tam_da, ca.h.khoe, [ca.h.giua_tren, ca.h.giua_duoi]);
    Some((ca, dc))
}

#[test]
fn quet_w_nho() {
    let Some((ca, dc)) = chuan_bi() else { return };
    let nhom = ca_w_nho();
    let (hong, max, ten) = cham(&ca, &dc, &nhom);
    println!("DO moi_xuyen_w_nho_so_ca={}", nhom.len());
    println!("DO moi_xuyen_w_nho_hong={hong}");
    println!("DO moi_xuyen_w_nho_sau_mm={max:.4} mm");
    println!("w nhỏ: {} ca, hỏng {hong}, sâu nhất {max:.3} mm ({ten})", nhom.len());
    assert_eq!(hong, 0, "w nhỏ xuyên > {XUYEN_MOI_MM} mm");
}

#[test]
fn press_ham_nho() {
    let Some((ca, dc)) = chuan_bi() else { return };
    let nhom = ca_press_ham();
    let (hong, max, ten) = cham(&ca, &dc, &nhom);
    println!("DO moi_xuyen_press_ham_so_ca={}", nhom.len());
    println!("DO moi_xuyen_press_ham_hong={hong}");
    println!("DO moi_xuyen_press_ham_sau_mm={max:.4} mm");
    println!("Press × jaw nhỏ: {} ca, hỏng {hong}, sâu nhất {max:.3} mm ({ten})", nhom.len());
    assert_eq!(hong, 0, "Press × jaw nhỏ xuyên > {XUYEN_MOI_MM} mm");
}

/// Giãn cạnh da lớn nhất (×) của dáng `p`.
fn gian(ca: &Ca, p: &[Vec3]) -> f32 {
    let nen = ca.nen();
    ca.tam_da.iter().flat_map(|t| (0..3).map(move |k| (t[k], t[(k + 1) % 3]))).map(|(a, b)| p[a as usize].distance(p[b as usize]) / nen[a as usize].distance(nen[b as usize]).max(1e-9)).fold(0.0, f32::max)
}

/// Chẩn đoán (CHAN_DOAN): trường khép K (`go_cai_khep`) theo cột 1 mm — khe cột nghỉ, |K| lớn nhất, khe sau K; cặp cắt
/// mới khi đặt K đủ (trần không hạ).
#[test]
fn chan_khep() {
    if std::env::var("CHAN_DOAN").is_err() {
        return;
    }
    let Some((ca, dc)) = chuan_bi() else { return };
    let nen = ca.nen();
    let k: Vec<Vec3> = nen.iter().zip(&ca.h.khep).map(|(a, b)| *a + *b).collect();
    let (a, b) = (dc.khe_cot(nen, -0.7, 0.7), dc.khe_cot(&k, -0.7, 0.7));
    for (x, y) in a.cot.iter().zip(&b.cot) {
        let kmax = (0..nen.len()).filter(|&i| ((nen[i] - dc.tam).dot(dc.truc[0]) * 1e3).floor() as i32 == x.0).map(|i| ca.h.khep[i].length()).fold(0.0f32, f32::max);
        println!("cột {:>3} mm: khe nghỉ {:.3} → sau K {:.3} mm, |K| max {:.3} mm", x.0, x.1 * 1e3, y.1 * 1e3, kmax * 1e3);
    }
    let x = dc.xuyen(&k, 0.0);
    println!("nghỉ + K: cặp {} + {}, sâu {:.3} mm", x.so_nhan, x.so_khong, x.sau * 1e3);
    if let Ok(cot) = std::env::var("CHAN_COT").map(|x| x.parse::<i32>().unwrap_or(11)) {
        let h = &ca.h;
        for i in (0..nen.len()).filter(|&i| dc.nhan[i] > 0 && ((nen[i] - dc.tam).dot(dc.truc[0]) * 1e3).floor() as i32 == cot) {
            let tk = |p: &[Vec3]| { let t: Vec<[u32; 3]> = ca.tam_da.iter().filter(|t| t.iter().all(|&j| dc.nhan[j as usize] == 3 - dc.nhan[i])).copied().collect(); do_cat::gan_mat(p[i], &t, p) };
            let (a, b) = (tk(nen), tk(&k));
            if a < 2.5e-3 {
                println!("  cột {cot}: nhãn do_cat {} / h.tren {} | u {:+.2} s {:+.2} mm | kc {:.3} → {:.3} mm | |K| {:.3}", dc.nhan[i], h.tren[i], h.u[i], h.s[i] * 1e3, a * 1e3, b * 1e3, h.khep[i].length() * 1e3);
            }
        }
    }
}

#[test]
fn bang_tom_tat() {
    let Some((ca, dc)) = chuan_bi() else { return };
    let bo = BoDo::moi(ca.nen(), &ca.tam_da, &ca.h);
    let dong = |ten: &str, nhom: Nhom| {
        let (h, m, t) = cham(&ca, &dc, &nhom);
        println!("| {ten} | {} ca | hỏng {h} | sâu nhất {m:.3} mm ({t}) |", nhom.len());
    };
    println!("dựng vùng môi {:.0} ms, {} hình sửa vùng môi", ca.ms_dung, ca.ra.sua.len());
    dong("jawOpen một mình 0,0025…1", (0..=40).map(|k| k as f32 * 0.025).chain([0.0025, 0.005, 0.0075, 0.01, 0.015]).map(|j| (format!("jaw {j}"), vec![(JawOpen, j)])).collect());
    dong("Close × jaw 8 × 41", (1..=8).flat_map(|c| (0..=40).map(move |j| (c as f32 * 0.125, j as f32 * 0.025))).map(|(c, j)| (format!("Close {c} jaw {j}"), vec![(JawOpen, j), (MouthClose, c)])).collect());
    dong("Press × jaw nhỏ", ca_press_ham());
    dong("Roll w nhỏ", W_NHO.iter().flat_map(|&w| [(format!("RollUpper {w}"), vec![(MouthRollUpper, w)]), (format!("RollLower {w}"), vec![(MouthRollLower, w)])]).collect());
    for n in [JawLeft, JawRight, JawForward] {
        dong(n.ten(), [0.25, 0.5, 0.75, 1.0].map(|w| (format!("{} {w}", n.ten()), vec![(n, w)])).to_vec());
    }
    let khe = |ws: &[(NutArkit, f32)], a: f32, b: f32| bo.dc.khe_cot(&ca.ap(ws), a, b);
    println!("| khe Close = 1 (jaw 1) | {} |", khe(&[(JawOpen, 1.0), (MouthClose, 1.0)], -0.7, 0.7).dong());
    println!("| khe Close = 1 (jaw 0,05) | {} |", khe(&[(JawOpen, 0.05), (MouthClose, 1.0)], -0.7, 0.7).dong());
    println!("| khe PressLeft 1 | {} |", khe(&[(MouthPressLeft, 1.0)], 0.15, 0.75).dong());
    println!("| khe PressRight 1 | {} |", khe(&[(MouthPressRight, 1.0)], -0.75, -0.15).dong());
    println!("| khe nghỉ | {} |", bo.dc.khe_cot(ca.nen(), -0.7, 0.7).dong());
    println!("| giãn cạnh jawOpen 1 | {:.2}× | jawOpen 0,5 {:.2}× | jawLeft 1 {:.2}× | jawForward 1 {:.2}× |", gian(&ca, &ca.ap(&[(JawOpen, 1.0)])), gian(&ca, &ca.ap(&[(JawOpen, 0.5)])), gian(&ca, &ca.ap(&[(JawLeft, 1.0)])), gian(&ca, &ca.ap(&[(JawForward, 1.0)])));
}
