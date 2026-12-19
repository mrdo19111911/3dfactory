//! Vật liệu vải trên GPU (`VlVai`, XEM-5.3), shader `vai.wgsl`:
//! - HAI MẶT: ống không loại mặt; mặt sau lật pháp tuyến (`phap_mat` của `chung.wgsl`) → mặt trong áo được chiếu
//!   sáng như mặt ngoài, không đen;
//! - ảnh màu (`mau`, sRGB) × `mau_goc`; ảnh pháp tuyến vải (`phap`, không gian tiếp tuyến, khung dựng từ đạo hàm
//!   màn hình của vị trí + uv, bitang theo +∂p/∂v như `vl_da`);
//! - vệt bóng mờ (sheen) Charlie (Estevez–Kulla, nhám sheen 0,5) + tầm nhìn Neubelt, cường độ `bong_mo`, màu
//!   sheen = nửa đường giữa albedo và trắng. Đóng góp đèn theo quy ước chung "albedo × E × cos".
//! Tham số vật: t0 = (mau_goc.rgb, bong_mo) · t1..t3 = 0. Nhóm 1 = `nhom_anh_vl` (anh_0 = màu, anh_1 = pháp).
//! Thiếu ảnh (None/id lạ) → màu = `mau_goc`, pháp = pháp tuyến đỉnh; không panic.

use crate::bang_vl::{MoTaVl, ThamSoVat, DON};
use crate::kieu::{VatLieu, VlVai};
use crate::nhom_anh_vl::NHOM_2_ANH;
use crate::toc_the::sach;

/// Mô tả ống của vật liệu này trong bảng `bang_vl::mo_ta`.
pub const MO_TA: MoTaVl = MoTaVl { ten: "vai", wgsl: include_str!("vai.wgsl"), dong_goi: dong_goi_vai, nhom_1: Some(NHOM_2_ANH), ..DON };

/// `VlVai` → tham số vật (không cấp phát). Loại khác → tham số của `VlVai::default()`.
pub fn dong_goi_vai(vl: &VatLieu) -> ThamSoVat {
    let mac_dinh;
    let v = match vl {
        VatLieu::Vai(v) => v,
        _ => {
            mac_dinh = VlVai::default();
            &mac_dinh
        }
    };
    let [r, g, b] = v.mau_goc.map(|x| sach(x, 0.0).max(0.0));
    [[r, g, b, sach(v.bong_mo, 0.0).clamp(0.0, 1.0)], [0.0; 4], [0.0; 4], [0.0; 4]]
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dong_goi_kep_sheen() {
        let vl = VatLieu::Vai(VlVai { mau: None, mau_goc: [0.2, f32::NAN, 0.4], phap: None, bong_mo: 3.0 });
        assert_eq!(dong_goi_vai(&vl)[0], [0.2, 0.0, 0.4, 1.0]);
        assert_eq!(dong_goi_vai(&VatLieu::Don([1.0; 3])), dong_goi_vai(&VatLieu::Vai(VlVai::default())));
    }
}
