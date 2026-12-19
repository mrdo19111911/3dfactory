//! Một khung hình: egui → `UngDung::khung` → cập nhật GPU → vẽ 3D → vẽ egui → (chụp) → hiện.
//! Kèm chế độ kiểm tự động / chụp tất định qua bộ biến môi trường `XUONG_XEM_*` (bảng ở doc đầu `ve/mod.rs`).

use super::canh::{Canh, MAU_TROI};
use super::chup::AnhChup;
use super::dong_ho::DongHo;
use super::giao_dien::GiaoDien;
use super::may_quay::MayQuay;
use super::tat_dinh::cau_hinh;
use super::thiet_bi::ThietBi;
use crate::kieu::{LenhCam, UngDung};
use std::path::PathBuf;

pub struct Vong {
    pub tb: ThietBi,
    pub gd: GiaoDien,
    pub may_quay: MayQuay,
    /// Vùng nhìn 3D (x, y, rộng, cao) điểm ảnh vật lý = cửa sổ trừ bảng egui; cập nhật mỗi khung.
    pub vung: [u32; 4],
    canh: Canh,
    ung_dung: Box<dyn UngDung>,
    tieu_de: String,
    dong_ho: DongHo,
    chup: Option<PathBuf>,
    /// `XUONG_XEM_GOC`: góc đặt ngay khi có lưới (rồi người dùng xoay tự do); `da_dat_goc` = đã đặt.
    goc: Option<LenhCam>,
    da_dat_goc: bool,
    /// `XUONG_XEM_AN_BANG`: không gọi `giao_dien` → không có bảng, vùng 3D = cả cửa sổ.
    an_bang: bool,
}

impl Vong {
    pub fn moi(tb: ThietBi, ung_dung: Box<dyn UngDung>, tieu_de: String) -> Self {
        let c = cau_hinh();
        let (gd, canh, dong_ho) = (GiaoDien::moi(&tb), Canh::moi(&tb), DongHo::moi(c));
        let (chup, goc, an_bang) = (c.chup.clone(), c.goc, c.an_bang);
        Vong { tb, gd, canh, may_quay: MayQuay::default(), vung: [0, 0, 1, 1], ung_dung, tieu_de, dong_ho, chup, goc, da_dat_goc: false, an_bang }
    }

    /// Vẽ cảnh 3D (MSAA, gộp xuống `dich`) rồi egui đè lên.
    fn ve_vao(&self, lenh: &mut wgpu::CommandEncoder, dich: &wgpu::TextureView) {
        {
            let mut luot = lenh.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("canh_3d"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.tb.mau_msaa,
                    depth_slice: None,
                    resolve_target: Some(dich),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(MAU_TROI), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.tb.sau,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            // cảnh 3D chỉ vẽ trong phần không bị bảng che (nền trời vẫn tô cả khung)
            let [x, y, w, h] = self.vung;
            luot.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
            luot.set_scissor_rect(x, y, w, h);
            self.canh.ve(&mut luot);
        }
        let luot = lenh.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("egui"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dich,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        self.gd.ve(&mut luot.forget_lifetime());
    }

    /// Chạy một khung hình. Trả `Ok(false)` khi đến lúc tự thoát.
    pub fn khung(&mut self) -> Result<bool, String> {
        let (dt, het_gio) = self.dong_ho.buoc();

        let co = self.tb.cua_so.inner_size();
        if co.width == 0 || co.height == 0 {
            // đang thu nhỏ: không vẽ, nghỉ một nhịp để khỏi quay vòng hết CPU
            std::thread::sleep(std::time::Duration::from_millis(30));
            return Ok(!het_gio);
        }
        self.tb.doi_co(co.width, co.height);

        let mut lenh = self.tb.may.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("khung") });
        let mut cac_lenh = self.gd.chay(&self.tb, &mut *self.ung_dung, &mut lenh, self.an_bang);
        let tieu_de = self.ung_dung.tieu_de();
        if tieu_de != self.tieu_de {
            self.tb.cua_so.set_title(&tieu_de);
            self.tieu_de = tieu_de;
        }
        {
            let k = self.ung_dung.khung(dt);
            let (rong, cao) = self.tb.co();
            self.vung = self.gd.vung_3d(rong, cao);
            self.may_quay.ti_le = self.vung[2] as f32 / self.vung[3].max(1) as f32;
            let dat_lai = self.may_quay.tu_dong(!k.dinh.is_empty(), k.the_he, k.hop);
            if let Some(g) = self.goc.filter(|_| dat_lai || !self.da_dat_goc) {
                self.may_quay.lenh(g, k.hop);
                self.da_dat_goc = true;
            }
            if let Some(l) = k.lenh_cam {
                self.may_quay.lenh(l, k.hop);
            }
            self.canh.cap_nhat(&self.tb, &k, &self.may_quay);
        }

        let man = self.tb.lay_khung()?;
        if let Some(m) = &man {
            self.ve_vao(&mut lenh, &m.texture.create_view(&wgpu::TextureViewDescriptor::default()));
        }
        let den_luc_chup = self.dong_ho.den_luc_chup(het_gio);
        self.dong_ho.so_khung += 1;
        let anh = (self.chup.is_some() && den_luc_chup).then(|| AnhChup::moi(&self.tb));
        if let Some(a) = &anh {
            self.ve_vao(&mut lenh, &a.nhin);
        }
        cac_lenh.push(lenh.finish());
        self.tb.hang.submit(cac_lenh);
        if let Some((a, duong)) = anh.as_ref().and_then(|a| Some((a, self.chup.take()?))) {
            a.luu(&self.tb, &duong)?;
            eprintln!("xuong-xem: đã chụp khung {} ra {}", self.dong_ho.so_khung, duong.display());
        }
        if let Some(m) = man {
            self.tb.cua_so.pre_present_notify();
            self.tb.hang.present(m);
        }
        Ok(!het_gio)
    }

    /// Dòng tóm tắt in lúc thoát (card, số khung, tốc độ).
    pub fn tom_tat(&self) -> String {
        // tính tới khung cuối, không kể thời gian đóng cửa sổ
        let (n, giay) = (self.dong_ho.so_khung, self.dong_ho.giay_that().max(1e-3));
        format!("xuong-xem: {} — {} khung trong {:.2} s = {:.1} khung/giây", self.tb.ten, n, giay, n as f32 / giay)
    }
}
