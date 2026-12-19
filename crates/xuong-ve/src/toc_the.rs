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
pub const MO_TA: MoTaVl = MoTaVl { ten: "toc_the", wgsl: include_str!("toc.wgsl"), dong_goi: dong_goi_toc, lop: 1, tron: None, ghi_sau: true, alpha_phu: true, nhom_1: Some(NHOM_2_ANH), vs: "vs_vl", fs: "fs", luot_2: None };

/// G-12 (tóc danh mục, `VlToc::hai_luot`): ngưỡng alpha tách phần đặc / phần mép. `toc.wgsl` lặp lại cùng giá trị (có test).
pub const NGUONG_MEP: f32 = 0.5;

/// Lượt 1 "đặc": `a0 ≥ NGUONG_MEP` vẽ alpha 1, ghi độ sâu, không A2C, không trộn; kéo theo lượt 2 `MO_TA_MEP`.
pub const MO_TA_DAC: MoTaVl = MoTaVl { ten: "toc_dac", alpha_phu: false, fs: "fs_dac", luot_2: Some(&MO_TA_MEP), ..MO_TA };

/// Lượt 2 "mép" (lớp 2, sau mọi vật lớp 0, 1): `1/255 < a0 < NGUONG_MEP` trộn alpha thường với `alpha_mep(a0)`,
/// thử độ sâu, không ghi, không sắp theo độ sâu.
pub const MO_TA_MEP: MoTaVl = MoTaVl { ten: "toc_mep", lop: 2, tron: Some(TRON_MEP), ghi_sau: false, alpha_phu: false, fs: "fs_mep", ..MO_TA };

/// Hai ống của đường hai lượt (dựng sẵn `toc_dac`; nạp nóng dựng lại ống nào đã có).
pub const HAI_LUOT: [&MoTaVl; 2] = [&MO_TA_DAC, &MO_TA_MEP];

/// Mã đoạn vật liệu của ống hai lượt từ `toc` (= `toc.wgsl`, nhúng hoặc nạp nóng): giữ nguyên `toc`, thêm hàm
/// `to_toc` = CHÍNH thân `fs` (một nguồn tô/đèn; `fs` không đổi một byte ⇒ đường cũ và mốc B0 giữ) với hai chỗ đổi:
/// bỏ `discard` theo alpha làm sắc, trả `(màu đã tô, a0)`; rồi nối `toc_hai.wgsl` (`fs_dac`, `fs_mep`).
/// Không thấy mẫu (tệp nạp nóng đã sửa đầu/cuối `fs`) ⇒ không thêm ⇒ dựng ống lỗi "thiếu fs_dac" (nạp nóng bắt lỗi).
pub(crate) fn them_hai_luot(toc: &str) -> String {
    const DAU: &str = "@fragment\nfn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32> {";
    const BO: &str = "    if (a <= 0.0) {\n        discard;\n    }\n";
    const CUOI: &str = "return ra_man_a(s, a);";
    let Some(than) = toc.find(DAU).map(|i| &toc[i + DAU.len()..]).filter(|t| t.contains(BO) && t.contains(CUOI)) else {
        return toc.to_string();
    };
    let than = than.replacen(BO, "", 1).replacen(CUOI, "return vec4<f32>(s, a0);", 1);
    format!("{toc}\nfn to_toc(v: VaoVl, truoc: bool) -> vec4<f32> {{{than}\n{}", include_str!("toc_hai.wgsl"))
}

/// Màu: SrcAlpha / OneMinusSrcAlpha; alpha: One / OneMinusSrcAlpha.
const TRON_MEP: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
    alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add },
};

/// Độ trộn của lượt mép theo alpha mẫu `a0` (đúng như `fs_mep`): 0 khi `a0 ≤ 1/255` hoặc `a0 ≥ NGUONG_MEP` (mảnh bị bỏ;
/// phần ≥ ngưỡng thuộc lượt đặc, alpha 1), còn lại `a0 / NGUONG_MEP` (→ 1 tại ngưỡng: liên tục với lượt đặc).
pub fn alpha_mep(a0: f32) -> f32 {
    if a0 <= 1.0 / 255.0 || a0 >= NGUONG_MEP || a0.is_nan() { 0.0 } else { a0 / NGUONG_MEP }
}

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

    #[test]
    fn alpha_mep_lien_tuc_don_dieu() {
        assert_eq!(alpha_mep(0.0), 0.0);
        assert_eq!(alpha_mep(1.0 / 255.0), 0.0);
        assert!((alpha_mep(NGUONG_MEP - 1e-6) - 1.0).abs() < 1e-5, "liên tục tại ngưỡng (→ 1 = alpha của lượt đặc)");
        assert_eq!(alpha_mep(0.25), 0.5);
        let ds: Vec<f32> = (2..128).map(|i| alpha_mep(i as f32 / 255.0)).collect();
        assert!(ds.windows(2).all(|w| w[0] < w[1]), "đơn điệu tăng trong dải mép");
        assert_eq!(alpha_mep(NGUONG_MEP), 0.0, "≥ ngưỡng: thuộc lượt đặc");
    }

    #[test]
    fn hai_luot_dung_mo_ta_va_wgsl() {
        use crate::bang_vl::{ghep_wgsl, mo_ta};
        let m = mo_ta(&VatLieu::Toc(VlToc { hai_luot: true, ..VlToc::default() }));
        assert_eq!((m.ten, m.fs, m.lop, m.ghi_sau, m.alpha_phu, m.tron.is_none()), ("toc_dac", "fs_dac", 1, true, false, true));
        let m2 = m.luot_2.expect("lượt 2");
        assert_eq!((m2.ten, m2.fs, m2.lop, m2.ghi_sau, m2.alpha_phu, m2.luot_2.is_none()), ("toc_mep", "fs_mep", 2, false, false, true));
        assert_eq!(m2.tron, Some(TRON_MEP));
        let cu = mo_ta(&VatLieu::Toc(VlToc::default()));
        assert_eq!((cu.ten, cu.fs, cu.alpha_phu, cu.luot_2.is_none()), ("toc_the", "fs", true, true));
        let w = ghep_wgsl(m);
        assert!(w.contains("fn fs_dac(") && w.contains("fn fs_mep(") && w.contains("fn fs(") && w.contains("fn to_toc("));
        assert!(w.contains(&format!("const NGUONG_MEP: f32 = {NGUONG_MEP:?};")), "hằng WGSL phải trùng hằng Rust");
    }
}
