//! Bố cục mục con của thẻ Dáng người (chế độ `viet` khi thanh đã xếp vào các vùng của `ten_viet`): bảng chỉ hiện
//! thanh của MỤC đang chọn (`muc`): 0 = danh sách phẳng thanh chính; k = vùng thứ k−1, chia thành các PHẦN đóng/mở
//! (tối đa một phần mở, mặc định phần đầu). Đang gõ tìm hoặc bật "chỉ hiện thanh đã chỉnh" → một danh sách phẳng
//! xuyên mọi mục. Phần đóng không dựng thanh con; hàng ngoài vùng nhìn thấy của ô cuộn chỉ chiếm chỗ (bước cao
//! đã đo), không dựng.
use super::{bo_dau, khop, CachVe, NhomThanh};
use crate::nav::HO_PHACH;
use crate::kieu::{Lenh, ThanhXem};
use crate::thanh_keo::{khac_hien, TheoDoiKeo};
use crate::ten_viet;
use egui::{Align, Button, Frame, Layout, Margin, RichText, Ui};

/// Thanh thân "đã chỉnh" theo đúng số đang hiện (phần trăm nguyên); mọi chấm/đếm/nút "Đặt lại" dùng hàm này.
pub(crate) fn lech(t: &ThanhXem) -> bool {
    khac_hien(t.gia_tri, t.mac_dinh, t.min, t.max)
}

impl NhomThanh {
    /// Chỉ số các thanh của mục `muc` (0 = thanh chính; k = vùng k−1) vào `ra`.
    pub fn thanh_cua_muc(&self, thanh: &[ThanhXem], muc: usize, ra: &mut Vec<u32>) {
        ra.clear();
        if muc == 0 {
            let ao = |k: &str| self.gop.iter().position(|t| t.ten == k).map(|g| thanh.len() + g);
            ra.extend(self.hang_cao(thanh.len()).map(|i| i as u32));
            ra.extend(ten_viet::thanh_chinh().iter().filter_map(|k| thanh.iter().position(|t| t.ten == *k).or_else(|| ao(k))).map(|i| i as u32));
        } else if let Some(v) = ten_viet::vung(muc - 1) {
            ra.extend((0..thanh.len() as u32).filter(|&i| thanh[i as usize].nhom == v));
        }
    }

    pub(super) fn ve_vung(&mut self, ui: &mut Ui, thanh: &[ThanhXem], cach: CachVe<'_>, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
        let n = thanh.len();
        if self.cao.len() != n + self.gop.len() {
            self.cao = vec![0.0; n + self.gop.len()];
        }
        let mut tam = std::mem::take(&mut self.tam);
        if !cach.loc.is_empty() || self.chi_da_chinh {
            let kim = bo_dau(cach.loc);
            tam.clear();
            tam.extend(self.hang_cao(n).into_iter().chain(0..n).filter(|&i| {
                let t = thanh.get(i).unwrap_or_else(|| &self.gop[i - n]);
                (!self.chi_da_chinh || self.lech_i(thanh, i)) && khop(true, t, cach.loc, &kim)
            }).map(|i| i as u32));
            if tam.is_empty() {
                ui.weak("Không có thanh nào khớp. Xoá ô tìm hoặc bỏ lọc để xem lại đủ thanh.");
            }
            self.ve_ds(ui, thanh, &tam, cach, keo, ra);
        } else if self.muc == 0 {
            self.thanh_cua_muc(thanh, 0, &mut tam);
            self.ve_ds(ui, thanh, &tam, cach, keo, ra);
        } else {
            self.thanh_cua_muc(thanh, self.muc, &mut tam);
            self.ve_cac_phan(ui, thanh, &tam, cach, keo, ra);
        }
        self.tam = tam;
    }

    /// Các phần của vùng đang xem; `vung_ds` = chỉ số thanh của cả vùng.
    fn ve_cac_phan(&mut self, ui: &mut Ui, thanh: &[ThanhXem], vung_ds: &[u32], cach: CachVe<'_>, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
        let v = ten_viet::vung(self.muc - 1).unwrap_or("");
        let ps = ten_viet::phan(v);
        let cua: Vec<usize> = vung_ds.iter().map(|&i| ten_viet::phan_cua(v, &thanh[i as usize].ten)).collect();
        let mut ds = Vec::new();
        for (k, ten) in ps.iter().enumerate() {
            ds.clear();
            ds.extend(vung_ds.iter().zip(&cua).filter(|(_, c)| **c == k).map(|(&i, _)| i));
            let da = ds.iter().filter(|&&i| lech(&thanh[i as usize])).count();
            let mo = self.phan_mo == k;
            let bam = Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(4).inner_margin(Margin::symmetric(4, 2)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let bam = ui.add(Button::new(format!("{}  {ten}", if mo { "–" } else { "+" })).frame(false)).clicked();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.weak(ds.len().to_string());
                        if da > 0 {
                            ui.label(RichText::new(format!("{da} đã chỉnh")).color(HO_PHACH));
                        }
                    });
                    bam
                })
                .inner
            });
            if bam.inner {
                self.phan_mo = if mo { usize::MAX } else { k };
            }
            if mo {
                self.ve_ds(ui, thanh, &ds, cach, keo, ra);
            }
        }
    }

    /// Các hàng `ds`; hàng ngoài vùng nhìn thấy chỉ `add_space` đúng bước cao đã đo (chưa đo → ước bằng hàng một dòng).
    fn ve_ds(&mut self, ui: &mut Ui, thanh: &[ThanhXem], ds: &[u32], cach: CachVe<'_>, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
        let (nhin, uoc) = (ui.clip_rect(), ui.spacing().interact_size.y + ui.spacing().item_spacing.y);
        for &i in ds {
            let (y, dai) = (ui.cursor().min.y, self.cao[i as usize]);
            let buoc = if dai > 0.0 { dai } else { uoc };
            if y + buoc < nhin.min.y || y > nhin.max.y {
                ui.add_space(buoc);
                continue;
            }
            self.ve_hang(ui, thanh, i as usize, cach, keo, ra);
            self.cao[i as usize] = ui.cursor().min.y - y;
        }
    }
}
