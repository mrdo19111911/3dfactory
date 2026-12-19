//! Nhóm 1 dùng chung cho tóc thẻ, vải, mắt (XEM-5.2/5.3/5.4): 2 ảnh theo `VatLieu::cac_anh()` + bộ lấy mẫu
//! (lặp, tuyến tính, mipmap, dị hướng ×`DI_HUONG`) + uniform cờ `vec4(có ảnh 0, có ảnh 1, 0, 0)`.
//!
//! WGSL tương ứng (mỗi shader tự khai):
//! ```wgsl
//! @group(1) @binding(0) var anh_0: texture_2d<f32>;
//! @group(1) @binding(1) var anh_1: texture_2d<f32>;
//! @group(1) @binding(2) var lay_mau: sampler;
//! @group(1) @binding(3) var<uniform> co_anh: vec4<f32>;
//! ```
//! Ảnh thiếu (None hoặc id không có trong kho) → ảnh 1×1 thay thế (GPU tự điền 0) + cờ 0 → shader dùng mặc định.
//! Nhóm chỉ dựng khi `cac_anh()` hoặc thế hệ kho ảnh đổi (`ve_vl`), nên các lần tạo ảnh thay/bộ lấy mẫu ở đây không chạy mỗi khung.

use crate::bang_vl::NhomRieng;
use crate::kho_anh::{AnhGpu, KhoAnh};
use crate::kieu::VatLieu;

/// Lọc dị hướng tối đa (cần lọc tuyến tính cả 3): hết vằn moiré khi nhìn chếch mặt có hoạ tiết.
pub const DI_HUONG: u16 = 16;

/// Mô tả nhóm 1 để đặt vào `MoTaVl::nhom_1`.
pub const NHOM_2_ANH: NhomRieng = NhomRieng { bo_cuc, nhom };

fn bo_cuc(may: &wgpu::Device) -> wgpu::BindGroupLayout {
    let fs = wgpu::ShaderStages::FRAGMENT;
    let anh = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: fs,
        ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
        count: None,
    };
    let lay = wgpu::BindGroupLayoutEntry { binding: 2, visibility: fs, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
    let co = wgpu::BindGroupLayoutEntry {
        binding: 3,
        visibility: fs,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(16) },
        count: None,
    };
    may.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("vl_2_anh"), entries: &[anh(0), anh(1), lay, co] })
}

/// Ảnh 1×1 thay thế (GPU tự điền 0); shader không đọc nó khi cờ = 0.
fn anh_thay(may: &wgpu::Device) -> wgpu::TextureView {
    let t = may.create_texture(&wgpu::TextureDescriptor {
        label: Some("vl_anh_thay"),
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

/// Uniform cờ, ghi lúc tạo (không cần hàng lệnh).
fn uniform_co(may: &wgpu::Device, co: [bool; 2]) -> wgpu::Buffer {
    let b = may.create_buffer(&wgpu::BufferDescriptor { label: Some("vl_co_anh"), size: 16, usage: wgpu::BufferUsages::UNIFORM, mapped_at_creation: true });
    {
        let mut v = b.get_mapped_range_mut(..).expect("bộ đệm vừa tạo đang ánh xạ");
        let c = [co[0] as u32 as f32, co[1] as u32 as f32, 0.0, 0.0];
        v.slice(..).copy_from_slice(bytemuck::cast_slice(&c));
    }
    b.unmap();
    b
}

fn nhom(may: &wgpu::Device, bc: &wgpu::BindGroupLayout, vl: &VatLieu, kho: &KhoAnh) -> wgpu::BindGroup {
    let [a, b] = vl.cac_anh().map(|id| id.and_then(|id| kho.lay(id)));
    let thay = (a.is_none() || b.is_none()).then(|| anh_thay(may));
    let nhin = |x: Option<&'_ AnhGpu>| -> wgpu::TextureView { x.map(|x| &x.nhin).or(thay.as_ref()).expect("có ảnh thay khi thiếu").clone() };
    let lay = may.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("vl_lay"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: DI_HUONG,
        ..Default::default()
    });
    let u = uniform_co(may, [a.is_some(), b.is_some()]);
    may.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("vl_2_anh"),
        layout: bc,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&nhin(a)) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&nhin(b)) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&lay) },
            wgpu::BindGroupEntry { binding: 3, resource: u.as_entire_binding() },
        ],
    })
}
