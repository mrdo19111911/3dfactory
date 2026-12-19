//! Phông chữ có dấu tiếng Việt từ máy (GD-3.1, chuyển nguyên từ `xuong-xem/src/bang/phong.rs`).
//! egui 0.38 KHÔNG kèm phông nào nếu không bật feature `default_fonts` (dự án không bật), nên phải nạp phông
//! của máy; không có phông thì egui vẽ ô trống, không panic. Biến `XUONG_PHONG` / `XUONG_PHONG_DEU_NET` = tệp .ttf riêng.
use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::{Arc, OnceLock};

/// Phông chữ thường, thử theo thứ tự; cái nào đọc được trước thì dùng.
const THUONG: &[&str] = &[
    "C:/Windows/Fonts/segoeui.ttf",
    "C:/Windows/Fonts/tahoma.ttf",
    "C:/Windows/Fonts/arial.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
];
/// Phông đều nét (cho ký hiệu gập/mở của cây xương).
const DEU_NET: &[&str] = &[
    "C:/Windows/Fonts/consola.ttf",
    "C:/Windows/Fonts/cour.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/System/Library/Fonts/Supplemental/Courier New.ttf",
];

/// Đọc file phông đầu tiên có trên máy (biến môi trường `bien`, nếu đặt, được thử trước).
fn doc_phong(bien: &str, duong: &[&str]) -> Option<Vec<u8>> {
    let rieng = std::env::var(bien).ok();
    rieng.iter().map(String::as_str).chain(duong.iter().copied()).find_map(|d| std::fs::read(d).ok())
}

/// Dựng bộ phông từ các file phông của máy. None nếu không tìm được phông chữ thường nào.
pub fn bo_phong() -> Option<FontDefinitions> {
    let thuong = doc_phong("XUONG_PHONG", THUONG)?;
    let mut bo = FontDefinitions::empty();
    bo.font_data.insert("thuong".to_owned(), Arc::new(FontData::from_owned(thuong)));
    bo.families.insert(FontFamily::Proportional, vec!["thuong".to_owned()]);
    let mut deu = vec!["thuong".to_owned()];
    if let Some(d) = doc_phong("XUONG_PHONG_DEU_NET", DEU_NET) {
        bo.font_data.insert("deu_net".to_owned(), Arc::new(FontData::from_owned(d)));
        deu.insert(0, "deu_net".to_owned());
    }
    bo.families.insert(FontFamily::Monospace, deu);
    Some(bo)
}

/// Bộ phông đọc MỘT lần cho cả tiến trình (nhiều Context — test, bảng thử — không đọc lại tệp).
fn bo_phong_chung() -> Option<&'static FontDefinitions> {
    static BO: OnceLock<Option<FontDefinitions>> = OnceLock::new();
    BO.get_or_init(bo_phong).as_ref()
}

/// Gọi MỘT lần sau khi tạo `egui::Context`. Trả true nếu đã nạp được phông có dấu (false: máy không có phông
/// nào trong danh sách — đặt `XUONG_PHONG=<file .ttf>`).
pub fn cai_phong_chu(ctx: &egui::Context) -> bool {
    match bo_phong_chung() {
        Some(bo) => {
            ctx.set_fonts(bo.clone());
            true
        }
        None => false,
    }
}
