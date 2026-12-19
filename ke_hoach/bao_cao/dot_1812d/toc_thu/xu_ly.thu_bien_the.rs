//! Lõi đo + đẩy từng đỉnh/đoạn đỉnh của `DayTocNhanh` (dời nguyên văn từ `day_nhanh.rs`).
//! BẢN THỬ (điều tra tóc 2026-12-18): biến môi trường TOC_THU chọn biến thể, TOC_DIAG=<tệp> ghi chẩn đoán.

use super::{Chung, Doan, LUOT, MAX_PHAN, SAU_MAX, TRAN, XET};
use crate::day_mot::do_mot;
use crate::day_phan::{can_vien, PhanDay};
use crate::kieu::{DemDay, ThanVung, Vec3};
use std::io::Write;
use std::sync::OnceLock;

/// Biến thể: 0 = D43, 1 = T-A (giữ trong thân → muon), 2 = T-B (đẩy lại vị trí giữ), 3 = T-C (B rồi A),
/// 4 = chỉ lặp 2 vòng phần (không giới hạn khác D43), 5 = T-B + lặp 2 vòng.
fn bien_the() -> u32 {
    static B: OnceLock<u32> = OnceLock::new();
    *B.get_or_init(|| std::env::var("TOC_THU").ok().and_then(|s| s.parse().ok()).unwrap_or(0))
}
fn tep_diag() -> Option<&'static std::sync::Mutex<std::fs::File>> {
    static F: OnceLock<Option<std::sync::Mutex<std::fs::File>>> = OnceLock::new();
    F.get_or_init(|| std::env::var("TOC_DIAG").ok().map(|p| std::sync::Mutex::new(std::fs::File::create(p).expect("diag"))))
        .as_ref()
}
fn t0() -> std::time::Instant {
    static T: OnceLock<std::time::Instant> = OnceLock::new();
    *T.get_or_init(std::time::Instant::now)
}

fn sau_max() -> f32 {
    static B: OnceLock<f32> = OnceLock::new();
    *B.get_or_init(|| std::env::var("TOC_SAU").ok().and_then(|s| s.parse().ok()).unwrap_or(SAU_MAX))
}

fn do_day(ph: &PhanDay, toi: f32, t: &mut u32, p: Vec3, dem: &mut DemDay) -> (Vec3, f32) {
    let (vung, than): (&ThanVung, &[Vec3]) = (&ph.vung, &ph.than);
    let (mut q, mut kc) = (p, f32::INFINITY);
    let mut t_sao = *t;
    for luot in 0..LUOT {
        let tt = if luot == 0 { &mut *t } else { &mut t_sao };
        let (mut d, mut moi) = do_mot(q, tt, vung, than, toi);
        if luot == 0 {
            if let Some((t2, d2, m2)) = ph.nghi.kiem(q, *tt, d, vung, than, toi) {
                dem.so_nhay += 1;
                (*tt, d, moi) = (t2, d2, m2);
            }
            t_sao = *tt;
        }
        kc = d;
        if !(d < toi) || d < -sau_max() {
            dem.so_bo_sau += (d < -sau_max()) as u32;
            break;
        }
        q = moi;
        kc = toi;
    }
    (q, kc)
}

/// kc có dấu từ `q` tới phần (đi bộ từ tam giác nhớ và từ tam giác tìm lại; lấy |kc| nhỏ hơn). Không đổi trạng thái.
fn kc_phan(ph: &PhanDay, t0: u32, q: Vec3) -> f32 {
    let mut best = f32::INFINITY;
    for t in [t0, ph.nghi.tim_lai(q, t0, &ph.vung, &ph.than)] {
        let mut t = t;
        let (mut d, _) = do_mot(q, &mut t, &ph.vung, &ph.than, 0.0);
        if let Some((_, d2, _)) = ph.nghi.kiem(q, t, d, &ph.vung, &ph.than, 0.0) {
            d = d2;
        }
        if d.abs() < best.abs() {
            best = d;
        }
    }
    best
}

