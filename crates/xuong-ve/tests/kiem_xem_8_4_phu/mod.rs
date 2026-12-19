//! Bộ sinh ngẫu nhiên, lưới thử và ứng dụng thử dời từ `kiem_xem_8_4.rs` (chỉ dời chỗ).

use xuong_ve::ngoai_man::gpu_chung;
use xuong_ve::kieu::*;

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn n(&mut self, m: usize) -> usize {
        (self.u() % m as u64) as usize
    }
    pub fn f(&mut self) -> f32 {
        (self.u() >> 40) as f32 / (1u64 << 24) as f32 - 0.5
    }
    pub fn phap(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(self.f(), self.f(), self.f());
            if v.length() > 0.1 {
                return v.normalize();
            }
        }
    }
}

pub fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

// ---------- phần A: đếm byte qua KhoLuoi ----------
pub const N: usize = 20_000;

pub fn luoi(dong: bool) -> (LuoiVe, Vec<Vec3>, Vec<Vec3>) {
    let v: Vec<Vec3> = (0..N).map(|i| Vec3::new(i as f32 * 0.001, (i % 13) as f32, 0.25)).collect();
    let p = vec![Vec3::Y; N];
    (LuoiVe { vi_tri: v.clone(), phap: p.clone(), uv: None, tam: vec![[0, 1, 2]], dong }, v, p)
}

// ---------- phần B: kết quả vẽ trùng ghi toàn bộ ----------
pub const W: usize = 40;

pub struct LuoiApp {
    pub dong: bool,
    pub v: Vec<Vec3>,
    pub p: Vec<Vec3>,
    /// (đầu, dài) đoạn gửi mỗi khung; None = cả lưới
    pub doan: Option<(usize, usize)>,
    pub id: Option<IdLuoi>,
    pub vat: Vec<VatVe>,
    pub den: Vec<Den>,
}

impl LuoiApp {
    pub fn moi(dong: bool, v: Vec<Vec3>, p: Vec<Vec3>) -> Self {
        LuoiApp { dong, v, p, doan: None, id: None, vat: vec![], den: vec![Den::default()] }
    }
}

impl UngDung for LuoiApp {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        match self.id {
            None => {
                let mut tam = vec![];
                for y in 0..W - 1 {
                    for x in 0..W - 1 {
                        let a = (y * W + x) as u32;
                        tam.push([a, a + W as u32, a + 1]);
                        tam.push([a + 1, a + W as u32, a + W as u32 + 1]);
                    }
                }
                let id = bv.tai_luoi(&LuoiVe { vi_tri: self.v.clone(), phap: self.p.clone(), uv: None, tam, dong: self.dong });
                self.id = Some(id);
                self.vat = vec![VatVe { luoi: id, vat_lieu: VatLieu::Don([0.8, 0.7, 0.6]), hien: true, ma_chon: 1 }];
            }
            Some(id) => {
                let (d, n) = self.doan.unwrap_or((0, self.v.len()));
                bv.ghi_dinh(id, d as u32, &self.v[d..d + n], &self.p[d..d + n]);
            }
        }
        Canh { vat: &self.vat, den: &self.den, san: false, hop: (Vec3::new(-0.6, -0.6, -0.2), Vec3::new(0.6, 0.6, 0.2)), lenh_cam: Some(LenhCam::VuaKhung), ..Canh::default() }
    }
    fn tieu_de(&self) -> String {
        "luoi8_4".into()
    }
}
