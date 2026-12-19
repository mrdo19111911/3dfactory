//! Nạp Antonia (dáng gốc) cho test MAT-6.3: dùng lại `nap_moi` của `xuong-mat-vung` (lưới nghỉ, tam giác da, khớp,
//! nhóm) rồi thêm tam giác MẮT (`LoaiBe::Mat`), RĂNG (`LoaiBe::Rang`), LƯỠI (`LoaiBe::Luoi`) theo mảnh của
//! `vang/nguon/mat_vat_lieu` — đủ cho cả 8 vùng. Trả thêm tam giác mặt ngoài nhãn cầu từng bên (đo lót khuất).

use crate::nap_moi::{nap as nap_goc, DuLieuMoi};
use xuong_kieu::kieu::{LoaiBe, NhomLuoi};

pub struct DuLieuPhoi {
    pub du: DuLieuMoi,
    /// Số tam giác da (đứng đầu `du.nv.tam`).
    pub so_da: usize,
    /// Tam giác mảnh cầu mắt [L, R].
    pub cau: [Vec<[u32; 3]>; 2],
}

fn mo(mien: &str, ca: &str) -> Option<xuong_vang::kieu::Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

pub fn nap() -> Option<DuLieuPhoi> {
    let mut du = nap_goc()?;
    let (vfk, vvl) = (mo("loi", "antonia_fk")?, mo("nguon", "mat_vat_lieu")?);
    let ten = vvl.chuoi("ra.manh.ten").expect("tên mảnh");
    let manh = vvl.i64("ra.manh_dinh").expect("mảnh đỉnh");
    let o = |t: &str| ten.iter().position(|x| x == t).unwrap_or_else(|| panic!("thiếu mảnh {t}")) as i64;
    let tat: Vec<[u32; 3]> = vfk.i64("vao.tam").expect("tam").chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let cua = |t: &[u32; 3], m: &[i64]| t.iter().all(|&i| m.contains(&manh[i as usize]));
    let loc = |m: &[i64]| tat.iter().filter(|t| cua(t, m)).copied().collect::<Vec<_>>();
    let cau = [loc(&[o("cau_mat_L")]), loc(&[o("cau_mat_R")])];
    let mat = loc(&[o("cau_mat_L"), o("cau_mat_R"), o("mong_mat_L"), o("mong_mat_R")]);
    let (rang, luoi) = (loc(&[o("rang_tren"), o("rang_duoi")]), loc(&[o("luoi")]));
    let so_da = du.nv.tam.len();
    let mut nhom = vec![NhomLuoi { tam: 0..so_da as u32, vat_lieu: 0, loai: LoaiBe::Da }];
    for (ds, vl, loai) in [(mat, 1, LoaiBe::Mat), (rang, 2, LoaiBe::Rang), (luoi, 3, LoaiBe::Luoi)] {
        let a = du.nv.tam.len() as u32;
        du.nv.tam.extend(ds);
        nhom.push(NhomLuoi { tam: a..du.nv.tam.len() as u32, vat_lieu: vl, loai });
    }
    du.nv.nhom = nhom;
    Some(DuLieuPhoi { du, so_da, cau })
}
