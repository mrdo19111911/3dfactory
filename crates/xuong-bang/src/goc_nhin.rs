//! Bảng Góc nhìn (GD-3.1; nay là DẢI HẸP một dòng phía trên vùng 3D; nút "Tách tam giác" + popup ở `chia_nho`; Ánh sáng + chú giải xem `goc_nhin_noi`): nút Trước/Bên/Sau/Vừa khung
//! → `Lenh::Xem(LenhXem::Goc(..))`; ô Khung dây, Hiện xương → `LenhXem::KhungDay/HienXuong` (giá trị MỚI); cuối dải
//! hộp chọn "Ánh sáng: …" (nằm đè lên thanh trên cùng khi cửa sổ đủ rộng, không thì ngay trong dải) liệt kê các gói đèn của `XemGocNhin::ds_anh_sang` (dài bao nhiêu cũng được) →
//! `LenhXem::AnhSang(mã)` (chỉ khi chọn gói khác gói đang dùng).
//! Ô bật tắt và hộp chọn chỉ đọc trạng thái từ `XemGocNhin`, không tự giữ.
use crate::kieu::{Bang, GocNhin, Lenh, LenhXem, NguongTach, XemGocNhin};
use crate::vi_tri::ViTri;
use crate::tham_so::BangThamSo;
use egui::Button;

#[derive(Clone, Debug, Default)]
pub struct BangGocNhin {
    /// Ô các nút ở khung vừa rồi, theo đúng chữ trên nút ("Trước", "Bên", "Sau", "Vừa khung", "Khung dây",
    /// "Hiện xương", "Lệch pháp tuyến", "Tách tam giác", "Ánh sáng" (hộp chọn); khi popup Tách mở: "Cạnh dài hơn", "Lệch hơn",
    /// "Tách", "Bỏ tách", "Đóng tách").
    pub vi_tri: ViTri,
    /// Ô từng mục của hộp chọn Ánh sáng ở khung vừa rồi, theo tên gói (rỗng khi hộp đang đóng). Tách khỏi `vi_tri`
    /// vì tên gói đọc từ tệp, không phải chữ cố định.
    pub o_anh_sang: Vec<(String, egui::Rect)>,
    /// Bảng tham số của gói đèn đang chọn (popup "Chỉnh đèn").
    pub(crate) tham_so: BangThamSo,
    /// Ngưỡng NHÁP của popup Tách (đặt lại lúc mở: = đang áp nếu có, không thì mặc định).
    pub(crate) nhap: NguongTach,
    /// Popup Tách có đang mở ở khung trước không.
    pub(crate) tach_mo: bool,
    /// Giá trị `TachNhap` đã phát gần nhất (`None` = đã báo đóng), để không phát lặp.
    pub(crate) phat: Option<NguongTach>,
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
            self.ve_tach(ui, xem, ra);
            // cửa sổ hẹp: hộp Ánh sáng nằm ngay trong dải (không có chỗ nổi ở thanh trên)
            if crate::goc_nhin_noi::hop_trong_dai(ui) {
                self.ve_hop_anh_sang(ui, xem, ra);
            }
        });
        self.ve_anh_sang(ui, xem, ra);
        if let Some(mau) = xem.lech_phap_tuyen {
            self.ve_chu_giai(ui, mau);
        }
    }
}
