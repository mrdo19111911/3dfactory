//! Bảng đăng ký ống vật liệu kiểu mới (XEM-4.1): mỗi loại `VatLieu` → một `MoTaVl` (đoạn shader + cách đóng gói
//! tham số + cờ ống). `ve_vl::BoVatLieu` dựng ống LẦN ĐẦU gặp (theo `ten`) rồi giữ lại.
//!
//! CÁCH THÊM MỘT VẬT LIỆU (ví dụ da, XEM-3.3) — chỉ đụng file của mình:
//! 1. Viết `src/da.wgsl`: chỉ một `@fragment fn fs(v: VaoVl, @builtin(front_facing) truoc: bool) -> @location(0) vec4<f32>`.
//!    Có sẵn từ `chung.wgsl`: `u` (máy quay, `u.mat` = mắt), `anh_sang`, `phap_mat(v, truoc)`, `huong_mat(p)`,
//!    `anh_troi(n)`, `so_den()`, `tia_den(i, p, n)` (hướng + độ rọi, đã nhân bóng), `khuech_tan(p, n)`,
//!    `ra_man(mau_tuyen_tinh)` / `ra_man_a(mau, alpha)` (BẮT BUỘC dùng để ra màu: phơi sáng + ACES + sRGB).
//!    Tham số vật: `v.t0..v.t3` (4 × vec4, flat), `v.uv`, `v.the_gioi`, `v.phap`.
//! 2. Trong `src/vl_da.rs` thay `pub const MO_TA` (đã có sẵn bản tạm = `DON`):
//!    `MoTaVl { ten: "da", wgsl: include_str!("da.wgsl"), dong_goi: dong_goi_da, ..DON }` và viết
//!    `fn dong_goi_da(vl: &VatLieu) -> ThamSoVat` (xếp `VlDa` vào 16 số; KHÔNG cấp phát).
//! 3. Cần ảnh: đặt `nhom_1: Some(NhomRieng { bo_cuc, nhom })` — `bo_cuc` dựng bố cục nhóm 1 (ảnh + bộ lấy mẫu),
//!    `nhom` dựng nhóm cho một vật từ `KhoAnh` (`kho.lay(id)`). Nhóm được giữ, chỉ dựng lại khi `cac_anh()` đổi
//!    → mọi thứ phụ thuộc ảnh để ở nhóm 1, hằng số để ở `ThamSoVat`. WGSL khai `@group(1) @binding(k)`.
//! 4. Trong suốt / tóc thẻ: `lop: 1` (vẽ sau mọi vật lớp 0), `tron: Some(BlendState::…)`, `ghi_sau: false`,
//!    hoặc `alpha_phu: true` (alpha-to-coverage, MSAA 4).
//! 5. Test: `tests/<mục>.rs` vẽ qua `ve_ngoai` với `Canh.den` CÓ ĐÈN (cảnh không đèn = kiểu cũ màu đặc).
//! Không cần sửa `bang_vl.rs`, `ve_vl.rs`, `canh_ve.rs`. Bảng: Don → `DON`, Da → `vl_da`, Toc → `toc_the`,
//! Vai → `vl_vai`, Mat → `vl_mat`, Toc có `anh_alpha == Some(ANH_SOI)` → tóc sợi `vl_toc` (XEM-5.1; hàm đỉnh riêng qua `MoTaVl::vs`).

use crate::kho_anh::KhoAnh;
use crate::kieu::VatLieu;
use crate::mau_vat::mau_vat_lieu;
use crate::shader_nong::{chen_den, lay, tep_vl, NguonShader};

/// Tham số riêng của một vật: 4 × vec4 → `v.t0..v.t3` trong shader.
pub type ThamSoVat = [[f32; 4]; 4];

/// Nhóm gắn 1 riêng của vật liệu (ảnh, bộ lấy mẫu…).
#[derive(Clone, Copy)]
pub struct NhomRieng {
    /// Dựng bố cục nhóm 1 (gọi một lần khi dựng ống).
    pub bo_cuc: fn(&wgpu::Device) -> wgpu::BindGroupLayout,
    /// Dựng nhóm 1 cho một vật (gọi lại khi `VatLieu::cac_anh()` đổi). Ảnh thiếu → tự dùng ảnh thay thế.
    pub nhom: fn(&wgpu::Device, &wgpu::BindGroupLayout, &VatLieu, &KhoAnh) -> wgpu::BindGroup,
}

