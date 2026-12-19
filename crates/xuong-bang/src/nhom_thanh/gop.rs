//! Hàng ẢO của thanh chính, KHÔNG nằm trong `xem.thanh` (chỉ số ≥ số thanh thật):
//! - thanh GỘP (`gop` trong `ten_viet.tsv`, vd. "Chân dài" = 4 thanh dài đùi/cẳng chân trái/phải): giá trị là phần đầu
//!   thanh (1 = 100 %), trung bình của các thành phần; kéo = đặt CÙNG phần trăm cho mọi thành phần, mỗi thanh tính theo
//!   đầu thanh của chính nó (một bước hoàn tác); "đặt lại" = đưa các thành phần về mặc định;
//! - "Chiều cao" (hàng cuối): cỡ người `k` hiện ra cm, kéo phát `Lenh::DatCoNguoi`.
use super::{vung::lech, NhomThanh};
use crate::kieu::{Lenh, TangId, ThanhXem, XemTaoThan};
use crate::ten_viet;
use crate::thanh_keo::phan_tram;

pub const CHIEU_CAO: &str = "Chiều cao";
/// Khoảng kéo của Chiều cao (cm): chỉ dáng người lớn.
const CAO_CM: (f32, f32) = (150.0, 220.0);

/// Thành phần đang có của thanh gộp `ten` trong `thanh`.
fn thanh_phan<'a>(thanh: &'a [ThanhXem], ten: &str) -> Vec<&'a ThanhXem> {
    let ds = ten_viet::gop(ten).unwrap_or(&[]);
    ds.iter().filter_map(|k| thanh.iter().find(|t| t.ten == *k)).collect()
}

/// Hàng ảo của thanh gộp `ten` + "có thành phần khác mặc định". `None` = thanh nguồn không có thành phần nào.
pub fn tinh(thanh: &[ThanhXem], ten: &str) -> Option<(ThanhXem, bool)> {
    let ds = thanh_phan(thanh, ten);
    let (a, n) = (ds.first()?, ds.len() as f32);
    let tb = |f: fn(&ThanhXem) -> f32| ds.iter().map(|t| phan_tram(f(t), t.min, t.max) / 100.0).sum::<f32>() / n;
    let hang = ThanhXem {
        ten: ten.to_owned(),
        nhom: a.nhom.clone(),
        min: -1.0,
        max: 1.0,
        mac_dinh: tb(|t| t.mac_dinh),
        gia_tri: tb(|t| t.gia_tri),
    };
    Some((hang, ds.iter().any(|t| lech(t))))
}

/// Lệnh đặt thanh gộp `ten`: `Some(p)` = đặt mỗi thành phần ở phần `p` của đầu thanh nó; `None` = đưa về mặc định (chỉ các thành phần đang lệch).
pub fn lenh(thanh: &[ThanhXem], ten: &str, p: Option<f32>) -> Vec<Lenh> {
    let ds = thanh_phan(thanh, ten).into_iter();
    let ds = ds.filter(|t| p.is_some() || t.gia_tri != t.mac_dinh);
    let moi = |t: &ThanhXem| p.map(|p| p * if p < 0.0 { t.min.abs() } else { t.max.abs() });
    ds.map(|t| Lenh::DatThanh { tang: TangId::Than, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: moi(t) }).collect()
}

/// Chiều cao đã chỉnh: khác gốc ở số cm đang hiện.
pub fn cao_lech(xem: &XemTaoThan) -> bool {
    (xem.co_nguoi * xem.cao_goc_m * 100.0).round() != (xem.cao_goc_m * 100.0).round()
}

impl NhomThanh {
    /// Tính lại các hàng ảo của thanh chính (gọi mỗi khung trước khi vẽ).
    pub fn dat_gop(&mut self, xem: &XemTaoThan) {
        self.gop.clear();
        self.gop_lech.clear();
        for k in ten_viet::thanh_chinh() {
            if let Some((h, l)) = tinh(&xem.thanh, k) {
                self.gop.push(h);
                self.gop_lech.push(l);
            }
        }
        self.co_nguoi = xem.co_nguoi;
        if xem.cao_goc_m > 0.0 {
            let goc = xem.cao_goc_m * 100.0;
            self.gop.push(ThanhXem { ten: CHIEU_CAO.into(), nhom: String::new(), min: CAO_CM.0, max: CAO_CM.1, mac_dinh: goc, gia_tri: xem.co_nguoi * goc });
            self.gop_lech.push(cao_lech(xem));
        }
    }

    /// Chỉ số hàng "Chiều cao" (`n` = số thanh thật); `None` = chưa biết chiều cao gốc.
    pub fn hang_cao(&self, n: usize) -> Option<usize> {
        self.gop.last().filter(|t| t.ten == CHIEU_CAO).map(|_| n + self.gop.len() - 1)
    }

    /// Lệnh đặt hàng ảo `g`: `Some(v)` = giá trị đang hiện trên hàng; `None` = đặt lại.
    pub(super) fn lenh_ao(&self, thanh: &[ThanhXem], g: usize, v: Option<f32>) -> Vec<Lenh> {
        let h = &self.gop[g];
        if h.ten != CHIEU_CAO {
            return lenh(thanh, &h.ten, v);
        }
        let (cu, moi) = (self.co_nguoi, v.map_or(1.0, |cm| cm / h.mac_dinh));
        if moi == cu { vec![] } else { vec![Lenh::DatCoNguoi { cu, moi }] }
    }

    /// Hàng `i` (chỉ số < số thanh thật = thanh thật; còn lại = hàng ảo) có lệch mặc định không.
    pub fn lech_i(&self, thanh: &[ThanhXem], i: usize) -> bool {
        thanh.get(i).map_or_else(|| self.gop_lech[i - thanh.len()], lech)
    }

    /// Số thanh người dùng thấy đã chỉnh: thanh thật lệch (trừ thành phần của thanh gộp, vì chúng hiện thành MỘT hàng) + hàng ảo lệch.
    pub fn so_da_chinh(&self, thanh: &[ThanhXem]) -> usize {
        let la_phan = |t: &ThanhXem| ten_viet::thanh_chinh().iter().filter_map(|k| ten_viet::gop(k)).any(|d| d.contains(&t.ten.as_str()));
        thanh.iter().filter(|t| lech(t) && !la_phan(t)).count() + self.gop_lech.iter().filter(|&&l| l).count()
    }

    /// Lệnh "đặt lại" của hàng `i` (thanh thật lệch → một lệnh; hàng ảo → các thành phần lệch).
    pub fn lenh_dat_lai(&self, thanh: &[ThanhXem], i: usize) -> Vec<Lenh> {
        match thanh.get(i) {
            Some(t) if lech(t) => vec![Lenh::DatThanh { tang: TangId::Than, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: None }],
            Some(_) => vec![],
            None if self.lech_i(thanh, i) => self.lenh_ao(thanh, i - thanh.len(), None),
            None => vec![],
        }
    }
}
