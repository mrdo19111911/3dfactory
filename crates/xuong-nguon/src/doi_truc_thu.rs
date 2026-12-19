//! Thử NGUON-5.1: tính chất của C, khứ hồi, quaternion, trùng `chung.py`, LBS giao hoán với đổi trục.
//! Thử golden `vang/nguon/bx_*.npz` ở `doi_truc_vang.rs`.

use super::*;
use xuong_kieu::kieu::gia::{chuyen_dong_gia, nhan_vat_gia};
use xuong_kieu::kieu::{lbs, tu_the_khung, TuThe};

/// Số giả ngẫu nhiên tất định trong [−1, 1).
struct Lcg(u64);
impl Lcg {
    fn so(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
    }
    fn v3(&mut self) -> DVec3 {
        DVec3::new(self.so(), self.so(), self.so()) * 3.0
    }
    fn q(&mut self) -> DQuat {
        DQuat::from_xyzw(self.so(), self.so(), self.so(), self.so()).normalize()
    }
}

#[test]
fn c_truc_chuan_det_mot() {
    assert!((C.transpose() * C - DMat3::IDENTITY).to_cols_array().iter().all(|x| x.abs() <= 1e-15));
    assert_eq!(C.determinant(), 1.0);
    assert_eq!(c4().determinant(), 1.0);
}

#[test]
fn huong_co_ban() {
    assert_eq!(huong_d(DVec3::NEG_Y), DVec3::Z, "mặt −y → +z");
    assert_eq!(huong_d(DVec3::Z), DVec3::Y, "lên z → y");
    assert_eq!(huong_d(DVec3::X), DVec3::X, "trái +x giữ");
    let mut r = Lcg(7);
    for _ in 0..100 {
        let p = r.v3();
        assert_eq!(C * p, diem_d(p));
    }
}

#[test]
fn trung_chung_py() {
    // Giá trị tính bằng chung.doi_truc_diem / doi_truc_quat.
    assert_eq!(diem_d(DVec3::new(1.0, 2.0, 3.0)), DVec3::new(1.0, 3.0, -2.0));
    let q = quat_d(DQuat::from_xyzw(0.1, 0.2, 0.3, 0.9));
    assert_eq!(q.to_array(), [0.1, 0.3, -0.2, 0.9]);
    assert_eq!(diem_nguoc_d(DVec3::new(1.0, 3.0, -2.0)), DVec3::new(1.0, 2.0, 3.0));
}

#[test]
fn khu_hoi() {
    let mut r = Lcg(11);
    for _ in 0..1000 {
        let (p, q) = (r.v3(), r.q());
        let m = DMat4::from_rotation_translation(r.q(), r.v3());
        assert!((diem_nguoc_d(diem_d(p)) - p).abs().max_element() <= 1e-12);
        assert!((diem_d(diem_nguoc_d(p)) - p).abs().max_element() <= 1e-12);
        assert!(quat_nguoc_d(quat_d(q)).abs_diff_eq(q, 1e-12));
        assert!(ma_tran_nguoc_d(ma_tran_d(m)).abs_diff_eq(m, 1e-12));
        let pf = p.as_vec3();
        assert_eq!(diem_nguoc(diem(pf)), pf);
        assert_eq!(quat_nguoc(quat(q.as_quat())), q.as_quat());
        assert_eq!(ma_tran_nguoc(ma_tran(m.as_mat4())), m.as_mat4());
    }
}

#[test]
fn quat_trung_ma_tran() {
    let mut r = Lcg(3);
    for _ in 0..1000 {
        let q = r.q();
        let tren = DMat3::from_quat(quat_d(q));
        let duoi = C * DMat3::from_quat(q) * C.transpose();
        assert!((tren - duoi).to_cols_array().iter().all(|x| x.abs() <= 1e-12));
        // Ma trận thế giới: phần xoay của C4·M = C·R (khác C·R·Cᵀ: hệ cục bộ xương không đổi).
        let m = ma_tran_d(DMat4::from_quat(q));
        assert!(DMat3::from_mat4(m).abs_diff_eq(C * DMat3::from_quat(q), 1e-12));
    }
}

