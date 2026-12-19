//! Khung mông thật sự tì ghế (cho thước trọng tâm `than_trong_tam.rs`).
//!
//! QUY TẮC (siết DONG-8.1 vòng 3): clip tự khai mốc `cham_ghe`/`roi_ghe` thì CHƯA đủ để bỏ qua khung. Một khung chỉ
//! bị bỏ qua khi (1) nó nằm trong đoạn khai [cham_ghe, roi_ghe] VÀ (2) hình học xác nhận: đáy chậu (cùng định nghĩa
//! với bộ sinh `ngoi`: trung điểm hai khớp háng hạ `DC_TI_LE` × dài đùi theo trục đứng của hông; `ngoi.rs:5,67-78`)
//! cách mặt ghế (meta `cao_ghe`, mét; `ngoi.rs:128-130`) không quá `DUNG_SAI_GHE_M` (5 mm, cùng số kiểm 4.3:
//! `xuong-dong-tac/tests/kiem_4_3.rs:72`). Khung trong đoạn khai mà không ở mặt ghế KHÔNG bỏ qua (vẫn chấm trọng tâm,
//! khung bay như thường). Có mốc ghế mà thiếu/hỏng meta `cao_ghe` → không bỏ qua khung nào (khắt khe).

use crate::kieu::{delta, BoKhung, ChuyenDong, DongTacRa, TenVrm, M4, V3};
use xuong_dong::huong::dau_nghi;
use xuong_dong::xoay_tg::the_gioi_d;

/// Đáy chậu dưới trung điểm khớp háng = tỉ lệ này × dài đùi (bản sao `xuong_dong_tac::ngoi::DC_TI_LE`; crate này
/// không phụ thuộc xuong-dong-tac).
pub const DC_TI_LE: f64 = 0.2;
/// Dung sai "đáy chậu chạm mặt ghế" (m): ± 5 mm như kiểm 4.3 (`kiem_4_3.rs:72`).
pub const DUNG_SAI_GHE_M: f64 = 0.005;

/// Đáy chậu thế giới ở khung `f` từ FK `w` đã tính (như `ngoi::day_chau`); thiếu xương → None.
pub fn day_chau_tu(k: &BoKhung, cd: &ChuyenDong, f: usize, w: &[M4]) -> Option<V3> {
    let (l, r) = (k.vrm_xuong(TenVrm::LeftUpperLeg)?, k.vrm_xuong(TenVrm::RightUpperLeg)?);
    let (h, g) = (k.vrm_xuong(TenVrm::Hips)?, k.vrm_xuong(TenVrm::LeftLowerLeg)?);
    let len = delta(k, cd, f, h) * crate::kieu::LEN;
    let dc = DC_TI_LE * (dau_nghi(k, g) - dau_nghi(k, l)).length();
    Some(0.5 * (w[l].w_axis.truncate() + w[r].w_axis.truncate()) - len * dc)
}

/// Các đoạn khung [từ, đến] (gồm hai đầu) mông tì ghế THẬT: giao của đoạn khai `cham_ghe..roi_ghe` với khung có đáy
/// chậu ở mặt ghế ± dung sai. `tg[f]` = FK của khung f (dài ≥ số khung). Xem doc đầu file.
pub fn bo_qua_ghe_tg(k: &BoKhung, ra: &DongTacRa, tg: &[Vec<M4>]) -> Vec<(usize, usize)> {
    let tim = |ten: &str| ra.moc.iter().find(|m| m.0 == ten).map(|m| (m.1 * ra.cd.fps as f64).round() as usize);
    let (Some(a), Some(b)) = (tim("cham_ghe"), tim("roi_ghe")) else { return Vec::new() };
    let Some(cao) = ra.cd.meta.get("cao_ghe").and_then(|s| s.trim().parse::<f64>().ok()).filter(|c| c.is_finite()) else {
        return Vec::new();
    };
    let b = b.min(ra.cd.so_khung.saturating_sub(1));
    let mut doan: Vec<(usize, usize)> = Vec::new();
    for f in a..=b {
        let o_ghe = day_chau_tu(k, &ra.cd, f, &tg[f]).is_some_and(|p| (p.y - cao).abs() <= DUNG_SAI_GHE_M);
        if !o_ghe {
            continue;
        }
        match doan.last_mut() {
            Some(d) if d.1 + 1 == f => d.1 = f,
            _ => doan.push((f, f)),
        }
    }
    doan
}

/// Như `bo_qua_ghe_tg` nhưng tự tính FK (chỉ các khung trong đoạn khai).
pub fn bo_qua_ghe(k: &BoKhung, ra: &DongTacRa) -> Vec<(usize, usize)> {
    let mut tg: Vec<Vec<M4>> = vec![Vec::new(); ra.cd.so_khung];
    for f in 0..ra.cd.so_khung {
        tg[f] = the_gioi_d(k, &ra.cd, f);
    }
    bo_qua_ghe_tg(k, ra, &tg)
}
