//! Danh sách thanh trượt chia NHÓM gập mở (dùng chung cho bảng thân và bảng mặt): lọc theo tên, nút
//! "Về mặc định" từng nhóm, kéo thanh → `Lenh::DatThanh { tang, .. }`.
//! Nhóm xếp theo thứ tự xuất hiện đầu tiên trong `thanh`. Mọi bộ đệm dùng lại giữa các khung (không cấp phát
//! sau khung đầu, trừ chuỗi tiêu đề nhóm và chữ số của hàng đang thấy).
use crate::kieu::{Lenh, TangId, ThanhXem};
use crate::loc::khop_loc;
use crate::ten_viet;
use crate::thanh_keo::{day_nhom, hang_thanh_g, DangSo, TheoDoiKeo};
use crate::nav::cham_cam;
use egui::{pos2, Button, CollapsingHeader, Id, Rect, Ui};

pub mod gop;
pub(crate) mod vung;

#[derive(Clone, Debug, Default)]
pub struct NhomThanh {
    /// Mỗi nhóm: chỉ số thanh ĐẦU TIÊN thuộc nhóm (đại diện, để đọc tên nhóm).
    nhom_dau: Vec<u32>,
    /// Nhóm của từng thanh.
    nhom_cua: Vec<u32>,
    /// `thu_tu[dau[g]..dau[g+1]]` = chỉ số các thanh của nhóm g (giữ thứ tự gốc).
    dau: Vec<u32>,
    thu_tu: Vec<u32>,
    /// (chỉ số thanh, ô hàng) của mọi hàng đã vẽ ở khung vừa rồi.
    pub da_ve: Vec<(u32, Rect)>,
    /// (số thứ tự thanh gộp, ô hàng) của các hàng ảo đã vẽ ở khung vừa rồi (`gop.rs`).
    pub da_gop: Vec<(u32, Rect)>,
    /// Hàng ảo của thanh gộp (chỉ số hàng = số thanh thật + số thứ tự) và "có thành phần lệch mặc định"; `dat_gop` tính mỗi khung.
    pub gop: Vec<ThanhXem>,
    gop_lech: Vec<bool>,
    /// Cỡ người của khung này (cho hàng ảo "Chiều cao").
    co_nguoi: f32,
    /// (chỉ số nhóm theo thứ tự hiện, ô nút "Về mặc định") ở khung vừa rồi.
    pub nut_mac_dinh: Vec<(u32, Rect)>,
    /// Chế độ "dễ dùng" (bảng Dáng người): tên Việt, tìm cả tên Việt lẫn tên gốc không phân biệt dấu,
    /// nhóm không chính gập trong "Nâng cao". Tắt (mặc định) = hành vi cũ của bảng mặt.
    pub viet: bool,
    /// Chế độ vùng (thẻ Dáng người): chỉ hiện thanh đã chỉnh (danh sách phẳng).
    pub chi_da_chinh: bool,
    /// Mục đang xem (chế độ vùng): 0 = thanh chính, k = vùng thứ k−1 của `ten_viet::vung`. Chỉ là trạng thái XEM.
    pub muc: usize,
    /// Phần đang mở trong vùng (tối đa một; `usize::MAX` = đóng hết). Mặc định mở phần đầu.
    pub phan_mo: usize,
    /// Bước cao (hàng + khoảng cách) đã đo của từng thanh, để bỏ qua hàng khuất mà không dựng.
    cao: Vec<f32>,
    /// Bộ đệm chỉ số thanh của danh sách đang vẽ.
    tam: Vec<u32>,
}

/// Chữ thường, bỏ dấu tiếng Việt (đ → d).
fn bo_dau(s: &str) -> String {
    const NHOM: [(&str, char); 7] = [
        ("àáạảãâầấậẩẫăằắặẳẵ", 'a'), ("èéẹẻẽêềếệểễ", 'e'), ("ìíịỉĩ", 'i'), ("òóọỏõôồốộổỗơờớợởỡ", 'o'),
        ("ùúụủũưừứựửữ", 'u'), ("ỳýỵỷỹ", 'y'), ("đ", 'd'),
    ];
    let thuong = s.chars().flat_map(char::to_lowercase);
    thuong.map(|c| NHOM.iter().find(|(g, _)| g.contains(c)).map_or(c, |(_, r)| *r)).collect()
}

/// Thanh `t` có khớp chữ lọc không (`loc` viết thường, `kim` = `loc` đã bỏ dấu).
fn khop(viet: bool, t: &ThanhXem, loc: &str, kim: &str) -> bool {
    if !viet {
        return khop_loc(&t.ten, loc);
    }
    if kim.is_empty() {
        return true;
    }
    let (goc, viet_bd) = (bo_dau(&t.ten), bo_dau(ten_viet::ten(&t.ten)));
    // Tên Việt: khớp theo ĐẦU TỪ ("eo" không ra "Quầng vú"); tên gốc: chuỗi con từ 3 chữ (ngắn hơn cũng theo đầu từ).
    dau_tu(&viet_bd, kim) || if kim.chars().count() >= 3 { goc.contains(kim) } else { dau_tu(&goc, kim) }
}

