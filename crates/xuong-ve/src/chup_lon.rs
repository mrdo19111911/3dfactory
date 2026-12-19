//! Chụp PNG cỡ tuỳ ý (tới 3840×2160 và hơn, giới hạn là `max_texture_dimension_2d` của card) ngoài màn hình
//! (XEM-7.1). Hai đường, cùng mã vẽ `BoVeGpu`:
//! - Không cửa sổ: `chup_png(u, rộng, cao, máy, dt, đường)` = `ve_ngoai` + ghi PNG (trả cả ảnh để so).
//! - Trong vòng cửa sổ (`XUONG_XEM_CHUP=*.png`): `chup_bo_ve` vẽ bộ vẽ của cửa sổ vào ảnh đích RIÊNG cỡ
//!   `XUONG_XEM_CO` (không có thì cỡ vùng 3D) với máy quay tỉ lệ rộng/cao đó — không phụ thuộc cỡ cửa sổ thật
//!   (hệ điều hành có thể không cho cửa sổ 4K).

use std::path::Path;

use crate::canh_ve::BoVeGpu;
use crate::chup::AnhChup;
use crate::kieu::{AnhRgba8, MayQuay, UngDung};
use crate::ngoai_man::ve_ngoai;
use crate::thiet_bi::DichVe;

/// Đường dẫn có đuôi `.png` (không phân biệt hoa thường).
pub fn la_png(duong: &Path) -> bool {
    duong.extension().is_some_and(|d| d.eq_ignore_ascii_case("png"))
}

/// Mã hoá PNG (qua `xuong-anh`) và ghi ra file.
pub fn ghi_png(a: &AnhRgba8, duong: &Path) -> Result<(), String> {
    let tep = xuong_anh::png::ghi_png(a).map_err(|e| format!("không mã hoá được PNG: {e:?}"))?;
    std::fs::write(duong, tep).map_err(|e| format!("không ghi được ảnh chụp {}: {e}", duong.display()))
}

/// Chạy một khung của `u`, vẽ ngoài màn hình cỡ `rong × cao` rồi ghi PNG ra `duong`. Trả ảnh đã ghi.
pub fn chup_png(u: &mut dyn UngDung, rong: u32, cao: u32, may: &MayQuay, dt: f32, duong: &Path) -> Result<AnhRgba8, String> {
    let a = ve_ngoai(u, rong, cao, may, dt)?;
    ghi_png(&a, duong)?;
    Ok(a)
}

/// Vẽ cảnh ĐÃ đưa lên GPU (`bv.cap_nhat` của khung vừa vẽ) vào ảnh `co` riêng rồi ghi PNG ra `duong`.
/// `kieu` = kiểu ảnh đích mà ống dẫn của `bv` được dịch cho. Đổi hằng máy quay của `bv`: khung sau
/// `cap_nhat` ghi lại như thường. Gọi SAU khi đã nộp lệnh của khung cửa sổ.
pub fn chup_bo_ve(
    may: &wgpu::Device,
    hang: &wgpu::Queue,
    bv: &BoVeGpu,
    cam: &MayQuay,
    co: (u32, u32),
    kieu: wgpu::TextureFormat,
    duong: &Path,
) -> Result<(), String> {
    let (rong, cao) = co;
    let toi_da = may.limits().max_texture_dimension_2d;
    if rong == 0 || cao == 0 || rong > toi_da || cao > toi_da {
        return Err(format!("chụp PNG: cỡ {rong}×{cao} không hợp lệ (1..={toi_da} mỗi cạnh)"));
    }
    let mut cam = cam.clone();
    cam.ti_le = rong as f32 / cao as f32;
    bv.dat_may(&cam);
    let (dich, anh) = (DichVe::moi(may, rong, cao, kieu), AnhChup::moi(may, rong, cao, kieu));
    let mut lenh = may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("chup_lon") });
    bv.ve_vao(&mut lenh, &dich, &anh.nhin, [0, 0, rong, cao]);
    hang.submit([lenh.finish()]);
    anh.luu(may, hang, duong)
}
