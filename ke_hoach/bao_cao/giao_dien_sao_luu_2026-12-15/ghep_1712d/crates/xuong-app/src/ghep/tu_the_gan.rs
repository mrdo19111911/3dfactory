//! Tệp có tư thế nghỉ của nút khác tư thế gắn da (VRM do app xuất: nút là chữ T, lưới và IBM là dáng của Antonia).
//! App coi tư thế nghỉ = dáng của đỉnh gốc: thân được gắn da nên đứng chữ T, còn áo mặc lên đỉnh gốc thì đứng yên ở dáng
//! Antonia → tay rời găng. Khi mọi `nghi·nghich_gan` là phép cứng và xương gốc không đổi, đưa tư thế nghỉ về tư thế gắn
//! (`nghi = nghich_gan⁻¹`): thân, áo, tóc cùng dáng, và khung trùng khung của tệp GLB cùng nhân vật.
use xuong_kieu::kieu::{BoKhung, Mat3, Mat4};

/// Sai số cho phép khi xét phép cứng và đơn vị.
const SAI: f32 = 1e-3;

/// Đặt tư thế nghỉ = tư thế gắn nếu hai tư thế chỉ khác nhau bởi các phép quay quanh khớp (xem đầu tệp); không thì giữ.
pub fn ve_tu_the_gan(khung: &mut BoKhung) {
    let Some(ng) = khung.nghich_gan.clone() else { return };
    let m: Vec<Mat4> = khung.xuong.iter().zip(&ng).map(|(x, g)| x.nghi * *g).collect();
    let cung = |m: &Mat4| {
        let r = Mat3::from_mat4(*m);
        (r.transpose() * r).abs_diff_eq(Mat3::IDENTITY, SAI) && r.determinant() > 0.0
    };
    let goc_yen = khung.xuong.iter().zip(&m).all(|(x, m)| x.cha.is_some() || m.abs_diff_eq(Mat4::IDENTITY, SAI));
    if !goc_yen || !m.iter().all(cung) || m.iter().all(|m| m.abs_diff_eq(Mat4::IDENTITY, 1e-4)) {
        return;
    }
    khung.xuong.iter_mut().zip(&ng).for_each(|(x, g)| x.nghi = g.inverse());
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_kieu::kieu::{Quat, Vec3};

    /// Khung 2 xương: gốc + tay; tư thế nghỉ của tay quay 40° so với tư thế gắn.
    fn khung(tay: Mat4, goc: Mat4) -> BoKhung {
        let mut k = xuong_vrm::gia::khung_gia();
        let ng: Vec<Mat4> = k.xuong.iter().map(|x| x.nghi.inverse()).collect();
        k.xuong.iter_mut().for_each(|x| x.nghi = if x.cha.is_some() { tay * x.nghi } else { goc * x.nghi });
        k.dat_nghich_gan(Some(ng)).unwrap();
        k
    }

    #[test]
    fn ve_tu_the_gan_khi_chi_quay() {
        let q = Mat4::from_quat(Quat::from_rotation_z(0.7));
        let mut k = khung(q, Mat4::IDENTITY);
        ve_tu_the_gan(&mut k);
        let ng = k.nghich_gan.clone().unwrap();
        assert!(k.xuong.iter().zip(&ng).all(|(x, g)| (x.nghi * *g).abs_diff_eq(Mat4::IDENTITY, 1e-5)), "về tư thế gắn");
        // gốc dời, phóng to, hoặc đã khớp: giữ nguyên
        for (tay, goc) in [(q, Mat4::from_translation(Vec3::X)), (Mat4::from_scale(Vec3::splat(1.2)), Mat4::IDENTITY), (Mat4::IDENTITY, Mat4::IDENTITY)] {
            let cu = khung(tay, goc);
            let mut k = cu.clone();
            ve_tu_the_gan(&mut k);
            assert_eq!(k, cu);
        }
    }
}
