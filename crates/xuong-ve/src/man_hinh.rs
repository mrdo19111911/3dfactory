//! Mặt vẽ của cửa sổ (phần DUY NHẤT của thiết bị dính winit): tạo, đổi cỡ, lấy ảnh màn hình mỗi khung.

use std::sync::Arc;
use winit::window::Window;

use crate::tat_dinh::cau_hinh;
use crate::thiet_bi::Gpu;

pub struct ManHinh {
    pub cua_so: Arc<Window>,
    goc: wgpu::Instance,
    be_mat: wgpu::Surface<'static>,
    pub cau_hinh: wgpu::SurfaceConfiguration,
}

impl ManHinh {
    /// Mở mặt vẽ + thiết bị vẽ được lên nó.
    /// Windows, cửa sổ hiện: DX12 trước (Vulkan + vsync trên NVIDIA mất thiết bị sau vài giây — "Unexpected error
    /// variant"), Vulkan dự phòng. `WGPU_BACKEND` đặt thì theo nó; cửa sổ ẩn giữ backend cũ (ảnh chuẩn không đổi).
    pub fn moi(cua_so: Arc<Window>, man_hinh: winit::event_loop::OwnedDisplayHandle) -> Result<(Self, Gpu), String> {
        if cfg!(windows) && !cau_hinh().an_cua_so && std::env::var_os("WGPU_BACKEND").is_none() {
            match Self::mo(cua_so.clone(), man_hinh.clone(), Some(wgpu::Backends::DX12)) {
                Ok(v) => return Ok(v),
                Err(e) => eprintln!("xuong-ve: DX12 không dùng được ({e}) — thử backend mặc định"),
            }
        }
        Self::mo(cua_so, man_hinh, None)
    }

    fn mo(cua_so: Arc<Window>, man_hinh: winit::event_loop::OwnedDisplayHandle, backends: Option<wgpu::Backends>) -> Result<(Self, Gpu), String> {
        let mut mo_ta = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(man_hinh));
        if let Some(b) = backends {
            mo_ta.backends = b;
        }
        let goc = wgpu::Instance::new(mo_ta.with_env());
        let be_mat = goc.create_surface(cua_so.clone()).map_err(|e| format!("không tạo được mặt vẽ cho cửa sổ: {e}"))?;
        let gpu = Gpu::moi(&goc, Some(&be_mat))?;
        let co = cua_so.inner_size();
        let kha_nang = be_mat.get_capabilities(&gpu.card);
        // egui muốn đích dạng không-sRGB (tự mã hoá gamma); shader 3D của ta cũng tự mã hoá.
        let kieu = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm]
            .into_iter()
            .find(|k| kha_nang.formats.contains(k))
            .ok_or_else(|| format!("mặt vẽ của {} không hỗ trợ Bgra8Unorm/Rgba8Unorm (có: {:?})", gpu.ten, kha_nang.formats))?;
        let mut ch = be_mat
            .get_default_config(&gpu.card, co.width.max(1), co.height.max(1))
            .ok_or_else(|| format!("card {} không vẽ được lên cửa sổ này", gpu.ten))?;
        ch.format = kieu;
        ch.present_mode = if cau_hinh().khong_vsync { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
        be_mat.configure(&gpu.may, &ch);
        Ok((ManHinh { cua_so, goc, be_mat, cau_hinh: ch }, gpu))
    }

    pub fn kieu(&self) -> wgpu::TextureFormat {
        self.cau_hinh.format
    }

    pub fn co(&self) -> (u32, u32) {
        (self.cau_hinh.width, self.cau_hinh.height)
    }

    /// Cửa sổ đổi cỡ. Cỡ 0 (thu nhỏ) thì bỏ qua, giữ cấu hình cũ.
    pub fn doi_co(&mut self, may: &wgpu::Device, rong: u32, cao: u32) {
        if rong == 0 || cao == 0 || (rong, cao) == self.co() {
            return;
        }
        self.cau_hinh.width = rong;
        self.cau_hinh.height = cao;
        self.be_mat.configure(may, &self.cau_hinh);
    }

    /// Lấy ảnh màn hình để vẽ khung này. None = bỏ qua khung (bị che, hết giờ, hoặc vừa cấu hình lại).
    pub fn lay_khung(&mut self, may: &wgpu::Device) -> Result<Option<wgpu::SurfaceTexture>, String> {
        use wgpu::CurrentSurfaceTexture as K;
        match self.be_mat.get_current_texture() {
            K::Success(a) | K::Suboptimal(a) => Ok(Some(a)),
            K::Timeout | K::Occluded | K::Validation => Ok(None),
            K::Outdated => {
                self.be_mat.configure(may, &self.cau_hinh);
                Ok(None)
            }
            K::Lost => {
                self.be_mat = self.goc.create_surface(self.cua_so.clone()).map_err(|e| format!("mất mặt vẽ và không tạo lại được: {e}"))?;
                self.be_mat.configure(may, &self.cau_hinh);
                Ok(None)
            }
        }
    }
}
