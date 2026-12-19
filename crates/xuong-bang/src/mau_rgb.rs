//! Chọn màu bằng ba thanh R, G, B (0–255 theo sRGB — thứ người dùng thấy; lưu vẫn là RGB TUYẾN TÍNH 0..1) và ô mã hex,
//! dùng chung cho các ô màu ngoại hình (tóc, mắt, môi…). Da: chỉ trong vùng màu da người thật (`vung_da`): kéo một thanh
//! thì màu đi dọc vùng da, hai thanh kia tự dịch theo (`keo_da`; phần thanh không tới được vẽ gạch chéo), mã hex ngoài vùng
//! được đưa về màu da gần nhất (`chieu_da`).
use crate::nav::HO_PHACH;
use crate::vung_da::{chieu_da, keo_da, khoang_da};
use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, RichText, Sense, Stroke, TextEdit, TextStyle, Ui, WidgetInfo};

/// Bề ngang một hàng thanh (điểm).
const RONG: f32 = 230.0;

/// RGB tuyến tính → sRGB 0..255.
pub fn sang_u8(c: [f32; 3]) -> [u8; 3] {
    c.map(gamma_u8_from_linear_f32)
}

/// sRGB 0..255 → RGB tuyến tính.
pub fn tu_u8(s: [u8; 3]) -> [f32; 3] {
    s.map(linear_f32_from_gamma_u8)
}

/// Mã "#RRGGBB" (sRGB) của màu tuyến tính `c`.
pub fn hex(c: [f32; 3]) -> String {
    let [r, g, b] = sang_u8(c);
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// Đọc "#RRGGBB" / "RRGGBB" → màu tuyến tính.
pub fn doc_hex(s: &str) -> Option<[f32; 3]> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let k = |i: usize| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok();
    Some(tu_u8([k(0)?, k(1)?, k(2)?]))
}

/// Kết quả `ve`: `moi` = màu mới (tuyến tính) nếu người dùng vừa đổi; `giu` = một thanh đang bị giữ chuột.
#[derive(Clone, Copy, Debug, Default)]
pub struct RgbRa {
    pub moi: Option<[f32; 3]>,
    pub giu: bool,
}

/// Ba thanh R, G, B + ô mã hex cho màu tuyến tính `c`; `da` = chỉ trong vùng màu da người thật.
pub fn ve(ui: &mut Ui, id: Id, c: [f32; 3], da: bool) -> RgbRa {
    let s = sang_u8(c);
    let mut ra = RgbRa::default();
    // Da: (kênh đang kéo, màu lúc bắt đầu kéo). Cả lần kéo tính từ màu ấy nên kéo đi kéo lại không trôi màu.
    let ig = id.with("goc");
    let cu: Option<(usize, [f32; 3])> = ui.data(|d| d.get_temp(ig)).flatten();
    let mut dang = None;
    for (k, ten) in ["R", "G", "B"].into_iter().enumerate() {
        let goc = cu.filter(|x| x.0 == k).map_or(c, |x| x.1);
        let (v, giu) = thanh_kenh(ui, id.with(k), ten, s[k], if da { khoang_da(goc, k) } else { (0, 255) }, k);
        if giu {
            ra.giu = true;
            dang = Some((k, goc));
        }
        if let Some(v) = v {
            let mut x = ra.moi.unwrap_or(c);
            x[k] = linear_f32_from_gamma_u8(v);
            ra.moi = Some(if da { keo_da(goc, k, v) } else { x });
        }
    }
    ui.data_mut(|d| d.insert_temp(ig, dang));
    // Ô hex: (chữ đang gõ, đã gõ chưa, vừa đưa về vùng da) giữ trong bộ nhớ egui giữa các khung.
    let te = id.with("hex");
    let (mut chu, mut sua, mut dua_ve): (String, bool, bool) = ui.data(|d| d.get_temp(te)).unwrap_or_default();
    dua_ve &= ra.moi.is_none();
    ui.horizontal(|ui| {
        ui.label("Mã hex");
        if !sua {
            chu = hex(c);
        }
        let r = ui.add(TextEdit::singleline(&mut chu).id(te).desired_width(70.0).char_limit(7));
        sua |= r.changed();
        if r.lost_focus() && sua {
            if let Some(x) = doc_hex(&chu) {
                let y = if da { chieu_da(x) } else { x };
                dua_ve = y != x;
                ra.moi = Some(y).filter(|y| *y != c);
            }
        }
        sua &= r.has_focus();
    });
    if dua_ve {
        ui.label(RichText::new("Đã đưa về màu da người thật gần nhất").small().color(HO_PHACH));
    } else if da {
        ui.label(RichText::new("Gạch chéo: ngoài vùng màu da người thật").small().weak());
    }
    ui.data_mut(|d| d.insert_temp(te, (chu, sua, dua_ve)));
    ra
}

