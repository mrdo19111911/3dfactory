//! Tích phân GỘP cho `buoc` (gói tối ưu VAI-1.9): cùng công thức `tich_phan::{du_doan, cap_nhat_van_toc,
//! kep_van_toc}` + lưu bản đầu bước con + kiểm hữu hạn, nhưng mỗi bước con chỉ quét mảng đỉnh HAI lần
//! (trước và sau giải ràng buộc) thay vì sáu lần (chép v, chép x, dự đoán, vận tốc, kẹp, tìm đỉnh hỏng).

use crate::kieu::Vec3;

/// Đầu bước con: x_cu ← x, v_cu ← v; đỉnh w > 0: v ← (v + g·dt)·giu, x ← x + v·dt (như `tich_phan::du_doan`,
/// giu = max(0, 1 − tat_dan·dt)). Mọi mảng cùng độ dài.
pub fn du_doan(x: &mut [Vec3], v: &mut [Vec3], w: &[f32], x_cu: &mut [Vec3], v_cu: &mut [Vec3], g: Vec3, tat_dan: f32, dt: f32) {
    let giu = (1.0 - tat_dan * dt).max(0.0);
    let dv = g * dt;
    for i in 0..x.len() {
        let xi = x[i];
        x_cu[i] = xi;
        v_cu[i] = v[i];
        if w[i] == 0.0 {
            continue;
        }
        let vi = (v[i] + dv) * giu;
        v[i] = vi;
        x[i] = xi + vi * dt;
    }
}

/// Cuối bước con: vận tốc như `tich_phan::cap_nhat_van_toc`, kẹp như `tich_phan::kep_van_toc`, rồi kiểm x, v
/// hữu hạn. Trả (số đỉnh bị kẹp, đỉnh hỏng ĐẦU TIÊN nếu có).
pub fn ket_thuc(x: &[Vec3], v: &mut [Vec3], w: &[f32], x_cu: &[Vec3], dt: f32, v_max: f32) -> (u64, Option<u32>) {
    let nghich_dt = 1.0 / dt;
    let co_kep = v_max > 0.0 && v_max.is_finite();
    let gh2 = v_max * v_max;
    let (mut kep, mut hong) = (0u64, None);
    for i in 0..x.len() {
        let xi = x[i];
        let mut vi = if w[i] == 0.0 {
            Vec3::ZERO
        } else if !v[i].is_finite() {
            (xi - x_cu[i]) * nghich_dt
        } else {
            let v_dd = v[i];
            v_dd + (xi - (x_cu[i] + v_dd * dt)) * nghich_dt
        };
        if co_kep {
            let l2 = vi.length_squared();
            if l2 > gh2 && l2.is_finite() {
                vi *= v_max / l2.sqrt();
                kep += 1;
            }
        }
        v[i] = vi;
        if hong.is_none() && !(xi.is_finite() && vi.is_finite()) {
            hong = Some(i as u32);
        }
    }
    (kep, hong)
}
