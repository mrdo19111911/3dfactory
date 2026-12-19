//! Nửa VẼ của `BoVeGpu` (lượt vẽ, nền, sàn, vật, đoạn) — con của `canh_ve` để dùng được các trường riêng.

use super::*;
use crate::ong_dan::{CANH, DOAN, MAT, NEN, SAN};
use crate::thiet_bi::DichVe;

impl BoVeGpu {
    /// Vẽ cảnh vào một lượt vẽ đã mở (viewport/scissor do người gọi đặt).
    pub fn ve(&self, luot: &mut wgpu::RenderPass<'_>) {
        if self.kieu_moi {
            // kiểu mới: nền + sàn tông ACES/sRGB, nhận đèn/bóng (XEM-4.3) — trừ `NEN_KIEM_CU` (nền/sàn đường cũ); rồi vật
            if self.bo_nen.cu() {
                self.ve_nen_cu(luot);
            } else {
                self.bo_nen.ve(luot, self.vl.nhom0().1);
            }
            self.vl.ve(luot, &self.kho);
            luot.set_bind_group(0, &self.nhom, &[]);
            return self.ve_phu(luot);
        }
        self.ve_nen_cu(luot);
        let Some((mau, _)) = &self.mau else { return self.ve_doan(luot) };
        self.ve_mau(luot, mau);
        self.ve_phu(luot);
    }

    /// Nền dải gamma 2,2 + lưới sàn của đường cũ (sau lời gọi nhóm 0 = `Chung`).
    fn ve_nen_cu(&self, luot: &mut wgpu::RenderPass<'_>) {
        luot.set_bind_group(0, &self.nhom, &[]);
        if self.nen.dai.is_some() {
            luot.set_pipeline(&self.ong[NEN]);
            luot.draw(0..3, 0..1);
        }
        if self.co_san {
            luot.set_pipeline(&self.ong[SAN]);
            self.san.ve(luot);
        }
    }

    /// Phần chung hai kiểu sau mặt vật: cạnh khung dây, đoạn.
    fn ve_phu(&self, luot: &mut wgpu::RenderPass<'_>) {
        if self.khung_day {
            luot.set_pipeline(&self.ong[CANH]);
            for l in self.ds.iter().filter_map(|id| self.kho.lay(*id)) {
                let Some((c, n)) = l.canh.as_ref().filter(|c| c.1 > 0) else { continue };
                luot.set_vertex_buffer(0, l.vi_tri.slice(..));
                luot.set_index_buffer(c.slice(..), wgpu::IndexFormat::Uint32);
                luot.draw_indexed(0..*n, 0, 0..1);
            }
        }
        self.ve_doan(luot);
    }

    /// Kiểu cũ: mặt các vật màu đặc (vật thứ i dùng màu thể hiện i).
    fn ve_mau(&self, luot: &mut wgpu::RenderPass<'_>, mau: &wgpu::Buffer) {
        luot.set_pipeline(&self.ong[MAT]);
        luot.set_vertex_buffer(2, mau.slice(..));
        for (i, l) in self.ds.iter().enumerate().filter_map(|(i, id)| Some((i as u32, self.kho.lay(*id)?))) {
            let Some(ch) = &l.chi_so else { continue };
            luot.set_vertex_buffer(0, l.vi_tri.slice(..));
            luot.set_vertex_buffer(1, l.phap.slice(..));
            luot.set_index_buffer(ch.slice(..), wgpu::IndexFormat::Uint32);
            luot.draw_indexed(0..l.so_chi_so, 0, i..i + 1);
        }
    }

    fn ve_doan(&self, luot: &mut wgpu::RenderPass<'_>) {
        luot.set_pipeline(&self.ong[DOAN]);
        self.doan.ve(luot);
    }

    /// Mở lượt vẽ: xoá nền cả ảnh, vẽ cảnh MSAA trong `vung` = [x, y, rộng, cao] px, gộp xuống `dich_anh`.
    pub fn ve_vao(&self, lenh: &mut wgpu::CommandEncoder, dich: &DichVe, dich_anh: &wgpu::TextureView, vung: [u32; 4]) {
        if self.kieu_moi {
            // lượt độ sâu trước lượt cảnh: bản đồ bóng (chỉ khi có đèn bóng) + ảnh tiếp xúc (chỉ khi có sàn)
            self.vl.bong.ve(lenh, &self.kho);
            self.bo_nen.ve_tiep_xuc(lenh, &self.kho, self.vl.bong.vat());
        }
        let [r, g, b] = self.nen.xoa;
        let mut luot = lenh.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("canh_3d"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &dich.mau_msaa,
                depth_slice: None,
                resolve_target: Some(dich_anh),
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: 1.0 }), store: wgpu::StoreOp::Discard },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &dich.sau,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let [x, y, w, h] = vung;
        // chiều cao vùng vẽ (px) cho shader tóc sợi (`Chung.mat.w`, ô đệm trống; shader khác không đọc)
        // HẠN CHẾ: `Chung.mat.w` là một giá trị cho cả lần nộp; hai `ve_vao` khác chiều cao trong cùng một lần nộp sẽ ghi đè nhau (tóc sợi lấy chiều cao của lần ghi sau).
        self.hang.write_buffer(&self.chung, 19 * 4, bytemuck::bytes_of(&(h as f32)));
        luot.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
        luot.set_scissor_rect(x, y, w, h);
        self.ve(&mut luot);
    }
}
