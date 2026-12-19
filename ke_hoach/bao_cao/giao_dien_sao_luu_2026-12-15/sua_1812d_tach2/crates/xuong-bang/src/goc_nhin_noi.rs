//! Phần của bảng Góc nhìn không chiếm chỗ của dải: hộp chọn "Ánh sáng" + nút "Chỉnh đèn" (cửa sổ rộng ≥ `RONG_NOI_MIN`: Ui con đặt đè
//! góc phải thanh trên cùng, thanh trên chừa `CHO_ANH_SANG`; hẹp hơn: nằm trong dải) và chú giải thang màu Lệch pháp tuyến
//! (egui::Area không bắt chuột, góc trái-trên vùng 3D). Vẫn được `BangGocNhin::ve` gọi nên interface không đổi.
use crate::goc_nhin::BangGocNhin;
use crate::kieu::{Lenh, LenhXem, XemGocNhin};
use egui::{Align, Area, Button, Color32, Frame, Id, Layout, Order, Popup, PopupCloseBehavior};

const LE: f32 = 8.0;
/// Cửa sổ rộng từ mức này thì hộp Ánh sáng nổi ở thanh trên cùng; hẹp hơn thì nằm trong dải (không đè nút Xuất…).
pub const RONG_NOI_MIN: f32 = 1000.0;
/// Chỗ thanh trên chừa ở mép phải cho hộp Ánh sáng nổi (cả lề).
pub const CHO_ANH_SANG: f32 = 360.0;

/// Cửa sổ quá hẹp để hộp Ánh sáng nổi ở thanh trên: hộp phải nằm trong dải.
pub(crate) fn hop_trong_dai(ui: &egui::Ui) -> bool {
    ui.ctx().content_rect().width() < RONG_NOI_MIN
}

impl BangGocNhin {
    /// Hộp "Ánh sáng" khi cửa sổ đủ rộng (`!hop_trong_dai`): Ui con xếp phải→trái đặt đè lên góc phải thanh trên cùng (cao
    /// `ui.max_rect().top() − lề` của dải), canh giữa theo chiều dọc. Thanh trên chừa sẵn chỗ (`CHO_ANH_SANG`). Cửa sổ hẹp:
    /// hộp nằm trong dải (`ve_hop_anh_sang` được gọi từ `BangGocNhin::ve`), hàm này không làm gì.
    pub(crate) fn ve_anh_sang(&mut self, ui: &mut egui::Ui, xem: &XemGocNhin, ra: &mut Vec<Lenh>) {
        if hop_trong_dai(ui) {
            return;
        }
        let man = ui.ctx().content_rect();
        let tren = ui.max_rect().top() - Frame::side_top_panel(ui.style()).inner_margin.topf();
        // dải đứng một mình (không có thanh trên): neo vào chính dải
        let cy = if tren >= 8.0 { tren / 2.0 } else { ui.max_rect().top() + 12.0 };
        let vung = egui::Rect::from_min_max(egui::pos2(man.right() - LE - CHO_ANH_SANG, cy - 15.0), egui::pos2(man.right() - LE, cy + 15.0));
        let mut con = ui.new_child(egui::UiBuilder::new().max_rect(vung).layout(Layout::right_to_left(Align::Center)));
        con.set_clip_rect(man);
        self.ve_hop_anh_sang(&mut con, xem, ra);
    }

    /// Hộp chọn "Ánh sáng: …" + nút "Chỉnh đèn" (chỉ khi gói đèn khai tham số), vẽ vào `con` theo bố cục của nó.
    pub(crate) fn ve_hop_anh_sang(&mut self, con: &mut egui::Ui, xem: &XemGocNhin, ra: &mut Vec<Lenh>) {
        let mut mo = false;
        if !xem.tham_so.is_empty() {
            let r = con.add(Button::new("Chỉnh đèn").small());
            self.vi_tri.ghi("Chỉnh đèn", r.rect);
            Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                mo = true;
                self.tham_so.ve(ui, &xem.tham_so, ra);
            });
        }
        let ten = xem.ds_anh_sang.iter().find(|(m, _)| *m == xem.anh_sang).map_or(xem.anh_sang.as_str(), |(_, t)| t);
        let chu = format!("Ánh sáng: {ten}");
        let r = egui::ComboBox::from_id_salt("goc_nhin_anh_sang").selected_text(chu).show_ui(con, |ui| {
            for (ma, ten) in &xem.ds_anh_sang {
                let dang = *ma == xem.anh_sang;
                let r = ui.selectable_label(dang, ten.as_str());
                self.o_anh_sang.push((ten.clone(), r.rect));
                if r.clicked() && !dang {
                    ra.push(Lenh::Xem(LenhXem::AnhSang(ma.clone())));
                }
            }
        });
        self.vi_tri.ghi("Ánh sáng", r.response.rect);
        // popup đóng / hết tham số ⇒ chấm dứt lần kéo dở
        if !mo {
            self.tham_so.dung_keo(ra);
        }
    }

    /// Chú giải thang màu: dải ô màu (log, e 0,001…1) + e và góc θ = acos(1 − e/2) ở hai đầu và giữa; xám = không xác định.
    /// Nổi ở góc trái-trên vùng 3D, ngay dưới dải (`day` = mép dưới dải), nền mờ nhẹ, không bắt chuột.
    pub(crate) fn ve_chu_giai(&mut self, ui: &egui::Ui, mau: &[[u8; 3]]) {
        let m = Frame::side_top_panel(ui.style()).inner_margin;
        let day = ui.min_rect().bottom() + m.bottomf();
        let pos = egui::pos2(ui.max_rect().left() - m.leftf() + LE, day + LE);
        let ctx = ui.ctx().clone();
        let r = Area::new(Id::unique("goc_nhin_chu_giai")).order(Order::Middle).interactable(false).fixed_pos(pos).show(&ctx, |ui| {
            Frame::NONE.fill(Color32::from_black_alpha(130)).inner_margin(4.0).corner_radius(3.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rong, cao) = (6.0, 12.0);
                    let (_, vung) = ui.allocate_space(egui::vec2(rong * mau.len() as f32, cao));
                    for (i, m) in mau.iter().enumerate() {
                        let o = egui::Rect::from_min_size(vung.min + egui::vec2(rong * i as f32, 0.0), egui::vec2(rong, cao));
                        ui.painter().rect_filled(o, 0.0, Color32::from_rgb(m[0], m[1], m[2]));
                    }
                    ui.small("e 0,001 (θ 1,8°) · 0,03 (10°) · 1 (60°) · xám: không xác định");
                });
            });
        });
        self.vi_tri.ghi("Chú giải thang màu", r.response.rect);
    }
}
