//! Nạp + đo ĐỘC LẬP cho test lưỡi trên dữ liệu thật (không gọi mã dựng vùng lưỡi): lưới đủ tam giác + nhóm lưới
//! theo `mat_vat_lieu` (thứ tự `ra.thu_tu`, khoảng `ra.nhom.*`), mảnh đỉnh `ra.manh_dinh` (lưỡi = loại 3),
//! hàm = vùng hàm thật `ham::truong_ham` (MAT-5.7; hàm tạm MAT-1.2 giữ để so), cặp tam giác cắt nhau từ `do_vung`.

use crate::do_vung;
use crate::nap_moi::{self, DuLieuMoi};
use std::collections::HashSet;
use xuong_kieu::kieu::{LoaiBe, NhomLuoi, Vec3};
use xuong_mat::ap::ap;
use xuong_mat::cong_thuc::cong_thuc;
use xuong_mat::kieu::{Muc, NutArkit, VaoVung};

pub struct DuLieuLuoi {
    pub du: DuLieuMoi,
    /// Loại mảnh của từng đỉnh (0 da, 1 mắt, 2 răng, 3 lưỡi).
    pub loai_dinh: Vec<u8>,
    /// Tam giác lưỡi / răng / da quanh miệng (≤ 50 mm quanh tâm môi).
    pub tam_luoi: Vec<[u32; 3]>,
    pub tam_rang: Vec<[u32; 3]>,
    pub tam_da: Vec<[u32; 3]>,
}

fn nap1(mien: &str, ca: &str) -> Option<xuong_vang::kieu::Vang> {
    xuong_vang::nap::nap(mien, ca).expect("đọc golden")
}

