//! Test NGUON-3.4: trait trùng bit với gọi thẳng `MayHinh`; nhóm thanh theo `nhom.py`; `thanh_doi_xuong` = khớp
//! có đổi khi kéo thanh (vét cạn); golden `nguon/luoi_nghi` qua `dyn MayHinhNguoi` ≤ 1e-6 sau đổi trục.

use super::*;
use crate::doi_truc;
use crate::gia::{ncm_gia, ncm_gia_rigify};
use crate::khop::khop_tu_luoi;
use crate::thanh::vang::{antonia, hang, nap_vang, tham_so_tu};
use std::sync::Arc;
use xuong_vang::kieu::{BaoCao, Nguong};
use xuong_vang::so;

#[test]
fn nhom_theo_luat_python() {
    for (ten, can) in [
        ("Breast big left", "Breast"),
        ("Belly", "Belly"),
        ("Arms_petite_more", "Arms"),
        ("_le", "_le"),
        ("NM mui cao", "Nét · mũi"),
        ("NM nhan trung dai", "Nét · nhân trung"),
        ("NM mi tren", "Nét · mí mắt"),
        ("NM khoi mui", "Nét · khối (tầng thô)"),
        ("NM la xa", "Nét · la"),
        ("MR dai cang tay L", "Dài đoạn xương"),
        ("MR chu vi dui", "Chu vi"),
    ] {
        assert_eq!(nhom_thanh(ten), can, "nhóm của '{ten}'");
    }
    assert_eq!(nhom_thanh_nguon("Belly", "chu_vi"), "Chu vi");
    assert_eq!(nhom_thanh_nguon("NM", "mat"), "Mặt (mở rộng)");
    assert_eq!(nhom_thanh_nguon("abc", "la"), "Mở rộng khác");
}

#[test]
fn thanh_truot_gia() {
    let nv = ncm_gia();
    let may = MayHinh::moi(Arc::new(nv.clone()));
    let t = MayHinhNguoi::thanh(&may);
    assert_eq!(t.len(), nv.thanh.so_thanh());
    for (k, tt) in t.iter().enumerate() {
        assert_eq!(tt.ten, nv.thanh.ten[k]);
        assert_eq!((tt.nho_nhat, tt.lon_nhat, tt.mac_dinh), (nv.thanh.nho_nhat[k] as f32, nv.thanh.lon_nhat[k] as f32, 0.0));
    }
    assert_eq!(t[1].nhom, "Than");
}

/// Qua `Box<dyn MayHinhNguoi>` cho kết quả trùng từng bit với gọi thẳng `MayHinh` + `doi_truc`.
#[test]
fn trait_trung_bit_goi_thang() {
    let nv = Arc::new(ncm_gia());
    let mut thang = MayHinh::moi(nv.clone());
    let mut dyn_may: Box<dyn MayHinhNguoi> = Box::new(MayHinh::moi(nv));
    let mut ra = Vec::new();
    for (k, x) in [(0usize, 0.7f32), (1, -0.4), (2, 0.9), (3, -1.3), (1, 0.6), (0, 2.0), (9, 1.0)] {
        if k < 4 {
            thang.dat_thanh(k, f64::from(x));
        }
        dyn_may.dat_thanh(k, x); // k = 9 ngoài khoảng: trait bỏ qua, không panic
        dyn_may.luoi_nghi(&mut ra);
        let mut can = Vec::new();
        doi_truc::nhieu_diem(thang.luoi_nghi_py_ref(), &mut can);
        assert_eq!(ra.len(), 12);
        assert!(ra.iter().zip(&can).all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits)));
        for kk in 0..4 {
            assert_eq!(dyn_may.gia_tri(kk).to_bits(), (thang.v()[kk] as f32).to_bits());
        }
    }
    assert_eq!(dyn_may.tam(), thang.nv().tam.as_slice());
}

