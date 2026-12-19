//! Đồ dùng chung của các test KIỂM ĐỘC LẬP miền XEM (không phải test tác giả): lưới sinh bằng code, ảnh giả,
//! ứng dụng cấu hình được `Dong` (nạp ảnh muộn, nhiều khung) vẽ qua `NgoaiMan::moi` riêng (id lưới/ảnh bắt đầu từ 1).
#![allow(dead_code)]
use std::f32::consts::{PI, TAU};
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};

pub fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

/// Cầu tâm gốc bán kính `r`, 64 × 48 ô, uv (u quanh, v từ cực trên).
pub fn cau(r: f32, uv: bool) -> LuoiVe {
    let (nu, nv) = (64u32, 48u32);
    let (mut p, mut n, mut t, mut tam) = (vec![], vec![], vec![], vec![]);
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let ((st, ct), (sp, cp)) = ((TAU * u).sin_cos(), (PI * v).sin_cos());
            let d = Vec3::new(sp * st, cp, sp * ct);
            p.push(d * r);
            n.push(d);
            t.push(Vec2::new(u, v));
        }
    }
    for j in 0..nv {
        for i in 0..nu {
            let a = j * (nu + 1) + i;
            let (b, c, d) = (a + 1, a + nu + 2, a + nu + 1);
            if j > 0 {
                tam.push([a, d, b]);
            }
            if j + 1 < nv {
                tam.push([b, d, c]);
            }
        }
    }
    LuoiVe { vi_tri: p, phap: n, uv: uv.then_some(t), tam, dong: false }
}

/// Tấm vuông cạnh 2·`nua` ở z = 0, pháp tuyến +z, uv 0..1.
pub fn tam(nua: f32, uv: bool) -> LuoiVe {
    let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    LuoiVe {
        vi_tri: p.iter().map(|&(x, y)| Vec3::new(x * nua, y * nua, 0.0)).collect(),
        phap: vec![Vec3::Z; 4],
        uv: uv.then(|| p.iter().map(|&(x, y)| Vec2::new(x * 0.5 + 0.5, 0.5 - y * 0.5)).collect()),
        tam: vec![[0, 1, 2], [0, 2, 3]],
        dong: false,
    }
}

pub fn anh_phang(n: u32, c: [u8; 4], srgb: bool) -> AnhRgba8 {
    AnhRgba8 { rong: n, cao: n, dl: (0..n * n).flat_map(|_| c).collect(), srgb }
}

/// Bàn cờ n × n, ô 4 px.
pub fn anh_o(n: u32, a: [u8; 4], b: [u8; 4], srgb: bool) -> AnhRgba8 {
    let dl = (0..n * n).flat_map(|i| if (i % n / 4 + i / n / 4) % 2 == 0 { a } else { b }).collect();
    AnhRgba8 { rong: n, cao: n, dl, srgb }
}

pub fn lech(a: &AnhRgba8, b: &AnhRgba8, kenh: u8) -> (u64, f64) {
    let s = xuong_anh::so::so_anh(a, b, kenh).unwrap();
    (s.so_diem_lech, s.ti_le_lech * 100.0)
}

pub fn diem(a: &AnhRgba8, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * a.rong + x) * 4) as usize;
    [a.dl[i], a.dl[i + 1], a.dl[i + 2]]
}

pub fn giua(a: &AnhRgba8) -> [u8; 3] {
    diem(a, a.rong / 2, a.cao / 2)
}

/// Số điểm khác điểm góc trên-trái (coi là nền) quá `nguong` ở kênh nào đó.
pub fn so_khac_nen(a: &AnhRgba8, nguong: i32) -> usize {
    let g = diem(a, 0, 0);
    (0..a.rong * a.cao).filter(|&i| (0..3).any(|k| (a.dl[i as usize * 4 + k] as i32 - g[k] as i32).abs() > nguong)).count()
}

pub fn den_x(cd: f32) -> Vec<Den> {
    vec![Den { huong: -Vec3::X, mau: [1.0; 3], cuong_do: cd, bong: false, diem: None, ..Den::default() }]
}

pub fn may_cho(hop: (Vec3, Vec3), rong: u32, cao: u32) -> MayQuay {
    let mut m = MayQuay::default();
    m.ti_le = rong as f32 / cao as f32;
    m.vua_khung(hop);
    m
}

/// Ứng dụng một vật: lưới + `vl(ids)`; ảnh nạp ở khung thứ `nap_o` (khung trước đó `vl` nhận id DỰ ĐOÁN 2,3,…
/// nếu `du_doan`, hoặc None). Id ảnh thật khi dùng `NgoaiMan::moi` mới: lưới = 1, ảnh = 2, 3, …
pub struct Dong {
    pub luoi: LuoiVe,
    pub vl: Box<dyn Fn(&[Option<IdAnh>]) -> VatLieu>,
    pub anh: Vec<AnhRgba8>,
    pub nap_o: usize,
    pub du_doan: bool,
    pub den: Vec<Den>,
    pub nen: Nen,
    pub san: bool,
    pub hop: (Vec3, Vec3),
    pub vat: Vec<VatVe>,
    pub k: usize,
    ids: Vec<Option<IdAnh>>,
}

