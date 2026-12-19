//! NGUON-4.6 — tư thế nguồn (trục-góc THẾ GIỚI quanh khớp đầu) → `ChuyenDong` 1 khung (hệ glTF).
//!
//! Đáp án Python: `bo_xuong/tu_ncm.py::tu_the_sang_chuyen_dong`. Công thức (làm thẳng ở hệ glTF: v' = C·v):
//! - xoay[0, b] = q_tu_truc_goc(Rnᵀ·v') với Rn = phần xoay của nghi[b] (glTF) — bằng hệ Python vì Rn' = C·Rn.
//! - Xương có tam_xoay (đầu ≠ tâm nguồn o): doi = (R(v') − I)·(đầu − o'); tinh_tien[0, b] = doi nếu gốc,
//!   ngược lại Rn_chaᵀ·doi.
//! - Tên xương lạ → `LoiNguon::TenLa { loai: "xương" }`. meta["nguon"] = "\"tu_the newcharmorph\"" (JSON).
//!
//! Tính f64 (từ nghi f32 của khung), ép f32 ở đầu ra. ChuyenDong: ten "tu_the", fps 30, 1 khung, lap = true.
//!
//! Kiểm: 5 tư thế (≤ 40°, có xương gốc lệch tâm): xoay ≤ 1e-4 rad, tinh_tien ≤ 2e-5 m; `xuong_kieu::lbs` của
//! kết quả so `dat_tu_the` Python (đã đổi trục) ≤ 2e-5 m tại 4000 đỉnh mẫu (golden `nguon/tu_the_doi`).

use crate::doi_truc;
use crate::kieu::{KetQuaDung, LoiNguon};
use glam::{DMat3, DQuat, DVec3};
use std::collections::BTreeMap;
use xuong_kieu::kieu::ChuyenDong;

/// `tu_the_py`: tên xương → trục-góc (rad) hệ THẾ GIỚI Python (đổi trục bên trong).
pub fn sang_chuyen_dong(kq: &KetQuaDung, tu_the_py: &BTreeMap<String, [f64; 3]>) -> Result<ChuyenDong, LoiNguon> {
    let k = &kq.nv.khung;
    let mut cd = ChuyenDong::nghi(k, 1, 30.0, "tu_the");
    let xoay_cua = |b: usize| k.xuong.get(b).map(|x| DMat3::from_mat4(x.nghi.as_dmat4()));
    for (ten, g) in tu_the_py {
        let la = || LoiNguon::TenLa { loai: "xương", ten: ten.clone() };
        let b = k.vi_tri(ten).ok_or_else(la)?;
        let (Some(x), Some(rn)) = (k.xuong.get(b), xoay_cua(b)) else { return Err(la()) };
        let v = doi_truc::huong_d(DVec3::from_array(*g));
        let o = cd.o(0, b);
        if let Some(q) = cd.xoay.get_mut(o) {
            *q = DQuat::from_scaled_axis(rn.transpose() * v).as_quat();
        }
        let Some(Some(tam)) = kq.tam_xoay.get(b) else { continue };
        let r = DMat3::from_quat(DQuat::from_scaled_axis(v));
        let doi = (r - DMat3::IDENTITY) * (x.nghi.w_axis.truncate().as_dvec3() - tam.as_dvec3());
        let t = match x.cha.and_then(xoay_cua) {
            None => doi,
            Some(rc) => rc.transpose() * doi,
        };
        if let Some(o) = cd.tinh_tien.get_mut(o) {
            *o = t.as_vec3();
        }
    }
    cd.meta.insert("nguon".into(), "\"tu_the newcharmorph\"".into());
    Ok(cd)
}

#[cfg(test)]
#[path = "tu_the_doi_thu.rs"]
mod thu;

#[cfg(test)]
#[path = "tu_the_doi_vang.rs"]
mod vang;
