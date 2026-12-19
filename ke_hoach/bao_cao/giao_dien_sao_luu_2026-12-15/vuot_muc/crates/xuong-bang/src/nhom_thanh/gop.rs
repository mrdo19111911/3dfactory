//! Thanh GỘP của thanh chính (`gop` trong `ten_viet.tsv`, vd. "Chân dài" = 4 thanh dài đùi/cẳng chân trái/phải):
//! hàng ảo, KHÔNG nằm trong `xem.thanh` (chỉ số ≥ số thanh thật). Giá trị hiện = trung bình các thành phần; kéo = đặt
//! CÙNG giá trị cho mọi thành phần (một bước hoàn tác); "đặt lại" = đưa các thành phần về mặc định.
use super::NhomThanh;
use crate::kieu::{Lenh, TangId, ThanhXem};
use crate::ten_viet;

/// Thành phần đang có của thanh gộp `ten` trong `thanh`.
fn thanh_phan<'a>(thanh: &'a [ThanhXem], ten: &str) -> Vec<&'a ThanhXem> {
    let ds = ten_viet::gop(ten).unwrap_or(&[]);
    ds.iter().filter_map(|k| thanh.iter().find(|t| t.ten == *k)).collect()
}

/// Hàng ảo của thanh gộp `ten` + "có thành phần khác mặc định". `None` = thanh nguồn không có thành phần nào.
pub fn tinh(thanh: &[ThanhXem], ten: &str) -> Option<(ThanhXem, bool)> {
    let ds = thanh_phan(thanh, ten);
    let (a, n) = (ds.first()?, ds.len() as f32);
    let tb = |f: fn(&ThanhXem) -> f32| ds.iter().map(|t| f(t)).sum::<f32>() / n;
    let hang = ThanhXem {
        ten: ten.to_owned(),
        nhom: a.nhom.clone(),
        min: ds.iter().map(|t| t.min).fold(f32::INFINITY, f32::min),
        max: ds.iter().map(|t| t.max).fold(f32::NEG_INFINITY, f32::max),
        mac_dinh: tb(|t| t.mac_dinh),
        gia_tri: tb(|t| t.gia_tri),
    };
    Some((hang, ds.iter().any(|t| t.gia_tri != t.mac_dinh)))
}

/// Lệnh đặt thanh gộp `ten`: `Some(v)` = đặt chung `v`; `None` = đưa về mặc định (chỉ các thành phần đang lệch).
pub fn lenh(thanh: &[ThanhXem], ten: &str, v: Option<f32>) -> Vec<Lenh> {
    let ds = thanh_phan(thanh, ten).into_iter();
    let ds = ds.filter(|t| v.is_some() || t.gia_tri != t.mac_dinh);
    ds.map(|t| Lenh::DatThanh { tang: TangId::Than, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: v }).collect()
}

impl NhomThanh {
    /// Tính lại các hàng ảo của thanh chính (gọi mỗi khung trước khi vẽ).
    pub fn dat_gop(&mut self, thanh: &[ThanhXem]) {
        self.gop.clear();
        self.gop_lech.clear();
        for k in ten_viet::thanh_chinh() {
            if let Some((h, l)) = tinh(thanh, k) {
                self.gop.push(h);
                self.gop_lech.push(l);
            }
        }
    }

    /// Hàng `i` (chỉ số < số thanh thật = thanh thật; còn lại = hàng ảo) có lệch mặc định không.
    pub(super) fn lech_i(&self, thanh: &[ThanhXem], i: usize) -> bool {
        thanh.get(i).map_or_else(|| self.gop_lech[i - thanh.len()], |t| t.gia_tri != t.mac_dinh)
    }

    /// Lệnh "đặt lại" của hàng `i` (thanh thật lệch → một lệnh; hàng ảo → các thành phần lệch).
    pub fn lenh_dat_lai(&self, thanh: &[ThanhXem], i: usize) -> Vec<Lenh> {
        match thanh.get(i) {
            Some(t) if t.gia_tri != t.mac_dinh => vec![Lenh::DatThanh { tang: TangId::Than, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: None }],
            Some(_) => vec![],
            None => lenh(thanh, &self.gop[i - thanh.len()].ten, None),
        }
    }
}
