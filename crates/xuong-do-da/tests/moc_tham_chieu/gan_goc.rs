//! Bộ gắn da "rig gốc" Antonia (CharMorph/Rigify) dựng lại trên 54 xương của app, dữ liệu từ
//! `vang_py/_moc_tham_chieu.py` (`<MOC_THU_MUC>/da/moc_rig_goc.npz`):
//! - 54 ma trận da của cổng + 6 xương trợ GỐC của rig: knee.{L,R} (Copy Rotation shin 0,5 → nửa góc thigh↔shin,
//!   quay quanh đầu knee), DEF-thigh-lateral/medial.{L,R} (đầu gắn `goc`, Stretch To điểm trên thigh, giữ thể tích);
//! - trộn LBS/DQS theo đỉnh: `p = (1 − d)·LBS + d·DQS`, d = 1 − w(preserve_volume_inv) (CharMorph `rigging.py`).
//! `tron = false` → LBS thuần với cùng xương trợ (tách tác dụng của xương trợ với của DQS).

use std::cell::RefCell;
use xuong_kieu::kieu::*;

pub struct Tro {
    pub kieu: i64,
    pub a: usize,
    pub b: usize,
    pub dau: Vec3,
    pub dich: Vec3,
}

pub struct GanGoc {
    pub da: Da,
    pub dqs: Vec<f32>,
    pub tro: Vec<Tro>,
    pub tron: bool,
    tam: RefCell<(Vec<Mat4>, Vec<Vec3>)>,
}

impl GanGoc {
    pub fn moi(da: Da, dqs: Vec<f32>, tro: Vec<Tro>, tron: bool) -> Self {
        GanGoc { da, dqs, tro, tron, tam: RefCell::new((Vec::new(), Vec::new())) }
    }
}

fn xoay(m: &Mat4) -> Quat {
    m.to_scale_rotation_translation().1.normalize()
}

/// Ma trận da của một xương trợ từ ma trận da hai xương mốc.
pub fn ma_tran_tro(t: &Tro, m: &[Mat4]) -> Mat4 {
    let (ma, mb) = (m[t.a], m[t.b]);
    match t.kieu {
        0 => {
            let q = xoay(&ma).slerp(xoay(&mb), 0.5).normalize();
            Mat4::from_translation(ma.transform_point3(t.dau)) * Mat4::from_quat(q) * Mat4::from_translation(-t.dau)
        }
        _ => {
            let (h1, t1) = (ma.transform_point3(t.dau), mb.transform_point3(t.dich));
            let d0 = t.dich - t.dau;
            let ra = xoay(&ma);
            let (d0r, d1) = (ra * d0, t1 - h1);
            let sw = Quat::from_rotation_arc(d0r.normalize(), d1.normalize());
            let s = d1.length() / d0.length();
            let u = d0.normalize();
            let uu = Mat3::from_cols(u * u.x, u * u.y, u * u.z);
            let k = 1.0 / s.sqrt();
            let sm = Mat3::IDENTITY * k + uu * (s - k);
            Mat4::from_translation(h1) * Mat4::from_quat((sw * ra).normalize()) * Mat4::from_mat3(sm) * Mat4::from_translation(-t.dau)
        }
    }
}

impl GanDa for GanGoc {
    fn chuan_bi(&mut self, _nv: &NhanVat) {}

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        let mut tam = self.tam.borrow_mut();
        let (m, dq) = &mut *tam;
        m.clear();
        m.extend_from_slice(ma_tran_da);
        for t in &self.tro {
            m.push(ma_tran_tro(t, ma_tran_da));
        }
        xuong_da::lbs::lbs_csr(&self.da, m, dinh_nghi, ra);
        if !self.tron {
            return;
        }
        dq.clear();
        dq.resize(dinh_nghi.len(), Vec3::ZERO);
        xuong_da::dqs::dqs_csr(&self.da, m, dinh_nghi, dq);
        for ((r, d), &w) in ra.iter_mut().zip(dq.iter()).zip(&self.dqs) {
            *r = *r * (1.0 - w) + *d * w;
        }
    }
}
