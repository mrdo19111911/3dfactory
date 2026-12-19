//! Ba mục đầu của bảng: Thông tin, Góc nhìn, Chuyển động.
use super::{ThongTin, TrangThai};
use crate::kieu::{LenhCam, NhanVat};
use egui::{CollapsingHeader, Color32, ComboBox, Grid, Slider, TextStyle, Ui};

/// Mục 1: tên file, trạng thái và các con số của nhân vật.
pub(super) fn thong_tin(ui: &mut Ui, nv: &NhanVat, tin: &ThongTin) {
    CollapsingHeader::new("Thông tin").default_open(true).show(ui, |ui| {
        ui.label(if tin.tep.is_empty() { nv.ten.as_str() } else { tin.tep.as_str() });
        if !tin.trang_thai.is_empty() {
            ui.weak(&tin.trang_thai);
        }
        Grid::new("luoi_thong_tin").num_columns(2).spacing([12.0, 2.0]).show(ui, |ui| {
            let mut hang = |ten: &str, so: usize| {
                ui.label(ten);
                ui.label(so.to_string());
                ui.end_row();
            };
            hang("Đỉnh", nv.dinh.len());
            hang("Tam giác", nv.tam.len());
            hang("Xương", nv.xuong.len());
            hang("Nút gạt", nv.hinh.len());
            hang("Hoạt ảnh", nv.hoat_anh.len());
        });
        ui.label(format!("Nhiều nhất {} xương mỗi đỉnh", tin.xuong_moi_dinh));
        ui.label(format!("Gắn da {:.2} ms", tin.ms_gan_da));
    });
}

/// Mục 2: nút đặt máy quay và hai ô bật tắt cách vẽ.
pub(super) fn goc_nhin(ui: &mut Ui, tt: &mut TrangThai) {
    CollapsingHeader::new("Góc nhìn").default_open(true).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (chu, lenh) in [
                ("Trước", LenhCam::Truoc),
                ("Bên", LenhCam::Ben),
                ("Sau", LenhCam::Sau),
                ("Cận mặt", LenhCam::CanMat),
                ("Vừa khung", LenhCam::VuaKhung),
            ] {
                if ui.button(chu).clicked() {
                    tt.lenh_cam = Some(lenh);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut tt.khung_day, "Khung dây");
            ui.checkbox(&mut tt.hien_xuong, "Hiện xương");
        });
    });
}

/// Mục 3: chọn hoạt ảnh, phát / dừng, thanh thời gian và tốc độ.
pub(super) fn chuyen_dong(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai) {
    CollapsingHeader::new("Chuyển động").default_open(true).show(ui, |ui| {
        chon_hoat_anh(ui, nv, tt);
        let dai = tt.hoat_anh.and_then(|i| nv.hoat_anh.get(i)).map_or(0.0, |h| h.dai_giay());
        ui.horizontal(|ui| {
            if ui.button(if tt.phat { "Dừng" } else { "Phát" }).clicked() {
                tt.phat = !tt.phat;
            }
            if ui.button("Về đầu").clicked() {
                tt.giay = 0.0;
            }
        });
        // Thanh co theo bảng: trừ đúng bề rộng ô số + chữ của cả hàng, để hàng không đẩy bảng nở ra.
        let rong = rong_thanh(ui, "thời gian", &format!("{:.2} s", dai.max(1e-3))).min(rong_thanh(ui, "tốc độ", "2.00×"));
        ui.spacing_mut().slider_width = rong;
        // thanh thời gian: kéo thì đặt tt.giay; không có hoạt ảnh thì khoá
        ui.add_enabled_ui(dai > 0.0, |ui| {
            let mut giay = if dai > 0.0 { tt.giay.clamp(0.0, dai) } else { 0.0 };
            let thanh = Slider::new(&mut giay, 0.0..=dai.max(1e-3)).fixed_decimals(2).suffix(" s").text("thời gian");
            if ui.add(thanh).changed() {
                tt.giay = giay;
            }
        });
        ui.add(Slider::new(&mut tt.toc_do, 0.0..=2.0).fixed_decimals(2).suffix("×").text("tốc độ"));
    });
}

/// Bề rộng thanh trượt sao cho cả hàng (thanh + ô số + chữ + hai khoảng cách) vừa bề rộng còn lại của bảng.
/// Đo chữ thật bằng phông đang dùng thay vì đoán một hằng số (hằng cũ 110 điểm thiếu → bảng nở mỗi khung).
pub(super) fn rong_thanh(ui: &Ui, chu: &str, so_dai_nhat: &str) -> f32 {
    let do_rong = |s: &str, kieu: TextStyle| {
        let phong = kieu.resolve(ui.style());
        ui.painter().fonts_mut(|f| f.layout_no_wrap(s.to_owned(), phong, Color32::WHITE).size().x)
    };
    let sp = ui.spacing();
    let o_so = (do_rong(so_dai_nhat, TextStyle::Button) + 2.0 * sp.button_padding.x).max(sp.interact_size.x);
    let phan_khac = o_so + do_rong(chu, TextStyle::Body) + 2.0 * sp.item_spacing.x + 4.0;
    (ui.available_width() - phan_khac).max(40.0)
}

/// Hộp chọn hoạt ảnh, có mục "(nghỉ)". Đổi hoạt ảnh thì về giây 0.
fn chon_hoat_anh(ui: &mut Ui, nv: &NhanVat, tt: &mut TrangThai) {
    const NGHI: &str = "(nghỉ)";
    let dang = tt.hoat_anh.and_then(|i| nv.hoat_anh.get(i)).map_or(NGHI, |h| h.ten.as_str());
    let truoc = tt.hoat_anh;
    ComboBox::from_id_salt("chon_hoat_anh").width(ui.available_width() - 8.0).selected_text(dang).show_ui(ui, |ui| {
        ui.selectable_value(&mut tt.hoat_anh, None, NGHI);
        for (i, h) in nv.hoat_anh.iter().enumerate() {
            let chu = format!("{}  ({:.1} s)", h.ten, h.dai_giay());
            ui.selectable_value(&mut tt.hoat_anh, Some(i), chu);
        }
    });
    if tt.hoat_anh != truoc {
        tt.giay = 0.0;
    }
}