pub fn nap() -> Option<DuLieuLuoi> {
    let mut du = nap_moi::nap()?;
    let (vfk, vvl) = (nap1("loi", "antonia_fk")?, nap1("nguon", "mat_vat_lieu")?);
    let goc: Vec<[u32; 3]> = vfk.i64("vao.tam").unwrap().chunks_exact(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let thu_tu = vvl.i64("ra.thu_tu").unwrap();
    du.nv.tam = thu_tu.iter().map(|&k| goc[k as usize]).collect();
    let (bd, kt, lo) = (vvl.i64("ra.nhom.bat_dau").unwrap(), vvl.i64("ra.nhom.ket_thuc").unwrap(), vvl.i64("ra.nhom.loai").unwrap());
    let loai = |x: i64| match x { 0 => LoaiBe::Da, 1 => LoaiBe::Mat, 2 => LoaiBe::Rang, 3 => LoaiBe::Luoi, _ => LoaiBe::Khac };
    du.nv.nhom = (0..bd.len()).map(|i| NhomLuoi { tam: bd[i] as u32..kt[i] as u32, vat_lieu: i as u32, loai: loai(lo[i]) }).collect();
    let (manh, ml) = (vvl.i64("ra.manh_dinh").unwrap(), vvl.i64("ra.manh.loai").unwrap());
    let loai_dinh: Vec<u8> = manh.iter().map(|&m| ml[m as usize] as u8).collect();
    let tam_moi = du.khop.tim("joint_lip.T.L_head").unwrap().vi_tri(&du.nv.dinh);
    let chon = |l: LoaiBe| -> Vec<[u32; 3]> {
        du.nv.nhom.iter().filter(|g| g.loai == l).flat_map(|g| g.tam.clone()).map(|k| du.nv.tam[k as usize]).collect()
    };
    let (tam_luoi, tam_rang) = (chon(LoaiBe::Luoi), chon(LoaiBe::Rang));
    let tam_da = chon(LoaiBe::Da).into_iter().filter(|t| t.iter().all(|&i| du.nv.dinh[i as usize].distance(tam_moi) < 0.05)).collect();
    Some(DuLieuLuoi { du, loai_dinh, tam_luoi, tam_rang, tam_da })
}

/// Lưới khi chỉ vùng hàm THẬT (MAT-5.7, `ham::truong_ham`) há `jo`.
pub fn ham(d: &DuLieuMoi, jo: f32) -> Vec<Vec3> {
    let vao = VaoVung { luoi: &d.nv, nen_goc: &d.nv.dinh, l3: &[], nhom: &d.nhom, khop: &d.khop, muc: Muc::Phim };
    let mut w = [0.0f32; 52];
    w[NutArkit::JawOpen.chi_so()] = jo;
    let t = xuong_mat_vung::ham::truong_ham(&vao, &d.nv.dinh, &w).expect("trường hàm");
    d.nv.dinh.iter().zip(&t).map(|(p, v)| *p + *v).collect()
}

/// Lưới khi chỉ hàm TẠM (MAT-1.2) há `jo` (so sánh).
#[allow(dead_code)]
pub fn ham_tam(d: &DuLieuMoi, jo: f32) -> Vec<Vec3> {
    if jo == 0.0 {
        return d.nv.dinh.clone();
    }
    let lenh = cong_thuc(NutArkit::JawOpen, jo, &[], &d.khop).expect("công thức jawOpen");
    let mut out = Vec::new();
    ap(&d.nv.dinh, &lenh, &[], &d.nhom, &d.khop, &mut out).expect("áp hàm");
    out
}

/// Mặt trước môi: z lớn nhất của đỉnh da |x| < 3 mm, cách độ cao khe môi (trung bình hai khớp giữa môi) ≤ 8 mm.
pub fn z_moi(du: &DuLieuLuoi, x: &[Vec3]) -> f32 {
    let nen = &du.du.nv.dinh;
    let y0 = ["joint_lip.T.L_head", "joint_lip.B.L_head"].iter().map(|t| du.du.khop.tim(t).unwrap().vi_tri(nen).y).sum::<f32>() / 2.0;
    (0..nen.len()).filter(|&i| du.loai_dinh[i] == 0 && nen[i].x.abs() < 0.003 && (nen[i].y - y0).abs() < 0.008).map(|i| x[i].z).fold(f32::MIN, f32::max)
}

/// Cặp xuyên MỚI (so `x0`) giữa tam giác lưỡi và `khac`: (số cặp mới, số cặp sâu > 0,1 mm, sâu nhất mm, số cặp
/// sâu > 0,1 mm mà tam giác kia bị hàm "xé" — có đỉnh dời theo hàm lẫn đỉnh đứng yên so `nen`).
pub fn xuyen(x: &[Vec3], x0: &[Vec3], nen: &[Vec3], luoi: &[[u32; 3]], khac: &[[u32; 3]], dong: &[bool]) -> (usize, usize, f32, usize) {
    let tam: Vec<[u32; 3]> = luoi.iter().chain(khac).copied().collect();
    let chia = luoi.len();
    let cheo = |s: HashSet<(usize, usize)>| -> HashSet<(usize, usize)> { s.into_iter().filter(|&(a, b)| (a < chia) != (b < chia)).collect() };
    let moi = cheo(do_vung::cap_cat(x, &tam, dong));
    let cu = cheo(do_vung::cap_cat(x0, &tam, dong));
    let xe = |k: usize| {
        let d: Vec<bool> = tam[k].iter().map(|&i| x0[i as usize].distance(nen[i as usize]) > 1e-6).collect();
        d.iter().any(|&a| a) && !d.iter().all(|&a| a)
    };
    let sau: Vec<(f32, bool)> = moi.difference(&cu).map(|&(a, b)| (do_vung::do_sau(x, tam[a], tam[b]) * 1e3, xe(a.max(b)))).collect();
    let lon: Vec<&(f32, bool)> = sau.iter().filter(|s| s.0 > 0.1).collect();
    (sau.len(), lon.len(), sau.iter().map(|s| s.0).fold(0.0, f32::max), lon.iter().filter(|s| s.1).count())
}
