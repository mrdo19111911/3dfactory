//! Hàm phụ và ứng dụng thử dời từ `kiem_xem_2_1_v2.rs` (chỉ dời chỗ).

use std::sync::Mutex;

use xuong_anh::so::so_anh;
use xuong_ve::gia::{anh_gia, luoi_gia};
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};

pub static KHOA: Mutex<()> = Mutex::new(());

pub fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

pub fn lech(a: &AnhRgba8, b: &AnhRgba8) -> u64 {
    so_anh(a, b, 0).unwrap().so_diem_lech
}

#[derive(Clone)]
pub enum Buoc {
    /// Tải `so` lưới màu `mau`; cảnh = các lưới đó. `bo_cu` = tự gọi `bo` các vật cũ trước.
    Nap { so: usize, mau: [f32; 3], bo_cu: bool },
    /// Như `Nap` nhưng tải thêm 1 lưới "dự phòng" màu `mau_du` KHÔNG đưa vào cảnh (ứng dụng tự giữ id).
    NapCoDuPhong { so: usize, mau: [f32; 3], mau_du: [f32; 3] },
    /// Giữ cảnh cũ, tải thêm 1 lưới mới đưa vào cảnh.
    Them { mau: [f32; 3] },
    /// Cảnh = chỉ lưới dự phòng đã tải trước đó (không tải gì).
    DungDuPhong,
    /// Nap kèm ảnh: lưới + ảnh màu mới, vật liệu Da dùng ảnh.
    NapAnh,
    /// Panic sau khi đã tải 1 lưới.
    TaiRoiHoang,
    /// Không đổi gì.
    Nguyen,
}

pub struct App {
    pub buoc: Vec<Buoc>,
    pub i: usize,
    pub vat: Vec<VatVe>,
    pub du_phong: Option<IdLuoi>,
    pub mau_du: [f32; 3],
}

impl App {
    pub fn moi(b: Vec<Buoc>) -> Self {
        App { buoc: b, i: 0, vat: vec![], du_phong: None, mau_du: [0.0; 3] }
    }
    pub fn mot(b: Buoc) -> Self {
        Self::moi(vec![b])
    }
}

pub fn them_luoi(bv: &mut dyn BoVe, k: usize, vl: VatLieu) -> VatVe {
    let mut l = luoi_gia().remove(1).0;
    for p in l.vi_tri.iter_mut() {
        p.x += 0.35 * k as f32 - 0.4;
    }
    VatVe { luoi: bv.tai_luoi(&l), vat_lieu: vl, hien: true, ma_chon: k as u32 + 1 }
}

impl UngDung for App {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let b = self.buoc.get(self.i).cloned().unwrap_or(Buoc::Nguyen);
        self.i += 1;
        match b {
            Buoc::Nap { so, mau, bo_cu } => {
                if bo_cu {
                    for v in self.vat.drain(..) {
                        bv.bo(v.luoi);
                    }
                }
                self.vat = (0..so).map(|k| them_luoi(bv, k, VatLieu::Don(mau))).collect();
            }
            Buoc::NapCoDuPhong { so, mau, mau_du } => {
                self.vat = (0..so).map(|k| them_luoi(bv, k, VatLieu::Don(mau))).collect();
                self.du_phong = Some(them_luoi(bv, 3, VatLieu::Don(mau_du)).luoi);
                self.mau_du = mau_du;
            }
            Buoc::Them { mau } => {
                let k = self.vat.len();
                self.vat.push(them_luoi(bv, k, VatLieu::Don(mau)));
            }
            Buoc::DungDuPhong => {
                self.vat = vec![VatVe { luoi: self.du_phong.unwrap(), vat_lieu: VatLieu::Don(self.mau_du), hien: true, ma_chon: 9 }];
            }
            Buoc::NapAnh => {
                let a = bv.tai_anh(&anh_gia(8, 8));
                let vl = VatLieu::Da(VlDa { mau: Some(a), mau_goc: [1.0; 3], phap: None, nham: 0.5, tan_xa: [0.8, 0.3, 0.2], ban_kinh_tan_xa: 0.0, ..VlDa::default() });
                self.vat = vec![them_luoi(bv, 1, vl)];
            }
            Buoc::TaiRoiHoang => {
                let _ = them_luoi(bv, 0, VatLieu::Don([1.0, 0.0, 0.0]));
                panic!("hoảng cố ý sau khi tải lưới (kiem_xem_2_1_v2)");
            }
            Buoc::Nguyen => {}
        }
        Canh { vat: &self.vat, den: &[], san: false, hop: (Vec3::splat(-1.0), Vec3::splat(1.0)), ..Canh::default() }
    }
    fn tieu_de(&self) -> String {
        "kiem".into()
    }
}

pub fn may() -> MayQuay {
    let mut m = MayQuay::default();
    m.huong = 0.3;
    m.nghieng = 0.2;
    m
}

pub const DO: [f32; 3] = [0.9, 0.1, 0.1];
pub const XANH: [f32; 3] = [0.1, 0.2, 0.9];
pub const LUC: [f32; 3] = [0.1, 0.9, 0.2];

/// Ảnh tham chiếu: bộ vẽ MỚI, ứng dụng mới chỉ làm đúng bước cuối.
pub fn tham_chieu(b: Buoc) -> AnhRgba8 {
    NgoaiMan::moi(gpu_chung().unwrap()).ve(&mut App::mot(b), 96, 64, &may(), 0.0).unwrap()
}

pub fn chay(nm: &mut NgoaiMan, u: &mut App) -> AnhRgba8 {
    nm.ve(u, 96, 64, &may(), 0.0).unwrap()
}
