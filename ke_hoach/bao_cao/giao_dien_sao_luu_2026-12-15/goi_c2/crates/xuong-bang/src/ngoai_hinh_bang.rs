//! Phần "Màu sắc" ở đầu mục Đầu và mặt: mỗi bộ phận MỘT dòng [ô màu | tên | thanh đậm nhạt 0..1 | số], thanh "Tất cả"
//! và ô bật/tắt lông mi, lông vùng kín. Bấm ô màu mở bảng nhỏ: màu sẵn + thanh R G B, mã hex (`mau_rgb`) + ô HSV (da: không). Mọi thay đổi phát `Lenh::DatNgoaiHinh` (cả
//! lần kéo = một bước hoàn tác); app chỉ đổi vật liệu, không tính lại thân. Màu sẵn lấy từ `BangMau` (gói `mau/<mã>`).
use crate::kieu::Lenh;
use crate::mau_rgb;
use crate::nav::HO_PHACH;
use crate::ngoai_hinh::{moi_theo_da, mong_theo_da, nguc_theo_da, BangMau, MucMau, NgoaiHinh, OMau, LONG_MAY_MAC_DINH};
use crate::thanh_keo::{hang_thanh, DangSo, TheoDoiKeo};
use egui::color_picker::{color_picker_color32, Alpha};
use egui::{vec2, Align, Button, Color32, Frame, Id, Layout, Margin, Popup, PopupCloseBehavior, Rgba, RichText, Sense, Ui, WidgetInfo};

const CO_O: egui::Vec2 = vec2(26.0, 18.0);
/// Số ô màu sẵn trên một dòng của bảng chọn (bảng 24 ô = 3 dòng, không tràn bề ngang).
const O_MOT_DONG: usize = 8;

/// Một bộ phận có màu.
struct Hang {
    ten: &'static str,
    /// Bảng màu sẵn của bộ phận; rỗng = không có bảng chọn (chỉ ô màu).
    san: fn(&BangMau) -> &[OMau],
    /// Nhãn của lựa chọn "không chọn màu riêng" (`None` trong `NgoaiHinh`); rỗng = không có.
    theo: &'static str,
    mau: fn(&NgoaiHinh) -> [f32; 3],
    dat: fn(&mut NgoaiHinh, Option<[f32; 3]>),
    muc: fn(&mut NgoaiHinh) -> &mut f32,
}

const HANG: [Hang; 8] = [
    Hang { ten: "Da", san: |b| &b.da[..], theo: "", mau: |n| n.mau_da, dat: |n, c| n.mau_da = c.unwrap_or(n.mau_da), muc: |n| &mut n.muc.da },
    Hang { ten: "Môi", san: |b| &b.moi[..], theo: "Theo màu da", mau: |n| n.mau_moi.unwrap_or_else(|| moi_theo_da(n.mau_da)), dat: |n, c| n.mau_moi = c, muc: |n| &mut n.muc.moi },
    Hang { ten: "Ngực", san: |b| &b.nguc[..], theo: "Theo màu da", mau: |n| n.mau_nguc.unwrap_or_else(|| nguc_theo_da(n.mau_da)), dat: |n, c| n.mau_nguc = c, muc: |n| &mut n.muc.nguc },
    Hang { ten: "Mắt", san: |b| &b.mat[..], theo: "", mau: |n| n.mau_mat, dat: |n, c| n.mau_mat = c.unwrap_or(n.mau_mat), muc: |n| &mut n.muc.mat },
    Hang { ten: "Lông mày, lông mi", san: |b| &b.may[..], theo: "", mau: |n| n.mau_long_may, dat: |n, c| n.mau_long_may = c.unwrap_or(n.mau_long_may), muc: |n| &mut n.muc.may },
    Hang { ten: "Răng, lưỡi", san: |_| &[], theo: "", mau: |_| [0.5, 0.17, 0.16], dat: |_, _| {}, muc: |n| &mut n.muc.mieng },
    Hang { ten: "Móng", san: |b| &b.mong[..], theo: "Theo màu da", mau: |n| n.mau_mong.unwrap_or_else(|| mong_theo_da(n.mau_da)), dat: |n, c| n.mau_mong = c, muc: |n| &mut n.muc.mong },
    // giữ như bản cũ: hàng "Màu tóc" dùng bảng lông mày (`may`), màu khi theo kiểu tóc = lông mày mặc định
    Hang { ten: "Màu tóc", san: |b| &b.may[..], theo: "Theo kiểu tóc", mau: |n| n.mau_toc.unwrap_or(LONG_MAY_MAC_DINH), dat: |n, c| n.mau_toc = c, muc: |n| &mut n.muc.toc },
];

