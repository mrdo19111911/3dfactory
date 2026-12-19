//! Bảng Tạo thân (GD-3.2, thiết kế 2026-12-16): thẻ Dáng người chia MỤC CON ở cột trái (`nav`: Thanh chính + 6 vùng,
//! kèm số thanh và chấm cam nếu có thanh đã chỉnh); bảng này CHỈ hiện thanh của mục đang chọn (`ds.muc`), ô tìm và
//! "Chỉ hiện thanh đã chỉnh" áp dụng cho mọi mục (danh sách phẳng). "Đặt lại mục này" / "Đặt lại tất cả" =
//! `Lenh::DatThanh { tang: Than, moi: None }` gói MỘT bước hoàn tác; kéo thanh bọc `BatDauKeo … KetThucKeo`.
//! Đổi mục không phát lệnh. Thanh không xếp vùng (nguồn giả/GLB) vẽ kiểu cũ: mọi nhóm mở. Chung: `nhom_thanh.rs`.
use crate::kieu::{Bang, Lenh, TangId, ThanhXem, XemTaoThan};
use crate::loc::OLoc;
use crate::nav::hang_nav;
use crate::nhom_thanh::{gop, CachVe, NhomThanh};
use crate::ngoai_hinh::NgoaiHinh;
use crate::ngoai_hinh_bang;
use crate::ten_viet;
use crate::thanh_keo::{day_nhom, TheoDoiKeo};
use egui::{Align, Button, Layout, Rect, RichText, Ui};

/// Số mục con: Thanh chính + 6 vùng.
pub const SO_MUC: usize = 7;

#[derive(Clone, Debug)]
pub struct BangTaoThan {
    pub loc: OLoc,
    pub ds: NhomThanh,
    /// Ô nút "Đặt lại …" (mục này / tất cả) ở khung vừa rồi.
    pub nut_tat_ca: Rect,
    /// Ô các mục con ở cột trái (theo thứ tự mục) ở khung vừa rồi; `Rect::NOTHING` = chưa vẽ.
    pub o_muc: [Rect; SO_MUC],
    /// Phần Màu sắc (mục Đầu và mặt) đang mở.
    mau_mo: bool,
    keo: TheoDoiKeo,
}

impl Default for BangTaoThan {
    fn default() -> Self {
        let mut ds = NhomThanh::default();
        ds.viet = true;
        BangTaoThan { loc: OLoc::default(), ds, nut_tat_ca: Rect::NOTHING, o_muc: [Rect::NOTHING; SO_MUC], mau_mo: true, keo: TheoDoiKeo::default() }
    }
}

/// Phần lớn thanh đã xếp vào các vùng của `ten_viet` (còn không → bố cục cũ).
pub fn la_vung(thanh: &[ThanhXem]) -> bool {
    thanh.iter().filter(|t| ten_viet::la_nhom_chinh(&t.nhom)).count() * 2 > thanh.len()
}

/// (số thanh, số đã chỉnh) của từng mục: 0 = thanh chính (tính cả thanh gộp), k = vùng k−1 (chỉ thanh thật: tổng = số thanh).
pub fn dem_muc(thanh: &[ThanhXem]) -> [(u32, u32); SO_MUC] {
    let mut d = [(0, 0); SO_MUC];
    for t in thanh {
        let la_chinh = ten_viet::thanh_chinh().contains(&t.ten.as_str());
        let vung = (0..SO_MUC - 1).find(|&k| ten_viet::vung(k) == Some(t.nhom.as_str()));
        for k in [la_chinh.then_some(0), vung.map(|k| k + 1)].into_iter().flatten() {
            d[k].0 += 1;
            d[k].1 += crate::nhom_thanh::vung::lech(t) as u32;
        }
    }
    for (_, lech) in ten_viet::thanh_chinh().iter().filter_map(|k| gop::tinh(thanh, k)) {
        d[0].0 += 1;
        d[0].1 += lech as u32;
    }
    d
}

impl BangTaoThan {
    /// Bảng bị ẩn (đổi thẻ) khi đang kéo: phát `KetThucKeo` ngay để nhóm hoàn tác không treo.
    pub fn dung_keo(&mut self, ra: &mut Vec<Lenh>) {
        self.keo.ket_thuc(ra);
    }

