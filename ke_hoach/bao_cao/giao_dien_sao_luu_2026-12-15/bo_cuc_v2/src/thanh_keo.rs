//! Hàng thanh trượt dùng chung (thân, mặt, nút gạt, xoay xương) + theo dõi một lần kéo để bọc lệnh bằng
//! `BatDauKeo … KetThucKeo` (cả lần kéo = 1 bước hoàn tác).
//!
//! Hàng tự vẽ (một `interact` + vài lệnh vẽ) thay cho `egui::Slider` vì: (1) nhanh hơn nhiều (Slider dựng thêm
//! DragValue + Label mỗi hàng), (2) không tự làm tròn giá trị rồi báo "đổi" khi không ai đụng, (3) bề rộng = đúng
//! phần còn trống của Ui → hàng không bao giờ đẩy bảng nở ra.
use crate::kieu::Lenh;
use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Align2, Id, Rect, Sense, TextStyle, Ui};
use std::ops::RangeInclusive;

/// Bề rộng dành cho ô số bên phải hàng.
const RONG_SO: f32 = 46.0;

/// Cách hiện số: số chữ số thập phân + hậu tố ("°", "").
#[derive(Clone, Copy, Debug)]
pub struct DangSo {
    pub so_le: usize,
    pub hau_to: &'static str,
}

impl DangSo {
    pub const HAI_SO: DangSo = DangSo { so_le: 2, hau_to: "" };
    pub const DO: DangSo = DangSo { so_le: 1, hau_to: "°" };
}

/// Kết quả một hàng trong khung.
#[derive(Clone, Copy, Debug)]
pub struct HangRa {
    /// Hàng chứa thanh + số (hàng 2 dòng: dòng dưới; tên nằm trên nó).
    pub o: Rect,
    /// Vùng chữ tên (để người gọi gắn gợi ý khi rê chuột; rỗng nếu hàng không có tên).
    pub o_ten: Rect,
    /// Chuột đang giữ trên thanh.
    pub giu: bool,
    /// Giá trị mới nếu người dùng vừa đổi (khác `gia_tri` vào); luôn hữu hạn, nằm trong khoảng.
    pub moi: Option<f32>,
}

/// Vẽ một hàng `[tên | thanh | số]` cao một ô tương tác, rộng hết phần còn trống. `dam` = tên chữ đậm
/// (thanh đã lệch mặc định / đang chỉnh tay). `id` phải ổn định giữa các khung (vd. băm từ tên thanh).
pub fn hang_thanh(ui: &mut Ui, id: Id, ten: &str, gia_tri: f32, khoang: RangeInclusive<f32>, dam: bool, so: DangSo) -> HangRa {
    hang_thanh_g(ui, id, ten, gia_tri, khoang, dam, so, false)
}

/// Như `hang_thanh`; `hai_dong` = tên dài quá cột tên thì hàng cao gấp đôi: tên đủ chữ ở dòng trên, thanh ở dòng dưới.
/// (Chỉ dùng ở danh sách không có hàng cao cố định, vd. `ScrollArea::show_rows` thì không.)
#[allow(clippy::too_many_arguments)]
pub fn hang_thanh_g(ui: &mut Ui, id: Id, ten: &str, gia_tri: f32, khoang: RangeInclusive<f32>, dam: bool, so: DangSo, hai_dong: bool) -> HangRa {
    let cao = ui.spacing().interact_size.y;
    let rong = ui.available_width().max(60.0);
    let cot_ten = if ten.is_empty() { 0.0 } else { (rong * 0.5).clamp(12.0, 210.0) };
    let dai = hai_dong && cot_ten > 0.0 && {
        let phong = TextStyle::Body.resolve(ui.style());
        ui.painter().layout_no_wrap(ten.to_owned(), phong, egui::Color32::WHITE).size().x > cot_ten
    };
    let (o, _) = ui.allocate_exact_size(vec2(rong, if dai { cao * 2.0 } else { cao }), Sense::hover());
    let duoi = Rect::from_min_max(pos2(o.left(), o.bottom() - cao), o.max);
    let o_ten = if dai { Rect::from_min_size(o.min, vec2(rong, cao)) } else { Rect::from_min_size(o.min, vec2(cot_ten, cao)) };
    let rong_ten = if dai { 0.0 } else { cot_ten };
    let ray = Rect::from_min_max(pos2(o.left() + rong_ten + 4.0, duoi.top()), pos2(o.right() - RONG_SO, o.bottom()));
    let resp = ui.interact(ray, id, Sense::drag());
    let (min, max) = (*khoang.start(), *khoang.end());
    // kịch bản tìm thanh theo tên + khoảng (AccessKit; chỉ tốn công khi ctx bật accesskit)
    resp.widget_info(|| egui::WidgetInfo::slider(true, gia_tri as f64, ten));
    ui.ctx().accesskit_node_builder(id, |n| {
        n.set_min_numeric_value(min as f64);
        n.set_max_numeric_value(max as f64);
    });
    let mut moi = None;
    if let Some(p) = resp.interact_pointer_pos() {
        if max > min && ray.width() > 1.0 {
            let v = min + ((p.x - ray.left()) / ray.width()).clamp(0.0, 1.0) * (max - min);
            if v.is_finite() && v != gia_tri {
                moi = Some(v);
            }
        }
    }
    if ui.is_rect_visible(o) {
        let hien = moi.unwrap_or(gia_tri);
        ve_hang(ui, &resp, (o, duoi, o_ten), ray, ten, (hien, min, max), dam, so);
    }
    HangRa { o: duoi, o_ten: if ten.is_empty() { Rect::NOTHING } else { o_ten }, giu: resp.is_pointer_button_down_on(), moi }
}

