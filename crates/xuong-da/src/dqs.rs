//! Gắn da trộn quaternion kép (DQS — Kavan, Collins, Žára, O'Sullivan 2008, "Geometric Skinning with
//! Approximate Dual Quaternion Blending", ACM TOG 27(4)).
//!
//! Mỗi ma trận da M_j (f32) đổi sang f64 rồi tách M_j = T(t_j) · R_j · S_j với R_j là phép xoay (glam
//! `to_scale_rotation_translation`) và S_j = R_jᵀ · M3_j (phần còn lại 3×3, ĐÚNG với mọi ma trận, kể cả
//! tỉ lệ không đều/cắt). Quaternion kép: q̂_j = q_j + ε·½·(t_j, 0)·q_j.
//! Với đỉnh v, trọng số w_j: chọn xương trội p (w lớn nhất, hoà → xương đứng trước), dấu s_j = sign(q_j·q_p)
//! (≥ 0 → +1) để mọi q_j cùng nửa cầu với q_p (xử lý q ≡ −q);
//! b̂ = Σ s_j w_j q̂_j, ĉ = b̂ / ‖b₀‖; v_s = (Σ w_j S_j)·v (trộn tỉ lệ tuyến tính TRƯỚC, Kavan 2008 §4.2);
//! v' = v_s + 2·c₀ᵥ × (c₀ᵥ × v_s + c₀w·v_s) + 2·(c₀w·cₑᵥ − cₑw·c₀ᵥ + c₀ᵥ × cₑᵥ).
//! Hành vi tỉ lệ ≠ 1: 1 xương/đỉnh trùng LBS; vùng trộn thì tỉ lệ trộn tuyến tính, xoay+dời trộn DQS.
//! Ma trận suy biến (tỉ lệ 0, NaN) → xoay = đơn vị, không panic. Phản chiếu (det < 0): glam đẩy dấu vào S.

use std::cell::RefCell;
use xuong_kieu::kieu::{DMat3, DQuat, DVec3, Da, GanDa, Mat4, NhanVat, Vec3};

thread_local! {
    /// Bộ đệm `QuatKep` dùng lại giữa các lần gọi `dqs_csr` (mỗi luồng một bộ): không cấp phát sau lần đầu.
    static DEM_QK: RefCell<Vec<QuatKep>> = const { RefCell::new(Vec::new()) };
}

/// Gắn da DQS. Giữ bản sao da CSR sau `chuan_bi`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GanDqs {
    pub da: Da,
}

impl GanDa for GanDqs {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        self.da = nv.da.clone().unwrap_or_default();
    }

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        dqs_csr(&self.da, ma_tran_da, dinh_nghi, ra);
    }
}

/// Quaternion kép của một xương (f64) kèm phần tỉ lệ/cắt S = Rᵀ·M3 (đơn vị nếu ma trận cứng).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuatKep {
    /// Phần thực q (xoay, đơn vị).
    pub thuc: DQuat,
    /// Phần đối ½·(t, 0)·q (dời).
    pub doi: DQuat,
    /// S = Rᵀ·M3: phần tỉ lệ còn lại sau khi rút phép xoay.
    pub gian: DMat3,
}

impl QuatKep {
    /// Cùng phép biến đổi với dấu ngược (−q̂ ≡ q̂): dùng để thử bất biến q/−q.
    pub fn doi_dau(&self) -> QuatKep {
        QuatKep { thuc: -self.thuc, doi: -self.doi, gian: self.gian }
    }
}

/// Tách ma trận da thành quaternion kép + phần tỉ lệ. Không panic với ma trận suy biến.
pub fn quat_kep_tu(m: &Mat4) -> QuatKep {
    let m = m.as_dmat4();
    let (_, mut q, t) = m.to_scale_rotation_translation();
    if !q.is_finite() || q.length_squared() < 1e-12 {
        q = DQuat::IDENTITY;
    }
    let q = q.normalize();
    let m3 = DMat3::from_mat4(m);
    let gian = DMat3::from_quat(q).transpose() * m3;
    let t = if t.is_finite() { t } else { DVec3::ZERO };
    let doi = DQuat::from_xyzw(t.x, t.y, t.z, 0.0) * q * 0.5;
    QuatKep { thuc: q, doi, gian }
}

/// DQS theo da CSR; đỉnh hàng rỗng (hoặc mọi xương ngoài `ma_tran_da`) giữ nguyên. Cần `ra.len() == dinh.len()`.
/// Hàng có tổng quaternion suy biến (‖b₀‖ ≤ 1e-12, vd trọng số 0 hoặc ±w triệt tiêu) cũng giữ nguyên.
/// Ma trận NaN: đỉnh dùng xương đó ra NaN (không rơi về LBS). Dùng bộ đệm theo luồng, không cấp phát mỗi lần gọi.
pub fn dqs_csr(da: &Da, ma_tran_da: &[Mat4], dinh: &[Vec3], ra: &mut [Vec3]) {
    DEM_QK.with(|o| {
        let mut qk = o.borrow_mut();
        qk.clear();
        qk.extend(ma_tran_da.iter().map(quat_kep_tu));
        dqs_qk(da, &qk, dinh, ra);
    });
}

/// DQS từ quaternion kép đã tách sẵn (mỗi xương một `QuatKep`).
pub fn dqs_qk(da: &Da, qk: &[QuatKep], dinh: &[Vec3], ra: &mut [Vec3]) {
    let n_da = da.so_dinh();
    for (i, r) in ra.iter_mut().enumerate() {
        *r = dinh[i];
        if i < n_da {
            let (xs, ws) = da.hang(i);
            if let Some(p) = dqs_dinh(xs, ws, qk, dinh[i].as_dvec3()) {
                *r = p.as_vec3();
            }
        }
    }
}

/// DQS cho một đỉnh; None nếu không xương nào hợp lệ hoặc tổng quaternion suy biến.
fn dqs_dinh(xs: &[u32], ws: &[f32], qk: &[QuatKep], v: DVec3) -> Option<DVec3> {
    // Xương trội: w lớn nhất (hoà → đứng trước), chỉ xét xương có trong qk.
    let mut troi: Option<(usize, f32)> = None;
    for (&b, &w) in xs.iter().zip(ws) {
        if (b as usize) < qk.len() && troi.is_none_or(|(_, wt)| w > wt) {
            troi = Some((b as usize, w));
        }
    }
    let q_troi = qk[troi?.0].thuc;
    let (mut b0, mut be) = (DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0), DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0));
    let mut s = DMat3::ZERO;
    for (&b, &w) in xs.iter().zip(ws) {
        let Some(k) = qk.get(b as usize) else { continue };
        let w = w as f64;
        let dau = if k.thuc.dot(q_troi) >= 0.0 { w } else { -w };
        b0 = b0 + k.thuc * dau;
        be = be + k.doi * dau;
        s += k.gian * w;
    }
    let n = b0.length();
    if !(n > 1e-12) {
        return None;
    }
    let (c0, ce) = (b0 * (1.0 / n), be * (1.0 / n));
    let vs = s * v;
    let (r, rw) = (DVec3::new(c0.x, c0.y, c0.z), c0.w);
    let (e, ew) = (DVec3::new(ce.x, ce.y, ce.z), ce.w);
    let xoay = vs + 2.0 * r.cross(r.cross(vs) + rw * vs);
    let doi = 2.0 * (rw * e - ew * r + r.cross(e));
    Some(xoay + doi)
}
