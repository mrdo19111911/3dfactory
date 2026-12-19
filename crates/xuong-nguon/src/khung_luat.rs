//! NGUON-4.2 — thứ tự cha trước con + luật đầu/đuôi xương + phân luật trục gập (hệ Python, f64).
//!
//! Đáp án Python: `bo_xuong/_tu_ncm_khung.py` (`thu_tu_cha_truoc`, `dau_duoi`, `_bo_doc`, `_truc_gap`, `_chon_dau`).
//! - thu_tu: nguồn đã đúng (cha[i] < i) → giữ nguyên; chưa → xếp theo tầng: mỗi lượt lấy (theo thứ tự gốc) mọi
//!   xương có cha đã ra; lượt không lấy được gì → `LoiNguon::CayVong`.
//! - dau_duoi: có khớp đầu → đầu = tâm = khớp; không → tâm = 0, đầu = trung bình tâm các con trực tiếp có khớp
//!   (không con → 0). Có khớp đuôi → đuôi = khớp, không → đuôi = đầu. |đuôi − đầu| ≤ SAT → đuôi = đầu + (đuôi_cha −
//!   đầu_cha)·0,5; không cha → đầu + LEN·mac_dinh, mac_dinh = 0,5·trung vị độ dài các xương "thật" (không có → 0,1).
//!   Trung vị như numpy (số chẵn phần tử → trung bình hai giữa).
//! - Phân luật trục gập 1–4 + chọn dấu Z: file con `khung_luat_truc.rs` (`truc_gap`, `chon_dau`, `LuatTruc`).
//!
//! `dau_duoi` không trả lỗi (chữ ký đã chốt): chỉ số khớp ngoài `c` hoặc mảng ngắn hơn `cha` → coi như −1.
//!
//! Kiểm: golden `nguon/khung`: thu_tu bằng tuyệt đối (cả ca cha sau con, ca vòng → lỗi); dau/duoi/tam ≤ 1e-9.

use crate::kieu::{DauDuoi, LoiNguon};
use glam::DVec3;

#[path = "khung_luat_truc.rs"]
mod truc;
pub use truc::{chon_dau, truc_gap, LuatTruc};

/// Hướng trước của nhân vật (hệ Python).
pub const TRUOC: DVec3 = DVec3::new(0.0, -1.0, 0.0);
/// Hướng lên (hệ Python).
pub const LEN: DVec3 = DVec3::new(0.0, 0.0, 1.0);
/// sin 15°: dưới góc này coi như thẳng.
pub const SIN_GAP: f64 = 0.258_819_045_102_520_74;
/// cos ngưỡng "song song" của dải xương anh em.
pub const COS_SONG_SONG: f64 = 0.7;
/// Mét: hai điểm coi là trùng.
pub const SAT: f64 = 1e-5;

/// (B,) chỉ số cũ theo thứ tự mới, cha đứng trước con. `cha[i] < 0` = gốc.
pub fn thu_tu_cha_truoc(cha: &[i32]) -> Result<Vec<usize>, LoiNguon> {
    let n = cha.len();
    if let Some((i, &c)) = cha.iter().enumerate().find(|&(_, &c)| c >= 0 && c as usize >= n) {
        return Err(LoiNguon::KhongHoTro(format!("cha[{i}] = {c} ngoài 0..{n}")));
    }
    if cha.iter().enumerate().all(|(i, &c)| (c as i64) < i as i64) {
        return Ok((0..n).collect());
    }
    let (mut ra, mut da_ra) = (Vec::with_capacity(n), vec![false; n]);
    while ra.len() < n {
        let them: Vec<usize> = (0..n).filter(|&i| !da_ra[i] && (cha[i] < 0 || da_ra[cha[i] as usize])).collect();
        if them.is_empty() {
            return Err(LoiNguon::CayVong);
        }
        for &i in &them {
            da_ra[i] = true;
        }
        ra.extend(them);
    }
    Ok(ra)
}

/// Đầu, đuôi, tâm xoay nguồn. `cha` đã sắp (cha trước con); `khop_dau`/`khop_duoi` −1 = không có;
/// `c` (J,) toạ độ khớp (từ `khop::khop_tu_luoi`).
///
/// Điều kiện tiền đề: mọi chỉ số truyền vào phải trong phạm vi (cha < số xương, khớp < `c.len()`, mảng khớp
/// đủ dài bằng `cha`). Bước dựng (`dung_buoc::kiem_chi_so`) đã kiểm trước khi gọi. Nếu vi phạm thì ở bản
/// release chỉ số ngoài phạm vi bị coi là "không có khớp" (không panic, không trả lỗi).
pub fn dau_duoi(cha: &[Option<usize>], khop_dau: &[i32], khop_duoi: &[i32], c: &[DVec3]) -> DauDuoi {
    let b_so = cha.len();
    let khop = |k: &[i32], b: usize| k.get(b).and_then(|&j| usize::try_from(j).ok()).and_then(|j| c.get(j)).copied();
    let tam: Vec<DVec3> = (0..b_so).map(|b| khop(khop_dau, b).unwrap_or(DVec3::ZERO)).collect();
    let co_dau: Vec<bool> = (0..b_so).map(|b| khop(khop_dau, b).is_some()).collect();
    let mut dau = tam.clone();
    for b in (0..b_so).filter(|&b| !co_dau[b]) {
        let con: Vec<usize> = (0..b_so).filter(|&k| cha[k] == Some(b) && co_dau[k]).collect();
        if !con.is_empty() {
            dau[b] = con.iter().fold(DVec3::ZERO, |s, &k| s + tam[k]) / con.len() as f64;
        }
    }
    let mut duoi: Vec<DVec3> = (0..b_so).map(|b| khop(khop_duoi, b).unwrap_or(dau[b])).collect();
    let that: Vec<bool> = (0..b_so).map(|b| (duoi[b] - dau[b]).length() > SAT).collect();
    let mut do_dai: Vec<f64> = (0..b_so).filter(|&b| that[b]).map(|b| (duoi[b] - dau[b]).length()).collect();
    let mac_dinh = if do_dai.is_empty() { 0.1 } else { 0.5 * trung_vi(&mut do_dai) };
    for b in (0..b_so).filter(|&b| !that[b]) {
        // cha[b] < b nên đuôi của cha đã xong.
        let doan = match cha[b] {
            Some(p) if p < b_so => (duoi[p] - dau[p]) * 0.5,
            _ => LEN * mac_dinh,
        };
        duoi[b] = dau[b] + doan;
    }
    DauDuoi { dau, duoi, tam }
}

/// Trung vị như `np.median` (mảng khác rỗng; số chẵn phần tử → trung bình hai phần tử giữa).
fn trung_vi(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

#[cfg(test)]
#[path = "khung_luat_vang.rs"]
pub(crate) mod vang;
