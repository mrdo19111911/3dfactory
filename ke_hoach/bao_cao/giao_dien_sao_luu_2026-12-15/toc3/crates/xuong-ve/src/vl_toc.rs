//! Vật liệu tóc SỢI trên GPU (XEM-5.1): `VlToc { anh_alpha: Some(ANH_SOI), .. }`, shader `toc_soi.wgsl`.
//! (Tóc thẻ XEM-5.2 ở `toc_the.rs` + `toc.wgsl`; hai loại dùng chung kiểu `VlToc`, chọn bằng `ANH_SOI` ở `bang_vl::mo_ta`.)
//!
//! Cách vẽ: mỗi sợi là dải 2 đỉnh/điểm (`toc_soi_luoi::luoi_soi`, uv.x = ± NỬA bề rộng sợi tính bằng mét), hàm đỉnh RIÊNG
//! `vs_soi` dời hai mép về hai phía của (hướng sợi × hướng tới mắt) → dải luôn quay mặt về máy, không cần sắp thứ tự;
//! thon dần về ngọn nhưng KHÔNG hẹp hơn 1 điểm ảnh (chiều cao vùng vẽ do `BoVeGpu::ve_vao` ghi vào `Chung.mat.w`; chưa
//! có thì coi 800); phần hẹp hơn được bù bằng độ trong → mật độ sợi giữ đúng khi xa. Độ trong qua alpha-to-coverage
//! (MSAA 4): không cần sắp xếp, có ghi độ sâu, lớp 1.
//! Ánh sáng: Kajiya-Kay 2 vệt (chính + phụ nhuốm màu tóc) + khuếch tán KK pha trụ tròn; quy ước đèn như vật liệu khác.
//! Tham số vật (giống tóc thẻ): t0 = (mau.rgb, nham) · t1 = (lech_bong[0], lech_bong[1], 0, 0).
//! Dữ liệu sợi thật chưa có (TOC chưa có nguồn tóc sợi): test dùng sợi GIẢ (`toc_soi_luoi::soi_gia`).

use crate::bang_vl::{MoTaVl, DON};
use crate::toc_the::dong_goi_toc;

/// Mô tả ống của vật liệu này trong bảng `bang_vl::mo_ta`.
pub const MO_TA: MoTaVl = MoTaVl { ten: "toc_soi", wgsl: include_str!("toc_soi.wgsl"), dong_goi: dong_goi_toc, lop: 1, alpha_phu: true, vs: "vs_soi", fs: "fs_soi", ..DON };

#[cfg(test)]
mod thu {
    use crate::kieu::{VatLieu, VlToc, ANH_SOI};

    #[test]
    fn chon_dung_ong_theo_anh_soi() {
        let soi = VatLieu::Toc(VlToc { anh_alpha: Some(ANH_SOI), ..VlToc::default() });
        assert_eq!(crate::bang_vl::mo_ta(&soi).ten, "toc_soi");
        assert_eq!(crate::bang_vl::mo_ta(&VatLieu::Toc(VlToc::default())).ten, "toc_the");
        assert_eq!(soi.cac_anh(), [None, None], "ANH_SOI không phải ảnh thật");
    }
}
