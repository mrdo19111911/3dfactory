//! Bước "mở phẳng tam giác" của trắc địa (MAT-2.1): tính khoảng cách tới đỉnh c qua tam giác (a, b, c)
//! khi đã biết khoảng cách d_a, d_b. Tính bằng f64 để tránh triệt tiêu khi d lớn so với cạnh.
//! Giữ làm API công khai (một tam giác, không mở quạt); từ vòng 2 `khoang_cach` dùng `trac_dia_cap` +
//! `trac_dia_quat` (mở quạt góc tù, chặn mặt sóng hội tụ).

use crate::kieu::Vec3;
use glam::DVec3;

/// cos góc lệch tối đa giữa hướng lan đã lưu ở a (hoặc b) và hướng S → a trong tam giác đang mở.
/// Lệch lớn nghĩa là a và b được hai mặt sóng ngược chiều chạm tới (vùng hội tụ, vd điểm đối cực):
/// ghép chúng thành một nguồn ảo sẽ cho khoảng cách hụt, nên bỏ và dùng cập nhật theo cạnh.
pub const COS_LECH_TOI_DA: f64 = 0.5;

/// Đỉnh đã chốt: vị trí, khoảng cách, hướng lan đơn vị (ZERO ở nguồn = không ràng buộc).
#[derive(Clone, Copy, Debug)]
pub struct DinhChot {
    pub p: Vec3,
    pub d: f64,
    pub huong: Vec3,
}

/// Khoảng cách tới `pc` từ nguồn ảo S nằm trong mặt phẳng tam giác, phía đối diện cạnh ab so với c,
/// với |S − a| = d_a, |S − b| = d_b; trả kèm hướng lan tại c. `None` nếu không có S (vi phạm bất đẳng
/// thức tam giác), tam giác suy biến, đường S → c không xuyên đoạn ab, hoặc S trái hướng lan ở a/b.
pub fn cap_nhat_tam(a: DinhChot, b: DinhChot, pc: Vec3) -> Option<(f64, Vec3)> {
    let (da, db) = (a.d, b.d);
    if !da.is_finite() || !db.is_finite() {
        return None;
    }
    let (qa, qc) = (a.p.as_dvec3(), pc.as_dvec3());
    let e = b.p.as_dvec3() - qa;
    let l = e.length();
    if l < 1e-12 {
        return None;
    }
    let u = e / l;
    let w = qc - qa;
    let cx = w.dot(u);
    let vy = w - u * cx;
    let cy = vy.length();
    if cy < 1e-12 * l {
        return None;
    }
    let v = vy / cy;
    let sx = (da * da - db * db + l * l) / (2.0 * l);
    let s2 = da * da - sx * sx;
    if s2 < 0.0 {
        return None;
    }
    let sy = -s2.sqrt();
    // Giao của đoạn S → c với trục ab (y = 0).
    let t = -sy / (cy - sy);
    let xi = sx + t * (cx - sx);
    if !(0.0..=l).contains(&xi) {
        return None;
    }
    let s = qa + u * sx + v * sy;
    if !hop_huong(a, s) || !hop_huong(b, s) {
        return None;
    }
    let sc = qc - s;
    let d = sc.length();
    Some((d, (sc / d.max(1e-300)).as_vec3()))
}

/// Hướng S → đỉnh có khớp hướng lan đã lưu của đỉnh không (đỉnh nguồn / sát S: luôn khớp).
fn hop_huong(x: DinhChot, s: DVec3) -> bool {
    let g = x.huong.as_dvec3();
    let r = x.p.as_dvec3() - s;
    let lr = r.length();
    g == DVec3::ZERO || lr < 1e-12 || g.dot(r) >= COS_LECH_TOI_DA * lr
}

#[cfg(test)]
mod thu {
    use super::*;

    fn chot(p: Vec3, d: f64) -> DinhChot {
        DinhChot { p, d, huong: Vec3::ZERO }
    }

    #[test]
    fn nguon_ao_dung() {
        // Nguồn điểm S = (0.3, −2): khoảng cách tới c = (0.5, 0.8) phải khôi phục đúng |c − S|.
        let s = DVec3::new(0.3, -2.0, 0.0);
        let (da, db) = (s.length(), (s - DVec3::X).length());
        let c = Vec3::new(0.5, 0.8, 0.0);
        let (v, h) = cap_nhat_tam(chot(Vec3::ZERO, da), chot(Vec3::X, db), c).unwrap_or_default();
        assert!((v - DVec3::new(0.2, 2.8, 0.0).length()).abs() < 1e-6, "{v}");
        assert!((h.length() - 1.0).abs() < 1e-6 && h.y > 0.9);
        // Đường S → c không xuyên cạnh ab → None.
        assert!(cap_nhat_tam(chot(Vec3::ZERO, 1.0), chot(Vec3::X, 1.2), Vec3::new(-2.0, 0.5, 0.0)).is_none());
        // Hai mặt sóng ngược chiều chạm a và b (hội tụ) → None.
        let a = DinhChot { p: Vec3::ZERO, d: 3.0, huong: Vec3::X };
        let b = DinhChot { p: Vec3::X, d: 3.0, huong: -Vec3::X };
        assert!(cap_nhat_tam(a, b, Vec3::new(0.5, 0.7, 0.0)).is_none());
    }
}
