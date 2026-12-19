//! Quay dãy ảnh TRONG vòng cửa sổ (`XUONG_XEM_QUAY=<thư mục>;<fps>;<giây>`, XEM-7.2). `Vong` chỉ cần:
//! `dt(k)` thay dt đồng hồ, `chup(...)` sau khi nộp lệnh của khung, `het()` để thoát. Ảnh vẽ từ bộ vẽ của cửa sổ
//! vào ảnh đích RIÊNG cỡ `XUONG_XEM_CO` (không có thì cỡ vùng 3D) như `chup_lon::chup_bo_ve`, đọc về rồi giao
//! luồng phụ nén + ghi.

use std::path::PathBuf;

use crate::canh_ve::BoVeGpu;
use crate::chup::AnhChup;
use crate::kieu::{AnhRgba8, MayQuay};
use crate::quay::{chuan_bi_thu_muc, dt_khung, so_khung, CauHinhQuay};
use crate::quay_ghi::{so_luong_ghi_mac_dinh, BoGhi};
use crate::thiet_bi::DichVe;

/// Trạng thái quay của một cửa sổ.
pub struct QuayCuaSo {
    c: CauHinhQuay,
    tep: Vec<PathBuf>,
    /// Số ảnh đã quay.
    pub da_quay: u32,
    ghi: Option<BoGhi>,
    /// Ảnh đích theo cỡ gần nhất (dựng lại chỉ khi đổi cỡ).
    dich: Option<(DichVe, AnhChup)>,
}

impl QuayCuaSo {
    /// Kiểm cấu hình + chuẩn bị thư mục (tạo nếu chưa có; có ảnh trùng tên → lỗi, không ghi đè).
    pub fn moi(c: &CauHinhQuay) -> Result<Self, String> {
        let n = so_khung(c.fps, c.giay)?;
        let tep = chuan_bi_thu_muc(&c.thu_muc, n)?;
        let ghi = Some(BoGhi::moi(so_luong_ghi_mac_dinh()));
        Ok(QuayCuaSo { c: c.clone(), tep, da_quay: 0, ghi, dich: None })
    }

    /// dt của khung sắp vẽ.
    pub fn dt(&self) -> f32 {
        dt_khung(self.da_quay + 1, self.c.fps)
    }

    /// Đã quay đủ.
    pub fn het(&self) -> bool {
        self.da_quay as usize >= self.tep.len()
    }

    /// Khung sắp vẽ là khung quay cuối.
    pub fn khung_cuoi(&self) -> bool {
        self.da_quay as usize + 1 >= self.tep.len()
    }

    /// Vẽ cảnh ĐÃ đưa lên GPU vào ảnh `co`, đọc về, giao luồng ghi. Ảnh cuối → chờ ghi xong hết.
    pub fn chup(&mut self, may: &wgpu::Device, hang: &wgpu::Queue, bv: &BoVeGpu, cam: &MayQuay, co: (u32, u32), kieu: wgpu::TextureFormat) -> Result<(), String> {
        let Some(duong) = self.tep.get(self.da_quay as usize).cloned() else { return Ok(()) };
        let (rong, cao) = co;
        let toi_da = may.limits().max_texture_dimension_2d;
        if rong == 0 || cao == 0 || rong > toi_da || cao > toi_da {
            return Err(format!("quay: cỡ {rong}×{cao} không hợp lệ (1..={toi_da} mỗi cạnh)"));
        }
        if self.dich.as_ref().is_none_or(|(d, a)| (a.rong, a.cao) != (rong, cao) || d.kieu != kieu) {
            self.dich = Some((DichVe::moi(may, rong, cao, kieu), AnhChup::moi(may, rong, cao, kieu)));
        }
        let (dich, anh) = self.dich.as_ref().expect("vừa dựng");
        let mut cam = cam.clone();
        cam.ti_le = rong as f32 / cao as f32;
        bv.dat_may(&cam);
        let mut lenh = may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("quay") });
        bv.ve_vao(&mut lenh, dich, &anh.nhin, [0, 0, rong, cao]);
        hang.submit([lenh.finish()]);
        let rgb = anh.doc_rgb(may, hang)?;
        let dl = rgb.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
        let ghi = self.ghi.as_mut().ok_or("quay: bộ ghi đã đóng")?;
        ghi.ghi(AnhRgba8 { rong, cao, dl, srgb: true }, duong)?;
        self.da_quay += 1;
        if self.het() {
            self.ghi.take().map_or(Ok(()), BoGhi::xong)?;
            eprintln!("xuong-ve: đã quay {} ảnh vào {}", self.da_quay, self.c.thu_muc.display());
        }
        Ok(())
    }
}