/// Mô tả một ống vật liệu.
#[derive(Clone, Copy)]
pub struct MoTaVl {
    /// Tên duy nhất — khoá giữ ống đã dựng.
    pub ten: &'static str,
    /// Đoạn shader riêng (chứa `fs`), ghép sau `chung.wgsl` + `bong.wgsl`.
    pub wgsl: &'static str,
    /// `VatLieu` → tham số vật (không cấp phát).
    pub dong_goi: fn(&VatLieu) -> ThamSoVat,
    /// Thứ tự vẽ: lớp nhỏ vẽ trước (0 = đục, 1 = trong suốt). Cùng lớp giữ thứ tự cảnh.
    pub lop: u8,
    /// Pha trộn màu; None = ghi đè.
    pub tron: Option<wgpu::BlendState>,
    /// Ghi độ sâu.
    pub ghi_sau: bool,
    /// Alpha-to-coverage (MSAA).
    pub alpha_phu: bool,
    pub nhom_1: Option<NhomRieng>,
    /// Tên hàm đỉnh / hàm mảnh trong `wgsl` ("vs_vl" của `chung.wgsl` / "fs"); tóc sợi dùng hàm đỉnh riêng.
    pub vs: &'static str,
    pub fs: &'static str,
    /// Lượt vẽ thứ hai của CÙNG vật (G-12 tóc hai lượt): `ve_vl` thêm một mục vẽ cùng tham số vật, ống dựng bằng cùng
    /// bố cục ống của lượt 1. None = một lượt.
    pub luot_2: Option<&'static MoTaVl>,
}

/// Albedo màu đặc (theo `mau_vat::mau_vat_lieu`) ở `t0.rgb`, `t0.a` = 1.
pub fn dong_goi_don(vl: &VatLieu) -> ThamSoVat {
    let [r, g, b] = mau_vat_lieu(vl);
    [[r, g, b, 1.0], [0.0; 4], [0.0; 4], [0.0; 4]]
}

/// Vật liệu mặc định: Lambert màu đặc (`don.wgsl`), đục.
pub const DON: MoTaVl = MoTaVl { ten: "don", wgsl: include_str!("don.wgsl"), dong_goi: dong_goi_don, lop: 0, tron: None, ghi_sau: true, alpha_phu: false, nhom_1: None, vs: "vs_vl", fs: "fs", luot_2: None };

/// Bảng đăng ký: loại vật liệu → mô tả ống.
pub fn mo_ta(vl: &VatLieu) -> &'static MoTaVl {
    match vl {
        VatLieu::Don(_) => &DON,
        VatLieu::Da(_) => &crate::vl_da::MO_TA,
        VatLieu::Toc(t) if t.anh_alpha == Some(crate::vat_lieu::ANH_SOI) => &crate::vl_toc::MO_TA,
        VatLieu::Toc(t) if t.hai_luot => &crate::toc_the::MO_TA_DAC,
        VatLieu::Toc(_) => &crate::toc_the::MO_TA,
        VatLieu::Vai(_) => &crate::vl_vai::MO_TA,
        VatLieu::Mat(_) => &crate::vl_mat::MO_TA,
    }
}

/// Mọi ống vật liệu một lượt (để dựng sẵn, `ve_vl::dung_san`; mốc B0 băm đúng các ống này). Ống hai lượt: `toc_the::HAI_LUOT`.
pub const TAT_CA: [&MoTaVl; 6] = [&DON, &crate::vl_da::MO_TA, &crate::vl_toc::MO_TA, &crate::toc_the::MO_TA, &crate::vl_vai::MO_TA, &crate::vl_mat::MO_TA];

/// Mã WGSL đủ của một ống: phần chung + bóng + đoạn vật liệu.
pub fn ghep_wgsl(m: &MoTaVl) -> String {
    ghep_wgsl_nguon(m, &NguonShader::new())
}

/// Như `ghep_wgsl` nhưng tệp nào có trong `nguon` (nạp nóng, `shader_nong`) thì dùng bản đó thay bản nhúng.
pub(crate) fn ghep_wgsl_nguon(m: &MoTaVl, nguon: &NguonShader) -> String {
    let vl = nguon.get(tep_vl(m)).map_or(m.wgsl, String::as_str);
    let vl = if crate::toc_the::HAI_LUOT.iter().any(|h| h.ten == m.ten) { crate::toc_the::them_hai_luot(vl) } else { vl.to_string() };
    chen_den(nguon, [lay(nguon, "chung"), lay(nguon, "bong"), &vl].join("\n"))
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::{VlDa, VlMat, VlToc, VlVai};

    #[test]
    fn moi_loai_co_mo_ta_va_ten_khac_nhau() {
        let ds = [VatLieu::Don([0.1; 3]), VatLieu::Da(VlDa::default()), VatLieu::Toc(VlToc::default()), VatLieu::Vai(VlVai::default()), VatLieu::Mat(VlMat::default()), VatLieu::Toc(VlToc { anh_alpha: Some(crate::vat_lieu::ANH_SOI), ..VlToc::default() })];
        let ten: Vec<_> = ds.iter().map(|v| mo_ta(v).ten).collect();
        for (i, t) in ten.iter().enumerate() {
            assert!(!ten[..i].contains(t), "tên ống trùng: {t}");
        }
        assert_eq!((mo_ta(&ds[0]).dong_goi)(&ds[0])[0], [0.1, 0.1, 0.1, 1.0]);
        assert!(ghep_wgsl(&DON).contains("fn fs(") && ghep_wgsl(&DON).contains("fn he_so_bong("));
    }
}
