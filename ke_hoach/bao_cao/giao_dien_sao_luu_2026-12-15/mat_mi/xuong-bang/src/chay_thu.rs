//! Chạy MỘT bảng KHÔNG cửa sổ bằng `egui::RawInput` (cách của `xuong-xem/tests/bang.rs`), dùng chung cho test của
//! mọi bảng và `examples/bang.rs`. Không cần GPU: phần cập nhật ảnh phông bị bỏ (`drop_without_applying_deltas`).
use crate::kieu::{Bang, Lenh};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};

/// Kết quả một khung.
#[derive(Clone, Debug)]
pub struct KetQuaChay {
    /// Lệnh bảng phát ra trong khung.
    pub lenh: Vec<Lenh>,
    /// Số hình egui sinh ra (> 0 nghĩa là bảng có vẽ).
    pub so_hinh: usize,
    /// Vùng còn trống của Ui gốc sau khi vẽ bảng (= chỗ cho cảnh 3D khi bảng là dải Panel).
    pub con_trong: Rect,
}

/// Context mới đã cài phông (nếu máy có).
pub fn ctx_moi() -> egui::Context {
    let ctx = egui::Context::default();
    crate::phong::cai_phong_chu(&ctx);
    ctx
}

/// Đầu vào một khung: màn hình `rong`×`cao` điểm ảnh, các sự kiện cho trước, thời điểm `giay`.
pub fn dau_vao(rong: f32, cao: f32, su_kien: Vec<Event>, giay: f64) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(rong, cao))),
        events: su_kien,
        time: Some(giay),
        ..Default::default()
    }
}

/// Vẽ bảng một khung với đầu vào `vao`; trả lệnh phát ra + số hình + vùng còn trống.
pub fn chay_bang<B: Bang>(ctx: &egui::Context, bang: &mut B, xem: &B::Xem, vao: RawInput) -> KetQuaChay {
    let mut lenh = Vec::new();
    let mut con_trong = Rect::NOTHING;
    let ra = ctx.run_ui(vao, |ui| {
        bang.ve(ui, xem, &mut lenh);
        con_trong = ui.available_rect_before_wrap();
    });
    let so_hinh = ra.shapes.len();
    ra.drop_without_applying_deltas();
    KetQuaChay { lenh, so_hinh, con_trong }
}

/// Chạy lần lượt nhiều khung (mỗi phần tử = sự kiện của một khung, cách nhau 1/60 s), màn hình 1280×800.
/// Trả kết quả từng khung. Khung đầu thường dùng để egui dựng bố cục trước khi nhận chuột.
pub fn chay_khung<B: Bang>(bang: &mut B, xem: &B::Xem, khung: Vec<Vec<Event>>) -> Vec<KetQuaChay> {
    let ctx = ctx_moi();
    khung
        .into_iter()
        .enumerate()
        .map(|(i, sk)| chay_bang(&ctx, bang, xem, dau_vao(1280.0, 800.0, sk, i as f64 / 60.0)))
        .collect()
}

/// Sự kiện nhấn (`nhan` = true) hoặc nhả chuột trái tại `o`.
pub fn chuot(o: Pos2, nhan: bool) -> Event {
    Event::PointerButton { pos: o, button: PointerButton::Primary, pressed: nhan, modifiers: Modifiers::NONE }
}

/// Sự kiện bấm (`nhan` = true) hoặc nhả phím.
pub fn phim(key: Key, nhan: bool) -> Event {
    Event::Key { key, physical_key: None, pressed: nhan, repeat: false, modifiers: Modifiers::NONE }
}

/// Dãy khung của một lần kéo chuột từ `tu` tới `toi` qua `buoc` bước: [di tới, nhấn, di… , nhả].
pub fn keo(tu: Pos2, toi: Pos2, buoc: usize) -> Vec<Vec<Event>> {
    let buoc = buoc.max(1);
    let mut ra = vec![vec![Event::PointerMoved(tu)], vec![chuot(tu, true)]];
    for k in 1..=buoc {
        ra.push(vec![Event::PointerMoved(tu.lerp(toi, k as f32 / buoc as f32))]);
    }
    ra.push(vec![chuot(toi, false)]);
    ra
}

/// Dãy khung của một lần bấm (nhấn rồi nhả) chuột trái tại `o`.
pub fn bam(o: Pos2) -> Vec<Vec<Event>> {
    vec![vec![Event::PointerMoved(o)], vec![chuot(o, true)], vec![chuot(o, false)]]
}
