//! Thiết bị wgpu + mặt vẽ của cửa sổ + ảnh MSAA và ảnh độ sâu (đổi cỡ theo cửa sổ).

use std::sync::Arc;
use winit::window::Window;

pub const SO_MAU: u32 = 4;
pub const KIEU_SAU: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub struct ThietBi {
    pub cua_so: Arc<Window>,
    goc: wgpu::Instance,
    be_mat: wgpu::Surface<'static>,
    pub may: wgpu::Device,
    pub hang: wgpu::Queue,
    pub cau_hinh: wgpu::SurfaceConfiguration,
    /// Ảnh màu nhiều mẫu (vẽ 3D vào đây rồi gộp xuống đích).
    pub mau_msaa: wgpu::TextureView,
    pub sau: wgpu::TextureView,
    /// Tên card + backend được chọn (để in ra / báo cáo).
    pub ten: String,
}

fn anh_phu(may: &wgpu::Device, c: &wgpu::SurfaceConfiguration, kieu: wgpu::TextureFormat, nhan: &str) -> wgpu::TextureView {
    let anh = may.create_texture(&wgpu::TextureDescriptor {
        label: Some(nhan),
        size: wgpu::Extent3d { width: c.width.max(1), height: c.height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: SO_MAU,
        dimension: wgpu::TextureDimension::D2,
        format: kieu,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    anh.create_view(&wgpu::TextureViewDescriptor::default())
}

impl ThietBi {
    pub fn moi(cua_so: Arc<Window>, man_hinh: winit::event_loop::OwnedDisplayHandle) -> Result<Self, String> {
        let goc = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(man_hinh)));
        let be_mat = goc.create_surface(cua_so.clone()).map_err(|e| format!("không tạo được mặt vẽ cho cửa sổ: {e}"))?;
        let card = pollster::block_on(goc.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&be_mat),
            ..Default::default()
        }))
        .map_err(|e| format!("không tìm thấy card đồ hoạ phù hợp: {e}"))?;
        let tt = card.get_info();
        let ten = format!("{} ({:?})", tt.name, tt.backend);
        let (may, hang) = pollster::block_on(card.request_device(&wgpu::DeviceDescriptor { label: Some("xuong-xem"), ..Default::default() }))
            .map_err(|e| format!("card {ten} không mở được thiết bị: {e}"))?;

        let co = cua_so.inner_size();
        let kha_nang = be_mat.get_capabilities(&card);
        // egui muốn đích dạng không-sRGB (tự mã hoá gamma); shader 3D của ta cũng tự mã hoá.
        let kieu = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm]
            .into_iter()
            .find(|k| kha_nang.formats.contains(k))
            .ok_or_else(|| format!("mặt vẽ của {ten} không hỗ trợ Bgra8Unorm/Rgba8Unorm (có: {:?})", kha_nang.formats))?;
        let mut cau_hinh = be_mat
            .get_default_config(&card, co.width.max(1), co.height.max(1))
            .ok_or_else(|| format!("card {ten} không vẽ được lên cửa sổ này"))?;
        cau_hinh.format = kieu;
        cau_hinh.present_mode = if super::tat_dinh::cau_hinh().khong_vsync { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
        be_mat.configure(&may, &cau_hinh);
        let mau_msaa = anh_phu(&may, &cau_hinh, kieu, "mau_msaa");
        let sau = anh_phu(&may, &cau_hinh, KIEU_SAU, "do_sau");
        Ok(ThietBi { cua_so, goc, be_mat, may, hang, cau_hinh, mau_msaa, sau, ten })
    }

    pub fn kieu(&self) -> wgpu::TextureFormat {
        self.cau_hinh.format
    }

    pub fn co(&self) -> (u32, u32) {
        (self.cau_hinh.width, self.cau_hinh.height)
    }

    /// Cửa sổ đổi cỡ. Cỡ 0 (thu nhỏ) thì bỏ qua, giữ cấu hình cũ.
    pub fn doi_co(&mut self, rong: u32, cao: u32) {
        if rong == 0 || cao == 0 || (rong, cao) == self.co() {
            return;
        }
        self.cau_hinh.width = rong;
        self.cau_hinh.height = cao;
        self.be_mat.configure(&self.may, &self.cau_hinh);
        self.mau_msaa = anh_phu(&self.may, &self.cau_hinh, self.cau_hinh.format, "mau_msaa");
        self.sau = anh_phu(&self.may, &self.cau_hinh, KIEU_SAU, "do_sau");
    }

    /// Lấy ảnh màn hình để vẽ khung này. None = bỏ qua khung (bị che, hết giờ, hoặc vừa cấu hình lại).
    pub fn lay_khung(&mut self) -> Result<Option<wgpu::SurfaceTexture>, String> {
        use wgpu::CurrentSurfaceTexture as K;
        match self.be_mat.get_current_texture() {
            K::Success(a) | K::Suboptimal(a) => Ok(Some(a)),
            K::Timeout | K::Occluded | K::Validation => Ok(None),
            K::Outdated => {
                self.be_mat.configure(&self.may, &self.cau_hinh);
                Ok(None)
            }
            K::Lost => {
                self.be_mat = self.goc.create_surface(self.cua_so.clone()).map_err(|e| format!("mất mặt vẽ và không tạo lại được: {e}"))?;
                self.be_mat.configure(&self.may, &self.cau_hinh);
                Ok(None)
            }
        }
    }
}
