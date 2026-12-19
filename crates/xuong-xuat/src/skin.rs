//! Skin glTF (Python: `_glb_xuong.them_skin`): joints = mọi xương theo thứ tự bộ khung + inverseBindMatrices.

use crate::kieu::LoiXuat;
use glam::{DMat4, DVec4};
use serde_json::json;
use xuong_kieu::kieu::{BoKhung, Mat4};

/// Ép hàng cuối (theo quy ước toán: hàng 3) của ma trận cột-chính glam thành đúng (0, 0, 0, 1).
fn ep_hang_cuoi(mut m: Mat4) -> Mat4 {
    m.x_axis.w = 0.0;
    m.y_axis.w = 0.0;
    m.z_axis.w = 0.0;
    m.w_axis.w = 1.0;
    m
}

/// Nghịch đảo tính bằng f64 rồi ép về f32 (tránh sai số tích luỹ của nghịch đảo f32).
fn nghich_f64(m: &Mat4) -> Mat4 {
    let d: DMat4 = m.as_dmat4();
    let mut n = d.inverse();
    n.x_axis.w = 0.0;
    n.y_axis.w = 0.0;
    n.z_axis.w = 0.0;
    n.w_axis = DVec4::new(n.w_axis.x, n.w_axis.y, n.w_axis.z, 1.0);
    n.as_mat4()
}

/// XUAT-2.3 — ma trận gắn ngược từng xương = `BoKhung::nghich_gan_cua(i)` (khi `nghich_gan` = None thì tự tính
/// `nghi⁻¹` bằng f64), ép hàng cuối đúng (0, 0, 0, 1). Pass: IBM lệch golden ≤ 1e-6; hàng cuối đúng (0,0,0,1).
pub fn ma_tran_gan_nguoc(khung: &BoKhung) -> Vec<Mat4> {
    match &khung.nghich_gan {
        Some(v) => v.iter().map(|m| ep_hang_cuoi(*m)).collect(),
        None => khung.xuong.iter().map(|x| nghich_f64(&x.nghi)).collect(),
    }
}

/// XUAT-2.3 — JSON `skin`: {"name": "khung", "joints": 0..B, "skeleton", "inverseBindMatrices": acc_ibm}.
/// Chỉ số nút = chỉ số xương nên `joints` = 0..B−1. Khung rỗng → `DauVaoSai` (glTF đòi joints ≥ 1 phần tử).
/// Pass: trùng `skins[0]` của golden.
pub fn json(so_xuong: usize, skeleton: u32, acc_ibm: u32) -> Result<serde_json::Value, LoiXuat> {
    if so_xuong == 0 {
        return Err(LoiXuat::DauVaoSai("skin cần ít nhất một xương".into()));
    }
    let joints: Vec<usize> = (0..so_xuong).collect();
    Ok(json!({
        "name": "khung",
        "joints": joints,
        "skeleton": skeleton,
        "inverseBindMatrices": acc_ibm,
    }))
}
