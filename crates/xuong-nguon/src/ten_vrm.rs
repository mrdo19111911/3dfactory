//! NGUON-4.1 — ánh xạ tên xương kiểu rigify → `TenVrm` (bảng 55 tên + 15 bắt buộc nằm ở lõi `xuong_kieu::ten_vrm`).
//!
//! Đáp án Python: `bo_xuong/ten_vrm.py` (`anh_xa`, `thieu_bat_buoc`, `thieu_tuy_chon`) và
//! `bo_xuong/tu_ncm.py::_sai_cay_vrm`. Luật:
//! - Thân: các tên có mặt trong CHUOI_THAN theo đúng thứ tự → lần lượt hips, spine, chest, upperChest.
//! - Ứng viên (neck: neck|spine.004; head: head|spine.006; jaw: jaw|jaw_master; leftEye: eye.L; rightEye: eye.R):
//!   tên đầu tiên có mặt VÀ chưa được dùng làm giá trị.
//! - Bên: "<rigify>.L/.R" theo BANG_BEN → "left…/right…" (thumb.01–03 = Metacarpal/Proximal/Distal).
//! - Kết quả xếp theo thứ tự bảng VRM (`TenVrm::chi_so`).
//! - sai_cay: các cặp (hips, spine), (hips, leftUpperLeg), (hips, rightUpperLeg), (spine, head), (spine,
//!   leftUpperArm), (spine, rightUpperArm): xương dưới không có tổ tiên là xương trên → "<dưới> không nằm dưới <trên>".
//!
//! Tên trùng trong `ds_ten`: lấy vị trí xuất hiện ĐẦU TIÊN (Python làm việc theo tên nên không phân biệt).
//!
//! Kiểm: golden `nguon/ten_vrm` (54 xương Antonia + rigify gốc, thiếu chest, thiếu mắt) bằng tuyệt đối.

use xuong_kieu::kieu::TenVrm;

/// Chuỗi tên thân (dưới lên) gán cho hips, spine, chest, upperChest.
pub const CHUOI_THAN: [&str; 5] = ["goc", "spine", "spine.001", "spine.002", "spine.003"];

/// Tên VRM thân theo thứ tự gán (như `TEN_THAN` Python).
const TEN_THAN: [TenVrm; 4] = [TenVrm::Hips, TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest];

/// (tên VRM, các tên nguồn ưu tiên từ trái) — ĐÚNG thứ tự duyệt của `UNG_VIEN` Python (ảnh hưởng luật "chưa dùng").
const UNG_VIEN: [(TenVrm, &[&str]); 5] = [
    (TenVrm::Neck, &["neck", "spine.004"]),
    (TenVrm::Head, &["head", "spine.006"]),
    (TenVrm::Jaw, &["jaw", "jaw_master"]),
    (TenVrm::LeftEye, &["eye.L"]),
    (TenVrm::RightEye, &["eye.R"]),
];

/// Tên rigify (chưa hậu tố bên) theo thứ tự 23 xương mỗi bên của bảng VRM (= `BANG_BEN` Python).
const BANG_BEN: [&str; 23] = [
    "shoulder", "upper_arm", "forearm", "hand", "thigh", "shin", "foot", "toe", "thumb.01", "thumb.02", "thumb.03",
    "f_index.01", "f_index.02", "f_index.03", "f_middle.01", "f_middle.02", "f_middle.03", "f_ring.01", "f_ring.02",
    "f_ring.03", "f_pinky.01", "f_pinky.02", "f_pinky.03",
];

/// Vị trí đầu tiên của khối bên trái trong bảng VRM (sau 9 xương thân/đầu); bên phải ngay sau 23 xương trái.
const DAU_BEN_TRAI: usize = 9;

/// Các cặp (trên, dưới) mà cây VRM đòi (như `can` trong `_sai_cay_vrm`).
const CAP_CAY: [(TenVrm, TenVrm); 6] = [
    (TenVrm::Hips, TenVrm::Spine),
    (TenVrm::Hips, TenVrm::LeftUpperLeg),
    (TenVrm::Hips, TenVrm::RightUpperLeg),
    (TenVrm::Spine, TenVrm::Head),
    (TenVrm::Spine, TenVrm::LeftUpperArm),
    (TenVrm::Spine, TenVrm::RightUpperArm),
];

/// (TenVrm, chỉ số trong `ds_ten`) theo thứ tự bảng VRM; tên VRM không tìm được nguồn thì vắng.
pub fn anh_xa<S: AsRef<str>>(ds_ten: &[S]) -> Vec<(TenVrm, usize)> {
    let vi_tri = |ten: &str| ds_ten.iter().position(|t| t.as_ref() == ten);
    let mut ra: [Option<usize>; 55] = [None; 55];
    let than = CHUOI_THAN.iter().filter_map(|t| vi_tri(t));
    for (tv, i) in TEN_THAN.iter().zip(than) {
        ra[tv.chi_so()] = Some(i);
    }
    for (tv, ung_vien) in UNG_VIEN {
        for nguon in ung_vien {
            if let Some(i) = vi_tri(nguon) {
                if !ra.contains(&Some(i)) {
                    ra[tv.chi_so()] = Some(i);
                    break;
                }
            }
        }
    }
    for (ben, hau_to) in [(0usize, "L"), (1, "R")] {
        for (k, rigify) in BANG_BEN.iter().enumerate() {
            if let Some(i) = vi_tri(&format!("{rigify}.{hau_to}")) {
                ra[DAU_BEN_TRAI + ben * BANG_BEN.len() + k] = Some(i);
            }
        }
    }
    TenVrm::TAT_CA.iter().zip(ra).filter_map(|(&tv, i)| i.map(|i| (tv, i))).collect()
}

/// Xương VRM bắt buộc chưa có trong ánh xạ (rỗng = đủ để xuất VRM).
pub fn thieu_bat_buoc(ax: &[(TenVrm, usize)]) -> Vec<TenVrm> {
    TenVrm::BAT_BUOC.iter().copied().filter(|t| !ax.iter().any(|(a, _)| a == t)).collect()
}

/// Xương VRM không bắt buộc mà nguồn không có.
pub fn thieu_tuy_chon(ax: &[(TenVrm, usize)]) -> Vec<TenVrm> {
    TenVrm::TAT_CA.iter().copied().filter(|t| !t.bat_buoc() && !ax.iter().any(|(a, _)| a == t)).collect()
}

/// Các cặp cha–con VRM mà cây thật không có (`cha` đã sắp, chỉ số theo cùng danh sách với `ax`).
pub fn sai_cay(cha: &[Option<usize>], ax: &[(TenVrm, usize)]) -> Vec<String> {
    let tim = |t: TenVrm| ax.iter().find(|(a, _)| *a == t).map(|&(_, i)| i);
    // Đi ngược từ cha của `duoi` lên gốc; gặp `tren` → là tổ tiên. Giới hạn số bước để cây vòng không treo.
    let la_to_tien = |tren: usize, duoi: usize| {
        let mut i = cha.get(duoi).copied().flatten();
        for _ in 0..=cha.len() {
            match i {
                Some(k) if k == tren => return true,
                Some(k) => i = cha.get(k).copied().flatten(),
                None => return false,
            }
        }
        false
    };
    CAP_CAY
        .iter()
        .filter_map(|&(t, d)| match (tim(t), tim(d)) {
            (Some(it), Some(id)) if !la_to_tien(it, id) => Some(format!("{} không nằm dưới {}", d.ten(), t.ten())),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
#[path = "ten_vrm_vang.rs"]
mod vang;
