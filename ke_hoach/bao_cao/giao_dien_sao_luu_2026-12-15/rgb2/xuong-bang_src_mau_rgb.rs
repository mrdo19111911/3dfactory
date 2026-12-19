//! Chọn màu bằng ba thanh R, G, B (0–255 theo sRGB — thứ người dùng thấy; lưu vẫn là RGB TUYẾN TÍNH 0..1) và ô mã hex,
//! dùng chung cho các ô màu ngoại hình (tóc, mắt, môi…). Da: chỉ trong vùng màu da người thật (`trong_vung_da`): mỗi thanh
//! chỉ kéo trong khoảng giữ màu trong vùng (hai kênh kia giữ nguyên, phần ngoài khoảng tô mờ), mã hex ngoài vùng được đưa
//! về màu da gần nhất (`chieu_da`, gần nhất theo ΔE*ab 1976).
//!
//! Vùng da trong CIELAB (D65, người quan sát 2°), lấy từ số đo phổ kế đã công bố:
//! - Xiao và cs. 2017, Skin Res Technol 23(1):21–29 (960 người Âu, Hoa, Kurd, Thái; D65): L* da người Âu ≈ 29–73,
//!   a* 2–20, b* 6–25 (→ C*ab ≈ 6–28, h_ab ≈ 30–80°).
//! - Wang, Luo và cs. 2017, Color Res Appl 42(6):764–774 (Hoa, Âu, Nam Á, nhóm da tối gồm người châu Phi): trung bình nhóm
//!   da tối L* 38–42, C*ab 14,5–18,3, h_ab 51–62°; trên mặt C*–L* da người có dáng "quả chuối": da sáng ít bão hoà, da rất
//!   tối cũng ít bão hoà, bão hoà nhất ở da vừa.
//! - Everett và cs. 2012, Clin Nurs Res 21(4):495–516 (237 phụ nữ Mỹ): da đen L* 46,5 ± 8,1 (mặt trong cánh tay)
//!   → mép dưới cỡ trung bình − 2,5 độ lệch ≈ 26.
//! Mép L* nới ra 24 và 81 để chứa đủ 6 màu sẵn `DA_SAN` (sáng nhất L* 80,5, tối nhất 26,1). Cả vùng nằm trong gam sRGB.
use crate::nav::HO_PHACH;
use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
use egui::{pos2, vec2, Align2, Color32, Id, Rect, RichText, Sense, TextEdit, TextStyle, Ui, WidgetInfo};

/// Đa giác lồi (L*, C*ab) của vùng da, theo chiều kim đồng hồ (L* là trục ngang).
const DA_LC: [[f32; 2]; 6] = [[24.0, 6.0], [24.0, 18.0], [40.0, 28.0], [60.0, 28.0], [81.0, 19.0], [81.0, 6.0]];
/// Góc màu h_ab (độ) của vùng da.
const DA_H: [f32; 2] = [30.0, 80.0];
/// Sai số cho phép khi xét "trong vùng" (đơn vị CIELAB, độ): rất nhỏ so với ngưỡng mắt thấy (~1).
const SAI: f32 = 0.01;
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

fn f_lab(t: f32) -> f32 {
    if t > 216.0 / 24389.0 { t.cbrt() } else { t * (841.0 / 108.0) + 4.0 / 29.0 }
}

fn f_lab_nguoc(t: f32) -> f32 {
    if t > 6.0 / 29.0 { t * t * t } else { (t - 4.0 / 29.0) * (108.0 / 841.0) }
}

