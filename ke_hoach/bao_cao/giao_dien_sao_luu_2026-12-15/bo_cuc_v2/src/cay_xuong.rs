//! Bảng Xương (GD-3.1, từ `xuong-xem/src/bang/muc_xuong.rs`): cây xương thụt lề theo cha–con, gập mở, lọc,
//! chỉ dựng hàng đang thấy. Bấm tên → `Lenh::Xem(LenhXem::ChonXuong(..))` (bấm lại xương đang chọn = bỏ chọn).
//! Phần xoay tay (3 thanh + "Về 0") ở `xoay_tay.rs`; dựng hàng cây ở `cay_xuong_hang.rs`.
use crate::cay_xuong_hang::{CayHang, HangCay};
use crate::kieu::{Bang, Lenh, LenhXem, XemCayXuong};
use crate::loc::OLoc;
use crate::thanh_keo::TheoDoiKeo;
use crate::vi_tri::ViTri;
use crate::xoay_tay::{da_xoay, ve_xoay};
use egui::{Button, CollapsingHeader, RichText, ScrollArea, Ui};

const CAO_CAY: f32 = 280.0;
const THUT: f32 = 10.0;
const RONG_NUT: f32 = 14.0;

#[derive(Clone, Debug, Default)]
pub struct BangCayXuong {
    pub loc: OLoc,
    /// Xương đang gập (con cháu bị ẩn); tự co giãn theo số xương.
    pub gap: Vec<bool>,
    /// Ô các nút ("mở hết", "gập hết", "Về 0", "Về 0 tất cả") ở khung vừa rồi.
    pub vi_tri: ViTri,
    pub cay: CayHang,
    /// (chỉ số xương, ô tên) các hàng đã vẽ ở khung vừa rồi.
    pub o_ten: Vec<(u32, egui::Rect)>,
    keo: TheoDoiKeo,
}

impl BangCayXuong {
    /// Bảng bị ẩn (đổi thẻ) khi đang kéo: phát `KetThucKeo` ngay để nhóm hoàn tác không treo.
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }
}

impl Bang for BangCayXuong {
    type Xem = XemCayXuong;

    fn ten(&self) -> &'static str {
        "cay_xuong"
    }

    fn ve(&mut self, ui: &mut egui::Ui, xem: &XemCayXuong, ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        self.vi_tri.xoa();
        self.o_ten.clear();
        self.gap.resize(xem.xuong.len(), false);
        let so_xoay = xem.xuong.iter().filter(|x| da_xoay(x.xoay_tay)).count();
        let tieu_de = if so_xoay > 0 { format!("Xương ({so_xoay} đã xoay)") } else { "Xương".to_owned() };
        CollapsingHeader::new(tieu_de).id_salt("muc_xuong").default_open(true).show(ui, |ui| {
            self.hang_loc(ui);
            self.cay.dung(&xem.xuong, &self.gap, self.loc.thuong());
            self.ve_cay(ui, xem, ra);
            ui.separator();
            ve_xoay(ui, xem, so_xoay, &mut self.keo, &mut self.vi_tri, ra);
        });
        self.keo.cuoi_khung(ra);
    }
}

impl BangCayXuong {
    /// Ô lọc + "mở hết" / "gập hết" (xuống dòng khi bảng hẹp).
    fn hang_loc(&mut self, ui: &mut Ui) {
        self.loc.ve(ui, "lọc theo tên");
        ui.horizontal_wrapped(|ui| {
            for (chu, gap) in [("mở hết", false), ("gập hết", true)] {
                let r = ui.small_button(chu);
                self.vi_tri.ghi(chu, r.rect);
                if r.clicked() {
                    self.gap.iter_mut().for_each(|g| *g = gap);
                }
            }
        });
    }

    /// Vùng cuộn chứa cây; chỉ dựng widget cho các hàng nằm trong khung nhìn.
    fn ve_cay(&mut self, ui: &mut Ui, xem: &XemCayXuong, ra: &mut Vec<Lenh>) {
        if self.cay.hang.is_empty() {
            ui.weak(if xem.xuong.is_empty() { "Không có xương nào." } else { "Không có xương nào khớp." });
            return;
        }
        let (hang, gap, o_ten) = (&self.cay.hang, &mut self.gap, &mut self.o_ten);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let cao_hang = ui.spacing().interact_size.y;
            ScrollArea::both().id_salt("cuon_cay_xuong").max_height(CAO_CAY).auto_shrink([false, true]).show_rows(
                ui,
                cao_hang,
                hang.len(),
                |ui, khoang| {
                    for &h in &hang[khoang] {
                        mot_hang(ui, xem, gap, h, ra, o_ten);
                    }
                },
            );
        });
    }
}

/// Một hàng: thụt lề, nút gập/mở (nếu có con), tên bấm được. Xương đã xoay tay thì chữ đậm kèm dấu •.
fn mot_hang(ui: &mut Ui, xem: &XemCayXuong, gap: &mut [bool], h: HangCay, ra: &mut Vec<Lenh>, o_ten: &mut Vec<(u32, egui::Rect)>) {
    let i = h.xuong as usize;
    let x = &xem.xuong[i];
    ui.push_id(i, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(h.sau as f32 * THUT);
            if h.co_con {
                let ky = if gap[i] { "+" } else { "-" };
                let nut = Button::new(RichText::new(ky).monospace()).frame(false).min_size(egui::vec2(RONG_NUT, 0.0));
                if ui.add(nut).clicked() {
                    gap[i] = !gap[i];
                }
            } else {
                ui.add_space(RONG_NUT + 2.0);
            }
            let chu = if da_xoay(x.xoay_tay) {
                RichText::new(format!("{} •", x.ten)).small().strong()
            } else {
                RichText::new(x.ten.as_str()).small()
            };
            let dang_chon = xem.chon == Some(i);
            let r = ui.selectable_label(dang_chon, chu);
            o_ten.push((h.xuong, r.rect));
            if r.clicked() {
                let moi = if dang_chon { None } else { Some(x.ten.clone()) };
                ra.push(Lenh::Xem(LenhXem::ChonXuong(moi)));
            }
        });
    });
}
