//! Vật liệu da trên GPU (`VlDa`, XEM-3.3), shader `da.wgsl`:
//! - ảnh màu (sRGB) × `mau_goc`; ảnh pháp tuyến không gian tiếp tuyến (khung tiếp tuyến dựng trong shader từ
//!   đạo hàm màn hình của vị trí + uv — bộ đệm đỉnh chưa có tiếp tuyến; bitang theo +∂p/∂v như glTF Sample Viewer);
//! - phản xạ gương GGX (nhám = `nham`, F0 = 0,028 của da), khuếch tán tán xạ dưới da kiểu rẻ: bảng tiền tích phân
//!   theo độ cong (`bang`) tra MỖI KÊNH với bán kính ρ_c = `ban_kinh_tan_xa` · `tan_xa`_c / max(`tan_xa`)
//!   + bọc sáng (wrap) nhẹ tỉ lệ ρ_c. `ban_kinh_tan_xa` = 0 → Lambert + GGX thường.
//!
//! Tham số vật (`ThamSoVat`): t0 = (mau_goc.rgb, nham) · t1 = (ρ_c / ban_kinh theo kênh, ban_kinh) · t2, t3 = 0.
//! Nhóm 1: ảnh màu, ảnh pháp, bộ lấy mẫu, uniform {cờ (có ảnh màu, có ảnh pháp, A_TOI_DA, 0), bảng}.
//! Ảnh thiếu (None hoặc id không có trong kho) → ảnh 1×1 thay thế + cờ 0 → shader dùng mặc định (màu = mau_goc,
//! pháp = pháp tuyến đỉnh): không panic, không ảnh hồng. Nhóm dựng lại khi `cac_anh()` hoặc thế hệ kho ảnh đổi
//! (`ve_vl`): ảnh nạp/thay/bỏ SAU khi nhóm đã dựng được dùng ngay từ khung kế tiếp.

#[path = "vl_da_bang.rs"]
pub mod bang;

use crate::bang_vl::{MoTaVl, NhomRieng, ThamSoVat, DON};
use crate::kho_anh::KhoAnh;
use crate::kieu::VatLieu;

/// Mô tả ống của vật liệu này trong bảng `bang_vl::mo_ta`.
pub const MO_TA: MoTaVl = MoTaVl { ten: "da", wgsl: include_str!("da.wgsl"), dong_goi: dong_goi_da, nhom_1: Some(NhomRieng { bo_cuc: bo_cuc_da, nhom: nhom_da }), ..DON };

/// Cỡ uniform nhóm 1 (byte): 1 vec4 cờ + bảng.
pub const CO_UNIFORM: u64 = (1 + bang::SO_VEC4 as u64) * 16;

fn sach(x: f32, mac_dinh: f32) -> f32 {
    if x.is_finite() { x } else { mac_dinh }
}

/// `VlDa` → tham số vật (không cấp phát). Loại khác → tham số của `VlDa::default()`.
pub fn dong_goi_da(vl: &VatLieu) -> ThamSoVat {
    let mac_dinh;
    let d = match vl {
        VatLieu::Da(d) => d,
        _ => {
            mac_dinh = crate::kieu::VlDa::default();
            &mac_dinh
        }
    };
    let [r, g, b] = d.mau_goc.map(|x| sach(x, 0.0).max(0.0));
    let nham = sach(d.nham, 0.5).clamp(0.03, 1.0);
    let tx = d.tan_xa.map(|x| sach(x, 0.0).max(0.0));
    let lon = tx[0].max(tx[1]).max(tx[2]);
    let bk = sach(d.ban_kinh_tan_xa, 0.0).max(0.0);
    let (s, bk) = if lon > 0.0 && bk > 0.0 { (tx.map(|x| x / lon), bk) } else { ([0.0; 3], 0.0) };
    [[r, g, b, nham], [s[0], s[1], s[2], bk], [0.0; 4], [0.0; 4]]
}

