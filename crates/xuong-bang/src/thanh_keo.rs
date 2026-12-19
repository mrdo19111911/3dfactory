//! Hàng thanh trượt dùng chung (thân, mặt, nút gạt, xoay xương) + theo dõi một lần kéo để bọc lệnh bằng
//! `BatDauKeo … KetThucKeo` (cả lần kéo = 1 bước hoàn tác).
//!
//! Hàng tự vẽ (một `interact` + vài lệnh vẽ) thay cho `egui::Slider` vì: (1) nhanh hơn nhiều (Slider dựng thêm
//! DragValue + Label mỗi hàng), (2) không tự làm tròn giá trị rồi báo "đổi" khi không ai đụng, (3) bề rộng = đúng
//! phần còn trống của Ui → hàng không bao giờ đẩy bảng nở ra.
use crate::kieu::Lenh;
use egui::text::{LayoutJob, TextWrapping};
use crate::nav::CHU;
use egui::{pos2, vec2, Align2, Color32, Id, Rect, Sense, TextStyle, Ui};
use std::ops::RangeInclusive;

/// Bề rộng dành cho ô số bên phải hàng.
const RONG_SO: f32 = 46.0;

/// Cách hiện số: số chữ số thập phân + hậu tố ("°", "").
#[derive(Clone, Copy, Debug)]
pub struct DangSo {
    pub so_le: usize,
    pub hau_to: &'static str,
    /// Hiện theo phần trăm đầu thanh (0 = gốc, 100 = đầu thanh); giá trị lưu vẫn là giá trị gốc.
    pub phan_tram: bool,
    /// Kéo quá đầu thanh được tới bấy nhiêu lần mức thường (1,0 = không vượt).
    pub vuot: f32,
    /// Hiện dấu "+" trước số dương (thanh "Chân tóc": "+12 mm").
    pub dau: bool,
}

impl DangSo {
    pub const HAI_SO: DangSo = DangSo { so_le: 2, hau_to: "", phan_tram: false, vuot: 1.0, dau: false };
    pub const DO: DangSo = DangSo { so_le: 1, hau_to: "°", phan_tram: false, vuot: 1.0, dau: false };
    /// Milimét nguyên có dấu ("+12 mm", "-5 mm", "0 mm").
    pub const MM_DAU: DangSo = DangSo { so_le: 0, hau_to: " mm", phan_tram: false, vuot: 1.0, dau: true };

    /// Thanh thân: hiện phần trăm, vượt được tới `vuot` lần.
    pub fn than(vuot: f32) -> DangSo {
        DangSo { so_le: 0, hau_to: "%", phan_tram: true, vuot, dau: false }
    }
}

/// Giá trị theo vị trí chuột `x` trên rãnh `[trai, trai + rong]`. Trong rãnh: tuyến tính như cũ. Quá một đầu (chỉ khi
/// `vuot > 1`): tăng tiếp từ chính giá trị đầu đó, đủ `vuot` lần khi chuột đi thêm nửa rãnh (liên tục, đơn điệu).
pub fn gia_tri_keo(x: f32, (trai, rong): (f32, f32), (min, max): (f32, f32), vuot: f32) -> f32 {
    let t = (x - trai) / rong;
    if vuot <= 1.0 || (0.0..=1.0).contains(&t) {
        return min + t.clamp(0.0, 1.0) * (max - min);
    }
    let (dau, goc, huong) = if t > 1.0 { (max, t - 1.0, 1.0) } else { (min, -t, -1.0) };
    dau + huong * (vuot - 1.0) * dau.abs() * (goc * 2.0).min(1.0)
}

/// Phần trăm đầu thanh của `v` (mỗi chiều tính theo đầu của chiều đó).
pub fn phan_tram(v: f32, min: f32, max: f32) -> f32 {
    let dau = if v < 0.0 { min.abs() } else { max.abs() };
    if dau > 0.0 { 100.0 * v / dau } else { 0.0 }
}