/// Phần vẽ của một hàng (chỉ gọi khi hàng thấy được).
#[allow(clippy::too_many_arguments)]
fn ve_hang(ui: &Ui, resp: &egui::Response, (o, duoi, o_ten): (Rect, Rect, Rect), ray: Rect, ten: &str, (v, min, max): (f32, f32, f32), dam: bool, so: DangSo) {
    let vs = ui.visuals();
    let mau_chu = if dam { vs.strong_text_color() } else { vs.text_color() };
    let phong = TextStyle::Body.resolve(ui.style());
    let p = ui.painter();
    if o_ten.width() > 0.0 {
        let mut job = LayoutJob::simple_singleline(ten.to_owned(), phong.clone(), mau_chu);
        job.wrap = TextWrapping::truncate_at_width(o_ten.width());
        let g = p.layout_job(job);
        p.galley(pos2(o_ten.left(), o_ten.center().y - g.size().y * 0.5), g, mau_chu);
    }
    let t = if max > min && v.is_finite() { ((v - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
    let ray_ve = Rect::from_center_size(ray.center(), vec2(ray.width() - 8.0, 4.0).max(vec2(1.0, 4.0)));
    let x = ray_ve.left() + t * ray_ve.width();
    p.rect_filled(ray_ve, 2.0, vs.widgets.inactive.bg_fill);
    p.rect_filled(Rect::from_min_max(ray_ve.min, pos2(x, ray_ve.max.y)), 2.0, vs.selection.bg_fill);
    let kieu = ui.style().interact(resp);
    p.circle(pos2(x, ray.center().y), ray.height() * 0.32, kieu.bg_fill, kieu.fg_stroke);
    let chu_so = format!("{:.*}{}", so.so_le, v, so.hau_to);
    p.text(pos2(o.right(), duoi.center().y), Align2::RIGHT_CENTER, chu_so, phong, mau_chu);
}

/// Theo dõi một lần kéo của MỘT bảng. Mỗi khung: `dau_khung` → (mỗi thanh) `giu` / `doi` → `cuoi_khung`.
/// Kéo (chuột giữ trên thanh) phát `BatDauKeo` ngay trước lệnh đổi đầu tiên và `KetThucKeo` ở khung nhả chuột
/// (hoặc khi thanh đang kéo không còn được vẽ). Đổi không do giữ chuột (bấm một lần nhả ngay…) phát lệnh trần.
#[derive(Clone, Debug, Default)]
pub struct TheoDoiKeo {
    dang_keo: bool,
    con_giu: bool,
}

impl TheoDoiKeo {
    pub fn dau_khung(&mut self) {
        self.con_giu = false;
    }

    /// Báo một thanh đang bị giữ chuột trong khung này.
    pub fn giu(&mut self) {
        self.con_giu = true;
    }

    /// Một thanh vừa đổi: đẩy `lenh` (kèm `BatDauKeo` nếu đây là lệnh đầu của một lần kéo).
    pub fn doi(&mut self, giu: bool, lenh: Lenh, ra: &mut Vec<Lenh>) {
        if giu {
            self.con_giu = true;
            if !self.dang_keo {
                self.dang_keo = true;
                ra.push(Lenh::BatDauKeo);
            }
        }
        ra.push(lenh);
    }

    pub fn cuoi_khung(&mut self, ra: &mut Vec<Lenh>) {
        if self.dang_keo && !self.con_giu {
            self.dang_keo = false;
            ra.push(Lenh::KetThucKeo);
        }
    }

    /// Kết thúc NGAY lần kéo dở (bảng chứa thanh không còn được vẽ, vd. đổi thẻ khi đang giữ chuột).
    pub fn ket_thuc(&mut self, ra: &mut Vec<Lenh>) {
        self.con_giu = false;
        self.cuoi_khung(ra);
    }

    pub fn dang_keo(&self) -> bool {
        self.dang_keo
    }
}

/// Đẩy cả nhóm lệnh thành MỘT bước hoàn tác (`BatDauKeo`, lệnh…, `KetThucKeo`); nhóm rỗng thì không đẩy gì.
pub fn day_nhom(ra: &mut Vec<Lenh>, lenh: impl IntoIterator<Item = Lenh>) {
    let dau = ra.len();
    ra.push(Lenh::BatDauKeo);
    ra.extend(lenh);
    if ra.len() == dau + 1 {
        ra.pop();
    } else {
        ra.push(Lenh::KetThucKeo);
    }
}