fn bo_cuc_da(may: &wgpu::Device) -> wgpu::BindGroupLayout {
    let fs = wgpu::ShaderStages::FRAGMENT;
    let anh = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: fs,
        ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
        count: None,
    };
    let lay = wgpu::BindGroupLayoutEntry { binding: 2, visibility: fs, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
    let bang = wgpu::BindGroupLayoutEntry {
        binding: 3,
        visibility: fs,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(CO_UNIFORM) },
        count: None,
    };
    may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("da_nhom1"), entries: &[anh(0), anh(1), lay, bang] })
}

/// Ảnh 1×1 thay thế (GPU tự điền 0); shader không đọc nó khi cờ = 0.
fn anh_thay(may: &wgpu::Device) -> wgpu::TextureView {
    let t = may.create_texture(&wgpu::TextureDescriptor {
        label: Some("da_anh_thay"),
        size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    t.create_view(&wgpu::TextureViewDescriptor::default())
}

/// Uniform cờ + bảng, ghi lúc tạo (không cần hàng lệnh).
fn uniform_da(may: &wgpu::Device, co_mau: bool, co_phap: bool) -> wgpu::Buffer {
    let b = may.create_buffer(&wgpu::BufferDescriptor { label: Some("da_bang"), size: CO_UNIFORM, usage: wgpu::BufferUsages::UNIFORM, mapped_at_creation: true });
    {
        let mut v = b.get_mapped_range_mut(..).expect("bộ đệm vừa tạo đang ánh xạ");
        let co = [co_mau as u32 as f32, co_phap as u32 as f32, bang::A_TOI_DA, 0.0];
        v.slice(..16).copy_from_slice(bytemuck::cast_slice(&co));
        v.slice(16..).copy_from_slice(bytemuck::cast_slice(bang::bang()));
    }
    b.unmap();
    b
}

fn nhom_da(may: &wgpu::Device, bc: &wgpu::BindGroupLayout, vl: &VatLieu, kho: &KhoAnh) -> wgpu::BindGroup {
    let [m, p] = vl.cac_anh();
    let (am, ap) = (m.and_then(|id| kho.lay(id)), p.and_then(|id| kho.lay(id)));
    let thay = (am.is_none() || ap.is_none()).then(|| anh_thay(may));
    fn chon<'a>(a: Option<&'a crate::kho_anh::AnhGpu>, thay: &'a Option<wgpu::TextureView>) -> &'a wgpu::TextureView {
        a.map(|a| &a.nhin).or(thay.as_ref()).expect("có ảnh thay khi thiếu")
    }
    let nhin = |a| chon(a, &thay);
    let lay = may.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("da_lay"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: crate::nhom_anh_vl::DI_HUONG,
        ..Default::default()
    });
    let u = uniform_da(may, am.is_some(), ap.is_some());
    may.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("da_nhom1"),
        layout: bc,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(nhin(am)) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(nhin(ap)) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&lay) },
            wgpu::BindGroupEntry { binding: 3, resource: u.as_entire_binding() },
        ],
    })
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::VlDa;

    #[test]
    fn dong_goi_va_hang_so_khop_shader() {
        let t = dong_goi_da(&VatLieu::Da(VlDa::default()));
        assert_eq!(t[0], [0.8, 0.6, 0.5, 0.5]);
        assert_eq!(t[1], [1.0, 0.3 / 0.9, 0.2 / 0.9, 0.005]);
        let tat = dong_goi_da(&VatLieu::Da(VlDa { ban_kinh_tan_xa: 0.0, nham: f32::NAN, ..VlDa::default() }));
        assert_eq!((tat[1], tat[0][3]), ([0.0; 4], 0.5));
        let w = include_str!("da.wgsl");
        assert!(w.contains(&format!("const DA_W: u32 = {}u;", bang::BANG_RONG)));
        assert!(w.contains(&format!("const DA_H: u32 = {}u;", bang::BANG_CAO)));
        assert!(w.contains(&format!("array<vec4<f32>, {}>", bang::SO_VEC4)));
    }
}