/// `kim` là phần đầu của một từ trong `s` (từ bắt đầu sau ký tự không phải chữ/số).
fn dau_tu(s: &str, kim: &str) -> bool {
    s.match_indices(kim).any(|(i, _)| s[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric()))
}

/// Lề trái của hàng (chỗ chấm "đã chỉnh").
const LE_DAU: f32 = 14.0;

/// Thông số một lần vẽ danh sách.
#[derive(Clone, Copy, Debug)]
pub struct CachVe<'a> {
    /// Muối id (duy nhất trong cùng bảng): "than", "num", "hinh"…
    pub muoi: &'static str,
    pub tang: TangId,
    /// Chữ lọc đã viết thường (rỗng = hiện hết).
    pub loc: &'a str,
}

impl NhomThanh {
    /// Chia nhóm (O(số thanh × số nhóm), dùng lại bộ đệm).
    fn xep(&mut self, thanh: &[ThanhXem]) {
        self.nhom_dau.clear();
        self.nhom_cua.clear();
        for (i, t) in thanh.iter().enumerate() {
            let g = match self.nhom_dau.iter().position(|&r| thanh[r as usize].nhom == t.nhom) {
                Some(g) => g,
                None => {
                    self.nhom_dau.push(i as u32);
                    self.nhom_dau.len() - 1
                }
            };
            self.nhom_cua.push(g as u32);
        }
        self.dau.clear();
        self.thu_tu.clear();
        for g in 0..self.nhom_dau.len() as u32 {
            self.dau.push(self.thu_tu.len() as u32);
            self.thu_tu.extend((0..thanh.len() as u32).filter(|&i| self.nhom_cua[i as usize] == g));
        }
        self.dau.push(self.thu_tu.len() as u32);
    }

    /// Số nhóm của lần vẽ vừa rồi.
    pub fn so_nhom(&self) -> usize {
        self.nhom_dau.len()
    }

    /// Vẽ mọi nhóm có ít nhất một thanh khớp lọc; đẩy lệnh vào `ra`. Chế độ `viet` mà có nhóm là vùng cơ thể
    /// (`tao_than::la_vung`): bố cục vùng (`vung.rs`); còn lại mọi nhóm mở sẵn.
    pub fn ve(&mut self, ui: &mut Ui, thanh: &[ThanhXem], cach: CachVe<'_>, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
        self.xep(thanh);
        self.da_ve.clear();
        self.da_gop.clear();
        self.nut_mac_dinh.clear();
        if thanh.is_empty() {
            ui.weak("Không có thanh nào.");
            return;
        }
        let kim = bo_dau(cach.loc);
        if self.viet && crate::tao_than::la_vung(thanh) {
            return self.ve_vung(ui, thanh, cach, keo, ra);
        }
        let mut co = false;
        for g in 0..self.nhom_dau.len() {
            co |= self.ve_nhom_dau(ui, thanh, g, (cach, &kim), keo, ra);
        }
        if !co {
            ui.weak("Không có thanh nào khớp.");
        }
    }

    fn so_khop(&self, thanh: &[ThanhXem], g: usize, loc: &str, kim: &str) -> usize {
        let (a, b) = (self.dau[g] as usize, self.dau[g + 1] as usize);
        self.thu_tu[a..b].iter().filter(|&&i| khop(self.viet, &thanh[i as usize], loc, kim)).count()
    }

