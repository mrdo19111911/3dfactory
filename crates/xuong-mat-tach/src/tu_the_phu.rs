//! Áp tư thế lên xương riêng (MAT-3.3; dùng để kiểm và cho miền ghép): mọi ma trận là biến đổi DELTA trong hệ
//! thế giới so với tư thế nghỉ. Xương i: D_i = D_cha · L_i (cha trong danh sách, hoặc head/hàm bên ngoài).
//! Đỉnh: v' = Σ w·D_i·v theo `XuongPhu::da`; hàng rỗng giữ nguyên.

use crate::kieu::{ChaNgoai, LoiMat, Vec3, XuongPhu, KHONG_CHA};
use glam::{Mat4, Quat};

/// Delta quay `goc` (rad) quanh trục `truc` qua điểm `tam`.
pub fn quay_quanh(tam: Vec3, truc: Vec3, goc: f32) -> Mat4 {
    Mat4::from_translation(tam) * Mat4::from_quat(Quat::from_axis_angle(truc.normalize(), goc)) * Mat4::from_translation(-tam)
}

/// Delta thế giới của từng xương. `head`, `ham`: delta của hai xương ngoài; `rieng[i]`: delta riêng của xương i
/// (thiếu → đơn vị). Lỗi khi cha trỏ ra sau chính nó (danh sách phải xếp cha trước con).
pub fn delta_xuong(xp: &XuongPhu, head: Mat4, ham: Mat4, rieng: &[Mat4]) -> Result<Vec<Mat4>, LoiMat> {
    let mut d: Vec<Mat4> = Vec::with_capacity(xp.xuong.len());
    for (i, x) in xp.xuong.iter().enumerate() {
        let cha = if x.cha == KHONG_CHA {
            match xp.cha_ngoai.get(i).copied().flatten() {
                Some(ChaNgoai::Ham) => ham,
                _ => head,
            }
        } else {
            *d.get(x.cha as usize).ok_or_else(|| LoiMat::Khac(format!("xương '{}': cha {} chưa dựng", x.ten, x.cha)))?
        };
        d.push(cha * rieng.get(i).copied().unwrap_or(Mat4::IDENTITY));
    }
    Ok(d)
}

/// Đỉnh sau tư thế (LBS theo da của xương riêng).
pub fn ap_tu_the(xp: &XuongPhu, dinh: &[Vec3], head: Mat4, ham: Mat4, rieng: &[Mat4]) -> Result<Vec<Vec3>, LoiMat> {
    let d = delta_xuong(xp, head, ham, rieng)?;
    if xp.da.con_tro.len() != dinh.len() + 1 {
        return Err(LoiMat::KichThuoc { vat: "da.con_tro (số đỉnh + 1)".into(), can: dinh.len() + 1, co: xp.da.con_tro.len() });
    }
    let mut ra = dinh.to_vec();
    for (i, v) in ra.iter_mut().enumerate() {
        let (a, b) = (xp.da.con_tro[i] as usize, xp.da.con_tro[i + 1] as usize);
        if a == b {
            continue;
        }
        let p = *v;
        *v = (a..b).map(|k| d[xp.da.xuong[k] as usize].transform_point3(p) * xp.da.trong_so[k]).sum();
    }
    Ok(ra)
}
