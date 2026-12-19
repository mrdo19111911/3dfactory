//! Bảng tham số tự vẽ của một gói (chặng C1): mỗi `[[tham_so]]` của gói một thanh trượt (số) hoặc một ô bật-tắt.
//! Bảng chỉ đọc `ThamSoXem` và phát `Lenh::DatThamSo`. (Khung — phần vẽ do agent B1 điền.)
use crate::kieu::Lenh;
use crate::thanh_keo::TheoDoiKeo;

/// Kiểu một tham số: số (thanh trượt) hoặc bật-tắt (ô đánh dấu).
#[derive(Clone, Debug, PartialEq)]
pub enum KieuThamSoXem {
    So { min: f32, max: f32, buoc: Option<f32>, nguyen: bool },
    BatTat,
}

/// Một tham số gói đang hiện.
#[derive(Clone, Debug, PartialEq)]
pub struct ThamSoXem {
    /// Khoá ĐẦY ĐỦ trong `DuAn.tham_so`: "<loai>/<ma_goi>/<khoa>".
    pub khoa: String,
    pub ten: String,
    pub kieu: KieuThamSoXem,
    pub mac_dinh: f32,
    /// `Some` = đang ghi đè (đã kẹp); `None` = dùng `mac_dinh`.
    pub gia_tri: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct BangThamSo {
    keo: TheoDoiKeo,
}

impl BangThamSo {
    /// Vẽ các tham số `ds` (rỗng = không vẽ gì); đổi giá trị → `Lenh::DatThamSo` vào `ra`.
    pub fn ve(&mut self, _ui: &mut egui::Ui, _ds: &[ThamSoXem], ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        self.keo.cuoi_khung(ra);
    }

    /// Kết thúc lần kéo còn dở (bảng không còn được vẽ).
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }
}
