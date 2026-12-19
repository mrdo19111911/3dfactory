//! ĐƯỜNG DỰNG MẶT của thư viện (MAT-5.6 × 5.7, quyết định 2026-12-11 "cho code tự gỡ"): mọi nơi dựng vùng mặt trên
//! nhân vật thật đi qua đây để lưới nghỉ được GỠ cặp môi cài sẵn ĐÚNG MỘT LẦN trước khi dựng 8 vùng.
//!
//! - `chuan_bi_luoi`: lưới nghỉ gốc (chỉ đọc) → `LuoiNghi` = lưới đã gỡ + delta gỡ + lưới gốc. Gọi lại trên lưới đã
//!   gỡ ra delta 0 (không còn cặp cài để gỡ) nên vô hại nếu lỡ gọi hai lần.
//! - `dung_vung`: dựng 8 vùng (`chung::tat_ca`) trên lưới đã gỡ.
//! - Khớp L3 (`xuong-mat-khop`, MAT-6.1) khớp trên lưới GỐC (golden Python tính trên lưới gốc); delta gỡ cài là LỚP NỀN
//!   CỐ ĐỊNH cộng SAU khớp (`cong_nen_go`: p = L3(gốc) + delta), không trộn theo trọng số — dáng nghỉ của L3 khi đó
//!   trùng đúng lưới đã gỡ mà các vùng dùng (lệch ≤ 0,49 mm chỉ ở môi, = delta).

use crate::go_cai::GoCai;
use crate::go_cai_moi::{ap_go_cai, go_cai_nhan_vat};
use crate::kieu::{LoiMat, RaVung, VaoVung, Vec3};
use xuong_kieu::kieu::NhanVat;
use xuong_mat::kieu::{KhopRigify, Muc, NhomTrongSo};

/// Lưới nghỉ đã chuẩn bị cho dựng mặt.
#[derive(Clone, Debug)]
pub struct LuoiNghi {
    /// Nhân vật với lưới nghỉ ĐÃ GỠ cặp môi cài sẵn.
    pub nv: NhanVat,
    /// Kết quả gỡ (delta = `nv.dinh` − `goc`).
    pub go: GoCai,
    /// Lưới nghỉ gốc (chưa gỡ) — cho khớp L3 / so golden.
    pub goc: Vec<Vec3>,
}

/// Gỡ cặp môi cài sẵn một lần trên lưới nghỉ của `nv` (vật cản kiểm = răng + lưỡi của `nv` + `chan_them`).
pub fn chuan_bi_luoi(nv: &NhanVat, khop: &KhopRigify, chan_them: &[[u32; 3]]) -> Result<LuoiNghi, LoiMat> {
    let go = go_cai_nhan_vat(nv, khop, chan_them)?;
    let mut sach = nv.clone();
    ap_go_cai(&mut sach, &go);
    Ok(LuoiNghi { nv: sach, go, goc: nv.dinh.clone() })
}

/// Dựng 8 vùng mặt (thứ tự `chung::tat_ca`) trên lưới đã gỡ của `ln`.
pub fn dung_vung(ln: &LuoiNghi, nhom: &NhomTrongSo, khop: &KhopRigify, muc: Muc) -> Result<Vec<RaVung>, LoiMat> {
    let vao = VaoVung { luoi: &ln.nv, nen_goc: &ln.nv.dinh, l3: &[], nhom, khop, muc };
    crate::chung::tat_ca().iter().map(|v| v.dung(&vao)).collect()
}

/// Cộng lớp nền gỡ cài vào dáng `p` tính trên lưới GỐC (vd dáng khớp L3): p += delta gỡ cài.
pub fn cong_nen_go(p: &mut [Vec3], go: &GoCai) {
    p.iter_mut().zip(&go.delta).for_each(|(a, d)| *a += *d);
}
