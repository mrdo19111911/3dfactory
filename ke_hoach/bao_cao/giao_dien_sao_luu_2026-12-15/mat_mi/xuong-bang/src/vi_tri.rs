//! Ghi lại hình chữ nhật của các nút quan trọng trong khung vừa vẽ (theo tên cố định), để test / kịch bản tự
//! động bấm đúng chỗ bằng `egui::RawInput` mà không đoán toạ độ. Vec dùng lại giữa các khung: không cấp phát
//! sau khung đầu.
use egui::Rect;

#[derive(Clone, Debug, Default)]
pub struct ViTri(Vec<(&'static str, Rect)>);

impl ViTri {
    /// Gọi đầu mỗi khung.
    pub fn xoa(&mut self) {
        self.0.clear();
    }

    pub fn ghi(&mut self, ten: &'static str, o: Rect) {
        self.0.push((ten, o));
    }

    /// Hình chữ nhật của nút `ten` trong khung vừa vẽ (`None` = khung đó không vẽ nút này).
    pub fn lay(&self, ten: &str) -> Option<Rect> {
        self.0.iter().find(|(t, _)| *t == ten).map(|(_, o)| *o)
    }
}
