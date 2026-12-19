//! Máy quay cận mặt: hàm thuần từ hộp bao → tham số máy quay (không GPU, không cửa sổ).
//! Giả định (model không báo xương đầu cho bộ vẽ): đầu = `TI_LE_DAU` chiều cao hộp bao, tính từ đỉnh xuống;
//! tâm nhìn = giữa đầu; nhìn chính diện từ +z (cùng quy ước với góc `Truoc`: `huong` = 0, `nghieng` = 0).

use super::may_quay::{MayQuay, GOC_NHIN};
use glam::Vec3;

/// Đầu cao khoảng 13 % thân (người 7,5–8 đầu).
pub const TI_LE_DAU: f32 = 0.13;
/// Đầu chiếm phần này của chiều cao khung nhìn.
pub const CHIEM_KHUNG: f32 = 0.70;

impl MayQuay {
    /// Máy quay cận mặt cho hộp bao `hop`; giữ `ti_le` khung. Hộp suy biến (NaN, cao ≤ 0) → máy mặc định, nhìn trước.
    pub fn can_mat(hop: (Vec3, Vec3), ti_le: f32) -> MayQuay {
        let mut m = MayQuay::default();
        m.ti_le = ti_le;
        let cao = hop.1.y - hop.0.y;
        if !(hop.0.is_finite() && hop.1.is_finite() && cao.is_finite() && cao > 1e-6) {
            return m;
        }
        let dau = cao * TI_LE_DAU;
        m.tam = Vec3::new((hop.0.x + hop.1.x) * 0.5, hop.1.y - dau * 0.5, (hop.0.z + hop.1.z) * 0.5);
        m.khoang_cach = dau / (CHIEM_KHUNG * 2.0 * (GOC_NHIN * 0.5).tan());
        m.ban_kinh = ((hop.1 - hop.0).length() * 0.5).max(1e-3);
        m.huong = 0.0;
        m.nghieng = 0.0;
        m
    }
}
