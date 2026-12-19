//! Test kiểm nhất quán khi đọc npz newcharmorph: mỗi ca hỏng (đổi một khoá của `ncm_gia()` ghi ra npz) phải trả
//! `LoiNguon` đúng loại — không panic, không cắt im lặng.

use super::super::thu::{khoa_cua, mo, nd};
use crate::doc_ncm::tu_npz;
use crate::gia::ncm_gia;
use crate::kieu::{LoiNguon, NcmNhanVat};
use xuong_npz::kieu::{DuLieu, MangNd};

/// Đọc lại `ncm_gia()` với khoá `k` thay bằng `m`.
fn doi(k: &str, m: MangNd) -> Result<NcmNhanVat, LoiNguon> {
    let mut v = khoa_cua(&ncm_gia());
    let o = v.iter_mut().find(|(x, _)| x == k).unwrap_or_else(|| panic!("không có khoá {k}"));
    o.1 = m;
    tu_npz(&mut mo(&v), "hong")
}

fn i64s(v: &[i64]) -> MangNd {
    nd(&[v.len()], DuLieu::I64(v.to_vec()))
}
fn i32s(v: &[i32]) -> MangNd {
    nd(&[v.len()], DuLieu::I32(v.to_vec()))
}
fn mot(x: i64) -> MangNd {
    nd(&[], DuLieu::I64(vec![x]))
}

/// Lỗi phải nhắc tới `chu` (tên khoá) trong thông báo.
fn loi_co(r: Result<NcmNhanVat, LoiNguon>, chu: &str) {
    match r {
        Ok(_) => panic!("ca hỏng '{chu}' vẫn đọc được"),
        Err(e) => assert!(e.to_string().contains(chu), "lỗi '{e}' không nhắc '{chu}'"),
    }
}

#[test]
fn kho_va_tam_hong() {
    let nv = ncm_gia();
    let mut ct: Vec<i64> = nv.kho.con_tro.iter().map(|&x| x as i64).collect();
    ct.pop();
    loi_co(doi("kho.con_tro", i64s(&ct)), "kho.con_tro");
    let mut ct: Vec<i64> = nv.kho.con_tro.iter().map(|&x| x as i64).collect();
    ct.swap(2, 3);
    loi_co(doi("kho.con_tro", i64s(&ct)), "kho.con_tro giảm");
    let mut cs: Vec<i32> = nv.kho.chi_so.iter().map(|&x| x as i32).collect();
    cs[5] = 12;
    loi_co(doi("kho.chi_so", i32s(&cs)), "kho.chi_so[5] = 12");
    cs[5] = -3;
    loi_co(doi("kho.chi_so", i32s(&cs)), "u32");
    let mut tam: Vec<i32> = nv.tam.iter().flatten().map(|&x| x as i32).collect();
    tam[4] = 99;
    loi_co(doi("tam", nd(&[8, 3], DuLieu::I32(tam.clone()))), "tam[4] = 99");
    tam.pop();
    loi_co(doi("tam", i32s(&tam)), "bội của 3");
}

#[test]
fn so_vo_huong_hong() {
    loi_co(doi("kho.n_dinh", mot(-1)), "kho.n_dinh");
    loi_co(doi("kho.n_dinh", mot(i64::MAX)), "nen");
    loi_co(doi("kho.n_dinh", mot(11)), "nen");
    loi_co(doi("kieu_mac_dinh", mot(2)), "kieu_mac_dinh = 2");
    loi_co(doi("kieu_mac_dinh", mot(-1)), "kieu_mac_dinh");
}

#[test]
fn thanh_meta_hong() {
    let nv = ncm_gia();
    let f = |v: &[f64]| nd(&[v.len()], DuLieu::F64(v.to_vec()));
    loi_co(doi("thanh.nho_nhat", f(&nv.thanh.nho_nhat[..3])), "thanh.nho_nhat");
    let mut loai: Vec<i64> = nv.thanh.loai.iter().map(|&x| x as i64).collect();
    loai[0] = 200;
    loi_co(doi("thanh.loai", i64s(&loai)), "thanh.loai[0] = 200");
    loai[0] = 5;
    loi_co(doi("thanh.loai", i64s(&loai)), "thanh.loai[0] = 5");
    loi_co(doi("thanh.tr_thanh", i32s(&[0, 1, 1, 2, 3, 2, 3, 2, 3, 2, 3, 4])), "thanh.tr_thanh");
    loi_co(doi("thanh.tr_dau", f(&[1.0; 11])), "thanh.tr_dau");
    loi_co(doi("meta.thanh", i32s(&[1, 4])), "meta.thanh");
    loi_co(doi("meta.c1", f(&[0.5])), "meta.c1");
}

#[test]
fn xuong_hong() {
    loi_co(doi("xuong.cha", i32s(&[-1, 0, 1, 4])), "xuong.cha[3] = 4");
    loi_co(doi("xuong.cha", i64s(&[-1, 0, 1, 1 << 40])), "i32");
    loi_co(doi("xuong.khop_dau", i32s(&[-1, 0, 1, 7])), "xuong.khop_dau");
    loi_co(doi("xuong.khop_duoi", i32s(&[-1, 1, 3])), "xuong.khop_duoi");
    loi_co(doi("xuong.k_lech", nd(&[11], DuLieu::F64(vec![0.0; 11]))), "bội của 3");
    loi_co(doi("xuong.k_lech", nd(&[3, 3], DuLieu::F64(vec![0.0; 9]))), "xuong.k_lech");
    let d_ct = [0i64, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 21, 19];
    loi_co(doi("xuong.d_con_tro", i64s(&d_ct)), "xuong.d_con_tro");
    let mut dx = vec![0i32; 21];
    dx[20] = 4;
    loi_co(doi("xuong.d_xuong", i32s(&dx)), "xuong.d_xuong[20] = 4");
    loi_co(doi("xuong.k_chi_so", i32s(&[3, 4, 5, 6, 7, 8, 9, 11, 12])), "xuong.k_chi_so");
}