/// RGB tuyến tính (sRGB, D65) → CIELAB [L*, a*, b*].
pub fn lab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let x = f_lab((0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47);
    let y = f_lab(0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b);
    let z = f_lab((0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// CIELAB → RGB tuyến tính (không kẹp).
fn tu_lab([l, a, b]: [f32; 3]) -> [f32; 3] {
    let fy = (l + 16.0) / 116.0;
    let (x, y, z) = (0.950_47 * f_lab_nguoc(fy + a / 500.0), f_lab_nguoc(fy), 1.088_83 * f_lab_nguoc(fy - b / 200.0));
    [
        3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z,
        -0.969_266 * x + 1.876_010_8 * y + 0.041_556 * z,
        0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z,
    ]
}

fn canh() -> impl Iterator<Item = ([f32; 2], [f32; 2])> {
    (0..DA_LC.len()).map(|i| (DA_LC[i], DA_LC[(i + 1) % DA_LC.len()]))
}

/// Khoảng cách có dấu từ `p` tới đường chứa cạnh `a→b` (dương = phía ngoài đa giác).
fn ngoai(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    let (e, d) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    (e[0] * d[1] - e[1] * d[0]) / e[0].hypot(e[1])
}

/// Điểm của đa giác `DA_LC` gần `p` nhất.
fn chieu_lc(p: [f32; 2]) -> [f32; 2] {
    if canh().all(|(a, b)| ngoai(a, b, p) <= 0.0) {
        return p;
    }
    let tren_canh = |(a, b): ([f32; 2], [f32; 2])| {
        let e = [b[0] - a[0], b[1] - a[1]];
        let t = (((p[0] - a[0]) * e[0] + (p[1] - a[1]) * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0.0, 1.0);
        [a[0] + t * e[0], a[1] + t * e[1]]
    };
    let d2 = |q: &[f32; 2]| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
    canh().map(tren_canh).min_by(|x, y| d2(x).total_cmp(&d2(y))).unwrap_or(p)
}

/// Màu tuyến tính `c` có nằm trong vùng màu da người thật không.
pub fn trong_vung_da(c: [f32; 3]) -> bool {
    let [l, a, b] = lab(c);
    let lc = [l, a.hypot(b)];
    (DA_H[0] - SAI..=DA_H[1] + SAI).contains(&b.atan2(a).to_degrees()) && canh().all(|(p, q)| ngoai(p, q, lc) <= SAI)
}

/// Màu da người thật gần `c` nhất (ΔE*ab 1976); `c` đã trong vùng thì trả lại đúng `c`.
pub fn chieu_da(c: [f32; 3]) -> [f32; 3] {
    if trong_vung_da(c) {
        return c;
    }
    let [l, a, b] = lab(c);
    let (cc, h) = (a.hypot(b), b.atan2(a).to_degrees());
    let dich = if (DA_H[0]..=DA_H[1]).contains(&h) {
        let [l2, c2] = chieu_lc([l, cc]);
        [l2, a * c2 / cc, b * c2 / cc]
    } else {
        // Ngoài góc màu: điểm gần nhất nằm trên một trong hai nửa mặt phẳng mép (h = DA_H[0] hoặc DA_H[1]).
        let tren_mep = |g: f32| {
            let (s, co) = g.to_radians().sin_cos();
            let [l2, c2] = chieu_lc([l, a * co + b * s]);
            [l2, c2 * co, c2 * s]
        };
        let d2 = |q: &[f32; 3]| (q[0] - l).powi(2) + (q[1] - a).powi(2) + (q[2] - b).powi(2);
        let (p, q) = (tren_mep(DA_H[0]), tren_mep(DA_H[1]));
        if d2(&p) <= d2(&q) { p } else { q }
    };
    tu_lab(dich).map(|x| x.clamp(0.0, 1.0))
}

/// Khoảng giá trị sRGB (0..255) kênh `k` kéo được mà màu vẫn trong vùng da (hai kênh kia giữ nguyên): đoạn liền chứa giá
/// trị hiện tại (màu ngoài vùng: đoạn gần nhất). Không giá trị nào được → cả 0..255 (kết quả sẽ được `chieu_da`).
pub fn khoang_da(c: [f32; 3], k: usize) -> (u8, u8) {
    let duoc = |v: u8| {
        let mut x = c;
        x[k] = linear_f32_from_gamma_u8(v);
        trong_vung_da(x)
    };
    let cu = gamma_u8_from_linear_f32(c[k]);
    let goc = if trong_vung_da(c) { Some(cu) } else { (0..=255u8).filter(|&v| duoc(v)).min_by_key(|&v| v.abs_diff(cu)) };
    let Some(g) = goc else { return (0, 255) };
    let (mut lo, mut hi) = (g, g);
    while lo > 0 && duoc(lo - 1) {
        lo -= 1;
    }
    while hi < 255 && duoc(hi + 1) {
        hi += 1;
    }
    (lo, hi)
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
    for (k, ten) in ["R", "G", "B"].into_iter().enumerate() {
        let (v, giu) = thanh_kenh(ui, id.with(k), ten, s[k], if da { khoang_da(c, k) } else { (0, 255) }, k);
        ra.giu |= giu;
        if let Some(v) = v {
            let mut x = ra.moi.unwrap_or(c);
            x[k] = linear_f32_from_gamma_u8(v);
            ra.moi = Some(if da { chieu_da(x) } else { x });
        }
    }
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
        ui.label(RichText::new("Phần tô mờ: ngoài vùng màu da người thật").small().weak());
    }
    ui.data_mut(|d| d.insert_temp(te, (chu, sua, dua_ve)));
    ra
}

/// Một hàng [tên | thanh 0..255 | số] cho kênh `k`; chỉ kéo được trong `lo..=hi` (phần ngoài tô mờ).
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
                p.rect_filled(Rect::from_x_y_ranges(x(a)..=x(b), y - 6.0..=y + 6.0), 2.0, vs.panel_fill.gamma_multiply(0.8));
            }
        }
        let kieu = ui.style().interact(&r);
        p.circle(pos2(x(hien), y), ray.height() * 0.32, kieu.bg_fill, kieu.fg_stroke);
        p.text(pos2(o.right(), y), Align2::RIGHT_CENTER, hien.to_string(), phong, vs.text_color());
    }
    (moi, r.is_pointer_button_down_on())
}
