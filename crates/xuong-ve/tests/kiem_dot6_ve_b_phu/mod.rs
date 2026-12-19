//! Ứng dụng thử và hàm phụ dời từ `kiem_dot6_ve_b.rs` (chỉ dời chỗ).
use crate::kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};

pub const DO: [u8; 4] = [255, 0, 0, 255];
pub const LUC: [u8; 4] = [0, 255, 0, 255];
pub const XANH: [u8; 4] = [0, 0, 255, 255];

/// Bước kịch bản mỗi khung của ứng dụng thử da có ảnh màu.
#[derive(Clone, Copy)]
pub enum B {
    /// Chưa có ảnh (vật liệu không ảnh).
    Khong,
    /// Nạp ảnh màu `c`, dùng ngay.
    Nap([u8; 4]),
    /// Dùng tiếp ảnh hiện có.
    Giu,
    /// Bỏ ảnh hiện có, vật liệu vẫn trỏ id cũ (id chết).
    Bo,
    /// Bỏ ảnh cũ + nạp ảnh `c` mới, dùng id mới.
    Doi([u8; 4]),
}

pub struct Kich {
    pub buoc: Vec<B>,
    pub k: usize,
    pub id_anh: Option<IdAnh>,
    pub luoi: Option<IdLuoi>,
    pub vat: Vec<VatVe>,
    pub den: Vec<Den>,
}

impl Kich {
    pub fn moi(buoc: Vec<B>) -> Self {
        Kich { buoc, k: 0, id_anh: None, luoi: None, vat: vec![], den: den_x(2.0) }
    }
}

impl UngDung for Kich {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let luoi = *self.luoi.get_or_insert_with(|| bv.tai_luoi(&cau(0.1, true)));
        match self.buoc[self.k.min(self.buoc.len() - 1)] {
            B::Khong | B::Giu => {}
            B::Nap(c) => self.id_anh = Some(bv.tai_anh(&anh_phang(4, c, true))),
            B::Bo => {
                if let Some(id) = self.id_anh {
                    bv.bo_anh(id);
                }
            }
            B::Doi(c) => {
                if let Some(id) = self.id_anh {
                    bv.bo_anh(id);
                }
                self.id_anh = Some(bv.tai_anh(&anh_phang(4, c, true)));
            }
        }
        self.k += 1;
        let vl = VlDa { mau: self.id_anh, mau_goc: [1.0; 3], ban_kinh_tan_xa: 0.0, ..VlDa::default() };
        self.vat = vec![VatVe { luoi, vat_lieu: VatLieu::Da(vl), hien: true, ma_chon: 1 }];
        self.den[0].huong = -Vec3::Z;
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.1), Vec3::splat(0.1)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "kịch bản ảnh".into()
    }
}

pub fn mau_giua(a: &AnhRgba8) -> [u8; 3] {
    giua(a)
}

pub fn chay_kich(buoc: Vec<B>, so: usize) -> Vec<AnhRgba8> {
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    let mut u = Kich::moi(buoc);
    let m = may_cho((Vec3::splat(-0.1), Vec3::splat(0.1)), 64, 64);
    (0..so).map(|_| nm.ve(&mut u, 64, 64, &m, 0.0).unwrap()).collect()
}

/// Ứng dụng giữ lưới ngoài cảnh rồi thay cả cảnh; sau đó dùng lại lưới dự phòng.
pub struct DuPhong {
    pub k: usize,
    pub ids: Vec<IdLuoi>,
    pub vat: Vec<VatVe>,
    pub den: Vec<Den>,
}

impl UngDung for DuPhong {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.k == 0 {
            self.ids = vec![bv.tai_luoi(&cau(0.1, false)), bv.tai_luoi(&cau(0.05, false))]; // [hiện tại, dự phòng]
        }
        if self.k == 1 {
            let moi = bv.tai_luoi(&cau(0.08, false)); // thay cả cảnh sang lưới mới
            self.vat.clear();
            self.vat.push(VatVe { luoi: moi, vat_lieu: VatLieu::Don([0.5; 3]), hien: true, ma_chon: 1 });
        } else {
            let l = if self.k == 0 { self.ids[0] } else { self.ids[1] };
            self.vat = vec![VatVe { luoi: l, vat_lieu: VatLieu::Don([0.5; 3]), hien: true, ma_chon: 1 }];
        }
        self.k += 1;
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.1), Vec3::splat(0.1)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "dự phòng".into()
    }
}

pub fn du_phong() -> DuPhong {
    DuPhong { k: 0, ids: vec![], vat: vec![], den: den_x(2.0) }
}

/// Ứng dụng thử cho `ve_ngoai`: tải lưới ở khung đầu rồi chỉ dùng id đó; màu theo `i`. `tai_lai` = nạp lại khi lưới mất.
pub struct Ung {
    pub i: usize,
    pub luoi: Option<IdLuoi>,
    pub vat: Vec<VatVe>,
    pub den: Vec<Den>,
}

impl UngDung for Ung {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let l = *self.luoi.get_or_insert_with(|| bv.tai_luoi(&cau(0.05 + 0.005 * self.i as f32, false)));
        let c = (self.i % 12) as f32 / 12.0;
        self.vat = vec![VatVe { luoi: l, vat_lieu: VatLieu::Don([1.0 - c, c, 0.4]), hien: true, ma_chon: 1 }];
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.1), Vec3::splat(0.1)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "ứng dụng".into()
    }
}
