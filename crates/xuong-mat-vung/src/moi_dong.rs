//! MouthClose (MAT-5.6): hình sửa phối hợp kích hoạt bởi jawOpen × mouthClose; một mình (jawOpen = 0) không dời gì.
//! Cách làm (luật chung, không theo chỉ số đỉnh): xấp xỉ trường jawOpen ở môi dưới bằng phép affine J (bình phương
//! nhỏ nhất); vùng môi (trọng số w = 1 trong `LAN_EP · dong_lan` quanh mép, về 0 ở `dong_lan`) được đưa về dáng
//! nghỉ + `dong_tren · J` — CẢ HAI môi cùng một trường trơn nên vị trí tương đối như lưới nghỉ (không thêm xuyên);
//! rồi khép nốt khe sẵn có ở lưới nghỉ (`go_cai_khep`), đối xứng hoá.
//!
//! Trường jawOpen: vùng hàm thật MAT-5.7 (`truong_ham_that`), để combo jawOpen + mouthClose qua `tron` khép đúng.
//! `truong_ham` (công thức lái ngay MAT-1.2: quay 22° quanh tâm thái dương) là trường TẠM cũ, giữ lại để so.

use crate::kieu::{LoiMat, NutArkit, VaoVung, Vec3};
use crate::moi_guong::doi_xung_truong;
use crate::moi_khep::LAN_EP;
use crate::moi_kieu::{em, HinhMoi};
use crate::moi_truong::kiem_hinh;
use glam::{DMat4, DVec3, DVec4};
use xuong_mat::ap::ap;
use xuong_mat::cong_thuc::cong_thuc;
use xuong_mat::kieu::Quat;

/// Góc há dự phòng (rad) khi không có công thức lái ngay.
const GOC_HA_DU_PHONG: f32 = 22.0 * std::f32::consts::PI / 180.0;

/// Delta jawOpen = 1 của vùng hàm THẬT (MAT-5.7, `ham::truong_ham`: LBS quanh bản lề lồi cầu, đúng như `tron`)
/// trên `dinh` (lưới nghỉ của `vao.luoi`). None nếu vùng hàm không dựng được.
pub fn truong_ham_that(vao: &VaoVung, dinh: &[Vec3]) -> Option<Vec<Vec3>> {
    let mut w = [0.0f32; 52];
    w[NutArkit::JawOpen.chi_so()] = 1.0;
    crate::ham::truong_ham(vao, dinh, &w).ok()
}

/// Delta jawOpen = 1 trên `vao.nen_goc` (TẠM MAT-1.2, xem đầu file; vùng môi nay dùng `truong_ham_that`, giữ để so).
/// None nếu không dựng được (thiếu cả khớp hàm).
pub fn truong_ham(vao: &VaoVung) -> Option<Vec<Vec3>> {
    let nen = vao.nen_goc;
    if let Some(lenh) = cong_thuc(NutArkit::JawOpen, 1.0, vao.l3, vao.khop) {
        let mut out = Vec::new();
        if ap(nen, &lenh, vao.l3, vao.nhom, vao.khop, &mut out).is_ok() {
            return Some(out.iter().zip(nen).map(|(a, b)| *a - *b).collect());
        }
    }
    let tam = ["joint_jaw_head", "joint_ham_head"].iter().find_map(|t| vao.khop.tim(t))?.vi_tri(nen);
    let (dinh, ts) = vao.nhom.nhom("DEF-jaw")?;
    let mut d = vec![Vec3::ZERO; nen.len()];
    for (&i, &w) in dinh.iter().zip(ts) {
        if let Some(p) = nen.get(i as usize) {
            d[i as usize] = (tam + Quat::from_rotation_x(GOC_HA_DU_PHONG) * (*p - tam) - *p) * w.clamp(0.0, 1.0);
        }
    }
    Some(d)
}

/// Affine J(x) = A·(x − gốc) + b khớp bình phương nhỏ nhất `ham` trên các đỉnh `chon`. None khi suy biến.
fn khop_affine(dinh: &[Vec3], ham: &[Vec3], chon: &[usize], goc: Vec3) -> Option<impl Fn(Vec3) -> Vec3> {
    let (mut m, mut r) = (DMat4::ZERO, [DVec4::ZERO; 3]);
    for &i in chon {
        let x = (dinh[i] - goc).as_dvec3().extend(1.0);
        m += DMat4::from_cols(x * x.x, x * x.y, x * x.z, x * x.w);
        let y = ham[i].as_dvec3();
        (0..3).for_each(|k| r[k] += x * y[k]);
    }
    if chon.len() < 4 || m.determinant().abs() < 1e-30 {
        return None;
    }
    let nghich = m.inverse();
    let hang = r.map(|v| nghich * v);
    Some(move |p: Vec3| {
        let x = (p - goc).as_dvec3().extend(1.0);
        DVec3::new(hang[0].dot(x), hang[1].dot(x), hang[2].dot(x)).as_vec3()
    })
}

/// Delta hình sửa jawOpen × mouthClose trên lưới nghỉ `dinh` với trường jawOpen `ham`.
pub fn sua_dong(h: &HinhMoi, dinh: &[Vec3], ham: &[Vec3]) -> Result<Vec<Vec3>, LoiMat> {
    kiem_hinh(h, dinh)?;
    if ham.len() != dinh.len() {
        return Err(LoiMat::KichThuoc { vat: "trường jawOpen".into(), can: dinh.len(), co: ham.len() });
    }
    if h.mep.dinh.is_empty() {
        return Err(LoiMat::ThieuDuLieu("mép khép môi (môi nghỉ không chạm nhau)".into()));
    }
    let (kc, ts) = (&h.kc_mep, &h.ts);
    let duoi: Vec<usize> = (0..dinh.len()).filter(|&i| !h.tren[i] && kc[i] < ts.dong_lan * LAN_EP && ham[i] != Vec3::ZERO).collect();
    let j = khop_affine(dinh, ham, &duoi, h.tam).ok_or_else(|| LoiMat::ThieuDuLieu("trường jawOpen ở môi dưới".into()))?;
    let loi = ts.dong_lan * LAN_EP;
    let w = |i: usize| h.vung[i] * em((ts.dong_lan - kc[i]) / (ts.dong_lan - loi).max(1e-6));
    // Khép khe sẵn có (trường theo vị trí, như Press), rồi đưa cả vùng (w = 1) qua cùng phép affine nghỉ → nghỉ + ty·J.
    let c = &h.khep;
    let mut d: Vec<Vec3> = (0..dinh.len())
        .map(|i| if kc[i].is_finite() { c[i] + (j(dinh[i] + c[i]) * ts.dong_tren - ham[i]) * w(i) } else { c[i] })
        .collect();
    doi_xung_truong(&mut d, &h.guong);
    Ok(d)
}
