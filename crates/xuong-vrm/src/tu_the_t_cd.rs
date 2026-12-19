//! XUAT-3.7 (phần chuyển động) — đổi `ChuyenDong` sang độ lệch so với nghỉ MỚI, giữ nguyên tư thế thế giới.
//!
//! Thuật toán: tư thế thế giới mỗi khung không đổi ⇒ TRS cục bộ TUYỆT ĐỐI của mọi xương cũng không đổi. Chỉ
//! xương có nghỉ cục bộ đổi (gốc nhóm dời: `doi[b] != doi[cha]`) mới cần tính lại:
//! `q' = r_mới⁻¹ ∘ (r_cũ ∘ q)`, `t' = t_cũ + t − t_mới`. Xương khác giữ nguyên từng bit. O(F × số xương đổi).

use super::luoi::Doi;
use glam::{DQuat, Quat};
use xuong_kieu::dong_hoc::nghi_cuc_bo;
use xuong_kieu::kieu::{BoKhung, ChuyenDong};

/// Xương `b` có nghỉ cục bộ đổi không (phép dời khác cha; gốc: có dời).
pub(super) fn la_goc_nhom(doi: &Doi, k: &BoKhung, b: usize) -> bool {
    match k.xuong[b].cha {
        Some(c) => doi[b] != doi[c],
        None => doi[b].is_some(),
    }
}

/// Chuyển động mới trên khung mới `moi` (cùng cấu trúc với `cu`; `doi` từ `tu_the_t`).
pub(super) fn doi_nghi(cd: &ChuyenDong, cu: &BoKhung, moi: &BoKhung, doi: &Doi) -> ChuyenDong {
    let doi_b: Vec<usize> = (0..cu.so_xuong()).filter(|&b| la_goc_nhom(doi, cu, b)).collect();
    let mut ra = cd.clone();
    if doi_b.is_empty() {
        return ra;
    }
    let (nghi_cu, nghi_moi) = (nghi_cuc_bo(cu), nghi_cuc_bo(moi));
    for &b in &doi_b {
        let r_moi_nghich = DQuat::from_xyzw(
            f64::from(nghi_moi[b].r.x), f64::from(nghi_moi[b].r.y), f64::from(nghi_moi[b].r.z), f64::from(nghi_moi[b].r.w),
        )
        .normalize()
        .inverse();
        let r_cu = nghi_cu[b].r;
        let r_cu = DQuat::from_xyzw(f64::from(r_cu.x), f64::from(r_cu.y), f64::from(r_cu.z), f64::from(r_cu.w)).normalize();
        let dt = nghi_cu[b].t.as_dvec3() - nghi_moi[b].t.as_dvec3();
        let mut truoc: Option<Quat> = None;
        for f in 0..cd.so_khung {
            let o = cd.o(f, b);
            let q = cd.xoay[o];
            let qd = DQuat::from_xyzw(f64::from(q.x), f64::from(q.y), f64::from(q.z), f64::from(q.w));
            let m = (r_moi_nghich * (r_cu * qd).normalize()).normalize();
            let mut qm = Quat::from_xyzw(m.x as f32, m.y as f32, m.z as f32, m.w as f32);
            // Giữ cùng bán cầu với khung trước (khung đầu: với xoay cũ) để kênh hoạt ảnh không nhảy dấu.
            if qm.dot(truoc.unwrap_or(q)) < 0.0 {
                qm = -qm;
            }
            truoc = Some(qm);
            ra.xoay[o] = qm;
            ra.tinh_tien[o] = (dt + cd.tinh_tien[o].as_dvec3()).as_vec3();
        }
    }
    ra
}