    /// Đầu nhóm `g` (gập mở) + thân; trả `false` nếu không thanh nào khớp lọc (không vẽ gì).
    fn ve_nhom_dau(&mut self, ui: &mut Ui, thanh: &[ThanhXem], g: usize, (cach, kim): (CachVe<'_>, &str), keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) -> bool {
        let (a, b) = (self.dau[g] as usize, self.dau[g + 1] as usize);
        let so_khop = self.so_khop(thanh, g, cach.loc, kim);
        if so_khop == 0 {
            return false;
        }
        let ten_nhom = thanh[self.nhom_dau[g] as usize].nhom.as_str();
        let mut dau = CollapsingHeader::new(format!("{ten_nhom} ({so_khop})")).id_salt((cach.muoi, ten_nhom)).default_open(true);
        if !cach.loc.is_empty() {
            dau = dau.open(Some(true));
        }
        dau.show(ui, |ui| self.ve_nhom(ui, thanh, (g, a, b), cach, kim, keo, ra));
        true
    }

    /// Thân một nhóm: nút "Về mặc định" (CHỈ đặt lại các thanh đang hiện — thanh bị bộ lọc ẩn giữ nguyên)
    /// + các hàng khớp lọc.
    fn ve_nhom(&mut self, ui: &mut Ui, thanh: &[ThanhXem], (g, a, b): (usize, usize, usize), cach: CachVe<'_>, kim: &str, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
        let (ds, viet) = (&self.thu_tu[a..b], self.viet);
        let lech = |i: &u32| {
            let t = &thanh[*i as usize];
            t.gia_tri != t.mac_dinh && khop(viet, t, cach.loc, kim)
        };
        let r = ui.add_enabled(ds.iter().any(lech), Button::new("Về mặc định").small());
        self.nut_mac_dinh.push((g as u32, r.rect));
        if r.clicked() {
            let lenh = ds.iter().filter(|i| lech(i)).map(|&i| {
                let t = &thanh[i as usize];
                Lenh::DatThanh { tang: cach.tang, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: None }
            });
            day_nhom(ra, lenh);
        }
        for k in a..b {
            let i = self.thu_tu[k];
            if khop(viet, &thanh[i as usize], cach.loc, kim) {
                self.ve_hang(ui, thanh, i as usize, cach, keo, ra);
            }
        }
    }

    /// Một hàng thanh `i` (≥ số thanh thật = hàng ảo của thanh gộp): tên hiện + thanh + số; thanh đã chỉnh (chế độ
    /// `viet`) có chấm hổ phách ở lề trái.
    fn ve_hang(&mut self, ui: &mut Ui, thanh: &[ThanhXem], i: usize, cach: CachVe<'_>, keo: &mut TheoDoiKeo, ra: &mut Vec<Lenh>) {
        let ao = (i >= thanh.len()).then(|| self.gop[i - thanh.len()].clone());
        let t = ao.as_ref().unwrap_or_else(|| &thanh[i]);
        let (id, hien, lech) = (Id::unique((cach.muoi, t.ten.as_str())), ten_viet::ten(&t.ten), self.lech_i(thanh, i));
        let khoang = t.min..=t.max;
        let la_cao = ao.is_some() && t.ten == gop::CHIEU_CAO;
        let (so, vuot) = if la_cao {
            (DangSo { so_le: 0, hau_to: " cm", phan_tram: false, vuot: 1.0, dau: false }, 1.0)
        } else if cach.tang == TangId::Than { let m = ten_viet::muc_vuot(&t.ten); (DangSo::than(m), m) } else { (DangSo::HAI_SO, 1.0) };
        let h = if self.viet {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(LE_DAU);
                hang_thanh_g(ui, id, hien, t.gia_tri, khoang, lech, so, true)
            })
            .inner
        } else {
            hang_thanh_g(ui, id, hien, t.gia_tri, khoang, lech, so, true)
        };
        match ao {
            Some(_) => self.da_gop.push(((i - thanh.len()) as u32, h.o)),
            None => self.da_ve.push((i as u32, h.o)),
        }
        if self.viet && h.o_ten.width() > 1.0 {
            if lech {
                cham_cam(ui.painter(), pos2(h.o_ten.left() - LE_DAU * 0.5, h.o_ten.center().y));
            }
            let goc = if la_cao {
                "phóng đều cả người, cả áo và tóc".into()
            } else if ao.is_some() { format!("đặt chung {} thanh", ten_viet::gop(&t.ten).map_or(0, <[&str]>::len)) } else { t.ten.clone() };
            let them = if vuot > 1.0 { "\nKéo quá đầu thanh để vượt mức 100" } else { "" };
            ui.interact(h.o_ten, id.with("ten"), egui::Sense::hover()).on_hover_text(format!("{hien}\n({goc}){them}"));
        }
        if h.giu {
            keo.giu();
        }
        if let Some(v) = h.moi {
            let ds = match ao {
                Some(_) => self.lenh_ao(thanh, i - thanh.len(), Some(v)),
                None => vec![Lenh::DatThanh { tang: cach.tang, ten: t.ten.clone(), cu: Some(t.gia_tri), moi: Some(v) }],
            };
            if h.giu || keo.dang_keo() || ds.len() == 1 {
                ds.into_iter().for_each(|l| keo.doi(h.giu, l, ra));
            } else {
                day_nhom(ra, ds);
            }
        }
    }

    /// Ô hàng của thanh `i` ở khung vừa rồi (`None` = không vẽ: lọc mất / nhóm gập).
    pub fn o_hang(&self, i: usize) -> Option<Rect> {
        self.da_ve.iter().find(|(k, _)| *k as usize == i).map(|(_, o)| *o)
    }
}