    /// Chọn mục con `k`: xoá ô tìm, bỏ lọc, mở phần đầu. Chỉ đổi trạng thái xem.
    pub fn chon_muc(&mut self, k: usize) {
        self.loc.dat("");
        self.ds.chi_da_chinh = false;
        self.ds.muc = k;
        self.ds.phan_mo = 0;
    }

    /// Các mục con thụt dưới nút "Dáng người" ở cột trái (không vẽ gì nếu thanh chưa xếp vùng).
    pub fn nav(&mut self, ui: &mut Ui, xem: &XemTaoThan) {
        if !la_vung(&xem.thanh) {
            return;
        }
        let (mut d, loc) = (dem_muc(&xem.thanh), !self.loc.chu().is_empty() || self.ds.chi_da_chinh);
        if xem.cao_goc_m > 0.0 {
            d[0].0 += 1; // thanh Chiều cao
            d[0].1 += gop::cao_lech(xem) as u32;
        }
        d[1].1 += (xem.ngoai_hinh != NgoaiHinh::default()) as u32;
        for k in 0..SO_MUC {
            let ten = if k == 0 { "Thanh chính" } else { ten_viet::vung(k - 1).unwrap_or("") };
            let r = hang_nav(ui, ten, &d[k].0.to_string(), !loc && self.ds.muc == k, d[k].1 > 0, 14.0);
            self.o_muc[k] = r.rect;
            if r.clicked() {
                self.chon_muc(k);
            }
        }
    }
}

impl Bang for BangTaoThan {
    type Xem = XemTaoThan;

    fn ten(&self) -> &'static str {
        "tao_than"
    }

    fn ve(&mut self, ui: &mut Ui, xem: &XemTaoThan, ra: &mut Vec<Lenh>) {
        self.keo.dau_khung();
        let (vung, loc) = (la_vung(&xem.thanh), !self.loc.chu().is_empty() || self.ds.chi_da_chinh);
        self.ds.dat_gop(xem);
        let moi_hang = (0..xem.thanh.len()).chain(self.ds.hang_cao(xem.thanh.len()));
        let da = self.ds.so_da_chinh(&xem.thanh);
        let ten_muc = match (vung, loc) {
            (false, _) => "Dáng người",
            (_, true) if self.ds.chi_da_chinh => "Thanh đã chỉnh",
            (_, true) => "Kết quả tìm",
            _ if self.ds.muc == 0 => "Thanh chính",
            _ => ten_viet::vung(self.ds.muc - 1).unwrap_or(""),
        };
        let mut muc = Vec::new();
        if vung && !loc {
            self.ds.thanh_cua_muc(&xem.thanh, self.ds.muc, &mut muc);
        }
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                if vung {
                    ui.label(RichText::new("Dáng người").small().weak());
                }
                ui.heading(ten_muc);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let tat_ca = !vung || loc;
                let lenh: Vec<Lenh> = if tat_ca {
                    moi_hang.flat_map(|i| self.ds.lenh_dat_lai(&xem.thanh, i)).collect()
                } else {
                    muc.iter().flat_map(|&i| self.ds.lenh_dat_lai(&xem.thanh, i as usize)).collect()
                };
                let r = ui.add_enabled(!lenh.is_empty(), Button::new(if tat_ca { "Đặt lại tất cả" } else { "Đặt lại mục này" }).small());
                self.nut_tat_ca = r.rect;
                if r.clicked() {
                    day_nhom(ra, lenh);
                }
            });
        });
        self.loc.ve(ui, "tìm trong mọi mục…");
        ui.checkbox(&mut self.ds.chi_da_chinh, format!("Chỉ hiện thanh đã chỉnh ({da})"));
        if vung && !loc && self.ds.muc == 1 {
            ngoai_hinh_bang::ve(ui, &xem.ngoai_hinh, &xem.bang_mau, &mut self.mau_mo, &mut self.keo, ra);
        }
        if let Some(t) = xem.luoi_tinh.filter(|_| xem.thanh.is_empty()) {
            return crate::tao_than_tinh::ve(ui, t, ra);
        }
        let cach = CachVe { muoi: "than", tang: TangId::Than, loc: self.loc.thuong() };
        self.ds.ve(ui, &xem.thanh, cach, &mut self.keo, ra);
        self.keo.cuoi_khung(ra);
    }
}
