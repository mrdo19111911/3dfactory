//! NGUON-7.1 — dữ liệu mặt → `DuLieuMat` (đã đổi trục sang glTF). Đặc tả đầy đủ: `xuong/vang/nguon/KHOA_MAT.md`.
//!
//! Đáp án Python: `xuong/vang_py/sinh_nguon_mat.py` (+ `bo_xuong/_arkit_nguon.py`). Nguồn (CHỈ ĐỌC):
//! (a) L3: `CM/morphs/L3.npz` gói CharMorph (names u1 nối NUL, cnt, idx u2, delta f4) → 33 `Hinh`, delta (dx, dz, −dy).
//! (b) 93 nhóm: `CM/weights/rigify.npz` (names = MỘT chuỗi `|S` vô hướng, tách '\0'; cnt u2; idx; weights f4) —
//!     giữ nhóm có tiền tố DEF-/MCH-/ORG- và gốc tên ∈ GOC_MAT (`la_nhom_mat`), thứ tự tệp, giữ ô 0.
//! (c) khớp: `nv.xuong` (antonia_e) — khớp `joint_<x>_head|_tail` với gốc tên của x (bỏ tiền tố) ∈ GOC_MAT ∪
//!     GOC_KHOP_THEM → `KhopDinh { chi_so, trong_so: f32, lech: đổi trục(k_lech) }` (128 khớp).
//! (d) vật liệu: SUY RA (chưa có material_index thật): thành phần liên thông; răng/lưỡi theo trọng số ≥ 0,5;
//!     tam giác theo đa số đỉnh; sắp ỔN ĐỊNH theo mảnh → `thu_tu_tam`, `nhom_luoi` (8 nhóm), `vat_lieu_suy = true`.
//! (e) 48 mốc: `tep_moc` → đỉnh Antonia = dinh_goc[moc_chi_so]; + 8 mốc ước lượng ở meta.moc_uoc_luong.
//!
//! cnt âm trong gói CharMorph → `LoiNguon::KhongHoTro`. Kiểm thứ tự đỉnh: N = nv.n_dinh (36 030).
//! Ngưỡng: hình/khớp/mốc ≤ 1e-6; chỉ số, tên, con_tro, nhóm lưới bằng tuyệt đối; mỗi tam giác thuộc đúng 1 nhóm.
//! Thân chia file: `doc_mat_goi.rs` (gói CharMorph, L3, nhóm), `doc_mat_vl.rs` (vật liệu suy),
//! `doc_mat_moc.rs` (khớp, mốc); test lỗi `doc_mat_thu.rs`, test golden `doc_mat_vang.rs`.

use crate::kieu::{DuLieuMat, LoiNguon, NcmNhanVat, NguonMat};
use std::path::Path;

#[path = "doc_mat_goi.rs"]
mod goi;
#[path = "doc_mat_moc.rs"]
mod moc;
#[path = "doc_mat_vl.rs"]
mod vl;

/// Tên gốc nhóm rigify thuộc đầu (như `GOC_MAT` Python).
pub const GOC_MAT: [&str; 14] = [
    "brow", "cheek", "chin", "ear", "forehead", "jaw", "lid", "lip", "nose", "pupil", "temple", "tongue", "eye", "teeth",
];
/// Gốc tên xương thêm khi lọc KHỚP mặt.
pub const GOC_KHOP_THEM: [&str; 2] = ["face", "lip-handle"];
/// Tiền tố nhóm/xương rigify.
pub const TIEN_TO: [&str; 3] = ["DEF-", "MCH-", "ORG-"];
/// Ngưỡng tổng trọng số răng/lưỡi khi suy vật liệu.
pub const NGUONG_RANG_LUOI: f64 = 0.5;

/// Số lượng đặc tả (`mat_gui_nguon.md`): khác thì ghi cảnh báo, không báo lỗi.
const MONG: [(&str, usize); 3] = [("hình L3", 33), ("nhóm trọng số đầu", 93), ("mốc mặt", 48)];

impl NguonMat {
    /// Đường dẫn mặc định dưới gốc dự án (`SP4_GOC`).
    pub fn mac_dinh(goc_du_an: &Path) -> Self {
        let noi = |ds: &[&str]| ds.iter().fold(goc_du_an.to_path_buf(), |p, c| p.join(c));
        NguonMat {
            thu_muc_cm: noi(&["nhan_vat_A", "charmorph", "tai", "CharMorph", "data", "characters", "Antonia"]),
            tep_moc: noi(&["thu_vien_net", "ra", "truot1", "mau.npz"]),
        }
    }
}

/// Gốc tên: bỏ tiền tố DEF-/MCH-/ORG- (nếu có) rồi lấy phần trước dấu chấm đầu ("DEF-lid.T.L.001" → "lid").
pub fn goc_ten(ten: &str) -> &str {
    let than = TIEN_TO.iter().find_map(|t| ten.strip_prefix(t)).unwrap_or(ten);
    than.split('.').next().unwrap_or("")
}

/// Nhóm trọng số thuộc mặt/đầu: CÓ tiền tố và gốc ∈ GOC_MAT.
pub fn la_nhom_mat(ten: &str) -> bool {
    TIEN_TO.iter().any(|t| ten.starts_with(t)) && GOC_MAT.contains(&goc_ten(ten))
}

/// Đọc dữ liệu mặt cho `nv` (khớp lấy từ `nv.xuong`).
pub fn nap(nguon: &NguonMat, nv: &NcmNhanVat) -> Result<DuLieuMat, LoiNguon> {
    let n = nv.n_dinh();
    let cm = &nguon.thu_muc_cm;
    let l3 = goi::doc_l3(&cm.join("morphs").join("L3.npz"), n)?;
    let w = goi::doc_goi(&cm.join("weights").join("rigify.npz"), "weights", 1, n)?;
    let nhom = goi::nhom_mat(&w);
    nhom.kiem(n)?;
    let khop = moc::khop_mat(nv)?;
    khop.kiem(n)?;
    let (moc_48, moc_uoc) = moc::doc_moc(&nguon.tep_moc, n)?;
    let ten_vat_lieu = goi::ten_vat_lieu(&cm.join("config.yaml"))?;
    let (thu_tu_tam, nhom_luoi) = vl::suy(nv, &w)?;
    let mut canh_bao = vec!["vật liệu SUY RA (thành phần liên thông + trọng số răng/lưỡi), chưa phải \
                             material_index của char.blend; chưa tách lợi/túi miệng, giác mạc/lòng trắng/đồng tử"
        .to_string()];
    for ((ten, can), co) in MONG.iter().zip([l3.len(), nhom.so_nhom(), moc_48.len()]) {
        if *can != co {
            canh_bao.push(format!("{ten}: có {co}, đặc tả {can}"));
        }
    }
    Ok(DuLieuMat {
        l3,
        nhom,
        khop,
        thu_tu_tam,
        nhom_luoi,
        ten_vat_lieu,
        vat_lieu_suy: true,
        moc: moc_48,
        moc_uoc,
        canh_bao,
    })
}

#[cfg(test)]
#[path = "doc_mat_thu.rs"]
mod thu;
#[cfg(test)]
#[path = "doc_mat_vang.rs"]
mod vang;
