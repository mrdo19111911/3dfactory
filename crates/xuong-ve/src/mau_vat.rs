//! Đổi vật liệu / nền → màu cho shader màu đặc (XEM-1.4). Thuần, test không cần GPU.
//! Ở mục này MỌI loại `VatLieu` vẽ bằng một màu đặc; shader riêng từng loại là XEM-3.3 (da), 5.x (tóc, vải, mắt).

use crate::kieu::{Nen, VatLieu};

/// Màu trời (nền) của crate cũ — đã ở dạng sRGB, ghi thẳng vào ảnh đích Unorm.
pub const MAU_TROI: [f64; 3] = [0.875, 0.902, 0.918];
/// Màu cạnh khung dây (như crate cũ).
pub const MAU_CANH: [f32; 4] = [0.16, 0.12, 0.11, 1.0];
/// Màu "trắng ngà" của mắt khi chưa có shader mắt (tuyến tính).
pub const MAU_MAT: [f32; 3] = [0.85, 0.82, 0.74];

/// Màu đặc tuyến tính của một vật liệu: `Don(m)` → m; `Da`/`Vai` → `mau_goc`; `Toc` → `mau`; `Mat` → trắng ngà.
pub fn mau_vat_lieu(vl: &VatLieu) -> [f32; 3] {
    match vl {
        VatLieu::Don(m) => *m,
        VatLieu::Da(d) => d.mau_goc,
        VatLieu::Vai(v) => v.mau_goc,
        VatLieu::Toc(t) => t.mau,
        VatLieu::Mat(_) => MAU_MAT,
    }
}

/// Tuyến tính → sRGB xấp xỉ gamma 2,2 (cùng công thức với shader).
pub fn ra_srgb(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x.max(0.0).powf(1.0 / 2.2))
}

/// Cách tô nền đã quy ra: màu xoá (sRGB) + dải màu (trên, dưới, sRGB) nếu cần vẽ dải.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NenVe {
    pub xoa: [f64; 3],
    pub dai: Option<([f32; 3], [f32; 3])>,
}

/// `TroiCu` → màu trời cũ (để ảnh trùng crate cũ); `Phang` → xoá bằng màu đó; `DaiMau` → dải (mọi giá trị).
pub fn nen_ve(n: &Nen) -> NenVe {
    match n {
        Nen::TroiCu => NenVe { xoa: MAU_TROI, dai: None },
        Nen::Phang(c) => NenVe { xoa: ra_srgb(*c).map(f64::from), dai: None },
        Nen::DaiMau(tren, duoi) => NenVe { xoa: ra_srgb(*duoi).map(f64::from), dai: Some((ra_srgb(*tren), ra_srgb(*duoi))) },
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::{VlDa, VlMat, VlToc, VlVai};

    #[test]
    fn moi_loai_vat_lieu_ra_mot_mau() {
        assert_eq!(mau_vat_lieu(&VatLieu::Don([0.1, 0.2, 0.3])), [0.1, 0.2, 0.3]);
        let da = VlDa { mau_goc: [0.5, 0.4, 0.3], ..Default::default() };
        assert_eq!(mau_vat_lieu(&VatLieu::Da(da)), [0.5, 0.4, 0.3]);
        let vai = VlVai { mau_goc: [0.2, 0.2, 0.9], ..Default::default() };
        assert_eq!(mau_vat_lieu(&VatLieu::Vai(vai)), [0.2, 0.2, 0.9]);
        assert_eq!(mau_vat_lieu(&VatLieu::Toc(VlToc::default())), VlToc::default().mau);
        assert_eq!(mau_vat_lieu(&VatLieu::Mat(VlMat::default())), MAU_MAT);
    }

    #[test]
    fn nen_mac_dinh_la_troi_cu() {
        assert_eq!(nen_ve(&Nen::default()), NenVe { xoa: MAU_TROI, dai: None });
        let p = nen_ve(&Nen::Phang([1.0, 0.0, 0.0]));
        assert_eq!((p.xoa, p.dai), ([1.0, 0.0, 0.0], None));
        let d = nen_ve(&Nen::DaiMau([1.0; 3], [0.0; 3]));
        assert_eq!(d.dai, Some(([1.0; 3], [0.0; 3])));
        // dải đúng bằng màu trời cũ vẫn là DẢI (không còn công tắc ngầm theo giá trị)
        let (t, du) = crate::vat_lieu::TROI_CU;
        assert!(nen_ve(&Nen::DaiMau(t, du)).dai.is_some());
        assert!((ra_srgb([0.5; 3])[0] - 0.5f32.powf(1.0 / 2.2)).abs() < 1e-7);
    }
}
