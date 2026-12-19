//! Vật liệu mắt trên GPU (`VlMat`, XEM-5.4), shader `mat.wgsl`. Một lưới nhãn cầu, uv phủ mặt trước mắt:
//! tâm uv (0,5; 0,5) = con ngươi, mống mắt trong bán kính uv `R_MONG`, ngoài là lòng trắng.
//! - Giác mạc trong suốt khúc xạ mống: tia nhìn khúc xạ qua mặt (chiết suất `chiet_suat`) rồi gặp mặt phẳng mống
//!   ⊥ trục mắt, sâu h = `sau_mong` · (1 − (r/R_MONG)²) dưới bề mặt (vòm giác mạc, 0 ở rìa mống). Trục mắt ước
//!   cục bộ từ độ cong của pháp tuyến + vectơ tới tâm uv (mặt cầu). Độ dời so với mống "vẽ trên mặt" (nhìn dọc
//!   trục) đổi sang uv bằng gradient uv (khung cotangent từ đạo hàm màn hình) → mống trôi theo góc nhìn (thị sai),
//!   con ngươi phóng to nhẹ như giác mạc thật; nhìn thẳng không khúc xạ thì không dời.
//! - Đốm sáng: GGX rất nhẵn (α = 0,02) + Fresnel Schlick (F0 = 0,025) + phản chiếu ánh trời.
//! - Vẽ SAU vật đục (lớp 1), có ghi độ sâu, kết quả đục (khúc xạ đã "nhìn xuyên" giác mạc trong shader).
//! Ảnh mống (`mong`, sRGB) đọc ở uv đã khúc xạ; thiếu ảnh → mắt thủ tục (lòng trắng, mống xanh nâu có vân,
//! con ngươi đen), không panic.
//! `mau_mong` → mống thủ tục theo màu đó (vân sợi, viền sẫm); `hoa` pha về màu nền phẳng.
//! Tham số vật: t0 = (chiet_suat, sau_mong, 0, 0) · t1 = (mau_mong, có 0|1) · t2 = (hoa.0, hoa.1) · t3 = 0. Nhóm 1 = `nhom_anh_vl` (anh_0 = mống).

use crate::bang_vl::{MoTaVl, ThamSoVat, DON};
use crate::kieu::{VatLieu, VlMat};
use crate::nhom_anh_vl::NHOM_2_ANH;
use crate::toc_the::sach;

/// Bán kính mống trong uv (phải trùng `R_MONG` trong `mat.wgsl`).
pub const R_MONG: f32 = 0.2;
/// Bán kính con ngươi của mắt thủ tục trong uv (trùng `R_NGUOI` trong `mat.wgsl`).
pub const R_NGUOI: f32 = 0.08;

/// Mô tả ống của vật liệu này trong bảng `bang_vl::mo_ta`.
pub const MO_TA: MoTaVl = MoTaVl { ten: "mat", wgsl: include_str!("mat.wgsl"), dong_goi: dong_goi_mat, lop: 1, nhom_1: Some(NHOM_2_ANH), ..DON };

/// `VlMat` → tham số vật (không cấp phát). Loại khác → tham số của `VlMat::default()`.
pub fn dong_goi_mat(vl: &VatLieu) -> ThamSoVat {
    let mac_dinh;
    let m = match vl {
        VatLieu::Mat(m) => m,
        _ => {
            mac_dinh = VlMat::default();
            &mac_dinh
        }
    };
    let ior = sach(m.chiet_suat, 1.376).clamp(1.0, 3.0);
    let sau = sach(m.sau_mong, 0.0).clamp(0.0, 0.05);
    let mau = |c: [f32; 3], w: f32| [sach(c[0], 0.0).max(0.0), sach(c[1], 0.0).max(0.0), sach(c[2], 0.0).max(0.0), w];
    let t1 = m.mau_mong.map_or([0.0; 4], |c| mau(c, 1.0));
    [[ior, sau, 0.0, 0.0], t1, mau(m.hoa.0, sach(m.hoa.1, 1.0).clamp(0.0, 1.0)), [0.0; 4]]
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dong_goi_kep_so_hong() {
        let vl = VatLieu::Mat(VlMat { mong: None, chiet_suat: 0.5, sau_mong: f32::NAN, ..VlMat::default() });
        assert_eq!(dong_goi_mat(&vl)[0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(dong_goi_mat(&VatLieu::Don([1.0; 3]))[0], [1.376, 0.002, 0.0, 0.0]);
        let nau = VatLieu::Mat(VlMat { mau_mong: Some([0.2, -1.0, 0.1]), hoa: ([0.8, 0.6, 0.5], 0.25), ..VlMat::default() });
        assert_eq!(dong_goi_mat(&nau)[1..3], [[0.2, 0.0, 0.1, 1.0], [0.8, 0.6, 0.5, 0.25]]);
        assert!(MO_TA.lop > 0, "mắt vẽ sau vật đục");
    }
}
