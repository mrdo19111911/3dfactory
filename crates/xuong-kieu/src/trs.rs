//! Biến đổi dời – xoay – co giãn (TRS) cục bộ của một xương, như một nút glTF.

use glam::{Mat4, Quat, Vec3};

/// Dời `t` (mét, hệ CHA), xoay `r` (quaternion đơn vị x,y,z,w), co giãn `s`. Ma trận = T · R · S.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Trs {
    pub t: Vec3,
    pub r: Quat,
    pub s: Vec3,
}

impl Trs {
    /// Biến đổi đơn vị: không dời, không xoay, co giãn 1.
    pub const DON_VI: Trs = Trs { t: Vec3::ZERO, r: Quat::IDENTITY, s: Vec3::ONE };

    /// Ma trận 4×4 = T · R · S (cột là trục, như glam/glTF).
    pub fn ma_tran(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.s, self.r, self.t)
    }

    /// Tách ma trận affine (không trượt) thành TRS. Ma trận có trượt/co âm thì kết quả chỉ gần đúng.
    pub fn tu_ma_tran(m: &Mat4) -> Trs {
        let (s, r, t) = m.to_scale_rotation_translation();
        Trs { t, r, s }
    }
}

impl Default for Trs {
    fn default() -> Self {
        Trs::DON_VI
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn don_vi_la_ma_tran_don_vi() {
        assert_eq!(Trs::DON_VI.ma_tran(), Mat4::IDENTITY);
    }

    #[test]
    fn khu_hoi_ma_tran() {
        let a = Trs {
            t: Vec3::new(0.1, 0.2, -0.3),
            r: Quat::from_rotation_y(0.7),
            s: Vec3::new(1.0, 2.0, 1.5),
        };
        let b = Trs::tu_ma_tran(&a.ma_tran());
        assert!(a.t.abs_diff_eq(b.t, 1e-6));
        assert!(a.s.abs_diff_eq(b.s, 1e-5));
        assert!(a.r.dot(b.r).abs() > 1.0 - 1e-6);
    }
}
