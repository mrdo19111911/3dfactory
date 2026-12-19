//! Lõi đo + đẩy từng đỉnh/đoạn đỉnh của `DayTocNhanh` (dời nguyên văn từ `day_nhanh.rs`).

use super::{Chung, Doan, LUOT, MAX_PHAN, SAU_MAX, TRAN, XET};
use crate::day_mot::do_mot;
use crate::day_phan::{can_vien, PhanDay};
use crate::kieu::{DemDay, ThanVung, Vec3};
use xuong_va_cham::kc_luoi::diem_gan_tam_giac;

/// Mỗi phần là lưới HỞ (vai cắt khỏi tay, tay cắt khỏi thân). Điểm gần nhất từ `q` tới tam giác `t` nằm trên CẠNH
/// BIÊN (cạnh không có tam giác kề, kể cả hai đầu cạnh) → `q` ở ngoài vết cắt: dấu theo pháp tuyến mặt khi đó không
/// nói được trong/ngoài (lượt 2 D45: điểm ngoài thân 0,43 mm bị đo "sâu 71 mm" ở mép vai rồi bị ném 71 mm).
fn ngoai_mep(q: Vec3, t: u32, vung: &ThanVung, than: &[Vec3]) -> bool {
    let [a, b, c] = vung.tam[t as usize].map(|i| than[i as usize]);
    let w = diem_gan_tam_giac(q, a, b, c).1.to_array();
    // Cạnh k = (đỉnh k, đỉnh k+1) chứa điểm gần nhất khi trọng số đỉnh đối diện (k+2) bằng 0.
    (0..3).any(|k| vung.ke[t as usize][k] == u32::MAX && w[(k + 2) % 3] == 0.0)
}
/// Đo + đẩy một đỉnh với một phần (tối đa `LUOT` lượt). Trả (điểm đích, kc sau cùng). Chỉ lượt 1 (điểm CHƯA
/// đẩy, liên tục giữa các khung) cập nhật tam giác nhớ; lượt sau đi bộ trên bản sao — nếu không, tam giác nhớ
/// nhảy qua lại giữa "của điểm chưa đẩy" và "của điểm đã đẩy" → giật.
/// MẶT ĐỐI DIỆN GẦN (lượt 1): tam giác tới được nằm ở chỗ lõm (`NghiNgo`: sau vành tai, khe) → kiểm bằng cây
/// tư thế nghỉ (`NghiNgo::kiem`); có mặt gần hơn thì bám sang đó, đếm `so_nhay`.
/// Trả thêm `mep`: kc âm nhưng điểm ở ngoài vết cắt (`ngoai_mep`) → không đẩy.
fn do_day(ph: &PhanDay, toi: f32, t: &mut u32, p: Vec3, dem: &mut DemDay) -> (Vec3, f32, bool) {
    let (vung, than): (&ThanVung, &[Vec3]) = (&ph.vung, &ph.than);
    let (mut q, mut kc) = (p, f32::INFINITY);
    let mut t_sao = *t;
    let mut mep = false;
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
        mep = d < 0.0 && ngoai_mep(q, t_sao, vung, than); // t_sao = tam giác vừa đo (lượt 1: đã chép từ *t)
        if !(d < toi) || d < -SAU_MAX || mep {
            dem.so_bo_sau += (d < -SAU_MAX) as u32;
            break;
        }
        q = moi;
        kc = toi;
    }
    (q, kc, mep)
}

/// `q` nằm trong một phần (kc < 0, không sâu quá `SAU_MAX`)? Bỏ phần có cận `du` − |q − điểm lúc đo| > 0. Đi bộ từ
/// tam giác nhớ và từ tam giác tìm lại (bản sao, không đổi trạng thái); mặt gần hơn quyết định dấu.
fn trong_than(c: &Chung, du: &[f32], tam: &[u32], i: usize, sau: &[Vec3; MAX_PHAN], q: Vec3) -> bool {
    let np = c.phan.len();
    (0..np).any(|k| {
        let (ph, j) = (&c.phan[k], i * np + k);
        if du[j] - q.distance(sau[k]) > 0.0 {
            return false;
        }
        let mut kc = f32::INFINITY;
        for mut t in [tam[j], ph.nghi.tim_lai(q, tam[j], &ph.vung, &ph.than)] {
            let (mut x, _) = do_mot(q, &mut t, &ph.vung, &ph.than, 0.0);
            if let Some((t2, x2, _)) = ph.nghi.kiem(q, t, x, &ph.vung, &ph.than, 0.0) {
                (t, x) = (t2, x2);
            }
            if x < 0.0 && ngoai_mep(q, t, &ph.vung, &ph.than) {
                x = -x;
            }
            if x.abs() < kc.abs() {
                kc = x;
            }
        }
        kc < 0.0 && kc > -SAU_MAX
    })
}

