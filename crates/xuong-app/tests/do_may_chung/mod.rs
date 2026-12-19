//! Trợ giúp chung cho test đồ may sẵn: bộ vẽ ghi lại lưới đang sống, đồ may giả, kho giả.
#![allow(dead_code)]
use std::collections::BTreeMap;
use std::time::Duration;
use xuong_app::canh::DuLieuCanh;
use xuong_app::kieu::LuoiVe;
use xuong_app::kieu_ghep::KhoVai;
use xuong_bang::kieu::MonDoXem;
use xuong_kieu::kieu::{AnhRgba8, Da, NhanVat, Vec3};
use xuong_vai::do_may::{doc_gan, DoMay, K};
use xuong_vai::kieu::{BoDo, Manh};
use xuong_ve::kieu::{BoVe, IdAnh, IdLuoi};

pub type Tam = Vec<[u32; 3]>;

/// Bộ vẽ giả giữ vị trí + tam giác của mọi lưới còn sống.
#[derive(Default)]
pub struct GhiLai {
    pub luoi: BTreeMap<IdLuoi, (Vec<Vec3>, Tam)>,
    pub so_tai: usize,
}

impl BoVe for GhiLai {
    fn tai_luoi(&mut self, l: &LuoiVe) -> IdLuoi {
        self.so_tai += 1;
        self.luoi.insert(self.so_tai as u32, (l.vi_tri.clone(), l.tam.clone()));
        self.so_tai as u32
    }
    fn ghi_dinh(&mut self, id: IdLuoi, dau: u32, vi_tri: &[Vec3], _phap: &[Vec3]) {
        self.luoi.get_mut(&id).expect("ghi lưới đã bỏ").0[dau as usize..][..vi_tri.len()].copy_from_slice(vi_tri);
    }
    fn tai_anh(&mut self, _a: &AnhRgba8) -> IdAnh {
        self.so_tai += 1;
        self.so_tai as u32
    }
    fn bo(&mut self, id: IdLuoi) {
        self.luoi.remove(&id).expect("bỏ lưới hai lần");
    }
    fn bo_anh(&mut self, _id: IdAnh) {}
}

impl GhiLai {
    /// Lưới của vật thứ `i` trên cảnh.
    pub fn vat(&self, c: &DuLieuCanh, i: usize) -> &(Vec<Vec3>, Tam) {
        &self.luoi[&c.canh().vat[i].luoi]
    }
}

/// Món đồ giả: mỗi đỉnh nằm đúng trên một đỉnh thân trong `dinh`, dời 1 cm theo z; che các đỉnh thân trong `an`.
pub fn do_gia(than: &[Vec3], da: &Da, dinh: std::ops::Range<usize>, an: std::ops::Range<usize>, de_giay: f32) -> DoMay {
    let n = dinh.len();
    let mut b = b"GANDO001".to_vec();
    [1, n, than.len(), K].iter().for_each(|&x| b.extend((x as u32).to_le_bytes()));
    b.extend(de_giay.to_le_bytes());
    b.push(0);
    b.extend((0..than.len()).map(|i| an.contains(&i) as u8));
    dinh.clone().for_each(|i| (0..K).for_each(|_| b.extend((i as u16).to_le_bytes())));
    (0..n * K).for_each(|_| b.extend(1u16.to_le_bytes()));
    let manh = Manh { dinh: dinh.map(|i| than[i] + Vec3::Z * 0.01).collect(), tam: (0..n as u32 / 3).map(|t| [3 * t, 3 * t + 1, 3 * t + 2]).collect(), ..Default::default() };
    DoMay::moi(BoDo { manh: vec![manh], ..Default::default() }, doc_gan(&b).expect("gan giả"), da).expect("đồ giả")
}

/// Kho đồ may giả; mỗi lần mặc tốn `cham`. `may` = false: giấu đồ may (như đường cũ).
pub struct KhoMayGia {
    pub mon: BTreeMap<String, DoMay>,
    pub than_goc: Vec<Vec3>,
    pub cham: Duration,
    pub may: bool,
}

impl KhoVai for KhoMayGia {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        Vec::new()
    }
    fn mac(&mut self, id: &str, _nv: &NhanVat, dinh: &[Vec3], _mo_phong: bool) -> Result<LuoiVe, String> {
        std::thread::sleep(self.cham);
        let m = self.mon.get(id).ok_or("không có món này")?;
        let vi_tri = m.dinh_moi(dinh, &self.than_goc);
        Ok(LuoiVe { phap: vec![Vec3::Z; vi_tri.len()], vi_tri, uv: None, tam: m.bo.manh[0].tam.clone(), dong: false })
    }
    fn may(&self, id: &str) -> Option<&DoMay> {
        self.mon.get(id).filter(|_| self.may)
    }
}
