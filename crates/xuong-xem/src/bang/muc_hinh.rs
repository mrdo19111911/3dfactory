//! Mục 4: nút gạt hình dáng. Mỗi nút gạt một hàng: ô "tự tay" + thanh trượt 0..1 + tên (chữ nhỏ).
use super::{khop_loc, ThongTin, TrangThai};
use crate::kieu::NhanVat;
use egui::{CollapsingHeader, RichText, ScrollArea, Slider, TextEdit, Ui};

/// Chiều cao tối đa của vùng cuộn danh sách nút gạt.
const CAO_DANH_SACH: f32 = 260.0;

pub(super) fn nut_gat(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai, tin: &ThongTin) {
    let so_tay = tt.hinh_tay.iter().filter(|v| v.is_some()).count();
    let tieu_de = if so_tay > 0 { format!("Nút gạt ({so_tay} tự tay)") } else { "Nút gạt".to_owned() };
    CollapsingHeader::new(tieu_de).id_salt("muc_nut_gat").default_open(nv.hinh.len() <= 12).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut tt.loc_hinh).hint_text("lọc theo tên").desired_width(120.0));
            if ui.small_button("xoá lọc").clicked() {
                tt.loc_hinh.clear();
            }
        });
        if ui.add_enabled(so_tay > 0, egui::Button::new("Trả hết về hoạt ảnh")).clicked() {
            tt.hinh_tay.iter_mut().for_each(|v| *v = None);
        }
        let loc = tt.loc_hinh.to_lowercase();
        let hien: Vec<usize> = (0..nv.hinh.len()).filter(|&k| khop_loc(&nv.hinh[k].ten, &loc)).collect();
        if hien.is_empty() {
            ui.weak("Không có nút gạt nào khớp.");
            return;
        }
        ui.spacing_mut().slider_width = 80.0;
        ui.spacing_mut().item_spacing.y = 2.0;
        let cao_hang = ui.spacing().interact_size.y;
        ScrollArea::vertical().id_salt("cuon_nut_gat").max_height(CAO_DANH_SACH).auto_shrink([false, true]).show_rows(
            ui,
            cao_hang,
            hien.len(),
            |ui, khoang| {
                for &k in &hien[khoang] {
                    hang(ui, nv, tt, tin, k);
                }
            },
        );
    });
}

/// Một hàng nút gạt. Đánh dấu ô = chỉnh tay (Some), bỏ dấu = theo hoạt ảnh (None); kéo thanh thì tự thành Some.
fn hang(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai, tin: &ThongTin, k: usize) {
    let dang_hien = tin.hinh_hien.get(k).copied().unwrap_or(0.0);
    ui.push_id(k, |ui| {
        ui.horizontal(|ui| {
            let mut tu_tay = tt.hinh_tay[k].is_some();
            if ui.checkbox(&mut tu_tay, "").on_hover_text("Tự tay (bỏ dấu để theo hoạt ảnh)").changed() {
                tt.hinh_tay[k] = tu_tay.then_some(dang_hien.clamp(0.0, 1.0));
            }
            let truoc = tt.hinh_tay[k].unwrap_or(dang_hien);
            let mut v = truoc;
            let r = ui.add(Slider::new(&mut v, 0.0..=1.0).fixed_decimals(2));
            // Slider tự làm tròn 2 chữ số (và ép vào 0..1) rồi báo `changed` dù không ai đụng: với nút gạt đang
            // theo hoạt ảnh, chỉ nhận khi người dùng kéo thật hoặc giá trị lệch hơn mức làm tròn.
            let that = tt.hinh_tay[k].is_some() || r.dragged() || (v - truoc.clamp(0.0, 1.0)).abs() > 0.0051;
            if r.changed() && that {
                tt.hinh_tay[k] = Some(v);
            }
            let ten = RichText::new(&nv.hinh[k].ten).small();
            let ten = if tt.hinh_tay[k].is_some() { ten.strong() } else { ten };
            ui.add(egui::Label::new(ten).truncate());
        });
    });
}
