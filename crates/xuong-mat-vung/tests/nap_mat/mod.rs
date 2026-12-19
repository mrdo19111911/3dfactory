//! Nạp Antonia cho test mí / nhãn cầu: dùng lại `nap_moi` (lưới nghỉ, khớp, nhóm) rồi thêm tam giác MẮT
//! (`vang/loi/antonia_fk` lọc theo mảnh `cau_mat_*`/`mong_mat_*` của `vang/nguon/mat_vat_lieu`) thành nhóm
//! `LoaiBe::Mat` sau nhóm da. Trả thêm tam giác mặt ngoài nhãn cầu (mảnh cầu, không mống) từng bên cho phép đo.

use crate::nap_moi::{nap as nap_goc, DuLieuMoi};
use xuong_kieu::kieu::{LoaiBe, NhomLuoi};

pub struct DuLieuMat {
    pub du: DuLieuMoi,
    /// Tam giác mảnh cầu mắt [L, R] (mặt ngoài: lòng trắng + giác mạc).
    pub cau: [Vec<[u32; 3]>; 2],
}

fn mo(mien: &str, ca: &str) -> Option<xuong_vang::kieu::Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

pub fn nap() -> Option<DuLieuMat> {
    let mut du = nap_goc()?;
    let (vfk, vvl) = (mo("loi", "antonia_fk")?, mo("nguon", "mat_vat_lieu")?);
    let ten = vvl.chuoi("ra.manh.ten").unwrap();
    let manh = vvl.i64("ra.manh_dinh").unwrap();
    let o = |t: &str| ten.iter().position(|x| x == t).expect("mảnh mắt") as i64;
    let (cau, mong) = ([o("cau_mat_L"), o("cau_mat_R")], [o("mong_mat_L"), o("mong_mat_R")]);
    let tat: Vec<[u32; 3]> = vfk.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let cua = |t: &[u32; 3], m: i64| t.iter().all(|&i| manh[i as usize] == m);
    let mat: Vec<[u32; 3]> = tat.iter().filter(|t| (0..2).any(|b| cua(t, cau[b]) || cua(t, mong[b]))).copied().collect();
    let cau_tg = [0, 1].map(|b| tat.iter().filter(|t| cua(t, cau[b])).copied().collect());
    let so_da = du.nv.tam.len() as u32;
    du.nv.tam.extend(mat);
    du.nv.nhom = vec![
        NhomLuoi { tam: 0..so_da, vat_lieu: 0, loai: LoaiBe::Da },
        NhomLuoi { tam: so_da..du.nv.tam.len() as u32, vat_lieu: 1, loai: LoaiBe::Mat },
    ];
    Some(DuLieuMat { du, cau: cau_tg })
}