fn sang_32(c: [f32; 3]) -> Color32 {
    Color32::from(Rgba::from_rgb(c[0], c[1], c[2]))
}

/// Ô màu + bảng chọn của `h` (màu sẵn, ba thanh R G B + mã hex, ô HSV; da: không có ô HSV, chỉ trong vùng da người
/// thật). Trả: có thanh R G B nào đang bị giữ chuột.
fn o_mau(ui: &mut Ui, h: &Hang, b: &BangMau, n: &mut NgoaiHinh) -> bool {
    let (c, san) = (sang_32((h.mau)(n)), (h.san)(b));
    if san.is_empty() {
        let (o, _) = ui.allocate_exact_size(CO_O, Sense::hover());
        ui.painter().rect_filled(o, 3.0, c);
        return false;
    }
    let r = ui.add(Button::new("").fill(c).min_size(CO_O));
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Chọn màu: {}", h.ten)));
    let mut giu = false;
    Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        for dong in san.chunks(O_MOT_DONG) {
            ui.horizontal(|ui| {
                for (ten, m) in dong {
                    let b = ui.add(Button::new("").fill(sang_32(*m)).min_size(vec2(30.0, 24.0)));
                    b.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, ten));
                    if b.on_hover_text(ten.as_str()).clicked() {
                        (h.dat)(n, Some(*m));
                    }
                }
            });
        }
        if !h.theo.is_empty() && ui.button(h.theo).clicked() {
            (h.dat)(n, None);
        }
        let da = h.ten == "Da";
        let kq = mau_rgb::ve(ui, Id::unique(("rgb", h.ten)), (h.mau)(n), da);
        giu = kq.giu;
        if kq.moi.is_some() {
            (h.dat)(n, kq.moi);
        }
        let mut t = c;
        if !da && color_picker_color32(ui, &mut t, Alpha::Opaque) && t != c {
            let m = Rgba::from(t);
            (h.dat)(n, Some([m.r(), m.g(), m.b()]));
        }
    });
    giu
}

/// Vẽ phần Màu sắc (màu sẵn theo `bang`); `mo` = đang mở.
pub fn ve(ui: &mut Ui, n: &NgoaiHinh, bang: &BangMau, mo: &mut bool, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
    let (mut m, goc) = (*n, NgoaiHinh::default());
    Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(4).inner_margin(Margin::symmetric(4, 2)).show(ui, |ui| {
        ui.horizontal(|ui| {
            *mo ^= ui.add(Button::new(format!("{}  Màu sắc", if *mo { "–" } else { "+" })).frame(false)).clicked();
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if m != goc {
                    if ui.small_button("Về màu mặc định").clicked() {
                        m = goc;
                    }
                    ui.label(RichText::new("đã chỉnh").color(HO_PHACH));
                }
            });
        });
    });
    let nhan = ui.input(|i| i.pointer.primary_down());
    let (mut giu, mut giu_o) = (false, false);
    let mut thanh = |ui: &mut Ui, ten: &str, v: f32| {
        let r = hang_thanh(ui, Id::unique(("mau", ten)), ten, v, 0.0..=1.0, v != if ten == "Ngực" { 0.0 } else { 0.5 }, DangSo::HAI_SO);
        giu |= r.giu;
        r.moi
    };
    if *mo {
        ui.horizontal(|ui| {
            ui.allocate_exact_size(CO_O, Sense::hover());
            let k = m.muc;
            if let Some(v) = thanh(ui, "Tất cả", (k.da + k.moi + k.mat + k.mieng + k.mong + k.may + k.toc) / 7.0) {
                m.muc = MucMau { nguc: k.nguc, ..MucMau::deu(v) };
            }
        });
        for h in &HANG {
            ui.horizontal(|ui| {
                giu_o |= o_mau(ui, h, bang, &mut m);
                let v = (h.muc)(&mut m);
                if let Some(x) = thanh(ui, h.ten, *v) {
                    *v = x;
                }
            });
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut m.long_mi, "Lông mi");
            ui.checkbox(&mut m.long_mu, "Lông vùng kín");
        });
    }
    if giu || giu_o || (nhan && keo.dang_keo()) {
        keo.giu();
    }
    if m != *n {
        keo.doi(nhan, Lenh::DatNgoaiHinh(m), ra);
    }
}