/// Vét cạn: thanh k đổi khung ⇔ kéo thanh k về nho_nhat hoặc lon_nhat làm một khớp dời
/// > NGUONG_DOI_KHOP·|Δv| (lưới máy hình thật, `khop_tu_luoi`).
fn vet_can(may: &MayHinh) -> Vec<bool> {
    let nv = may.nv();
    let Some(x) = &nv.xuong else { return vec![false; nv.thanh.so_thanh()] };
    let goc = khop_tu_luoi(x, may.luoi_nghi_py_ref());
    (0..nv.thanh.so_thanh())
        .map(|k| {
            [nv.thanh.nho_nhat[k], nv.thanh.lon_nhat[k]].iter().any(|&v| {
                let mut m = may.clone();
                MayHinh::dat_thanh(&mut m, k, v);
                let doi = khop_tu_luoi(x, m.luoi_nghi_py_ref())
                    .iter()
                    .zip(&goc)
                    .map(|(a, b)| (*a - *b).abs().max_element())
                    .fold(0.0, f64::max);
                doi > NGUONG_DOI_KHOP * (v - may.v()[k]).abs()
            })
        })
        .collect()
}

#[test]
fn thanh_doi_xuong_gia() {
    for nv in [ncm_gia(), ncm_gia_rigify()] {
        let mut may = MayHinh::moi(Arc::new(nv));
        for kieu in [0, 1] {
            may.dat_kieu(kieu).unwrap();
            let can = vet_can(&may);
            let co: Vec<bool> = (0..can.len()).map(|k| MayHinhNguoi::thanh_doi_xuong(&may, k)).collect();
            assert_eq!(co, can, "{} kiểu {kieu}", may.nv().ten);
        }
        assert!(!MayHinhNguoi::thanh_doi_xuong(&may, 99));
    }
}

/// Golden `luoi_nghi`: antonia 4 bộ đầy đủ + gia (đổi trục glTF) qua `dyn` ≤ 1e-6; 385 thanh, khoảng trùng nguồn;
/// thanh_doi_xuong trùng vét cạn trên cả 385 thanh.
#[test]
fn vang_trait_antonia() {
    let Some(v) = nap_vang("luoi_nghi") else { return };
    let nv = antonia(&v);
    let (kk, n) = (nv.thanh.so_thanh(), nv.n_dinh());
    let bv = v.f64("vao.antonia.bo.v").unwrap();
    let kep = v.i64("vao.antonia.bo.kep").unwrap();
    let day = v.f64("ra.antonia.day_du").unwrap();
    let so_bo = day.len() / (3 * n);
    assert_eq!(day.len(), so_bo * 3 * n, "độ dài day_du");
    assert!(bv.len() >= so_bo * kk && kep.len() >= so_bo, "độ dài bộ");
    let (mut thuc, mut ra) = (Vec::new(), Vec::new());
    for (i, &kp) in kep.iter().enumerate().take(so_bo) {
        let mut may = MayHinh::moi(nv.clone());
        may.dat_kep(kp != 0);
        may.dat_tham_so(&tham_so_tu(&nv, hang(&bv, kk, i), &[], "")).unwrap();
        let d: &dyn MayHinhNguoi = &may;
        d.luoi_nghi(&mut ra);
        thuc.extend(ra.iter().flat_map(|p| p.to_array().map(f64::from)));
    }
    let can: Vec<f64> =
        day.as_chunks::<3>().0.iter().flat_map(|p| doi_truc::diem_d(glam::DVec3::from_array(*p)).to_array()).collect();
    let mut bc = BaoCao::moi("nguon/luoi_nghi qua MayHinhNguoi (may_trait.rs)");
    bc.them(so::so_so("ra.antonia.day_du (glTF)", &thuc, &can, Nguong::tuyet_doi(1e-6)));
    println!("{}", bc.bang());
    bc.kiem();

    let may = MayHinh::moi(nv.clone());
    let t = MayHinhNguoi::thanh(&may);
    assert_eq!(t.len(), 385);
    for (k, tt) in t.iter().enumerate() {
        assert_eq!((tt.nho_nhat, tt.lon_nhat), (nv.thanh.nho_nhat[k] as f32, nv.thanh.lon_nhat[k] as f32));
    }
    let can = vet_can(&may);
    let co: Vec<bool> = (0..kk).map(|k| MayHinhNguoi::thanh_doi_xuong(&may, k)).collect();
    println!("thanh_doi_xuong Antonia: {} / {kk} thanh làm khung bẩn (trùng vét cạn)", co.iter().filter(|&&b| b).count());
    assert_eq!(co, can);
}
