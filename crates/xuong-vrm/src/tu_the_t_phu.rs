//! XUAT-3.8 (vòng 5) — xương PHỤ ở tư thế nghỉ chữ T theo LUẬT DẪN ĐỘNG thật của miền DA (`xuong_phu`).
//!
//! Lỗi cũ: `tinh_doi` xoay CỨNG cả cây con upperArm / lowerArm nên xương phụ (khớp cầu vai `*_khop*`, xoắn
//! `*_xoan*`, sửa khuỷu `*_sua*`) quay trọn góc A→T của tổ tiên, trong khi lúc tạo dáng app chỉ cho chúng MỘT PHẦN
//! (múi vòng k: xoay `D^(k/(n+1))` + dời theo bảng K; xoắn: vặn `θ·h`) → lưới nghỉ T gãy bậc thang ở vai/khuỷu.
//!
//! Sửa: xương chính đặt T (phép dời cứng như cũ) → `xuong_phu::chuoi::tinh_ghi` (đúng hàm app gọi mỗi khung, đọc
//! luật đã áp từ `ghi_chu["xuong_phu"]`) cho TRS cục bộ của xương phụ → thế giới = thế giới T của cha · cục bộ →
//! `D_j = W_j · nghi_j⁻¹`. Phần sau (IBM cũ, đổi chuyển động giữ thế giới từng khung) KHÔNG đổi, nên tiêu chí
//! XUAT-3.7 giữ nguyên; chỉ lưới hiển thị ở nghỉ đổi thành đúng lưới app dựng ở tư thế T.
//! Không có ghi (nhân vật không qua `xuong_phu`) → không biết luật, giữ dời cứng như cũ. O(xương), không theo đỉnh.

use super::luoi::Doi;
use glam::{DMat3, DMat4, DQuat};
use xuong_kieu::kieu::{BoKhung, NhanVat, Trs, TuThe};
use xuong_phu::chuoi::{mac_dinh, tinh_ghi};
use xuong_phu::kieu::GhiPhu;

/// Xương phụ mà phép dời mới khác phép dời của cha dưới ngưỡng này (đơn vị ma trận: rad / mét) coi như đứng yên
/// theo cha — giữ ĐÚNG TỪNG BIT phép dời của cha (chân, xương phụ không bị kéo). Nhiễu f32 của `tinh_ghi` ~1e-7.
const NGUONG_YEN: f64 = 1e-6;

/// TRS cục bộ (f32) từ ma trận cục bộ f64 cứng.
fn trs(l: DMat4) -> Trs {
    let r = DQuat::from_mat3(&DMat3::from_mat4(l)).normalize();
    Trs { t: l.w_axis.truncate().as_vec3(), r: r.as_quat(), s: glam::Vec3::ONE }
}

fn nghi(k: &BoKhung, b: usize) -> DMat4 {
    k.xuong[b].nghi.as_dmat4()
}

/// Chênh lớn nhất từng phần tử giữa hai phép dời (None = đơn vị).
fn chenh(a: Option<DMat4>, b: Option<DMat4>) -> f64 {
    let (a, b) = (a.unwrap_or(DMat4::IDENTITY), b.unwrap_or(DMat4::IDENTITY));
    (a - b).to_cols_array().iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// Đặt lại phép dời của các xương phụ đã ghi trong `nv.ghi_chu` theo luật dẫn động (xem đầu module).
/// Trả số xương phụ được đặt khác cha. Ghi hỏng / thiếu xương → Err (thông báo của `xuong_phu`).
pub(super) fn dat_xuong_phu(nv: &NhanVat, doi: &mut Doi) -> Result<usize, String> {
    let k = &nv.khung;
    let n = k.so_xuong();
    let ghi = GhiPhu::doc_tu(nv).map_err(|e| e.to_string())?;
    let mut la_phu = vec![false; n];
    for j in ghi.iter().flat_map(|g| g.ten.iter()).filter_map(|t| k.vi_tri(t)) {
        la_phu[j] = true;
    }
    if !la_phu.contains(&true) {
        return Ok(0);
    }
    // Tư thế T của xương chính (cục bộ tuyệt đối, f64 → f32); xương phụ được `tinh_ghi` ghi đè.
    let w_t: Vec<DMat4> = (0..n).map(|b| doi[b].unwrap_or(DMat4::IDENTITY) * nghi(k, b)).collect();
    let cuc_bo = (0..n)
        .map(|b| trs(k.xuong[b].cha.map_or(w_t[b], |c| w_t[c].inverse() * w_t[b])))
        .collect();
    let mut tt = TuThe { cuc_bo, hinh: Vec::new() };
    tinh_ghi(k, &ghi, &mac_dinh(), &mut tt).map_err(|e| e.to_string())?;
    // Thế giới mới theo thứ tự cha trước con: xương phụ = cha · cục bộ luật; con của xương đã đổi = cha · nghỉ cục bộ.
    let mut w = w_t;
    let mut da_doi = vec![false; n];
    let mut so = 0;
    for b in 0..n {
        let Some(c) = k.xuong[b].cha else { continue };
        let l = if la_phu[b] {
            DMat4::from_rotation_translation(tt.cuc_bo[b].r.as_dquat().normalize(), tt.cuc_bo[b].t.as_dvec3())
        } else if da_doi[c] {
            nghi(k, c).inverse() * nghi(k, b)
        } else {
            continue;
        };
        let d = w[c] * l * nghi(k, b).inverse();
        if chenh(Some(d), doi[c]) < NGUONG_YEN {
            doi[b] = doi[c];
            w[b] = doi[c].unwrap_or(DMat4::IDENTITY) * nghi(k, b);
        } else {
            (doi[b], w[b], da_doi[b]) = (Some(d), w[c] * l, true);
            so += usize::from(la_phu[b]);
        }
    }
    Ok(so)
}
