//! Lọc theo tên dùng chung cho các bảng: so khớp không phân biệt hoa thường KHÔNG cấp phát, và ô lọc
//! (chữ lọc + bản viết thường chỉ tính lại khi chữ đổi).
use egui::{Rect, TextEdit, Ui};

/// `ten` có chứa `kim` không, không phân biệt hoa thường. `kim` PHẢI đã viết thường; `kim` rỗng → true.
/// Không cấp phát (đường ASCII so byte; còn lại so theo ký tự đã `to_lowercase`).
pub fn khop_loc(ten: &str, kim: &str) -> bool {
    if kim.is_empty() {
        return true;
    }
    if ten.is_ascii() && kim.is_ascii() {
        let (a, b) = (ten.as_bytes(), kim.as_bytes());
        return a.len() >= b.len() && a.windows(b.len()).any(|w| w.iter().zip(b).all(|(x, y)| x.to_ascii_lowercase() == *y));
    }
    ten.char_indices().any(|(i, _)| bat_dau_bang(&ten[i..], kim))
}

/// `s` (viết thường từng ký tự) có bắt đầu bằng `kim` không.
fn bat_dau_bang(s: &str, kim: &str) -> bool {
    let mut a = s.chars().flat_map(char::to_lowercase);
    kim.chars().all(|c| a.next() == Some(c))
}

/// Ô lọc của một bảng. `o` = hình chữ nhật ô chữ ở khung vừa vẽ (để test bấm vào rồi gõ).
#[derive(Clone, Debug)]
pub struct OLoc {
    chu: String,
    thuong: String,
    pub o: Rect,
    /// Ô nút "xoá lọc" ở khung vừa vẽ; `Rect::NOTHING` = không hiện (chỉ hiện khi ô tìm có chữ).
    pub o_xoa: Rect,
}

impl Default for OLoc {
    fn default() -> Self {
        OLoc { chu: String::new(), thuong: String::new(), o: Rect::NOTHING, o_xoa: Rect::NOTHING }
    }
}

impl OLoc {
    pub fn chu(&self) -> &str {
        &self.chu
    }

    /// Chữ lọc đã viết thường (truyền cho `khop_loc`).
    pub fn thuong(&self) -> &str {
        &self.thuong
    }

    /// Đặt chữ lọc bằng mã (không qua bàn phím).
    pub fn dat(&mut self, chu: &str) {
        chu.clone_into(&mut self.chu);
        self.thuong = self.chu.to_lowercase();
    }

    /// Vẽ ô lọc; nút "xoá lọc" chỉ hiện khi ô có chữ (xuống dòng khi bảng hẹp, để hàng này không đẩy bảng nở ra).
    pub fn ve(&mut self, ui: &mut Ui, goi_y: &str) {
        ui.horizontal_wrapped(|ui| {
            let cho_nut = if self.chu.is_empty() { 0.0 } else { 76.0 };
            ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, crate::nav::CHU_PHU); // viền mảnh: không lẫn vào nền cột
            let r = ui.add(TextEdit::singleline(&mut self.chu).hint_text(goi_y).desired_width((ui.available_width() - cho_nut).clamp(110.0, 400.0)));
            self.o = r.rect;
            if r.changed() {
                self.thuong = self.chu.to_lowercase();
            }
            self.o_xoa = Rect::NOTHING;
            if !self.chu.is_empty() {
                let nut = ui.small_button("xoá lọc");
                self.o_xoa = nut.rect;
                if nut.clicked() {
                    self.dat("");
                }
            }
        });
    }
}
