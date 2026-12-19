//! Áp dụng tâm xoay tối ưu (DA-1.6, Le & Hodgins 2016 §3): với đỉnh v có tâm c,
//!   q = chuẩn hoá(Σ_j s_j·w_j·q_j)   (s_j = ±1 đưa q_j về cùng nửa cầu với xương trội — xử lý q ≡ −q),
//!   v' = R(q)·(v − c) + LBS(c),      LBS(c) = (Σ_j w_j·M_j)·c.
//! Xoay trộn quaternion (không "giấy gói kẹo" khi vặn), tịnh tiến lấy theo LBS tại tâm (không phồng như DQS).
//! q_j = phần xoay của ma trận da (tách như DQS: `quat_kep_tu`, đúng cả khi có tỉ lệ). Ma trận trộn cộng cột f32
//! theo đúng thứ tự `lbs.rs` ⇒ đỉnh 1 xương (c = v) cho kết quả TRÙNG BIT LBS.
//! Rơi về LBS khi: không có tâm (`co_tam` false / ngoài bảng tâm), hoặc tổng quaternion suy biến (‖q‖ ≤ 1e-12).
//! Hàng rỗng / vượt số hàng da / mọi xương ngoài `ma_tran_da` → giữ nguyên (như LBS).

use crate::cor_nhanh::tinh_tam_nhanh;
use crate::cor_tam::SIGMA_MAC_DINH;
use crate::dqs::quat_kep_tu;
use crate::kieu::TamXoay;
use crate::lbs::lbs_khoi;
use crate::song_song::{chia_chay, so_luong_hieu_luc};
use glam::Vec4;
use std::cell::RefCell;
use xuong_kieu::kieu::{Da, GanDa, Mat4, NhanVat, Quat, Vec3};

thread_local! {
    /// Bộ đệm quaternion xoay mỗi xương (mỗi luồng một bộ): không cấp phát sau lần gọi đầu.
    static DEM_Q: RefCell<Vec<Quat>> = const { RefCell::new(Vec::new()) };
}

/// Gắn da CoR. `chuan_bi` chép da và tính tâm xoay (đắt: gọi lại khi lưới nghỉ/da/khung đổi).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GanCor {
    pub da: Da,
    pub tam: TamXoay,
    /// Số luồng khi tính tâm và khi gắn da (0/1 = một luồng; lưới nhỏ tự về một luồng khi gắn).
    pub so_luong: usize,
}

impl GanDa for GanCor {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        self.da = nv.da.clone().unwrap_or_default();
        self.tam = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, self.so_luong);
    }

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        cor_song_song(&self.da, &self.tam, ma_tran_da, dinh_nghi, ra, self.so_luong);
    }
}

/// Quaternion xoay của mỗi ma trận da (f32, đơn vị).
pub fn quat_xoay(ma_tran_da: &[Mat4]) -> Vec<Quat> {
    ma_tran_da.iter().map(|m| quat_kep_tu(m).thuc.as_quat()).collect()
}

/// CoR theo da CSR, một luồng. Cần `ra.len() == dinh.len()`.
pub fn cor_csr(da: &Da, tam: &TamXoay, ma_tran_da: &[Mat4], dinh: &[Vec3], ra: &mut [Vec3]) {
    DEM_Q.with(|o| {
        let mut q = o.borrow_mut();
        q.clear();
        q.extend(ma_tran_da.iter().map(|m| quat_kep_tu(m).thuc.as_quat())); // = quat_xoay, không cấp phát
        cor_khoi(da, tam, ma_tran_da, &q, dinh, 0, ra);
    });
}

/// CoR chia luồng (`so_luong` 0/1 = một luồng; lưới < `DINH_MOI_LUONG`/luồng tự giảm). Trùng bit bản một luồng.
pub fn cor_song_song(da: &Da, tam: &TamXoay, ma_tran_da: &[Mat4], dinh: &[Vec3], ra: &mut [Vec3], so_luong: usize) {
    let k = so_luong_hieu_luc(ra.len(), so_luong);
    if k <= 1 {
        return cor_csr(da, tam, ma_tran_da, dinh, ra);
    }
    let q = quat_xoay(ma_tran_da);
    chia_chay(ra, k, |dau, khoi| cor_khoi(da, tam, ma_tran_da, &q, dinh, dau, khoi));
}

/// CoR cho khối đỉnh `[dau, dau + ra.len())` với quaternion xoay `quat` đã tách sẵn (mỗi xương một).
pub fn cor_khoi(da: &Da, tam: &TamXoay, ma_tran_da: &[Mat4], quat: &[Quat], dinh: &[Vec3], dau: usize, ra: &mut [Vec3]) {
    let n_da = da.so_dinh();
    for k in 0..ra.len() {
        let i = dau + k;
        let co_tam = i < tam.so_dinh() && tam.co_tam.get(i).copied().unwrap_or(false);
        let kq = if co_tam && i < n_da { cor_dinh(da, i, tam.tam[i], ma_tran_da, quat, dinh[i]) } else { None };
        match kq {
            Some(p) => ra[k] = p,
            None => lbs_khoi(da, ma_tran_da, dinh, i, &mut ra[k..k + 1]),
        }
    }
}

/// CoR một đỉnh; None → để LBS lo (hàng rỗng, xương ngoài, quaternion suy biến).
fn cor_dinh(da: &Da, i: usize, c: Vec3, ma: &[Mat4], quat: &[Quat], v: Vec3) -> Option<Vec3> {
    let (a, b) = (da.con_tro[i] as usize, da.con_tro[i + 1] as usize);
    let (xs, ws) = (da.xuong.get(a..b)?, da.trong_so.get(a..b)?);
    // Xương trội: w lớn nhất (hoà → đứng trước), chỉ xét xương có ma trận.
    let mut troi: Option<(usize, f32)> = None;
    for (&x, &w) in xs.iter().zip(ws) {
        if (x as usize) < ma.len() && troi.is_none_or(|(_, wt)| w > wt) {
            troi = Some((x as usize, w));
        }
    }
    let q_troi = quat[troi?.0];
    let (mut c0, mut c1, mut c2, mut c3) = (Vec4::ZERO, Vec4::ZERO, Vec4::ZERO, Vec4::ZERO);
    let mut q = Vec4::ZERO;
    for (&x, &w) in xs.iter().zip(ws) {
        let Some(m) = ma.get(x as usize) else { continue };
        c0 += m.x_axis * w;
        c1 += m.y_axis * w;
        c2 += m.z_axis * w;
        c3 += m.w_axis * w;
        let qj = Vec4::from(quat[x as usize]);
        q += if qj.dot(Vec4::from(q_troi)) >= 0.0 { qj * w } else { qj * -w };
    }
    let n = q.length();
    if !(n > 1e-12) {
        return None;
    }
    let r = Quat::from_vec4(q / n);
    let lbs_c = (c0 * c.x + c1 * c.y + c2 * c.z + c3).truncate();
    Some(r * (v - c) + lbs_c)
}
