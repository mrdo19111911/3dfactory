//! Hình học vùng vai và hàm phụ dùng chung của `vai150_cd` (dời nguyên văn từ `vai150_cd.rs`).

use crate::chung_cong::antonia;
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::tu_the_chuan::{tu_the, CachVai, TuTheChuan};
use xuong_kieu::kieu::*;

/// Tên 8 vùng: (đỉnh vai | nách | trước | sau) × (thân t < 0 | tay t ≥ 0).
pub const VUNG: [&str; 8] = ["tren/than", "nach/than", "truoc/than", "sau/than", "tren/tay", "nach/tay", "truoc/tay", "sau/tay"];
/// Loại trọng số chính: cánh tay (cây con), xương phụ khớp vai (lớp Sua, cha = xương đòn), xương đòn, thân/khác.
pub const LOAI: [&str; 4] = ["canh_tay", "phu_vai", "don", "than"];

pub struct Hinh { pub c0: DVec3, a: DVec3, len: f64, up: DVec3, fr: DVec3 }

impl Hinh {
    pub fn moi(k: &BoKhung, phai: bool) -> (usize, Hinh) {
        let ben = |t: TenVrm| if phai { t.doi_ben() } else { t };
        let (i, j) = (k.vrm_xuong(ben(TenVrm::LeftUpperArm)).unwrap(), k.vrm_xuong(ben(TenVrm::LeftLowerArm)).unwrap());
        let (c0, c1) = (k.dau(i).as_dvec3(), k.dau(j).as_dvec3());
        let a = (c1 - c0).normalize();
        let up = (DVec3::Y - a * a.y).normalize();
        let fr = (DVec3::Z - a * a.z - up * up.z).normalize();
        (i, Hinh { c0, a, len: (c1 - c0).length(), up, fr })
    }
    /// (chỉ số vùng 0..8, t dọc trục theo dài cánh tay).
    pub fn vung(&self, p: DVec3) -> (usize, f64) {
        let d = p - self.c0;
        let (t, ru, rf) = (d.dot(self.a) / self.len, d.dot(self.up), d.dot(self.fr));
        let g = if ru.abs() >= rf.abs() { if ru > 0.0 { 0 } else { 1 } } else if rf > 0.0 { 2 } else { 3 };
        (g + if t < 0.0 { 0 } else { 4 }, t)
    }
}

/// Loại xương của mỗi xương khung (chỉ số `LOAI`).
pub fn loai_xuong(k: &BoKhung, i_tay: usize) -> Vec<usize> {
    let don = k.xuong[i_tay].cha;
    let mut cay = vec![false; k.so_xuong()];
    cay[i_tay] = true;
    for j in i_tay + 1..k.so_xuong() {
        cay[j] = k.xuong[j].cha.is_some_and(|c| cay[c]);
    }
    (0..k.so_xuong()).map(|j| {
        if cay[j] { 0 } else if Some(j) == don { 2 }
        else if k.xuong[j].cha == don && k.xuong[j].lop == LopXuong::Sua && k.xuong[j].ten.starts_with(&k.xuong[i_tay].ten) { 1 }
        else { 3 }
    }).collect()
}

pub fn loai_tam(nv: &NhanVat, loai: &[usize], t: &[u32; 3]) -> usize {
    let da = nv.da.as_ref().unwrap();
    let mut s = [0f64; 4];
    for &v in t {
        let (x, w) = da.hang(v as usize);
        x.iter().zip(w).for_each(|(&b, &w)| s[loai[b as usize]] += w as f64);
    }
    (0..4).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap()
}

pub fn tam_dvec(dinh: &[Vec3], t: &[u32; 3]) -> [DVec3; 3] {
    t.map(|v| dinh[v as usize].as_dvec3())
}

pub fn tu_the_nv(nv: &NhanVat, ten: &str) -> TuTheChuan {
    let mut t = tu_the(&nv.khung, ten, CachVai::KhongChiaDon).unwrap();
    t.tu_the.hinh = vec![0.0; nv.hinh.len()];
    t
}

/// (#14, #16) đã cắt k = 6.
pub fn hai_nv() -> [NhanVat; 2] {
    let goc = antonia();
    [xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap(), xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap()]
        .map(|nv| cat_nhan_vat(&nv, 6))
}