impl Dong {
    pub fn moi(luoi: LuoiVe, hop: (Vec3, Vec3), vl: impl Fn(&[Option<IdAnh>]) -> VatLieu + 'static) -> Self {
        Dong { luoi, vl: Box::new(vl), anh: vec![], nap_o: 0, du_doan: true, den: den_x(2.0), nen: Nen::Phang([0.0; 3]), san: false, hop, vat: vec![], k: 0, ids: vec![] }
    }
}

impl UngDung for Dong {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        let id = if self.k == 0 { bv.tai_luoi(&self.luoi) } else { self.vat[0].luoi };
        if self.k == self.nap_o {
            self.ids = self.anh.iter().map(|a| Some(bv.tai_anh(a))).collect();
        } else if self.k < self.nap_o {
            self.ids = (0..self.anh.len()).map(|i| self.du_doan.then_some(2 + i as u32)).collect();
        }
        let vl = (self.vl)(&self.ids);
        self.vat = vec![VatVe { luoi: id, vat_lieu: vl, hien: true, ma_chon: 1 }];
        self.k += 1;
        Canh { vat: &self.vat, den: &self.den, nen: self.nen.clone(), san: self.san, hop: self.hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "kiểm".into()
    }
}

/// Vẽ `so_khung` khung liên tiếp bằng MỘT `NgoaiMan` riêng; trả ảnh từng khung.
pub fn chay(d: &mut Dong, so_khung: usize, rong: u32, cao: u32, may: &MayQuay) -> Vec<AnhRgba8> {
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    (0..so_khung).map(|_| nm.ve(d, rong, cao, may, 0.0).unwrap()).collect()
}

/// Ảnh KHUNG CUỐI của một ứng dụng mới.
pub fn ve1(mut d: Dong, rong: u32, cao: u32, may: &MayQuay) -> AnhRgba8 {
    chay(&mut d, 1, rong, cao, may).pop().unwrap()
}

/// Thử "ảnh nạp SAU khi nhóm đã dựng cùng id": trả (khung cuối khi nạp muộn, khung cuối khi nạp ngay, khung đầu không ảnh).
pub fn thu_nap_muon(mk: impl Fn() -> Dong, rong: u32, cao: u32, may: &MayQuay) -> (AnhRgba8, AnhRgba8, AnhRgba8) {
    let mut muon = mk();
    muon.nap_o = 1;
    let mut r = chay(&mut muon, 3, rong, cao, may);
    let (cuoi, dau) = (r.pop().unwrap(), r.swap_remove(0));
    (cuoi, ve1(mk(), rong, cao, may), dau)
}

/// Ứng dụng nhiều vật (tải một lần ở khung đầu); `hien[i]` đổi được giữa các khung.
pub struct Nhieu {
    pub luoi: Vec<(LuoiVe, VatLieu)>,
    pub hien: Vec<bool>,
    pub den: Vec<Den>,
    pub nen: Nen,
    pub san: bool,
    pub hop: (Vec3, Vec3),
    pub vat: Vec<VatVe>,
}

impl Nhieu {
    pub fn moi(luoi: Vec<(LuoiVe, VatLieu)>, hop: (Vec3, Vec3), den: Vec<Den>) -> Self {
        let hien = vec![true; luoi.len()];
        Nhieu { luoi, hien, den, nen: Nen::Phang([0.0; 3]), san: false, hop, vat: vec![] }
    }
}

impl UngDung for Nhieu {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            self.vat = self.luoi.iter().enumerate().map(|(i, (l, vl))| VatVe { luoi: bv.tai_luoi(l), vat_lieu: vl.clone(), hien: true, ma_chon: i as u32 + 1 }).collect();
        }
        for (v, h) in self.vat.iter_mut().zip(&self.hien) {
            v.hien = *h;
        }
        Canh { vat: &self.vat, den: &self.den, nen: self.nen.clone(), san: self.san, hop: self.hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "kiểm nhiều vật".into()
    }
}

pub fn ve_nhieu(d: &mut Nhieu, rong: u32, cao: u32, may: &MayQuay) -> AnhRgba8 {
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    nm.ve(d, rong, cao, may, 0.0).unwrap()
}

/// Dời mọi đỉnh của lưới.
pub fn doi(mut l: LuoiVe, d: Vec3) -> LuoiVe {
    l.vi_tri.iter_mut().for_each(|p| *p += d);
    l
}

/// Sàn ngang y = 0 cạnh 2·nua, pháp tuyến +y.
pub fn san_ngang(nua: f32) -> LuoiVe {
    let mut l = tam(nua, false);
    l.vi_tri = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| Vec3::new(x * nua, 0.0, z * nua)).to_vec();
    l.phap = vec![Vec3::Y; 4];
    l.tam = vec![[0, 2, 1], [0, 3, 2]];
    l
}

/// Độ sáng trung bình 3×3 quanh điểm thế giới `p`.
pub fn sang_tai(a: &AnhRgba8, cam: &MayQuay, p: Vec3) -> f32 {
    let q = cam.nhin_chieu().project_point3(p);
    let (x, y) = (((q.x * 0.5 + 0.5) * a.rong as f32) as i32, ((0.5 - q.y * 0.5) * a.cao as f32) as i32);
    let mut s = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let c = diem(a, (x + dx).clamp(0, a.rong as i32 - 1) as u32, (y + dy).clamp(0, a.cao as i32 - 1) as u32);
            s += (c[0] as f32 + c[1] as f32 + c[2] as f32) / 3.0;
        }
    }
    s / 9.0
}
