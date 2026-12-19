//! Tóc dạng thẻ (XEM-5.2): lưới thẻ + ảnh sợi (`VlToc::anh_alpha`: A = độ trong, RGB = sắc độ sợi theo `soi`), shader `toc.wgsl`.
//!
//! Thứ tự / độ trong (lý do chọn): thẻ tóc chồng nhau dày, trộn alpha cần sắp từng tam giác sau → trước MỖI
//! KHUNG (cấp phát + ghi lại bộ đệm chỉ số, vẫn sai khi thẻ cắt nhau) và nhấp nháy khi xoay vì thứ tự nhảy.
//! Ở đây dùng **cắt alpha có khử răng cưa + alpha-to-coverage** (MSAA 4): alpha được làm sắc quanh ngưỡng 0,5
//! theo `fwidth` (mép mềm ≈ 1 px), độ phủ mẫu do phần cứng chia → KHÔNG phụ thuộc thứ tự vẽ, có ghi độ sâu,
//! nên xoay 360° không nhấp nháy. Vẽ ở lớp 1 (sau mọi vật đục, `bang_vl`), hai mặt (ống không loại mặt).
//!
//! Ánh sáng: Kajiya-Kay 2 vệt — hướng sợi = ∂p/∂v (dọc thẻ theo `v`) dựng từ đạo hàm màn hình; vệt chính dời theo
//! `lech_bong[0]`, vệt phụ (nhuốm màu tóc) theo `lech_bong[1]`; độ nhọn theo `nham`. Khuếch tán bọc (wrap) nhẹ.
//! Tham số vật: t0 = (mau.rgb, nham) · t1 = (lech_bong[0], lech_bong[1], soi, 0).
//! Thiếu ảnh alpha (None/id lạ) → alpha = 1 (thẻ đặc), không panic.

use crate::bang_vl::{MoTaVl, ThamSoVat};
use crate::kieu::{VatLieu, VlToc};
use crate::nhom_anh_vl::NHOM_2_ANH;

/// Mô tả ống của vật liệu này trong bảng `bang_vl::mo_ta`.
pub const MO_TA: MoTaVl = MoTaVl { ten: "toc_the", wgsl: include_str!("toc.wgsl"), dong_goi: dong_goi_toc, lop: 1, tron: None, ghi_sau: true, alpha_phu: true, nhom_1: Some(NHOM_2_ANH), vs: "vs_vl", fs: "fs" };

/// Số hữu hạn hoặc giá trị mặc định.
pub(crate) fn sach(x: f32, mac_dinh: f32) -> f32 {
    if x.is_finite() { x } else { mac_dinh }
}

/// `VlToc` → tham số vật (không cấp phát). Loại khác → tham số của `VlToc::default()`.
pub fn dong_goi_toc(vl: &VatLieu) -> ThamSoVat {
    let mac_dinh;
    let t = match vl {
        VatLieu::Toc(t) => t,
        _ => {
            mac_dinh = VlToc::default();
            &mac_dinh
        }
    };
    let [r, g, b] = t.mau.map(|x| sach(x, 0.0).max(0.0));
    let nham = sach(t.nham, 0.4).clamp(0.02, 1.0);
    let [l0, l1] = t.lech_bong.map(|x| sach(x, 0.0).clamp(-1.0, 1.0));
    [[r, g, b, nham], [l0, l1, sach(t.soi, 0.0).clamp(0.0, 1.0), 0.0], [0.0; 4], [0.0; 4]]
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn dong_goi_sach_so_hong() {
        let vl = VatLieu::Toc(VlToc { mau: [f32::NAN, 0.2, -1.0], anh_alpha: None, lech_bong: [f32::INFINITY, -0.1], nham: f32::NAN, ..VlToc::default() });
        let t = dong_goi_toc(&vl);
        assert_eq!(t[0], [0.0, 0.2, 0.0, 0.4]);
        assert_eq!(t[1], [0.0, -0.1, 0.0, 0.0]);
        assert_eq!(dong_goi_toc(&VatLieu::Don([1.0; 3])), dong_goi_toc(&VatLieu::Toc(VlToc::default())));
    }
}
