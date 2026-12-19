//! Bảng Thông tin (GD-3.1, từ `xuong-xem/src/bang/muc_chung.rs`): tên tệp, trạng thái, số đỉnh/tam giác/xương/
//! nút gạt/hoạt ảnh, số xương mỗi đỉnh, ms gắn da, đường tệp nhật ký từng bước. Chỉ hiện, KHÔNG phát lệnh.
use crate::kieu::{Bang, Lenh, XemThongTin};
use egui::{CollapsingHeader, Grid};

#[derive(Clone, Debug, Default)]
pub struct BangThongTin {
    /// Đóng sẵn khi vẽ lần đầu (bố cục chung); bảng chạy riêng để `false`.
    pub dong_san: bool,
}

impl Bang for BangThongTin {
    type Xem = XemThongTin;

    fn ten(&self) -> &'static str {
        "thong_tin"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemThongTin, _ra: &mut Vec<Lenh>) {
        CollapsingHeader::new("Thông tin").id_salt("thong_tin").default_open(!self.dong_san).show(ui, |ui| {
            ui.label(if xem.tep.is_empty() { "(chưa mở tệp)" } else { xem.tep.as_str() });
            if !xem.trang_thai.is_empty() {
                ui.weak(&xem.trang_thai);
            }
            Grid::new("luoi_thong_tin").num_columns(2).spacing([12.0, 2.0]).show(ui, |ui| {
                for (ten, so) in [
                    ("Đỉnh", xem.so_dinh),
                    ("Tam giác", xem.so_tam),
                    ("Xương", xem.so_xuong),
                    ("Nút gạt", xem.so_nut_gat),
                    ("Hoạt ảnh", xem.so_hoat_anh),
                ] {
                    ui.label(ten);
                    ui.label(so.to_string());
                    ui.end_row();
                }
            });
            ui.label(format!("Nhiều nhất {} xương mỗi đỉnh", xem.xuong_moi_dinh));
            ui.label(format!("Gắn da {:.2} ms", xem.ms_gan_da));
            if let Some(p) = xuong_nhat_ky::duong() {
                ui.label(format!("Nhật ký: {}", p.display())); // nhật ký từng bước (N-4); chưa mở / tắt → không có dòng
            }
        });
    }
}
