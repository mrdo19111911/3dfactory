//! Mục 5: cây xương (thụt lề theo cha–con, gập mở, chỉ vẽ các hàng đang thấy) và 3 thanh xoay tay.
use super::{khop_loc, TrangThai};
use crate::kieu::NhanVat;
use egui::{Button, CollapsingHeader, RichText, ScrollArea, Slider, TextEdit, Ui};

const CAO_CAY: f32 = 280.0;
const THUT: f32 = 10.0;
const RONG_NUT: f32 = 14.0;

/// Một hàng của cây: (chỉ số xương, độ sâu, có con không).
type Hang = (usize, usize, bool);

/// Danh sách con của từng xương, và các xương gốc (không cha hoặc cha không hợp lệ).
fn cay_con(nv: &NhanVat) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut con = vec![Vec::new(); nv.xuong.len()];
    let mut goc = Vec::new();
    for (i, x) in nv.xuong.iter().enumerate() {
        match x.cha {
            Some(c) if c < i => con[c].push(i),
            _ => goc.push(i),
        }
    }
    (con, goc)
}

/// Các hàng cần hiện. Không lọc: đi cây theo chiều sâu, bỏ con cháu của xương đang gập.
/// Có lọc: danh sách phẳng những xương khớp tên.
pub(super) fn hang_hien(nv: &NhanVat, gap: &[bool], loc_thuong: &str) -> Vec<Hang> {
    let (con, goc) = cay_con(nv);
    if !loc_thuong.is_empty() {
        return (0..nv.xuong.len()).filter(|&i| khop_loc(&nv.xuong[i].ten, loc_thuong)).map(|i| (i, 0, false)).collect();
    }
    let mut ra = Vec::with_capacity(nv.xuong.len());
    let mut cho: Vec<(usize, usize)> = goc.iter().rev().map(|&i| (i, 0)).collect();
    while let Some((i, sau)) = cho.pop() {
        ra.push((i, sau, !con[i].is_empty()));
        if !gap.get(i).copied().unwrap_or(false) {
            cho.extend(con[i].iter().rev().map(|&c| (c, sau + 1)));
        }
    }
    ra
}

pub(super) fn xuong(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai) {
    let so_xoay = tt.xoay_tay.iter().filter(|g| **g != [0.0; 3]).count();
    let tieu_de = if so_xoay > 0 { format!("Xương ({so_xoay} đã xoay)") } else { "Xương".to_owned() };
    CollapsingHeader::new(tieu_de).id_salt("muc_xuong").default_open(true).show(ui, |ui| {
        // xuống dòng khi bảng hẹp, để hàng này không đẩy bảng nở ra
        ui.horizontal_wrapped(|ui| {
            ui.add(TextEdit::singleline(&mut tt.loc_ten).hint_text("lọc theo tên").desired_width(110.0));
            if ui.small_button("xoá lọc").clicked() {
                tt.loc_ten.clear();
            }
            if ui.small_button("mở hết").clicked() {
                tt.xuong_gap.iter_mut().for_each(|g| *g = false);
            }
            if ui.small_button("gập hết").clicked() {
                tt.xuong_gap.iter_mut().for_each(|g| *g = true);
            }
        });
        cay(ui, nv, tt);
        ui.separator();
        xoay_tay(ui, nv, tt, so_xoay);
    });
}

/// Vùng cuộn chứa cây; chỉ dựng widget cho các hàng nằm trong khung nhìn.
fn cay(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai) {
    let hang = hang_hien(nv, &tt.xuong_gap, &tt.loc_ten.to_lowercase());
    if hang.is_empty() {
        ui.weak("Không có xương nào khớp.");
        return;
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let cao_hang = ui.spacing().interact_size.y;
        ScrollArea::both().id_salt("cuon_cay_xuong").max_height(CAO_CAY).auto_shrink([false, true]).show_rows(
            ui,
            cao_hang,
            hang.len(),
            |ui, khoang| {
                for &h in &hang[khoang] {
                    mot_hang(ui, nv, tt, h);
                }
            },
        );
    });
}

/// Một hàng: thụt lề, nút gập/mở (nếu có con), tên bấm được. Xương đã xoay tay thì chữ đậm kèm dấu •.
fn mot_hang(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai, (i, sau, co_con): Hang) {
    ui.push_id(i, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(sau as f32 * THUT);
            if co_con {
                let ky = if tt.xuong_gap[i] { "+" } else { "-" };
                let nut = Button::new(RichText::new(ky).monospace()).frame(false).min_size(egui::vec2(RONG_NUT, 0.0));
                if ui.add(nut).clicked() {
                    tt.xuong_gap[i] = !tt.xuong_gap[i];
                }
            } else {
                ui.add_space(RONG_NUT + 2.0);
            }
            let da_xoay = tt.xoay_tay[i] != [0.0; 3];
            let chu = if da_xoay {
                RichText::new(format!("{} •", nv.xuong[i].ten)).small().strong()
            } else {
                RichText::new(&nv.xuong[i].ten).small()
            };
            if ui.selectable_label(tt.xuong_chon == Some(i), chu).clicked() {
                // bấm lại vào xương đang chọn thì bỏ chọn
                tt.xuong_chon = if tt.xuong_chon == Some(i) { None } else { Some(i) };
            }
        });
    });
}

/// Ba thanh xoay (độ, trục x/y/z cục bộ) của xương đang chọn, và các nút về 0.
fn xoay_tay(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai, so_xoay: usize) {
    match tt.xuong_chon {
        None => {
            ui.weak("Bấm một xương ở trên để xoay tay.");
        }
        Some(i) => {
            ui.strong(&nv.xuong[i].ten);
            // đo đúng ô số + nhãn dài nhất như thanh thời gian, để thanh co theo bảng
            ui.spacing_mut().slider_width = super::muc_chung::rong_thanh(ui, "x", "-180.0°");
            for (truc, ten) in ["x", "y", "z"].into_iter().enumerate() {
                let thanh = Slider::new(&mut tt.xoay_tay[i][truc], -180.0..=180.0).fixed_decimals(1).suffix("°").text(ten);
                ui.add(thanh);
            }
        }
    }
    ui.horizontal(|ui| {
        if let Some(i) = tt.xuong_chon {
            if ui.add_enabled(tt.xoay_tay[i] != [0.0; 3], Button::new("Về 0")).clicked() {
                tt.xoay_tay[i] = [0.0; 3];
            }
        }
        if ui.add_enabled(so_xoay > 0, Button::new("Về 0 tất cả")).clicked() {
            tt.xoay_tay.iter_mut().for_each(|g| *g = [0.0; 3]);
        }
    });
}
