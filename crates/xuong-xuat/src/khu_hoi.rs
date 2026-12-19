//! (Chỉ dùng cho kiểm thử/dev) Khứ hồi: đọc lại GLB bằng `xuong-glb` rồi gắn da bằng `xuong_kieu::lbs`, để so
//! lưới dựng lại với golden. Không dùng trong luồng xuất.
//!
//! `doc_lai` + `luoi_khung` + `lech_lon_nhat` là phần đọc/so thô; `khu_hoi` (ở `khu_hoi_so.rs`) xuất bằng
//! `BoXuatGlb`, đọc lại, so xương/da/nút gạt/hoạt ảnh/lưới mọi khung với đầu vào và trả số lệch (`SoLech`).

#[path = "khu_hoi_so.rs"]
mod khu_hoi_so;
pub use khu_hoi_so::{khu_hoi, so_sanh, SoLech};

use crate::kieu::LoiXuat;
use xuong_kieu::kieu::{lay_mau, lbs, HoatAnh, NhanVat, TuThe, Vec3};

/// Nhân vật + hoạt ảnh đọc lại từ một GLB.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DocLai {
    pub nhan_vat: NhanVat,
    pub hoat_anh: Vec<HoatAnh>,
}

/// XUAT-2.10 — đọc GLB (byte) bằng `xuong-glb` (XUAT-8.1). GLB hỏng → `Glb`.
/// Pass (cùng `luoi_khung`): dựng lại GLB Python golden khớp lưới golden ≤ 0,01 mm mọi khung.
pub fn doc_lai(byte: &[u8]) -> Result<DocLai, LoiXuat> {
    let kq = xuong_glb::kieu::doc(byte).map_err(|e| LoiXuat::Glb(e.to_string()))?;
    Ok(DocLai { nhan_vat: kq.nhan_vat, hoat_anh: kq.hoat_anh })
}

/// XUAT-2.10 — lưới thế giới ở khung `khung` của animation `hoat_anh` (nút gạt cộng trước, rồi `lbs`).
/// Chỉ số ngoài → `DauVaoSai`.
pub fn luoi_khung(dl: &DocLai, hoat_anh: usize, khung: usize) -> Result<Vec<Vec3>, LoiXuat> {
    let ha = dl
        .hoat_anh
        .get(hoat_anh)
        .ok_or_else(|| LoiXuat::DauVaoSai(format!("hoạt ảnh {hoat_anh} ≥ {}", dl.hoat_anh.len())))?;
    if khung >= ha.so_khung || !(ha.fps > 0.0) {
        return Err(LoiXuat::DauVaoSai(format!("khung {khung} ngoài 0..{} (fps {})", ha.so_khung, ha.fps)));
    }
    let mut tt = TuThe::default();
    lay_mau(&dl.nhan_vat, ha, khung as f32 / ha.fps, &mut tt);
    let mut ra = Vec::with_capacity(dl.nhan_vat.dinh.len());
    lbs(&dl.nhan_vat, &tt, &mut ra);
    Ok(ra)
}

/// Lệch lớn nhất (mét) giữa hai lưới cùng số đỉnh; khác số đỉnh → vô cực.
pub fn lech_lon_nhat(a: &[Vec3], b: &[Vec3]) -> f32 {
    if a.len() != b.len() {
        return f32::INFINITY;
    }
    a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max)
}