/// Hai giá trị có khác nhau ở độ chính xác người dùng thấy (phần trăm nguyên) không. Kéo thanh về "0 %" bằng chuột
/// hiếm khi trúng đúng 0,000 → phần dư nhỏ không được tính là "đã chỉnh".
pub fn khac_hien(a: f32, b: f32, min: f32, max: f32) -> bool {
    phan_tram(a, min, max).round() != phan_tram(b, min, max).round()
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

/// Như `hang_thanh`; `hai_dong` = tên dài xuống dòng TRONG ô tên (tối đa 2 dòng, còn dư thì cắt bằng "…") và hàng cao hơn;
/// tắt = một dòng, cắt bằng "…". Cột tên luôn cùng bề rộng (45 % hàng) nên mọi thanh thẳng cột: [tên | thanh | số].
/// `o` trả về là cả hàng (kể cả khi 2 dòng), `o_ten` là ô tên.
#[allow(clippy::too_many_arguments)]
pub fn hang_thanh_g(ui: &mut Ui, id: Id, ten: &str, gia_tri: f32, khoang: RangeInclusive<f32>, dam: bool, so: DangSo, hai_dong: bool) -> HangRa {
    let cao = ui.spacing().interact_size.y;
    let rong = ui.available_width().max(60.0);
    let cot_ten = if ten.is_empty() { 0.0 } else { (rong * 0.45).clamp(12.0, 210.0) };
    let mau_chu = if dam { ui.visuals().strong_text_color() } else { CHU };
    let g = (cot_ten > 0.0).then(|| {
        let mut job = LayoutJob::simple(ten.to_owned(), TextStyle::Body.resolve(ui.style()), mau_chu, cot_ten);
        job.wrap = TextWrapping { max_width: cot_ten, max_rows: if hai_dong { 2 } else { 1 }, break_anywhere: false, overflow_character: Some('…') };
        ui.painter().layout_job(job)
    });
    let cao_hang = cao.max(g.as_ref().map_or(0.0, |g| g.size().y + 4.0));
    let (o, _) = ui.allocate_exact_size(vec2(rong, cao_hang), Sense::hover());
    let o_ten = Rect::from_min_size(o.min, vec2(cot_ten, cao_hang));
    let rong_so = if so.hau_to.len() > 2 { RONG_SO + 14.0 } else { RONG_SO }; // hậu tố dài (" cm"): chừa chỗ để núm không che chữ số đầu
    let ray = Rect::from_min_max(pos2(o.left() + cot_ten + 4.0, o.center().y - cao * 0.5), pos2(o.right() - rong_so, o.center().y + cao * 0.5));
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
            let v = gia_tri_keo(p.x, (ray.left(), ray.width()), (min, max), so.vuot);
            if v.is_finite() && v != gia_tri {
                moi = Some(v);
            }
        }
    }
    if ui.is_rect_visible(o) {
        let hien = moi.unwrap_or(gia_tri);
        ve_hang(ui, &resp, (o, o_ten, g), ray, (hien, min, max), mau_chu, so);
    }
    HangRa { o, o_ten: if ten.is_empty() { Rect::NOTHING } else { o_ten }, giu: resp.is_pointer_button_down_on(), moi }
}

/// Phần vẽ của một hàng (chỉ gọi khi hàng thấy được).
fn ve_hang(ui: &Ui, resp: &egui::Response, (o, o_ten, g): (Rect, Rect, Option<std::sync::Arc<egui::Galley>>), ray: Rect, (v, min, max): (f32, f32, f32), mau_chu: Color32, so: DangSo) {
    let vs = ui.visuals();
    let phong = TextStyle::Body.resolve(ui.style());
    let p = ui.painter();
    if let Some(g) = g {
        p.galley(pos2(o_ten.left(), o_ten.center().y - g.size().y * 0.5), g, mau_chu);
    }
    let t = if max > min && v.is_finite() { ((v - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
    let ray_ve = Rect::from_center_size(ray.center(), vec2(ray.width() - 8.0, 4.0).max(vec2(1.0, 4.0)));
    let x = ray_ve.left() + t * ray_ve.width();
    p.rect_filled(ray_ve, 2.0, vs.widgets.inactive.bg_fill);
    p.rect_filled(Rect::from_min_max(ray_ve.min, pos2(x, ray_ve.max.y)), 2.0, vs.selection.bg_fill);
    let kieu = ui.style().interact(resp);
    p.circle(pos2(x, ray.center().y), ray.height() * 0.32, kieu.bg_fill, kieu.fg_stroke);
    let (hien, vuot) = if so.phan_tram { (phan_tram(v, min, max).round() + 0.0, v < min || v > max) } else { (v, false) };
    let chu_so = if so.dau {
        let k = 10f32.powi(so.so_le as i32);
        let h = (hien * k).round() / k + 0.0; // + 0.0: "-0" thành "0"
        format!("{}{:.*}{}", if h > 0.0 { "+" } else { "" }, so.so_le, h, so.hau_to)
    } else {
        format!("{:.*}{}", so.so_le, hien, so.hau_to)
    };
    p.text(pos2(o.right(), o.center().y), Align2::RIGHT_CENTER, chu_so, phong, if vuot { crate::nav::HO_PHACH } else { mau_chu });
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
