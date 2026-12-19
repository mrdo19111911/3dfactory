//! Bảng Góc nhìn (GD-3.1; nay là DẢI HẸP một dòng phía trên vùng 3D): nút Trước/Bên/Sau/Vừa khung
//! → `Lenh::Xem(LenhXem::Goc(..))`; ô Khung dây, Hiện xương → `LenhXem::KhungDay/HienXuong` (giá trị MỚI); cuối dải
//! hộp chọn "Ánh sáng: …" liệt kê các gói đèn của `XemGocNhin::ds_anh_sang` (dài bao nhiêu cũng được) →
//! `LenhXem::AnhSang(mã)` (chỉ khi chọn gói khác gói đang dùng).
//! Ô bật tắt và hộp chọn chỉ đọc trạng thái từ `XemGocNhin`, không tự giữ.
use crate::kieu::{Bang, GocNhin, Lenh, LenhXem, XemGocNhin};
use crate::vi_tri::ViTri;
use crate::tham_so::BangThamSo;
use crate::chia_nho::ve_chia_nho;
use egui::{Button, Popup, PopupCloseBehavior};

/// Chú giải thang màu: dải ô màu (log, e 0,001…1) + e và góc θ = acos(1 − e/2) ở hai đầu và giữa; xám = không xác định.
fn chu_giai(ui: &mut egui::Ui, mau: &[[u8; 3]]) {
    let (rong, cao) = (6.0, 12.0);
    let (_, vung) = ui.allocate_space(egui::vec2(rong * mau.len() as f32, cao));
    for (i, m) in mau.iter().enumerate() {
        let o = egui::Rect::from_min_size(vung.min + egui::vec2(rong * i as f32, 0.0), egui::vec2(rong, cao));
        ui.painter().rect_filled(o, 0.0, egui::Color32::from_rgb(m[0], m[1], m[2]));
    }
    ui.small("e 0,001 (θ 1,8°) · 0,03 (10°) · 1 (60°) · xám: không xác định");
}

#[derive(Clone, Debug, Default)]
pub struct BangGocNhin {
    /// Ô các nút ở khung vừa rồi, theo đúng chữ trên nút ("Trước", "Bên", "Sau", "Vừa khung", "Khung dây",
    /// "Hiện xương", "Lệch pháp tuyến", "Chia nhỏ", "Chỉnh chia nhỏ" (khi bật), "Ánh sáng" (hộp chọn)).
    pub vi_tri: ViTri,
    /// Ô từng mục của hộp chọn Ánh sáng ở khung vừa rồi, theo tên gói (rỗng khi hộp đang đóng). Tách khỏi `vi_tri`
    /// vì tên gói đọc từ tệp, không phải chữ cố định.
    pub o_anh_sang: Vec<(String, egui::Rect)>,
    /// Bảng tham số của gói đèn đang chọn (popup "Chỉnh đèn").
    tham_so: BangThamSo,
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
            // khoảng trước mỗi mục 6 px; ô vuông sát chữ của chính nó (1 px); 3 nút đầu sát nhau 2 px — vẫn đủ một dòng ở 760 px
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.spacing_mut().icon_spacing = 1.0;
            ui.label("Góc nhìn");
            for (chu, goc) in NUT {
                ui.spacing_mut().item_spacing.x = if chu == "Vừa khung" { 6.0 } else { 2.0 };
                let r = ui.add(Button::new(chu).small());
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
            if let Some(mau) = xem.lech_phap_tuyen {
                chu_giai(ui, mau);
            }
            let mut cn = xem.chia_nho.is_some();
            let r = ui.checkbox(&mut cn, "Chia nhỏ");
            self.vi_tri.ghi("Chia nhỏ", r.rect);
            if r.changed() {
                ra.push(Lenh::Xem(LenhXem::ChiaNho(cn)));
            }
            if let Some(c) = xem.chia_nho {
                let r = ui.add(Button::new("Chỉnh chia nhỏ").small());
                self.vi_tri.ghi("Chỉnh chia nhỏ", r.rect);
                Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| ve_chia_nho(ui, &c, ra));
            }
            // hộp chọn "Ánh sáng: …" (một ô), CUỐI dải: cửa sổ hẹp thì riêng nó xuống dòng, các ô cũ giữ một dòng
            let ten = xem.ds_anh_sang.iter().find(|(m, _)| *m == xem.anh_sang).map_or(xem.anh_sang.as_str(), |(_, t)| t);
            let chu = format!("Ánh sáng: {ten}");
            let r = egui::ComboBox::from_id_salt("goc_nhin_anh_sang").selected_text(chu).show_ui(ui, |ui| {
                for (ma, ten) in &xem.ds_anh_sang {
                    let dang = *ma == xem.anh_sang;
                    let r = ui.selectable_label(dang, ten.as_str());
                    self.o_anh_sang.push((ten.clone(), r.rect));
                    if r.clicked() && !dang {
                        ra.push(Lenh::Xem(LenhXem::AnhSang(ma.clone())));
                    }
                }
            });
            self.vi_tri.ghi("Ánh sáng", r.response.rect);
            // "Chỉnh đèn": chỉ khi gói đèn khai tham số; popup đóng / hết tham số ⇒ chấm dứt lần kéo dở
            let mut mo = false;
            if !xem.tham_so.is_empty() {
                let r = ui.add(Button::new("Chỉnh đèn").small());
                self.vi_tri.ghi("Chỉnh đèn", r.rect);
                Popup::menu(&r).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    mo = true;
                    self.tham_so.ve(ui, &xem.tham_so, ra);
                });
            }
            if !mo {
                self.tham_so.dung_keo(ra);
            }
        });
    }
}
