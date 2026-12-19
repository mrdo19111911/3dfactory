//! Ca giả: vùng giả của `xuong_mat` dựng trên đầu giả + khung đỉnh của lưới nghỉ.

use crate::kieu::{KhungDinh, RaVung, VungMat};
use xuong_mat::gia::dau_gia;
use xuong_mat::gia_vung::VungGia;
use xuong_mat::kieu::Muc;
use xuong_mat_hinh::khung_dinh::khung_dinh;
use xuong_mat_hinh::kieu::Ke;

/// Vùng giả đã dựng + khung đỉnh.
pub struct CaGia {
    pub vung: VungGia,
    pub ra: RaVung,
    pub khung: Vec<KhungDinh>,
}

/// Dựng ca giả (L3 "SmileLeft" là `vung.dau.l3[2]`).
pub fn ca_gia() -> CaGia {
    let vung = VungGia { dau: dau_gia() };
    let ra = vung.dung(&vung.dau.vao(Muc::Phim)).expect("vùng giả dựng được");
    let nv = &vung.dau.nv;
    let khung = khung_dinh(&nv.dinh, &nv.tam, &Ke::tu_tam(&nv.tam, nv.dinh.len()));
    CaGia { vung, ra, khung }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn ca_gia_dung() {
        let c = ca_gia();
        assert_eq!(c.khung.len(), c.vung.dau.nv.dinh.len());
        assert_eq!(c.vung.dau.l3[2].ten, "SmileLeft");
    }
}
