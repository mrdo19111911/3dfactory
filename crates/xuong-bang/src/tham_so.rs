//! Bảng tham số tự vẽ của một gói (chặng C1): mỗi `[[tham_so]]` của gói một thanh trượt (số) hoặc một ô bật-tắt.
//! Bảng chỉ đọc `ThamSoXem` và phát `Lenh::DatThamSo`. 
use crate::kieu::Lenh;
use crate::thanh_keo::{day_nhom, hang_thanh, DangSo, TheoDoiKeo};
use egui::{Id, RichText};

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

/// Giá trị mới từ giá trị thô `v` (vị trí chuột): có `buoc` ⇒ bội của `buoc` tính từ `min`; `nguyen` ⇒ làm tròn;
/// cuối cùng kẹp vào `[min, max]`.
/// Nấc tính bằng f64 rồi mới đổi về f32 (nấc trùng số trong tệp thì ra đúng số đó, không lệch 1 ulp).
pub fn gia_tri_moi(min: f32, max: f32, buoc: Option<f32>, nguyen: bool, v: f32) -> f32 {
    let mut v = v;
    if let Some(b) = buoc.filter(|b| b.is_finite() && *b > 0.0) {
        let (m, b) = (f64::from(min), f64::from(b));
        v = (m + ((f64::from(v) - m) / b).round() * b) as f32;
    }
    if nguyen {
        v = v.round();
    }
    v.clamp(min, max)
}

/// Số chữ số thập phân khi hiện: `nguyen` ⇒ 0; ngược lại đủ thấy được bước nhỏ nhất (`buoc`, hoặc 1/100 độ rộng khoảng), tối đa 4.
pub fn so_le(min: f32, max: f32, buoc: Option<f32>, nguyen: bool) -> usize {
    if nguyen {
        return 0;
    }
    let b = buoc.filter(|b| b.is_finite() && *b > 0.0).unwrap_or((max - min) / 100.0);
    if !(b.is_finite() && b > 0.0) {
        return 2;
    }
    ((-b.log10() - 1e-4).ceil().max(0.0) as usize).min(4)
}

#[derive(Clone, Debug, Default)]
pub struct BangThamSo {
    keo: TheoDoiKeo,
}

impl BangThamSo {
    /// Vẽ các tham số `ds` (rỗng = không vẽ gì); đổi giá trị → `Lenh::DatThamSo` vào `ra`.
    pub fn ve(&mut self, ui: &mut egui::Ui, ds: &[ThamSoXem], ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        if !ds.is_empty() {
            for t in ds {
                self.hang(ui, t, ra);
            }
            if ds.iter().any(|t| t.gia_tri.is_some()) && ui.small_button("Đặt lại").clicked() {
                let lenh = ds.iter().filter(|t| t.gia_tri.is_some()).map(|t| Lenh::DatThamSo { khoa: t.khoa.clone(), cu: t.gia_tri, moi: None });
                day_nhom(ra, lenh);
            }
        }
        self.keo.cuoi_khung(ra);
    }

    fn hang(&mut self, ui: &mut egui::Ui, t: &ThamSoXem, ra: &mut Vec<Lenh>) {
        let id = Id::unique(("tham_so", t.khoa.as_str()));
        let hien = t.gia_tri.unwrap_or(t.mac_dinh);
        match t.kieu {
            KieuThamSoXem::So { min, max, buoc, nguyen } => {
                let dang = DangSo { so_le: so_le(min, max, buoc, nguyen), hau_to: "", phan_tram: false, vuot: 1.0, dau: false };
                let r = hang_thanh(ui, id, &t.ten, hien, min..=max, t.gia_tri.is_some(), dang);
                let nhan = ui.input(|i| i.pointer.primary_down());
                if r.giu || (nhan && self.keo.dang_keo()) {
                    self.keo.giu();
                }
                // về (gần đúng) mặc định ⇒ `moi: None`: xoá ghi đè, hết in đậm
                let mac_dinh = |v: f32| match buoc.filter(|b| b.is_finite() && *b > 0.0) {
                    Some(b) => (v - t.mac_dinh).abs() <= b / 1000.0,
                    None => v == t.mac_dinh,
                };
                let moi = r.moi.map(|v| gia_tri_moi(min, max, buoc, nguyen, v)).map(|v| (!mac_dinh(v)).then_some(v));
                if let Some(moi) = moi.filter(|m| *m != t.gia_tri) {
                    self.keo.doi(nhan, Lenh::DatThamSo { khoa: t.khoa.clone(), cu: t.gia_tri, moi }, ra);
                }
            }
            KieuThamSoXem::BatTat => {
                let mut bat = hien >= 0.5;
                let chu = if t.gia_tri.is_some() { RichText::new(&t.ten).strong() } else { RichText::new(&t.ten) };
                if ui.push_id(id, |ui| ui.checkbox(&mut bat, chu)).inner.changed() {
                    let v = if bat { 1.0 } else { 0.0 };
                    ra.push(Lenh::DatThamSo { khoa: t.khoa.clone(), cu: t.gia_tri, moi: (v != t.mac_dinh).then_some(v) });
                }
            }
        }
    }

    /// Kết thúc lần kéo còn dở (bảng không còn được vẽ).
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }
}
