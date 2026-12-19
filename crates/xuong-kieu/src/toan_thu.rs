//! Test đơn vị của `toan` (LOI-1.2).

use super::*;

/// Bộ sinh số giả ngẫu nhiên xorshift64* — đủ cho test, không cần crate ngoài.
struct Ngau(u64);

impl Ngau {
    fn so(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let v = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
    fn vec3(&mut self) -> Vec3 {
        Vec3::new(self.so(), self.so(), self.so())
    }
    fn quat(&mut self) -> Quat {
        loop {
            let v = Vec4::new(self.so(), self.so(), self.so(), self.so());
            if v.length() > 0.1 {
                return Quat::from_vec4(v).normalize();
            }
        }
    }
}

#[test]
fn truc_goc_khu_hoi() {
    let v = Vec3::new(0.3, -0.2, 0.5);
    let q = q_tu_truc_goc(v);
    assert!(q_thanh_truc_goc(q).abs_diff_eq(v, 1e-6));
    assert_eq!(q_tu_truc_goc(Vec3::ZERO), Quat::IDENTITY);
}

#[test]
fn goc_lech_coi_q_bang_tru_q() {
    let q = Quat::from_rotation_x(0.4);
    assert!(goc_lech(q, -q) < 1e-6);
    assert!((goc_lech(q, Quat::IDENTITY) - 0.4).abs() < 1e-5);
    assert!((goc_lech(Quat::from_rotation_z(3.0), Quat::IDENTITY) - 3.0).abs() < 1e-5);
}

#[test]
fn slerp_di_duong_ngan() {
    let a = Quat::from_rotation_y(0.2);
    let b = -Quat::from_rotation_y(0.6);
    let g = slerp_ngan(a, b, 0.5);
    assert!(goc_lech(g, Quat::from_rotation_y(0.4)) < 1e-3);
}

#[test]
fn nghin_quat_ngau_nhien() {
    let mut r = Ngau(0x1234_5678_9ABC_DEF1);
    for _ in 0..1000 {
        let q = r.quat();
        assert!(goc_lech(q * q.inverse(), Quat::IDENTITY) <= 1e-6);
        let p = ma_tran_thanh_q(Mat3::from_quat(q));
        assert!(p.w >= 0.0);
        assert!(goc_lech(p, q) <= 1e-6, "lệch {}", goc_lech(p, q));
    }
}

#[test]
fn ma_tran_gan_180_do_va_nhieu() {
    for truc in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(1.0, 1.0, 0.0).normalize()] {
        let q = Quat::from_axis_angle(truc, std::f32::consts::PI - 1e-6);
        assert!(goc_lech(ma_tran_thanh_q(Mat3::from_quat(q)), q) <= 1e-6);
    }
    // Nhiễu 1e-4 trên từng ô: trực chuẩn hoá trước nên vẫn ra quat đơn vị gần đúng.
    let q = Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-1.1);
    let mut m = Mat3::from_quat(q);
    m.x_axis.y += 1e-4;
    m.z_axis.x -= 1e-4;
    let p = ma_tran_thanh_q(m);
    assert!((p.length() - 1.0).abs() < 1e-6 && goc_lech(p, q) < 1e-3);
}

#[test]
fn khung_truc_chuan_va_y_theo_xuong() {
    let mut r = Ngau(42);
    for _ in 0..500 {
        let (dau, duoi, phu) = (r.vec3(), r.vec3(), r.vec3() * 3.0);
        let m = khung_tu_dau_duoi(dau, duoi, phu).unwrap();
        let r3 = Mat3::from_mat4(m);
        assert!((r3.transpose() * r3 - Mat3::IDENTITY).abs_diff_eq(Mat3::ZERO, 1e-6));
        assert!((r3.determinant() - 1.0).abs() <= 1e-6);
        let huong = (duoi - dau).normalize();
        assert!(m.y_axis.truncate().cross(huong).length() <= 1e-6 && m.y_axis.truncate().dot(huong) > 0.0);
        assert_eq!(m.w_axis, dau.extend(1.0));
        // Z nằm trong mặt phẳng (Y, trục phụ), cùng phía trục phụ.
        assert!(m.z_axis.truncate().dot(phu) >= 0.0);
    }
}

#[test]
fn khung_du_phong_va_loi() {
    // Trục phụ song song xương, |Y.x| < 0,9 → Z từ +X.
    let m = khung_tu_dau_duoi(Vec3::ZERO, Vec3::Y, Vec3::Y * 2.0).unwrap();
    assert!(m.z_axis.truncate().abs_diff_eq(Vec3::X, 1e-6));
    assert!(m.x_axis.truncate().abs_diff_eq(Vec3::Y.cross(Vec3::X), 1e-6));
    // |Y.x| ≥ 0,9 → Z từ +Y (= (0,0,1) của Python sau đổi trục).
    let m = khung_tu_dau_duoi(Vec3::ZERO, Vec3::X, -Vec3::X).unwrap();
    assert!(m.z_axis.truncate().abs_diff_eq(Vec3::Y, 1e-6));
    assert!(matches!(khung_tu_dau_duoi(Vec3::ONE, Vec3::ONE, Vec3::Z), Err(LoiKieu::DoDaiKhong(_))));
}
