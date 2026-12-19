//! Thiết bị wgpu KHÔNG dính cửa sổ: `Gpu` (adapter → device + queue) và `DichVe` (ảnh MSAA + độ sâu theo cỡ).
//! Cửa sổ dùng `Gpu::moi(goc, Some(&be_mat))` (xem `man_hinh.rs`); ngoài màn hình (XEM-2.1, test) dùng
//! `Gpu::ngoai_man()`. Mặt vẽ/ảnh đích luôn là Unorm (không sRGB): shader tự mã hoá gamma như crate cũ.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Số lỗi wgpu không bắt (validation, hết bộ nhớ…) từ lúc chạy — mọi thiết bị cộng lại.
static SO_LOI_GPU: AtomicU64 = AtomicU64::new(0);

/// Số lỗi wgpu không bắt đã gặp (mỗi lỗi đã in một dòng stderr). Test có thể đòi = 0.
pub fn so_loi_gpu() -> u64 {
    SO_LOI_GPU.load(Ordering::Relaxed)
}

static MAT_THIET_BI: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Lý do mất thiết bị wgpu (nếu đã mất): vòng khung kiểm trước khi vẽ để thoát có lỗi thay vì panic trong egui-wgpu.
pub fn mat_thiet_bi() -> Option<&'static str> {
    MAT_THIET_BI.get().map(String::as_str)
}

/// Số mẫu MSAA của cảnh 3D.
pub const SO_MAU: u32 = 4;
pub const KIEU_SAU: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Kiểu ảnh đích khi vẽ ngoài màn hình (cửa sổ thì theo mặt vẽ, thường là Bgra8Unorm).
pub const KIEU_NGOAI_MAN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Thiết bị đã mở: dùng chung cho cửa sổ và ngoài màn hình.
pub struct Gpu {
    pub card: wgpu::Adapter,
    pub may: wgpu::Device,
    pub hang: wgpu::Queue,
    /// Tên card + backend được chọn (để in ra / báo cáo).
    pub ten: String,
}

impl Gpu {
    /// Chọn card mạnh (vẽ được lên `be_mat` nếu có) rồi mở thiết bị.
    pub fn moi(goc: &wgpu::Instance, be_mat: Option<&wgpu::Surface<'_>>) -> Result<Self, String> {
        let card = pollster::block_on(goc.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: be_mat,
            ..Default::default()
        }))
        .map_err(|e| format!("không tìm thấy card đồ hoạ phù hợp: {e}"))?;
        let tt = card.get_info();
        let ten = format!("{} ({:?})", tt.name, tt.backend);
        let (may, hang) = pollster::block_on(card.request_device(&wgpu::DeviceDescriptor { label: Some("xuong-ve"), ..Default::default() }))
            .map_err(|e| format!("card {ten} không mở được thiết bị: {e}"))?;
        // mặc định wgpu panic khi có lỗi validation → in thông điệp rõ (kèm tên card) và đếm, không sập
        let ten_loi = ten.clone();
        may.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            SO_LOI_GPU.fetch_add(1, Ordering::Relaxed);
            eprintln!("xuong-ve: LỖI wgpu trên {ten_loi}: {e}");
        }));
        // mất thiết bị wgpu KHÔNG báo qua on_uncaptured_error → in lý do (trước đây chết im ở egui-wgpu)
        let ten_mat = ten.clone();
        may.set_device_lost_callback(move |ly_do, tin| {
            SO_LOI_GPU.fetch_add(1, Ordering::Relaxed);
            let _ = MAT_THIET_BI.set(format!("mất thiết bị đồ hoạ trên {ten_mat}: {ly_do:?} {tin}"));
            eprintln!("xuong-ve: MẤT THIẾT BỊ wgpu trên {ten_mat}: {ly_do:?} {tin}");
        });
        Ok(Gpu { card, may, hang, ten })
    }

    /// Thiết bị không cần cửa sổ (backend theo biến môi trường `WGPU_BACKEND` nếu có).
    pub fn ngoai_man() -> Result<Self, String> {
        let goc = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        Self::moi(&goc, None)
    }
}

/// Ảnh nhiều mẫu (màu + độ sâu) cỡ `rong × cao` để vẽ cảnh 3D rồi gộp xuống ảnh đích.
pub struct DichVe {
    pub mau_msaa: wgpu::TextureView,
    pub sau: wgpu::TextureView,
    pub rong: u32,
    pub cao: u32,
    pub kieu: wgpu::TextureFormat,
}

fn anh_phu(may: &wgpu::Device, rong: u32, cao: u32, kieu: wgpu::TextureFormat, nhan: &str) -> wgpu::TextureView {
    let anh = may.create_texture(&wgpu::TextureDescriptor {
        label: Some(nhan),
        size: wgpu::Extent3d { width: rong.max(1), height: cao.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: SO_MAU,
        dimension: wgpu::TextureDimension::D2,
        format: kieu,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    anh.create_view(&wgpu::TextureViewDescriptor::default())
}

impl DichVe {
    pub fn moi(may: &wgpu::Device, rong: u32, cao: u32, kieu: wgpu::TextureFormat) -> Self {
        let (rong, cao) = (rong.max(1), cao.max(1));
        DichVe { mau_msaa: anh_phu(may, rong, cao, kieu, "mau_msaa"), sau: anh_phu(may, rong, cao, KIEU_SAU, "do_sau"), rong, cao, kieu }
    }

    /// Dựng lại nếu cỡ khác (cỡ 0 thì bỏ qua).
    pub fn doi_co(&mut self, may: &wgpu::Device, rong: u32, cao: u32) {
        if rong == 0 || cao == 0 || (rong, cao) == (self.rong, self.cao) {
            return;
        }
        *self = DichVe::moi(may, rong, cao, self.kieu);
    }
}
