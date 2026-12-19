//! Tô các phần của thân mở từ GLB (`phan_glb.rs`) bằng các kiểu vật liệu sẵn có. Phần người dùng chưa chỉnh màu → màu và
//! ảnh của tệp; đã chỉnh → đúng như nhân vật của app.
use crate::canh::vl_toc;
use crate::ghep::mat_mi::BoPhan;
use crate::ghep::mau_ao::AnhVai;
use crate::ghep::phan_glb::{Loai, PhanTep};
use crate::ngoai_hinh::{vat_lieu, NgoaiHinh};
use std::sync::Arc;
use xuong_ve::kieu::{BoVe, IdAnh, VatLieu, VatVe, VlDa, VlMat, VlToc, VlVai};

impl PhanTep {
    /// Vật liệu của phần `i`; `id` = ảnh của `mau` đã lên bộ vẽ; None = ẩn.
    fn vat_lieu(&self, i: usize, n: &NgoaiHinh, id: &[IdAnh]) -> Option<VatLieu> {
        let (p, a) = (&self.phan[i], &self.mau.phan[i]);
        let anh = |k: Option<usize>| id.get(k?).copied();
        let soi = |n: &NgoaiHinh| {
            let n = NgoaiHinh { mau_toc: n.mau_toc.or(p.mau.map(|m| m[0])), ..*n };
            Some(VatLieu::Toc(VlToc { anh_alpha: anh(a.anh_mau), ..vl_toc(None, &n) }))
        };
        let Loai::Be(b) = p.loai else {
            return match p.loai {
                Loai::Vai => Some(VatLieu::Vai(VlVai { mau: anh(a.anh_mau), mau_goc: a.mau_goc, phap: anh(a.anh_phap), ..VlVai::default() })),
                Loai::Toc => soi(n),
                _ => soi(&NgoaiHinh::default()),
            };
        };
        // màu chưa chọn → lấy của tệp làm gốc (thanh đậm nhạt vẫn chạy trên màu đó)
        let md = NgoaiHinh::default();
        let cua = |b: BoPhan| self.phan.iter().find(|p| p.loai == Loai::Be(b)).and_then(|p| p.mau);
        let theo = |n: &NgoaiHinh| {
            let mut n = *n;
            if let Some([da, moi]) = cua(BoPhan::Da).filter(|_| n.mau_da == md.mau_da) {
                (n.mau_da, n.mau_moi) = (da, n.mau_moi.or(Some(moi)));
            }
            if let Some([may, _]) = cua(BoPhan::LongMay).filter(|_| n.mau_long_may == md.mau_long_may) {
                n.mau_long_may = may;
            }
            n
        };
        let v = vat_lieu(b, &theo(n));
        match (v, p.mau.filter(|_| vat_lieu(b, &theo(n)) == vat_lieu(b, &theo(&md)))) {
            (Some(VatLieu::Da(v)), Some([dau, cuoi])) => {
                // đầu phải của dải màu: môi, cửa miệng (vùng 2) hoặc da dưới mi, mày (vùng 3)
                let vung = |x: ([f32; 3], f32)| (cuoi, x.1);
                let vung_3 = if b == BoPhan::Da { v.vung_3 } else { v.vung_3.map(vung) };
                Some(VatLieu::Da(VlDa { mau_goc: dau, nham: p.nham, vung_2: v.vung_2.map(vung), vung_3, ..v }))
            }
            (Some(VatLieu::Mat(v)), Some(_)) if b == BoPhan::Mat => Some(VatLieu::Mat(VlMat { mong: anh(a.anh_mau), ..v })),
            (v, _) => v,
        }
    }
}

/// Phần của tệp GLB đang hiện trên cảnh + ảnh của nó trên bộ vẽ.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CanhTep {
    phan: Option<Arc<PhanTep>>,
    anh: AnhVai,
    /// Ảnh còn đang lên bộ vẽ (phần tạm hiện màu trơn).
    pub(crate) cho: bool,
}

impl CanhTep {
    /// Thân mới lên cảnh.
    pub(crate) fn dat(&mut self, phan: Option<&Arc<PhanTep>>) {
        if self.phan.as_ref().map(Arc::as_ptr) != phan.map(Arc::as_ptr) {
            (self.phan, self.cho) = (phan.cloned(), true);
        }
    }

    /// Đưa tiếp ảnh lên bộ vẽ. Trả true khi vừa lên đủ.
    pub(crate) fn tai(&mut self, bv: &mut dyn BoVe) -> bool {
        self.cho && {
            self.cho = !self.anh.dat(&[self.phan.as_ref().map(|p| p.mau.clone())], bv);
            !self.cho
        }
    }

    /// Đặt vật liệu cho `vat` (các lưới tầng GanDa đứng đầu).
    pub(crate) fn ap(&self, vat: &mut [VatVe], n: &NgoaiHinh) {
        let Some(p) = &self.phan else { return };
        for (i, v) in vat.iter_mut().take(p.phan.len()).enumerate() {
            let vl = p.vat_lieu(i, n, self.anh.id(&p.mau));
            v.hien = vl.is_some();
            v.vat_lieu = vl.unwrap_or(VatLieu::Don([0.0; 3]));
        }
    }
}
