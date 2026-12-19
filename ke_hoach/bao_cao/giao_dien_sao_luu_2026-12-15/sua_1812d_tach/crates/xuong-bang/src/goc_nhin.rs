//! Bảng Góc nhìn (GD-3.1; nay là DẢI HẸP một dòng phía trên vùng 3D; Ánh sáng + chú giải vẽ nổi, xem `goc_nhin_noi`): nút Trước/Bên/Sau/Vừa khung
//! → `Lenh::Xem(LenhXem::Goc(..))`; ô Khung dây, Hiện xương → `LenhXem::KhungDay/HienXuong` (giá trị MỚI); cuối dải
//! hộp chọn "Ánh sáng: …" (vẽ nổi ở thanh trên cùng) liệt kê các gói đèn của `XemGocNhin::ds_anh_sang` (dài bao nhiêu cũng được) →
//! `LenhXem::AnhSang(mã)` (chỉ khi chọn gói khác gói đang dùng).
//! Ô bật tắt và hộp chọn chỉ đọc trạng thái từ `XemGocNhin`, không tự giữ.
use crate::kieu::{Bang, GocNhin, Lenh, LenhXem, XemGocNhin};
use crate::vi_tri::ViTri;
use crate::tham_so::BangThamSo;
use crate::chia_nho::ve_chia_nho;
use egui::{Button, Popup, PopupCloseBehavior, Role, WidgetInfo};

#[derive(Clone, Debug, Default)]
pub struct BangGocNhin {
    /// Ô các nút ở khung vừa rồi, theo đúng chữ trên nút ("Trước", "Bên", "Sau", "Vừa khung", "Khung dây",
    /// "Hiện xương", "Lệch pháp tuyến", "Chia nhỏ", "Chỉnh chia nhỏ" (khi bật), "Ánh sáng" (hộp chọn)).
    pub vi_tri: ViTri,
    /// Ô từng mục của hộp chọn Ánh sáng ở khung vừa rồi, theo tên gói (rỗng khi hộp đang đóng). Tách khỏi `vi_tri`
    /// vì tên gói đọc từ tệp, không phải chữ cố định.
    pub o_anh_sang: Vec<(String, egui::Rect)>,
    /// Bảng tham số của gói đèn đang chọn (popup "Chỉnh đèn").
    pub(crate) tham_so: BangThamSo,
}

impl BangGocNhin {
    /// Ô của mục tên `ten` trong hộp chọn Ánh sáng ở khung vừa rồi (`None` = hộp đóng hoặc không có mục này).
    pub fn lay_anh_sang(&self, ten: &str) -> Option<egui::Rect> {
        self.o_anh_sang.iter().find(|(t, _)| t == ten).map(|(_, o)| *o)
    }
}

const NUT: [(&str, GocNhin); 4] =
    [("Trước", GocNhin::Truoc), ("Bên", GocNhin::Ben), ("Sau", GocNhin::Sau), ("Vừa khung", GocNhin::VuaKhung)];

impl Bang for BangGocNhin {
    type Xem = XemGocNhin;

    fn ten(&self) -> &'static str {
        "goc_nhin"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemGocNhin, ra: &mut Vec<Lenh>) {
        self.vi_tri.xoa();
        self.o_anh_sang.clear();
        ui.horizontal_wrapped(|ui| {
            // cụm 4 nút xem: không nhãn chữ, rê chuột hiện "Góc nhìn"
            for (chu, goc) in NUT {
                let r = ui.add(Button::new(chu).small()).on_hover_text("Góc nhìn");
                self.vi_tri.ghi(chu, r.rect);
                if r.clicked() {
                    ra.push(Lenh::Xem(LenhXem::Goc(goc)));
                }
            }
            let mut khung_day = xem.khung_day;
            let r = ui.checkbox(&mut khung_day, "Khung dây");
            self.vi_tri.ghi("Khung dây", r.rect);
            if r.changed() {
                ra.push(Lenh::Xem(LenhXem::KhungDay(khung_day)));
            }
            let mut hien = xem.hien_xuong;
            let r = ui.checkbox(&mut hien, "Hiện xương");
            self.vi_tri.ghi("Hiện xương", r.rect);
            if r.changed() {
                ra.push(Lenh::Xem(LenhXem::HienXuong(hien)));
            }
            let mut lpt = xem.lech_phap_tuyen.is_some();
            let r = ui.checkbox(&mut lpt, "Lệch pháp tuyến");
            self.vi_tri.ghi("Lệch pháp tuyến", r.rect);
            if r.changed() {
                ra.push(Lenh::Xem(LenhXem::LechPhapTuyen(lpt)));
            }
            let mut cn = xem.chia_nho.is_some();
            let r = ui.checkbox(&mut cn, "Chia nhỏ");
            self.vi_tri.ghi("Chia nhỏ", r.rect);
            if r.changed() {
                ra.push(Lenh::Xem(LenhXem::ChiaNho(cn)));
            }
            if let Some(c) = xem.chia_nho {
                // nút nhỏ "…"; tên truy cập vẫn là "Chỉnh chia nhỏ" (test / kịch bản bấm theo tên)
                let r = ui.add(Button::new("…").small());
                r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), "Chỉnh chia nhỏ"));
                self.vi_tri.ghi("Chỉnh chia nhỏ", r.rect);
                let r = r.on_hover_text("Chỉnh chia nhỏ");
                Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| ve_chia_nho(ui, &c, ra));
            }
        });
        self.ve_anh_sang(ui, xem, ra);
        if let Some(mau) = xem.lech_phap_tuyen {
            self.ve_chu_giai(ui, mau);
        }
    }
}