/// Xử lý một đoạn đỉnh: mỗi phần lọc theo cận `du` (+ viên nang), đo/đẩy; rồi giới hạn tốc độ đổi độ dời.
pub(super) fn xu_ly(c: &Chung, d: Doan) -> DemDay {
    let np = c.phan.len();
    let mut dem = DemDay::default();
    for (i, p) in d.toc.iter_mut().enumerate() {
        if !p.is_finite() {
            dem.khong_huu_han += 1;
            continue;
        }
        let mut dich = *p;
        let mut hong = false;
        // Điểm sau phần k (cận `du` của phần k tính tại đó; sau cùng trừ quãng tới vị trí chốt).
        let mut sau = [Vec3::ZERO; MAX_PHAN];
        let mut lw = (dich - d.p_truoc[i]).length();
        for k in (0..np).map(|k| (k + 1) % np) {
            let (ph, kh, j) = (&c.phan[k], &c.khung[k], i * np + k);
            // Cận thô |w − v| ≤ |w| + |v| (một căn mỗi đỉnh); chỉ tính đúng khi cận thô không đủ bỏ qua.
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
            if d.cu[j] && ph.vien.is_some() {
                d.tam[j] = ph.nghi.tim_lai(dich, d.tam[j], &ph.vung, &ph.than);
            }
            d.cu[j] = false;
            let (mut q, mut kc, mut mep) = do_day(ph, c.toi, &mut d.tam[j], dich, &mut dem);
            // Mỗi phần là lưới HỞ (vai cắt khỏi tay, tay cắt khỏi thân): đi bộ dừng ở mép cho "sâu" giả → đỉnh bị
            // đo lại mỗi khung. Tìm lại tam giác gần nhất bằng cây rồi đo lại; vẫn sâu → điểm ở ngoài mép (không
            // đẩy), cận = |kc| tới tam giác gần nhất (chặn `TRAN`). Ngoài vết cắt (`mep`) xử lý y như vậy.
            let tay_sau = kc < -SAU_MAX || mep;
            if tay_sau {
                d.tam[j] = ph.nghi.tim_lai(dich, d.tam[j], &ph.vung, &ph.than);
                (q, kc, mep) = do_day(ph, c.toi, &mut d.tam[j], dich, &mut dem);
            }
            if !q.is_finite() || kc.is_nan() {
                (hong, d.du[j]) = (true, 0.0);
                break;
            }
            d.du[j] = if tay_sau && (kc < -SAU_MAX || mep) { (-kc).min(TRAN) } else { kc.clamp(0.0, TRAN) };
            (dich, sau[k]) = (q, q);
            lw = (dich - d.p_truoc[i]).length();
        }
        if hong {
            dem.khong_huu_han += 1;
            continue;
        }
        // Giới hạn MỘT CHIỀU (D43, 2026-12-18): chỉ chặn khi NHẢ — độ đẩy |lech| giảm quá `gioi_han`/khung. Nhả quá nhanh
        // thì giữ |lech| = |cũ| − gioi_han nhưng theo hướng `muon` (đẩy dư ra ngoài, không xuyên). Hướng đảo (muon·cũ < 0)
        // hoặc muon = 0: thu lệch cũ về 0 trước, không đổi dấu giữa hai khung. Đẩy thêm: đẩy ngay.
        // Đỉnh chưa từng lệch và không cần đẩy: giữ nguyên bit.
        let muon = dich - *p;
        let cu = d.lech[i];
        let (nm, nc) = (muon.length(), cu.length());
        let mut lech = if !c.gioi_han.is_finite() {
            muon
        } else if muon.dot(cu) < 0.0 || (nm + c.gioi_han < nc && nm < 1e-9) {
            cu * ((nc - c.gioi_han).max(0.0) / nc)
        } else if nm + c.gioi_han >= nc {
            muon
        } else {
            muon * ((nc - c.gioi_han) / nm)
        };
        // T-A (thử 2026-12-18): giới hạn chỉ được giữ tóc NGOÀI thân. Vị trí giữ lại còn trong một phần
        // (độ đẩy cũ không còn đúng chỗ: thân đã dời, tóc lò xo đã xuyên qua) → đẩy ngay như `muon`.
        if lech != muon && trong_than(c, d.du, d.tam, i, &sau, *p + lech) {
            lech = muon;
        }
        if lech != muon {
            d.du[i * np..(i + 1) * np].fill(0.0);
        }
        d.lech[i] = lech;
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
    dem
}
