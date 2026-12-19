//! Dựng ca thật cho test MAT-6.2 (Antonia): xương MAT-4.3 + trọng số MAT-4.4 (dựng một lần ở mặt gốc), khớp
//! MAT-6.1 (xương răng khoá) cho 24 núm có L3, mảnh da/răng/mắt từ `mat_vat_lieu`. Không đo gì ở đây.

#![allow(dead_code)]
use crate::nap_mat::{self, DuLieuThat};
use std::time::Instant;
use xuong_kieu::kieu::{Hinh, Vec3};
use xuong_mat_khop::mat_ca::{CaMat, VaoMatGoc};

/// Ca thật: dữ liệu nạp + `CaMat` (lõi dời ra `src/mat_ca.rs` 2026-12-15; trường `bo`, `da`, `khop`… qua `Deref`).
pub struct CaThat {
    pub du: DuLieuThat,
    pub mat: CaMat,
    /// Loại mảnh từng đỉnh: 0 da, 1 mắt, 2 răng, 3 lưỡi.
    pub loai: Vec<i64>,
    pub giay_khop: f64,
}

impl std::ops::Deref for CaThat {
    type Target = CaMat;
    fn deref(&self) -> &CaMat {
        &self.mat
    }
}

/// 33 hình L3 (hệ glTF) từ `vang/nguon/mat_l3.npz`.
pub fn nap_l3() -> Option<Vec<Hinh>> {
    let v = xuong_vang::nap::nap("nguon", "mat_l3").expect("đọc mat_l3")?;
    assert_eq!(v.truc(), "gltf");
    let (ten, ct, cs, dl) = (v.chuoi("ra.ten").unwrap(), v.i64("ra.con_tro").unwrap(), v.i64("ra.chi_so").unwrap(), v.vec3("ra.delta").unwrap());
    Some(ten.into_iter().enumerate().map(|(k, ten)| {
        let r = ct[k] as usize..ct[k + 1] as usize;
        Hinh { ten, chi_so: cs[r.clone()].iter().map(|&i| i as u32).collect(), delta: dl[r].to_vec() }
    }).collect())
}

impl CaThat {
    pub fn dung() -> Option<CaThat> {
        let (du, l3) = (nap_mat::nap()?, nap_l3()?);
        // Lõi `CaMat` lấy đỉnh da = mảnh 0: đúng khi loại mảnh golden theo thứ tự 8 mảnh của `mat_vat_lieu`.
        assert_eq!(du.loai_manh, [0, 1, 1, 1, 1, 2, 2, 3], "loại 8 mảnh mat_vat_lieu");
        let v = VaoMatGoc { dinh: &du.dang[0], tam: &du.tam, manh: &du.manh, khop: &du.nguon.khop, nhom: &du.nguon.nhom, l3: &l3, moc: &du.moc, da_than: &du.da_than, ten_than: &du.ten_than };
        let mut mat = CaMat::dung(&v).expect("xương + trọng số");
        let t = Instant::now();
        mat.khop_l3(&du.dang[0]).expect("khớp");
        let giay_khop = t.elapsed().as_secs_f64();
        let loai = du.manh.iter().map(|&m| du.loai_manh[m as usize]).collect();
        Some(CaThat { du, mat, loai, giay_khop })
    }

    /// Đầu xương (tâm xoay) ở dáng `k`: xương thân không dùng (không được dời) → 0; xương mặt bám lưới nên đi theo dáng.
    pub fn dau(&self, k: usize) -> Vec<Vec3> {
        self.mat.dau(&self.du.dang[k])
    }

    pub fn la_da(&self) -> Vec<bool> {
        self.loai.iter().map(|&l| l == 0).collect()
    }

    /// Chỉ số dáng theo tên (`goc`, `eyes_big_p1`…).
    pub fn dang(&self, ten: &str) -> usize {
        self.du.ten_dang.iter().position(|t| t == ten).unwrap_or_else(|| panic!("thiếu dáng {ten}"))
    }
}