/// Một hàng [tên | thanh 0..255 | số] cho kênh `k`; chỉ kéo được trong `lo..=hi` (phần ngoài vẽ gạch chéo).
/// Trả (giá trị mới nếu vừa đổi, đang giữ chuột).
fn thanh_kenh(ui: &mut Ui, id: Id, ten: &str, v: u8, (lo, hi): (u8, u8), k: usize) -> (Option<u8>, bool) {
    let (o, _) = ui.allocate_exact_size(vec2(RONG, ui.spacing().interact_size.y), Sense::hover());
    let ray = Rect::from_min_max(pos2(o.left() + 16.0, o.top()), pos2(o.right() - 32.0, o.bottom()));
    let r = ui.interact(ray, id, Sense::drag());
    r.widget_info(|| WidgetInfo::slider(true, v as f64, ten));
    let (x0, w) = (ray.left() + 6.0, ray.width() - 12.0);
    let moi = r.interact_pointer_pos().map(|p| (255.0 * (p.x - x0) / w).round().clamp(lo as f32, hi as f32) as u8).filter(|m| *m != v);
    if ui.is_rect_visible(o) {
        let (p, vs, y) = (ui.painter(), ui.visuals(), o.center().y);
        let x = |v: u8| x0 + w * v as f32 / 255.0;
        let hien = moi.unwrap_or(v);
        let phong = TextStyle::Body.resolve(ui.style());
        p.text(pos2(o.left(), y), Align2::LEFT_CENTER, ten, phong.clone(), vs.text_color());
        p.rect_filled(Rect::from_x_y_ranges(x0..=x0 + w, y - 2.0..=y + 2.0), 2.0, vs.widgets.inactive.bg_fill);
        let mau = [Color32::from_rgb(210, 70, 70), Color32::from_rgb(70, 170, 80), Color32::from_rgb(80, 120, 220)][k];
        p.rect_filled(Rect::from_x_y_ranges(x0..=x(hien), y - 2.0..=y + 2.0), 2.0, mau);
        for (a, b) in [(0, lo), (hi, 255)] {
            if a != b {
                let cam = Rect::from_x_y_ranges(x(a)..=x(b), y - 5.0..=y + 5.0);
                p.rect_filled(cam, 0.0, vs.extreme_bg_color);
                let (p, net) = (p.with_clip_rect(cam.intersect(ui.clip_rect())), Stroke::new(1.0, vs.weak_text_color()));
                for i in 0..=(cam.width() / 6.0) as i32 + 1 {
                    let t = cam.left() + 6.0 * i as f32;
                    p.line_segment([pos2(t - 10.0, cam.bottom()), pos2(t, cam.top())], net);
                }
            }
        }
        let kieu = ui.style().interact(&r);
        p.circle(pos2(x(hien), y), ray.height() * 0.32, kieu.bg_fill, kieu.fg_stroke);
        p.text(pos2(o.right(), y), Align2::RIGHT_CENTER, hien.to_string(), phong, vs.text_color());
    }
    (moi, r.is_pointer_button_down_on())
}
