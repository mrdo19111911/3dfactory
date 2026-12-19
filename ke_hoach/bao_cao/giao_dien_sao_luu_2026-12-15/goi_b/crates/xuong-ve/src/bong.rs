//! Bóng đổ của đèn chính (XEM-4.2): bản đồ độ sâu 2048² từ MỘT đèn hướng có cờ `bong`, lọc PCF 3×3 trong
//! `bong.wgsl` (`he_so_bong`). Đèn đổ bóng = đèn hợp lệ ĐẦU TIÊN có `bong` (đúng luật `den::dong_goi`); nếu đó là
//! đèn điểm, hoặc không có, hoặc hộp bao cảnh hỏng → KHÔNG vẽ lượt bóng nào, shader trả 1.
//!
//! Khung bóng (`khung_bong`, thuần CPU): chiếu trực giao theo hướng đèn, ôm khít 8 đỉnh hộp bao `Canh.hop` (+1 cm).
//! Không phụ thuộc máy quay → xoay máy không rung bóng; nửa cạnh làm tròn lên 1 cm và tâm bám theo ô texel →
//! hộp nhích nhỏ (vật động) không làm bóng "bơi" dưới một texel.
//! Chống mụn bóng: lệch theo độ dốc ở ống độ sâu (`luot_sau`) + dời điểm theo pháp tuyến/hướng đèn ~1,5 texel
//! + lệch hằng nhỏ khi so độ sâu (shader). Không cấp phát mỗi khung (danh sách vật đổ bóng dùng lại).

use crate::bang_vl::mo_ta;
use crate::den::{den_gpu, SO_DEN_TOI_DA};
use crate::kho_luoi::KhoLuoi;
use crate::kieu::{Canh, Den, IdLuoi, Mat4, Vec3};
use glam::Vec4;
use crate::luot_sau::{LuotSau, OngSau};

/// Cạnh bản đồ bóng (px).
pub const CO_BONG: u32 = 2048;
/// Lề quanh hộp bao (m).
const LE: f32 = 0.01;
/// Bước làm tròn nửa cạnh khung bóng (m).
const BUOC_NUA: f32 = 0.01;

/// Hướng ĐI (đơn vị) của đèn đổ bóng nếu đó là đèn hướng; luật chọn trùng `den::dong_goi`.
pub fn den_bong(den: &[Den]) -> Option<Vec3> {
    let mut n = 0usize;
    for d in den {
        if n == SO_DEN_TOI_DA {
            return None;
        }
        if den_gpu(d).is_none() {
            continue;
        }
        if d.bong {
            return if d.diem.is_none() { Some(d.huong.normalize()) } else { None };
        }
        n += 1;
    }
    None
}

/// Ma trận nhìn theo hướng `d` (đơn vị), gốc toạ độ ở gốc thế giới (tay phải, nhìn về −z; glam bản này
/// không có `look_to_rh` nên tự dựng như `may_quay`).
fn nhin_theo(d: Vec3) -> Mat4 {
    let len = if d.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    let phai = d.cross(len).normalize();
    let tren = phai.cross(d);
    Mat4::from_cols(
        Vec4::new(phai.x, tren.x, -d.x, 0.0),
        Vec4::new(phai.y, tren.y, -d.y, 0.0),
        Vec4::new(phai.z, tren.z, -d.z, 0.0),
        Vec4::W,
    )
}

/// Chiếu trực giao tay phải, độ sâu 0..1 (gần → 0): x ∈ [t, p], y ∈ [d, tr], khoảng cách nhìn ∈ [gan, xa].
fn truc_giao(t: f32, p: f32, d: f32, tr: f32, gan: f32, xa: f32) -> Mat4 {
    let (rx, ry, rz) = (1.0 / (p - t), 1.0 / (tr - d), 1.0 / (xa - gan));
    Mat4::from_cols(
        Vec4::new(2.0 * rx, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 2.0 * ry, 0.0, 0.0),
        Vec4::new(0.0, 0.0, -rz, 0.0),
        Vec4::new(-(p + t) * rx, -(tr + d) * ry, -gan * rz, 1.0),
    )
}

