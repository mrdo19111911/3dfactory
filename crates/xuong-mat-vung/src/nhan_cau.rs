//! Vùng nhãn cầu (MAT-5.3): 8 eyeLook* quay XƯƠNG mắt thật quanh tâm nhãn cầu (đầu khớp `joint_eye.{B}`).
//! Góc ở w = 1 lấy từ kế hoạch: lên 25°, xuống 30°, ngang (vào/ra) 35°. Hệ glTF: y lên, +z mặt, trái = +x.
//! Nhìn lên = quay quanh −X, nhìn xuống = quanh +X; nhìn sang trái nhân vật (+x) = quanh +Y. Tổ hợp núm cộng
//! log-quat (đúng `xuong_mat::tron::lai_theo_bang`), nên một núm cho đúng góc, chéo cho góc ghép.
//! Mí theo nhìn (≥ 40 % góc khi nhìn xuống) do vùng mí lái — xem `mi.rs` (cùng hệ xương quay quanh tâm mắt).

use crate::kieu::{BangLai, LoiMat, NutArkit, RaVung, TrongNut, Trs, VaoVung, Vec3, VungMat, VungTen, XuongMat};
use crate::nhan_cau_hinh::{tim_mat, MatCau};
use glam::Quat;
use xuong_kieu::kieu::{q_tu_truc_goc, Da, KhopDinh};
use xuong_mat::kieu::KHONG_CHA;
use xuong_mat::tron::lai_theo_bang;

/// Vùng nhãn cầu (MAT-5.3).
pub struct VungNhanCau;

const NUT: &[NutArkit] = {
    use NutArkit::*;
    &[EyeLookDownLeft, EyeLookInLeft, EyeLookOutLeft, EyeLookUpLeft, EyeLookDownRight, EyeLookInRight, EyeLookOutRight, EyeLookUpRight]
};

/// Góc nhãn cầu ở w = 1 (độ) — `04_mat.md` MAT-5.3.
pub const GOC_LEN: f32 = 25.0;
pub const GOC_XUONG: f32 = 30.0;
pub const GOC_NGANG: f32 = 35.0;

/// Bốn núm nhìn của một bên (0 = L, 1 = R) và véc-tơ trục–góc (rad) của nhãn cầu ở w = 1.
pub fn truc_nhin(ben: usize) -> [(NutArkit, Vec3); 4] {
    use NutArkit::*;
    let ngang = GOC_NGANG.to_radians();
    let (ra, vao) = if ben == 0 { (Vec3::Y * ngang, -Vec3::Y * ngang) } else { (-Vec3::Y * ngang, Vec3::Y * ngang) };
    let n = if ben == 0 { [EyeLookUpLeft, EyeLookDownLeft, EyeLookOutLeft, EyeLookInLeft] } else { [EyeLookUpRight, EyeLookDownRight, EyeLookOutRight, EyeLookInRight] };
    [(n[0], -Vec3::X * GOC_LEN.to_radians()), (n[1], Vec3::X * GOC_XUONG.to_radians()), (n[2], ra), (n[3], vao)]
}

/// Quay nhãn cầu bên `ben` ở trọng số `w` (cộng log-quat như bảng lái).
pub fn quay_nhin(w: &TrongNut, ben: usize) -> Quat {
    q_tu_truc_goc(truc_nhin(ben).iter().map(|(n, v)| *v * w[n.chi_so()]).sum())
}

/// Dựng vùng: xương 0 `nhan_cau.goc` (đứng yên, giữ mọi đỉnh không phải mắt), 1–2 `nhan_cau.L/R` (đầu = tâm
/// mắt, đuôi = khớp trước mắt; đỉnh lưới mắt 100 %), bảng lái 8 dòng quay. Không có hình sửa.
pub fn dung_nhan_cau(vao: &VaoVung) -> Result<(RaVung, [MatCau; 2]), LoiMat> {
    let mat = tim_mat(vao)?;
    let n = vao.luoi.dinh.len();
    let giua = (mat[0].tam + mat[1].tam) * 0.5;
    let mut xuong = vec![XuongMat { ten: "nhan_cau.goc".into(), cha: KHONG_CHA, dau: KhopDinh::co_dinh(giua), duoi: KhopDinh::co_dinh(giua + Vec3::Y * 0.01) }];
    let mut cua = vec![0u32; n];
    let mut bang = BangLai::default();
    for (b, m) in mat.iter().enumerate() {
        xuong.push(XuongMat { ten: format!("nhan_cau.{}", ["L", "R"][b]), cha: 0, dau: m.dau.clone(), duoi: m.duoi.clone() });
        m.dinh.iter().for_each(|&i| cua[i as usize] = b as u32 + 1);
        for (nut, v) in truc_nhin(b) {
            bang.dong.push((nut, b as u16 + 1, Trs { r: q_tu_truc_goc(v), ..Trs::DON_VI }));
        }
    }
    let mut da = Da { con_tro: vec![0], ..Default::default() };
    for x in cua {
        da.xuong.push(x);
        da.trong_so.push(1.0);
        da.con_tro.push(da.xuong.len() as u32);
    }
    Ok((RaVung { xuong, da, bang, sua: Vec::new() }, mat))
}

impl VungMat for VungNhanCau {
    fn ten(&self) -> VungTen {
        VungTen::NhanCau
    }
    fn nut(&self) -> &'static [NutArkit] {
        NUT
    }
    fn dung(&self, vao: &VaoVung) -> Result<RaVung, LoiMat> {
        dung_nhan_cau(vao).map(|r| r.0)
    }
    fn lai(&self, ra: &RaVung, w: &TrongNut, tu_the: &mut [Trs]) {
        lai_theo_bang(&ra.bang, w, tu_the);
    }
    fn theo(&self) -> &'static [(&'static str, &'static str, f32)] {
        &[]
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::mi_gia::dau_gia_mi_mat;

    #[test]
    fn quay_dung_goc_va_doi_xung() {
        let mut w = [0.0f32; 52];
        w[NutArkit::EyeLookUpLeft.chi_so()] = 1.0;
        let q = quay_nhin(&w, 0);
        assert!((q.angle_between(Quat::IDENTITY).to_degrees() - GOC_LEN).abs() < 1e-3);
        assert!((q * Vec3::Z).y > 0.4, "nhìn lên phải ngẩng trục +z");
        w[NutArkit::EyeLookUpLeft.chi_so()] = 0.0;
        w[NutArkit::EyeLookOutLeft.chi_so()] = 1.0;
        w[NutArkit::EyeLookOutRight.chi_so()] = 1.0;
        let (l, r) = (quay_nhin(&w, 0) * Vec3::Z, quay_nhin(&w, 1) * Vec3::Z);
        assert!(l.x > 0.5 && (l.x + r.x).abs() < 1e-6, "nhìn ra: trái sang +x, phải gương");
    }

    #[test]
    fn dung_tren_dau_gia() {
        let g = dau_gia_mi_mat();
        let (ra, mat) = dung_nhan_cau(&g.vao()).unwrap();
        assert_eq!(ra.xuong.len(), 3);
        assert_eq!(ra.bang.dong.len(), 8);
        assert!(mat[0].tam.x > 0.0 && mat[1].tam.x < 0.0);
        assert!((mat[0].r_long_trang() - 0.012).abs() < 3e-4, "{}", mat[0].r_long_trang());
        ra.da.kiem(g.nv.dinh.len(), ra.xuong.len()).unwrap();
        crate::gia::kiem_vung(&VungNhanCau);
    }
}
