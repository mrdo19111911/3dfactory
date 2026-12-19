//! Dựng ca thật cho test MAT-6.2 (Antonia): xương MAT-4.3 + trọng số MAT-4.4 (dựng một lần ở mặt gốc), khớp
//! MAT-6.1 (xương răng khoá) cho 24 núm có L3, mảnh da/răng/mắt từ `mat_vat_lieu`. Không đo gì ở đây.

#![allow(dead_code)]
use crate::nap_mat::{self, DuLieuThat};
use std::time::Instant;
use xuong_kieu::kieu::{Da, Hinh, Vec3};
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_khop::kieu::{KhopXuong, NutArkit, TuyChonKhop, VaoKhop};
use xuong_mat_khop::{dich_cua_nut, duoc_doi_khoa_rang, khop_nhieu, nut_co_l3};
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::kieu::{BoXuongPhim, ThamSoTrongSo, VaoTrongSo};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

pub struct CaThat {
    pub du: DuLieuThat,
    pub bo: BoXuongPhim,
    pub da: Da,
    pub so_than: usize,
    pub ke_da: Ke,
    pub nut: Vec<NutArkit>,
    pub dich: Vec<Hinh>,
    pub khop: Vec<KhopXuong>,
    /// Loại mảnh từng đỉnh: 0 da, 1 mắt, 2 răng, 3 lưỡi.
    pub loai: Vec<i64>,
    pub giay_khop: f64,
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
        let nen = &du.dang[0];
        let n = nen.len();
        let be = BeMat::moi(nen, &du.tam_da).unwrap();
        let duong = dung_duong_mat(&be, &du.moc).expect("đường mặt");
        let rig = dung_rigify(&du.nguon.khop, &du.nguon.nhom).expect("rigify");
        let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop()).expect("lớp xương");
        let ke_da = Ke::tu_tam(&du.tam_da, n);
        let y_moi = y_moi_duoi(&bo, nen).expect("xương môi");
        let vao_ts = VaoTrongSo { dinh: nen, ke_da: &ke_da, bo: &bo, nhom: &du.nguon.nhom, da_than: &du.da_than, ten_than: &du.ten_than, y_moi_duoi: y_moi, manh: &du.manh };
        let dm = dung_trong_so(&vao_ts, &ThamSoTrongSo::default()).expect("trọng số");
        let loai = du.manh.iter().map(|&m| du.loai_manh[m as usize]).collect();
        let nut = nut_co_l3();
        let dich: Vec<Hinh> = nut.iter().map(|&k| dich_cua_nut(k, &l3).expect("hình đích")).collect();
        let mut ca = CaThat { du, bo, da: dm.da, so_than: dm.so_than, ke_da, nut, dich, khop: Vec::new(), loai, giay_khop: 0.0 };
        let dau = ca.dau(0);
        let duoc_doi = duoc_doi_khoa_rang((0..dau.len()).map(|b| b.checked_sub(ca.so_than).map(|m| ca.bo.xuong[m].ten.as_str())));
        let vao = VaoKhop { nen: &ca.du.dang[0], da: &ca.da, dau: &dau, duoc_doi: &duoc_doi };
        let t = Instant::now();
        ca.khop = khop_nhieu(&vao, &ca.dich, &TuyChonKhop::default()).into_iter().map(|k| k.expect("khớp")).collect();
        ca.giay_khop = t.elapsed().as_secs_f64();
        Some(ca)
    }

    /// Đầu xương (tâm xoay) ở dáng `k`: xương thân không dùng (không được dời) → 0; xương mặt bám lưới nên đi theo dáng.
    pub fn dau(&self, k: usize) -> Vec<Vec3> {
        let mut dau = vec![Vec3::ZERO; self.so_than];
        dau.extend(self.bo.xuong.iter().map(|x| x.dau.vi_tri(&self.du.dang[k])));
        dau
    }

    pub fn la_da(&self) -> Vec<bool> {
        self.loai.iter().map(|&l| l == 0).collect()
    }

    /// Chỉ số dáng theo tên (`goc`, `eyes_big_p1`…).
    pub fn dang(&self, ten: &str) -> usize {
        self.du.ten_dang.iter().position(|t| t == ten).unwrap_or_else(|| panic!("thiếu dáng {ten}"))
    }
}