/// Khung chiếu trực giao theo hướng ĐI `huong` ôm khít hộp `hop`, ảnh `co × co`:
/// trả (chiếu × nhìn, cỡ một texel lớn nhất theo m). None = hướng/hộp hỏng.
pub fn khung_bong(huong: Vec3, hop: (Vec3, Vec3), co: u32) -> Option<(Mat4, f32)> {
    let (a, b) = hop;
    if !(huong.is_finite() && huong.length_squared() > 1e-12 && a.is_finite() && b.is_finite() && a.cmple(b).all()) || co == 0 {
        return None;
    }
    let nhin = nhin_theo(huong.normalize());
    let (mut nho, mut lon) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for i in 0..8 {
        let p = Vec3::new(if i & 1 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 4 == 0 { a.z } else { b.z });
        let q = nhin.transform_point3(p);
        nho = nho.min(q);
        lon = lon.max(q);
    }
    let nua = |k: f32| ((k * 0.5 + LE) / BUOC_NUA).ceil() * BUOC_NUA;
    let (nx, ny) = (nua(lon.x - nho.x), nua(lon.y - nho.y));
    let (tx, ty) = (2.0 * nx / co as f32, 2.0 * ny / co as f32);
    let cx = ((nho.x + lon.x) * 0.5 / tx).round() * tx;
    let cy = ((nho.y + lon.y) * 0.5 / ty).round() * ty;
    // nhìn về −z: gần = −lon.z, xa = −nho.z
    let chieu = truc_giao(cx - nx, cx + nx, cy - ny, cy + ny, -lon.z - LE, -nho.z + LE);
    Some((chieu * nhin, tx.max(ty)))
}

/// Bố cục nhóm 0 phần bóng (gắn 2 = `BongGpu`, 3 = bản đồ, 4 = bộ lấy mẫu so sánh) — cho `ve_vl::bo_cuc_nhom0`.
pub fn muc_bo_cuc() -> [wgpu::BindGroupLayoutEntry; 3] {
    let f = wgpu::ShaderStages::FRAGMENT;
    [
        wgpu::BindGroupLayoutEntry { binding: 2, visibility: f, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
        wgpu::BindGroupLayoutEntry { binding: 3, visibility: f, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
        wgpu::BindGroupLayoutEntry { binding: 4, visibility: f, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison), count: None },
    ]
}

/// Bản đồ bóng trên GPU. `BongGpu` (20 số): ma trận, rồi (bật, cỡ texel m, 1/co, 0).
pub struct BoBong {
    ong: OngSau,
    luot: LuotSau,
    u: wgpu::Buffer,
    lay: wgpu::Sampler,
    bat: bool,
    /// Vật đổ bóng khung này (đục, đang hiện) — dùng lại cho bóng tiếp xúc.
    ds: Vec<IdLuoi>,
}

impl BoBong {
    pub fn moi(may: &wgpu::Device) -> Self {
        let ong = OngSau::moi(may);
        let luot = LuotSau::moi(may, &ong, CO_BONG, "ban_do_bong");
        let u = may.create_buffer(&wgpu::BufferDescriptor { label: Some("bong_u"), size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let lay = may.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lay_bong"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        BoBong { ong, luot, u, lay, bat: false, ds: Vec::new() }
    }

    /// Các mục gắn 2, 3, 4 của nhóm 0 kiểu mới.
    pub fn muc_nhom0(&self) -> [wgpu::BindGroupEntry<'_>; 3] {
        [
            wgpu::BindGroupEntry { binding: 2, resource: self.u.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&self.luot.nhin) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&self.lay) },
        ]
    }

    /// Chọn đèn bóng, tính khung, ghi hằng; lập danh sách vật đổ bóng (không cấp phát khi cảnh ổn định).
    pub fn cap_nhat(&mut self, hang: &wgpu::Queue, canh: &Canh, kho: &KhoLuoi) {
        self.ds.clear();
        self.ds.extend(canh.vat.iter().filter(|v| v.hien && kho.lay(v.luoi).is_some() && mo_ta(&v.vat_lieu).ghi_sau).map(|v| v.luoi));
        let khung = den_bong(canh.den).and_then(|h| khung_bong(h, canh.hop, CO_BONG));
        let mut nhap = [0.0f32; 20];
        self.bat = khung.is_some() && !self.ds.is_empty();
        if let (Some((mt, texel)), true) = (khung, self.bat) {
            nhap[..16].copy_from_slice(&mt.to_cols_array());
            nhap[16..19].copy_from_slice(&[1.0, texel, 1.0 / CO_BONG as f32]);
            self.luot.dat(hang, &mt);
        }
        hang.write_buffer(&self.u, 0, bytemuck::cast_slice(&nhap));
    }

    /// Có vẽ lượt bóng ở khung này không.
    pub fn bat(&self) -> bool {
        self.bat
    }

    /// Vật đục đang hiện (đổ bóng) của khung này.
    pub fn vat(&self) -> &[IdLuoi] {
        &self.ds
    }

    /// Lượt vẽ bản đồ bóng — gọi TRƯỚC lượt vẽ cảnh; không có đèn bóng → không làm gì.
    pub fn ve(&self, lenh: &mut wgpu::CommandEncoder, kho: &KhoLuoi) {
        if self.bat {
            self.luot.ve(lenh, &self.ong, kho, &self.ds);
        }
    }
}