/// kc nhỏ nhất (có dấu, bỏ qua sâu hơn SAU_MAX) từ `q` tới mọi phần, dùng cận `du`/`sau` để bỏ phần xa.
fn kc_min(c: &Chung, d: &Doan, i: usize, sau: &[Vec3; MAX_PHAN], q: Vec3) -> f32 {
    let np = c.phan.len();
    let mut m = f32::INFINITY;
    for k in 0..np {
        let j = i * np + k;
        if d.du[j] - q.distance(sau[k]) > 0.0 {
            continue;
        }
        let x = kc_phan(&c.phan[k], d.tam[j], q);
        if x > -SAU_MAX && x < m {
            m = x;
        }
    }
    m
}

/// Đẩy lại `q` qua mọi phần (tam giác nhớ bản sao), như vòng chính. Trả điểm mới.
fn day_lai(c: &Chung, d: &Doan, i: usize, sau: &[Vec3; MAX_PHAN], mut q: Vec3, dem: &mut DemDay) -> Vec3 {
    let np = c.phan.len();
    for k in (0..np).map(|k| (k + 1) % np) {
        let j = i * np + k;
        if d.du[j] - q.distance(sau[k]) > XET {
            continue;
        }
        let mut t = d.tam[j];
        let (q2, kc) = do_day(&c.phan[k], c.toi, &mut t, q, dem);
        if q2.is_finite() && !kc.is_nan() {
            q = q2;
        }
    }
    q
}

