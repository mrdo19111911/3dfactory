//! Lưới nhiều primitive chung một skin (Python: `_glb_luoi.them_luoi`, mở rộng theo `NhanVat::nhom`).
//! Dựng dữ liệu ở đây (`chi_so_nhom`, `dung`); ghi vào `BoDem` + JSON mesh ở `luoi_ghi` (`ghi_mesh`).

#[path = "luoi_ghi.rs"]
mod luoi_ghi;
pub use luoi_ghi::ghi_mesh;

use crate::kieu::{ChiSoTam, LoiXuat, LuoiXuat, NguyenThuy};
use xuong_kieu::kieu::{NhanVat, NhomLuoi, Vec3};

/// Số đỉnh từ mức này trở lên phải dùng chỉ số u32 (u16 tối đa 65535 — 65535 còn bị glTF dành cho "primitive restart").
pub const NGUONG_U32: usize = 65536;

/// XUAT-2.6 — chỉ số tam giác của một nhóm: u16 khi `so_dinh` < 65536, còn lại u32.
/// Pass: (cùng 2.6) kiểu chỉ số đúng ngưỡng; nội dung = `tam[nhom.tam]` phẳng. Khoảng nhóm vượt `tam` bị cắt cho
/// vừa (không panic); chỉ số đỉnh ≥ 65536 khi `so_dinh` < 65536 bị cắt bit — `dung` đã kiểm trước.
pub fn chi_so_nhom(tam: &[[u32; 3]], nhom: &NhomLuoi, so_dinh: usize) -> ChiSoTam {
    let a = (nhom.tam.start as usize).min(tam.len());
    let b = (nhom.tam.end as usize).min(tam.len()).max(a);
    let phan = &tam[a..b];
    if so_dinh < NGUONG_U32 {
        let mut v = Vec::with_capacity(phan.len() * 3);
        phan.iter().for_each(|t| v.extend_from_slice(&t.map(|i| i as u16)));
        ChiSoTam::U16(v)
    } else {
        ChiSoTam::U32(phan.as_flattened().to_vec())
    }
}

/// XUAT-2.6 — dựng thuộc tính đỉnh (POSITION = `nv.dinh`, NORMAL = `phap`, TEXCOORD_0 = `nv.uv`, TANGENT tuỳ có)
/// và một primitive mỗi `nv.nhom_hieu_luc()` (nhóm không có tam giác bị bỏ — glTF cấm accessor rỗng).
/// Không tam giác / tam trỏ ngoài / `phap` sai độ dài / nhóm vượt số tam giác → `DauVaoSai`.
/// Pass: 3 primitive (thân/tóc/áo) chung skin: gltf crate đọc đủ; chỉ số u16 khi N < 65536; TEXCOORD_0 lệch 0.
pub fn dung(nv: &NhanVat, phap: &[Vec3]) -> Result<LuoiXuat, LoiXuat> {
    dung_lay(nv, phap.to_vec())
}

/// Như `dung` nhưng NHẬN LUÔN mảng pháp tuyến (không chép lại) — cho bộ xuất vừa tự tính pháp tuyến.
pub fn dung_lay(nv: &NhanVat, phap: Vec<Vec3>) -> Result<LuoiXuat, LoiXuat> {
    let n = nv.dinh.len();
    let sai = |m: String| Err(LoiXuat::DauVaoSai(format!("lưới: {m}")));
    if n == 0 || nv.tam.is_empty() {
        return sai("cần ít nhất một đỉnh và một tam giác".into());
    }
    if phap.len() != n {
        return sai(format!("{} pháp tuyến nhưng {n} đỉnh", phap.len()));
    }
    if nv.uv.as_ref().is_some_and(|u| u.len() != n) {
        return sai(format!("{} uv nhưng {n} đỉnh", nv.uv.as_ref().map_or(0, Vec::len)));
    }
    if let Some(&c) = nv.tam.iter().flatten().find(|&&c| c as usize >= n) {
        return sai(format!("tam giác trỏ đỉnh {c} ≥ {n}"));
    }
    let so_tam = nv.tam.len() as u64;
    let mut nguyen_thuy = Vec::new();
    for (k, nhom) in nv.nhom_hieu_luc().iter().enumerate() {
        if nhom.tam.end as u64 > so_tam || nhom.tam.start > nhom.tam.end {
            return sai(format!("nhóm {k}: khoảng {:?} vượt {so_tam} tam giác", nhom.tam));
        }
        if nhom.tam.is_empty() {
            continue;
        }
        nguyen_thuy.push(NguyenThuy { chi_so: chi_so_nhom(&nv.tam, nhom, n), vat_lieu: nhom.vat_lieu });
    }
    if nguyen_thuy.is_empty() {
        return sai("mọi nhóm đều rỗng".into());
    }
    Ok(LuoiXuat { vi_tri: nv.dinh.clone(), phap, uv: nv.uv.clone(), tiep_tuyen: None, nguyen_thuy })
}
