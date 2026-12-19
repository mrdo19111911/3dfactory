//! Dải trên (G3): nút [Mở…] [Lưu] [Hoàn tác] [Làm lại] [Xuất GLB…] [Xuất VRM…] → `LenhXem::MoTep/Luu/HoanTac/LamLai/Xuat` (Hoàn tác mờ khi `xem.thong_tin.so_buoc_lui` = 0, Làm lại mờ khi `so_buoc_toi` = 0), rồi chữ trạng thái và lỗi mới
//! (`xem.de_dung`). Lỗi mới = "lời dễ hiểu\nchi tiết gốc": dòng đầu hiện đỏ, phần còn lại hiện khi rê chuột.
use crate::cai_dat::NUT_XUAT;
use crate::kieu::{Bang, Lenh, LenhXem, XemBoCuc};
use crate::vi_tri::ViTri;
use egui::{Color32, Label, RichText};

#[derive(Clone, Debug, Default)]
pub struct BangThanhTren {
    /// Ô các nút theo chữ trên nút (khung vừa vẽ).
    pub vi_tri: ViTri,
}

impl Bang for BangThanhTren {
    type Xem = XemBoCuc;

    fn ten(&self) -> &'static str {
        "thanh_tren"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemBoCuc, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        let d = &xem.de_dung;
        // cửa sổ đủ rộng: hộp Ánh sáng nổi đè góc phải thanh này → chừa chỗ cho nó (chữ trạng thái / lỗi bị cắt bằng "…")
        let cho = if ui.ctx().content_rect().width() >= crate::goc_nhin_noi::RONG_NOI_MIN { crate::goc_nhin_noi::CHO_ANH_SANG } else { 0.0 };
        ui.horizontal_wrapped(|ui| {
            ui.set_max_width((ui.max_rect().width() - cho).max(0.0));
            let mut nut = |ui: &mut egui::Ui, chu: &'static str, l: LenhXem, bat: bool| {
                let r = ui.add_enabled(bat, egui::Button::new(chu));
                self.vi_tri.ghi(chu, r.rect);
                if r.clicked() {
                    ra.push(Lenh::Xem(l));
                }
            };
            nut(ui, "Mở…", LenhXem::MoTep, true);
            nut(ui, "Lưu", LenhXem::Luu, true);
            nut(ui, "Hoàn tác", LenhXem::HoanTac, xem.thong_tin.so_buoc_lui > 0);
            nut(ui, "Làm lại", LenhXem::LamLai, xem.thong_tin.so_buoc_toi > 0);
            for (chu, dang) in NUT_XUAT {
                nut(ui, chu, LenhXem::Xuat(dang), true);
            }
            ui.separator();
            if d.dang_tinh {
                ui.spinner();
            }
            let tt = if d.trang_thai.is_empty() { "Sẵn sàng" } else { d.trang_thai.as_str() };
            ui.add(Label::new(tt).truncate());
            if let Some(l) = &d.loi_moi {
                let (loi, chi_tiet) = l.split_once('\n').unwrap_or((l.as_str(), ""));
                ui.separator();
                let r = ui.add(Label::new(RichText::new(format!("⚠ {loi}")).color(Color32::from_rgb(230, 80, 70))).truncate());
                if !chi_tiet.is_empty() {
                    r.on_hover_text(chi_tiet);
                }
            }
        });
    }
}