#[test]
fn lbs_giao_hoan() {
    // Người giả lõi đã ở glTF → đổi NGƯỢC để có bản "Python", thêm chuyển động gốc để thử tinh_tien.
    let nv_g = nhan_vat_gia(12, 25);
    let mut cd_g = chuyen_dong_gia(&nv_g, 16);
    let truc = Vec3::new(1.0, 2.0, 3.0).normalize();
    for f in 0..cd_g.so_khung {
        let o = cd_g.o(f, 0);
        cd_g.xoay[o] = Quat::from_axis_angle(truc, 0.05 * f as f32);
        cd_g.tinh_tien[o] = Vec3::new(0.01 * f as f32, -0.02, 0.005 * f as f32);
    }
    let nv_py = nhan_vat_nguoc(&nv_g);
    let cd_py = chuyen_dong_nguoc(&cd_g, &nv_g.khung);
    assert_eq!(nhan_vat(&nv_py), nv_g, "khứ hồi NhanVat");
    assert_eq!(chuyen_dong(&cd_py, &nv_py.khung), cd_g, "khứ hồi ChuyenDong");
    let (nv2, cd2) = (nhan_vat(&nv_py), chuyen_dong(&cd_py, &nv_py.khung));
    let (mut tt, mut a, mut b) = (TuThe::default(), Vec::new(), Vec::new());
    let mut lech = 0.0f32;
    for f in 0..cd_py.so_khung {
        tu_the_khung(&nv_py, &cd_py, f, &mut tt);
        lbs(&nv_py, &tt, &mut a);
        tu_the_khung(&nv2, &cd2, f, &mut tt);
        lbs(&nv2, &tt, &mut b);
        for (p, q) in a.iter().zip(&b) {
            lech = lech.max((diem(*p) - *q).abs().max_element());
        }
    }
    assert!(lech <= 1e-5, "LBS(đổi(nv), đổi(cd)) lệch đổi(LBS) {lech}");
}

#[test]
fn nghich_gan_doi_va_khu_hoi() {
    // Nghịch gắn hệ Python (lệch chút khỏi nghi⁻¹ để thấy được phép nhân phải) → glTF: ng' = ng·C4ᵀ.
    let mut nv_py = nhan_vat_nguoc(&nhan_vat_gia(6, 10));
    let ng: Vec<Mat4> = nv_py
        .khung
        .xuong
        .iter()
        .enumerate()
        .map(|(b, x)| Mat4::from_translation(Vec3::new(0.01 * b as f32, 0.0, -0.02)) * x.nghi.inverse())
        .collect();
    nv_py.khung.dat_nghich_gan(Some(ng.clone())).unwrap();
    let nv_g = nhan_vat(&nv_py);
    let ng_g = nv_g.khung.nghich_gan.as_ref().expect("nghich_gan phải được giữ khi đổi trục");
    assert_eq!(ng_g.len(), ng.len());
    for (b, (m, m0)) in ng_g.iter().zip(&ng).enumerate() {
        assert_eq!(*m, *m0 * c4().transpose().as_mat4(), "xương {b}: ng' ≠ ng·C4ᵀ");
        // M_da' = C4·nghi·ng·C4ᵀ = C4·M_da·C4ᵀ: điểm nghỉ đổi trục vẫn về đúng chỗ.
        let (da_g, da_py) = (nv_g.khung.xuong[b].nghi * *m, nv_py.khung.xuong[b].nghi * *m0);
        let p = Vec3::new(0.3, -0.2, 0.7);
        assert!((da_g.transform_point3(diem(p)) - diem(da_py.transform_point3(p))).abs().max_element() <= 1e-5);
    }
    assert_eq!(nhan_vat_nguoc(&nv_g), nv_py, "khứ hồi nghich_gan phải đúng từng bit");
}

#[path = "doi_truc_vang.rs"]
mod vang;
