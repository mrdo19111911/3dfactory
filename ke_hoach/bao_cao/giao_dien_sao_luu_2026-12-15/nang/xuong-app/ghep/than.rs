//! GD-7.1 — Ghép tầng thân + khung xương qua trait lõi `MayHinhNguoi` (NGUON cài `xuong_nguon::kieu::MayHinh`;
//! bản giả: `MayNguoiGia` của lõi). Hai tầng dùng CHUNG một máy (cùng luồng nền nên không tranh khoá):
//! - `Than`: đặt thanh theo `DuAn::than` (khoá vắng = mặc định của thanh; khoá `@…` là cài đặt tầng khác, bỏ qua)
//!   → `luoi_nghi` (nhanh) → `du_lieu.dinh_nghi`.
//! - `Xuong`: `dung_nhan_vat` (khung VRM + da + nút gạt; chậm hơn) → `du_lieu.nhan_vat` + đoạn xương nghỉ có tên.
//!   Thanh không đổi xương (`thanh_doi_xuong = false`) không làm bẩn tầng này (app dùng `doi_xuong_cua`).
use crate::kieu::{DuAn, KetQuaTang, LoiApp, MayTang, TangId};
use crate::kieu_ghep::DuLieuTang;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung};

/// Máy người dùng chung giữa tầng Than và Xuong.
pub type MayChung = Arc<Mutex<Box<dyn MayHinhNguoi + Send>>>;

/// Màu đoạn xương (như bộ giả GD-7.2).
pub const MAU_XUONG: [f32; 3] = crate::gia_xuong::MAU_XUONG;

/// Đặt mọi thanh của máy theo dự án (chỉ gọi `dat_thanh` khi giá trị khác).
pub fn ap_thanh(may: &mut dyn MayHinhNguoi, d: &DuAn) {
    for k in 0..may.thanh().len() {
        let v = {
            let t = &may.thanh()[k];
            d.than.get(&t.ten).copied().unwrap_or(t.mac_dinh)
        };
        if may.gia_tri(k) != v {
            may.dat_thanh(k, v);
        }
    }
}

/// Tên các thanh KHÔNG đổi khung xương (để app chỉ làm bẩn Than, không làm bẩn Xuong/Dong).
pub fn thanh_khong_doi_xuong(may: &dyn MayHinhNguoi) -> BTreeSet<String> {
    (0..may.thanh().len()).filter(|&k| !may.thanh_doi_xuong(k)).map(|k| may.thanh()[k].ten.clone()).collect()
}

/// Khoá máy; nếu lần trước panic làm khoá nhiễm độc thì lấy lại (máy được đặt lại thanh ở mỗi lần tính nên
/// trạng thái cũ không ảnh hưởng) — không để tầng kẹt vĩnh viễn.
fn khoa(may: &MayChung, _tang: TangId) -> Result<std::sync::MutexGuard<'_, Box<dyn MayHinhNguoi + Send>>, LoiApp> {
    Ok(may.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Tầng `TangId::Than`.
pub struct TangThan {
    pub may: MayChung,
}

impl MayTang for TangThan {
    fn tang(&self) -> TangId {
        TangId::Than
    }

    fn tinh(&mut self, du_an: &DuAn, _vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let mut m = khoa(&self.may, TangId::Than)?;
        ap_thanh(m.as_mut(), du_an);
        let mut dinh = Vec::new();
        m.luoi_nghi(&mut dinh);
        let du_lieu = DuLieuTang { dinh_nghi: Some(Arc::new(dinh)), ..Default::default() };
        Ok(KetQuaTang { tang: Some(TangId::Than), du_lieu, ..Default::default() })
    }
}

/// Tầng `TangId::Xuong`.
pub struct TangXuong {
    pub may: MayChung,
    pub tuy_chon: TuyChonDung,
}

impl MayTang for TangXuong {
    fn tang(&self) -> TangId {
        TangId::Xuong
    }

    fn tinh(&mut self, du_an: &DuAn, _vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let mut m = khoa(&self.may, TangId::Xuong)?;
        ap_thanh(m.as_mut(), du_an);
        let nv = m.dung_nhan_vat(&self.tuy_chon).map_err(|e| LoiApp::Tang { tang: TangId::Xuong, noi_dung: e.to_string() })?;
        let k = &nv.khung;
        let doan = (0..k.so_xuong()).map(|b| (k.dau(b), k.duoi(b), MAU_XUONG)).collect();
        let ten_doan = k.xuong.iter().map(|x| x.ten.clone()).collect();
        let du_lieu = DuLieuTang { nhan_vat: Some(Arc::new(nv)), ..Default::default() };
        Ok(KetQuaTang { tang: Some(TangId::Xuong), doan, ten_doan, du_lieu, ..Default::default() })
    }
}
