//! Nút + popup "Tách tam giác" của dải Góc nhìn (hợp đồng GIAO_DIEN_TACH.md T-6): hai thanh "Cạnh dài hơn" (mm) và
//! "Lệch hơn" (độ) đổi ngưỡng NHÁP ngay khi kéo (`LenhXem::TachNhap`, app tô màu + đếm), dòng trạng thái, ba nút
//! "Tách" (`Lenh::DatTach` với nháp), "Bỏ tách", "Đóng". Popup không đóng khi bấm ra ngoài để còn xoay máy quay xem màu tô.
use crate::goc_nhin::BangGocNhin;
use crate::kieu::{Lenh, LenhXem, NguongTach, XemGocNhin, TACH_CANH_MM, TACH_GOC_DO};
use crate::thanh_keo::{hang_thanh, DangSo};
use egui::{Button, Id, Popup, PopupCloseBehavior, Ui};

/// Chú thích mờ cuối popup.
pub const CHU_THICH: &str = "Không tách tam giác nằm trọn trên cạnh gãy hoặc mép lưới.";

/// Số nguyên có dấu chấm ngăn nghìn: 1234567 → "1.234.567".
pub fn so_cham(n: usize) -> String {
    let s = n.to_string();
    let mut ra = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            ra.push('.');
        }
        ra.push(c);
    }
    ra
}

/// Dòng trạng thái của popup đang mở với nháp `nhap`: có số xem trước → "sẽ tách N tam giác"; nháp khác `ap` mà chưa có số →
/// "đang đo…"; đã tách → "đã tách: A → B tam giác" (thêm "(có lưới chạm trần 1,5 triệu)" khi chạm trần); còn lại "chưa tách".
pub fn dong_trang_thai(xem: &XemGocNhin, nhap: NguongTach) -> String {
    let t = &xem.tach;
    match (t.so_vuot, t.ap) {
        (Some(n), _) => format!("sẽ tách {} tam giác", so_cham(n)),
        (None, ap) if ap != Some(nhap) => "đang đo…".to_owned(),
        (None, Some(_)) if t.so_tam == (0, 0) => "đang tách…".to_owned(),
        (None, Some(_)) => {
            let tran = if t.cham_tran { " (có lưới chạm trần 1,5 triệu)" } else { "" };
            format!("đã tách: {} → {} tam giác{tran}", so_cham(t.so_tam.0), so_cham(t.so_tam.1))
        }
        _ => "chưa tách".to_owned(),
    }
}

/// Làm tròn tới 0,1 (số hiện trên thanh) và giữ trong khoảng.
fn tron(v: f32, (min, max, _): (f32, f32, f32)) -> f32 {
    ((v * 10.0).round() / 10.0).clamp(min, max)
}

impl BangGocNhin {
    /// Nút "Tách tam giác" + popup. Phát `TachNhap(Some(nháp))` khi vừa mở và mỗi khi nháp đổi, `TachNhap(None)` khi đóng.
    pub(crate) fn ve_tach(&mut self, ui: &mut Ui, xem: &XemGocNhin, ra: &mut Vec<Lenh>) {
        let r = ui.add(Button::new("Tách tam giác").small().selected(xem.tach.ap.is_some()));
        self.vi_tri.ghi("Tách tam giác", r.rect);
        let (da_mo, mut mo) = (self.tach_mo, false);
        Popup::menu(&r).close_behavior(PopupCloseBehavior::IgnoreClicks).show(|ui| {
            mo = true;
            if !da_mo {
                self.nhap = xem.tach.ap.unwrap_or_default();
            }
            self.noi_dung_tach(ui, xem, ra);
        });
        self.tach_mo = mo;
        let can = mo.then_some(self.nhap);
        if can != self.phat {
            ra.push(Lenh::Xem(LenhXem::TachNhap(can)));
            self.phat = can;
        }
    }

    fn noi_dung_tach(&mut self, ui: &mut Ui, xem: &XemGocNhin, ra: &mut Vec<Lenh>) {
        ui.set_min_width(300.0);
        let mut n = self.nhap;
        let dang = DangSo { so_le: 1, hau_to: " mm", phan_tram: false, vuot: 1.0 };
        let h = hang_thanh(ui, Id::unique(("tach", "canh")), "Cạnh dài hơn", n.canh_mm, TACH_CANH_MM.0..=TACH_CANH_MM.1, false, dang);
        self.vi_tri.ghi("Cạnh dài hơn", h.o);
        if let Some(v) = h.moi {
            n.canh_mm = tron(v, TACH_CANH_MM);
        }
        let h = hang_thanh(ui, Id::unique(("tach", "goc")), "Lệch hơn", n.goc_do, TACH_GOC_DO.0..=TACH_GOC_DO.1, false, DangSo::DO);
        self.vi_tri.ghi("Lệch hơn", h.o);
        if let Some(v) = h.moi {
            n.goc_do = tron(v, TACH_GOC_DO);
        }
        self.nhap = n;
        ui.label(dong_trang_thai(xem, n));
        ui.set_max_width(ui.min_rect().width()); // chú thích tự xuống dòng, không nới popup
        ui.add(egui::Label::new(egui::RichText::new(CHU_THICH).small().weak()).wrap());
        ui.horizontal(|ui| {
            let r = ui.add_enabled(matches!(xem.tach.so_vuot, Some(k) if k > 0), Button::new("Tách"));
            self.vi_tri.ghi("Tách", r.rect);
            if r.clicked() {
                ra.push(Lenh::DatTach { cu: xem.tach.ap, moi: Some(n) });
            }
            let r = ui.add_enabled(xem.tach.ap.is_some(), Button::new("Bỏ tách"));
            self.vi_tri.ghi("Bỏ tách", r.rect);
            if r.clicked() {
                ra.push(Lenh::DatTach { cu: xem.tach.ap, moi: None });
            }
            let r = ui.button("Đóng");
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Đóng tách")); // tên truy cập theo hợp đồng
            self.vi_tri.ghi("Đóng tách", r.rect);
            if r.clicked() {
                ui.close();
            }
        });
    }
}