/// Xử lý một đoạn đỉnh: mỗi phần lọc theo cận `du` (+ viên nang), đo/đẩy; rồi giới hạn tốc độ đổi độ dời.
pub(super) fn xu_ly(c: &Chung, d: Doan) -> DemDay {
    let np = c.phan.len();
    let mut dem = DemDay::default();
    let bt = bien_the();
    let diag = tep_diag();
    let bat_dau = t0().elapsed().as_micros();
    // Chẩn đoán: [N, Z0, R, Z, H, R_fix, Z_fix, H_fix, N_khac] + max nhả, max |Δlech|, đổi dấu.
    let mut cnt = [0u32; 9];
    let (mut max_nha, mut max_dl, mut doi_dau, mut n_gh) = (0f32, 0f32, 0u32, 0u32);
    let mut d = d;
    for i in 0..d.toc.len() {
        let p = &mut d.toc[i];
        if !p.is_finite() {
            dem.khong_huu_han += 1;
            continue;
        }
        let p0 = *p;
        let mut dich = p0;
        let mut hong = false;
        let mut sau = [Vec3::ZERO; MAX_PHAN];
        let mut xet_k = [false; MAX_PHAN];
        let vong = if bt == 4 || bt == 5 { 2 } else { 1 };
        for v in 0..vong {
            let mut lw = (dich - d.p_truoc[i]).length();
            for k in (0..np).map(|k| (k + 1) % np) {
                let (ph, kh, j) = (&c.phan[k], &c.khung[k], i * np + k);
                if v > 0 {
                    // Vòng 2: chỉ đo lại phần mà điểm có thể đã bị đẩy vào.
                    if d.du[j] - dich.distance(sau[k]) > XET {
                        continue;
                    }
                    let mut t = d.tam[j];
                    let (q, kc) = do_day(ph, c.toi, &mut t, dich, &mut dem);
                    if q.is_finite() && !kc.is_nan() && q != dich {
                        (dich, sau[k], d.du[j]) = (q, q, kc.clamp(0.0, TRAN));
                    }
                    continue;
                }
                let mut du = d.du[j] - (lw + kh.v_dai + kh.r);
                if !(du > XET) {
                    du = d.du[j] - ((dich - d.p_truoc[i] - kh.v).length() + kh.r);
                }
                if !(du > XET) {
                    du = du.max(can_vien(dich, kh.vien));
                }
                if du > XET {
                    (d.du[j], d.cu[j], sau[k]) = (du, true, dich);
                    continue;
                }
                dem.so_xet += 1;
                xet_k[k] = true;
                if d.cu[j] && ph.vien.is_some() {
                    d.tam[j] = ph.nghi.tim_lai(dich, d.tam[j], &ph.vung, &ph.than);
                }
                d.cu[j] = false;
                let (mut q, mut kc) = do_day(ph, c.toi, &mut d.tam[j], dich, &mut dem);
                let tay_sau = kc < -sau_max();
                if tay_sau {
                    d.tam[j] = ph.nghi.tim_lai(dich, d.tam[j], &ph.vung, &ph.than);
                    (q, kc) = do_day(ph, c.toi, &mut d.tam[j], dich, &mut dem);
                }
                if !q.is_finite() || kc.is_nan() {
                    (hong, d.du[j]) = (true, 0.0);
                    break;
                }
                d.du[j] = if tay_sau && kc < -sau_max() { (-kc).min(TRAN) } else { kc.clamp(0.0, TRAN) };
                (dich, sau[k]) = (q, q);
                lw = (dich - d.p_truoc[i]).length();
            }
            if hong {
                break;
            }
        }
        if hong {
            dem.khong_huu_han += 1;
            continue;
        }
        let muon = dich - p0;
        let cu = d.lech[i];
        let (nm, nc) = (muon.length(), cu.length());
        let (nhanh, mut lech) = if !c.gioi_han.is_finite() {
            (0, muon)
        } else if muon.dot(cu) < 0.0 || (nm + c.gioi_han < nc && nm < 1e-9) {
            (if nm < 1e-9 { 3 } else { 2 }, cu * ((nc - c.gioi_han).max(0.0) / nc))
        } else if nm + c.gioi_han >= nc {
            (0, muon)
        } else {
            (4, muon * ((nc - c.gioi_han) / nm))
        };
        if lech != muon && (bt == 2 || bt == 3 || bt == 5) {
            lech = day_lai(c, &d, i, &sau, p0 + lech, &mut dem) - p0;
        }
        if lech != muon && (bt == 1 || bt == 3) && kc_min(c, &d, i, &sau, p0 + lech) < 0.0 {
            lech = muon;
        }
        if lech != muon && bt == 6 && kc_min(c, &d, i, &sau, p0 + lech) < 0.0 {
            let giu = lech;
            lech = muon;
            for t in [0.5f32, 0.25] {
                let x = muon + (giu - muon) * t;
                if kc_min(c, &d, i, &sau, p0 + x) >= 0.0 {
                    lech = x;
                    break;
                }
            }
        }
        if diag.is_some() {
            n_gh += (lech != muon) as u32;
            if xet_k[..np].iter().any(|&x| x) || lech != Vec3::ZERO || cu != Vec3::ZERO {
                let km = kc_min(c, &d, i, &sau, p0 + lech);
                if km < -0.003 {
                    let loai = if lech == muon { if nm < 1e-9 { 1 } else { 0 } } else { nhanh };
                    cnt[loai] += 1;
                    if loai >= 2 && kc_min(c, &d, i, &sau, dich) >= -0.003 {
                        cnt[loai + 3] += 1;
                    }
                }
            }
            max_nha = max_nha.max(nc - lech.length());
            max_dl = max_dl.max((lech - cu).length());
            doi_dau += (lech.dot(cu) < 0.0) as u32;
        }
        if lech != muon {
            d.du[i * np..(i + 1) * np].fill(0.0);
        }
        d.lech[i] = lech;
        let p = &mut d.toc[i];
        if lech != Vec3::ZERO {
            dem.so_day += 1;
            *p += lech;
        }
        if np > 1 && lech != Vec3::ZERO {
            for (k, q) in sau[..np].iter().enumerate() {
                let du = &mut d.du[i * np + k];
                *du = (*du - p.distance(*q)).max(0.0);
            }
        }
        d.p_truoc[i] = *p;
    }
    if let Some(f) = diag {
        let mut f = f.lock().unwrap();
        let _ = writeln!(
            f,
            "{} {} {} {:?} {:.2} {:.2} {} {} {}",
            bat_dau,
            d.toc.as_ptr() as usize,
            d.toc.len(),
            cnt,
            max_nha * 1e3,
            max_dl * 1e3,
            doi_dau,
            n_gh,
            dem.so_bo_sau
        );
    }
    dem
}
