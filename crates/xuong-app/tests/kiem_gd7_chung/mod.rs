//! Trợ giúp riêng của người kiểm độc lập đợt 7 cho GD-7.x: máy người "xấu" (panic / Err / NaN / lưới ngắn) và vài hàm nhỏ.
#![allow(dead_code)]
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::gia::nhan_vat_gia;
use xuong_kieu::kieu::{LoiKieu, MayHinhNguoi, NhanVat, ThanhTruot, TuyChonDung, Vec3};

/// Kiểu hỏng khi thanh "x" > 0,9.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hong {
    Khong,
    PanicDung,
    PanicLuoi,
    ErrDung,
    NanLuoi,
    LuoiNgan,
    NhanVatNgan,
}

/// Máy người trên ống giả của lõi, có hai thanh: "x" (đổi khung xương) và "y" (không đổi khung).
pub struct MayThu {
    pub nv: NhanVat,
    pub thanh: Vec<ThanhTruot>,
    pub gia_tri: Vec<f32>,
    pub hong: Hong,
    /// Máy cố tình chậm (ms) mỗi lần dựng nhân vật + đếm số lần dựng.
    pub cham_ms: u64,
    pub dem: Arc<AtomicUsize>,
}

impl MayThu {
    pub fn moi(hong: Hong) -> Self {
        let t = |ten: &str| ThanhTruot { ten: ten.into(), nho_nhat: 0.0, lon_nhat: 1.0, mac_dinh: 0.0, nhom: "T".into() };
        MayThu { nv: nhan_vat_gia(12, 25), thanh: vec![t("x"), t("y")], gia_tri: vec![0.0, 0.0], hong, cham_ms: 0, dem: Arc::new(AtomicUsize::new(0)) }
    }
    fn xau(&self) -> bool {
        self.gia_tri[0] > 0.9
    }
}

impl MayHinhNguoi for MayThu {
    fn thanh(&self) -> &[ThanhTruot] {
        &self.thanh
    }
    fn gia_tri(&self, k: usize) -> f32 {
        self.gia_tri[k]
    }
    fn dat_thanh(&mut self, k: usize, x: f32) {
        self.gia_tri[k] = x.clamp(0.0, 1.0);
    }
    fn thanh_doi_xuong(&self, k: usize) -> bool {
        k == 0
    }
    fn tam(&self) -> &[[u32; 3]] {
        &self.nv.tam
    }
    fn luoi_nghi(&self, ra: &mut Vec<Vec3>) {
        if self.xau() && self.hong == Hong::PanicLuoi {
            panic!("máy thử: luoi_nghi panic khi x > 0,9");
        }
        ra.clear();
        ra.extend(self.nv.dinh.iter().map(|p| *p + Vec3::new(0.0, 0.1 * self.gia_tri[1], 0.0)));
        if self.xau() && self.hong == Hong::NanLuoi {
            ra[3] = Vec3::NAN;
        }
        if self.xau() && self.hong == Hong::LuoiNgan {
            ra.truncate(ra.len() / 2);
        }
    }
    fn dung_nhan_vat(&self, _tc: &TuyChonDung) -> Result<NhanVat, LoiKieu> {
        self.dem.fetch_add(1, Ordering::SeqCst);
        if self.cham_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(self.cham_ms));
        }
        if self.xau() {
            match self.hong {
                Hong::PanicDung => panic!("máy thử: dung_nhan_vat panic khi x > 0,9"),
                Hong::ErrDung => return Err(LoiKieu::KichThuoc { vat: "máy thử".into(), can: 1, co: 0 }),
                Hong::NhanVatNgan => {
                    let mut nv = self.nv.clone();
                    nv.dinh.truncate(10);
                    return Ok(nv);
                }
                _ => {}
            }
        }
        Ok(self.nv.clone())
    }
}

/// App trên máy thử.
pub fn app_thu(hong: Hong) -> UngDungXuong {
    UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayThu::moi(hong)), "máy thử"), None)
}

/// App trên máy thử đã cấu hình sẵn (đếm/chậm).
pub fn app_may(m: MayThu) -> UngDungXuong {
    UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(m), "máy thử"), None)
}

/// App trên nhân vật cố định `nv` (không thanh).
pub fn app_nv(nv: NhanVat) -> UngDungXuong {
    UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), "nhân vật cố định"), None)
}

pub fn dat(ten: &str, v: f32) -> Lenh {
    Lenh::DatThanh { tang: TangId::Than, ten: ten.into(), cu: None, moi: Some(v) }
}

pub fn tap(u: &UngDungXuong) -> BTreeSet<TangId> {
    u.do_thi.ban().into_iter().collect()
}

/// Đợi tối đa `han` cho tới khi không còn tầng nào đang tính (không gỡ cờ bẩn của tầng lỗi). true = xong.
pub fn cho(u: &mut UngDungXuong, k: &mut super::gd_7_chung::Khung) -> bool {
    let ok = u.cho_tinh_xong(super::gd_7_chung::HAN);
    k.chay(u);
    k.chay(u);
    ok
}
