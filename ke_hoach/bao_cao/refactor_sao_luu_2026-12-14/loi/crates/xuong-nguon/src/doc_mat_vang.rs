//! Golden NGUON-7.1: `doc_mat::nap` so `vang/nguon/mat_{l3,nhom,khop,vat_lieu,moc}.npz` (sinh bởi
//! `xuong/vang_py/sinh_nguon_mat.py`). Thiếu golden hoặc tệp nguồn → BỎ QUA (trừ khi `XUONG_VANG_BAT_BUOC=1`).
//!
//! Nhân vật nạp bằng `doc_ncm::nap` (đường thật). Test phụ: `NcmNhanVat` tối thiểu tự dựng từ antonia_e.npz
//! (tam, nen, kieu_mac_dinh, xuong.khop_*/k_*; kho.n_dinh) cho cùng `DuLieuMat` — doc_mat chỉ dùng các trường đó.

use super::*;
use crate::doi_truc;
use crate::kieu::{BoXuongNguon, KhoMorph};
use std::path::PathBuf;
use xuong_kieu::kieu::{KhopDinh, Vec3};
use xuong_npz::npz::Npz;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::{nap as vnap, so};

fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

/// antonia_e.npz → NcmNhanVat tối thiểu (chỉ các trường doc_mat dùng).
fn nv_antonia(p: &std::path::Path) -> NcmNhanVat {
    let mut z = Npz::mo(p).unwrap();
    let mut doc = |k: &str| z.doc(k).unwrap_or_else(|e| panic!("{k}: {e}"));
    let tam = doc("tam").i64().unwrap().chunks(3).map(|c| [c[0] as u32, c[1] as u32, c[2] as u32]).collect();
    let nen_m = doc("nen");
    let (l, n) = (nen_m.hinh[0], nen_m.hinh[1]);
    let nen_f = nen_m.f32().unwrap();
    let nen = (0..l).map(|i| nen_f[i * n * 3..(i + 1) * n * 3].chunks(3).map(|c| [c[0], c[1], c[2]]).collect()).collect();
    let kieu_mac_dinh = doc("kieu_mac_dinh").mot_so().unwrap() as usize;
    let bx = BoXuongNguon {
        khop_ten: doc("xuong.khop_ten").chuoi().unwrap().to_vec(),
        k_con_tro: doc("xuong.k_con_tro").i64().unwrap().into_iter().map(|x| x as usize).collect(),
        k_chi_so: doc("xuong.k_chi_so").i64().unwrap().into_iter().map(|x| x as u32).collect(),
        k_trong_so: doc("xuong.k_trong_so").f64().unwrap(),
        k_lech: doc("xuong.k_lech").f64().unwrap().chunks(3).map(glam::DVec3::from_slice).collect(),
        ..Default::default()
    };
    NcmNhanVat {
        ten: "Antonia".into(),
        tam,
        nen,
        kieu_mac_dinh,
        kho: KhoMorph { n_dinh: n, ..Default::default() },
        xuong: Some(bx),
        ..Default::default()
    }
}

fn i(v: &[u32]) -> Vec<i64> {
    v.iter().map(|&x| x as i64).collect()
}

fn vi_tri(k: &[KhopDinh], luoi: &[Vec3]) -> Vec<Vec3> {
    k.iter().map(|k| k.vi_tri(luoi)).collect()
}

fn nap_vang(ca: &str) -> Option<Vang> {
    vnap::nap("nguon", ca).unwrap_or_else(|e| panic!("golden nguon/{ca}: {e}"))
}

#[test]
fn vang_doc_mat() {
    let goc = goc_du_an();
    let (tep_nv, nguon) = (crate::doc_ncm::tep_mac_dinh(&goc), NguonMat::mac_dinh(&goc));
    let co_nguon = tep_nv.is_file() && nguon.thu_muc_cm.is_dir() && nguon.tep_moc.is_file();
    if !co_nguon {
        assert!(!vnap::bat_buoc_tu_moi_truong(), "thiếu tệp nguồn mặt dưới {}", goc.display());
        eprintln!("BỎ QUA golden mặt: thiếu tệp nguồn dưới {}", goc.display());
        return;
    }
    let ds: Vec<Option<Vang>> = ["mat_l3", "mat_nhom", "mat_khop", "mat_vat_lieu", "mat_moc"].map(nap_vang).into();
    let [Some(l3), Some(nh), Some(kh), Some(vl), Some(mc)] = <[Option<Vang>; 5]>::try_from(ds).unwrap() else {
        return;
    };
    let nv = crate::doc_ncm::nap(&tep_nv).unwrap();
    let t0 = std::time::Instant::now();
    let d = nap(&nguon, &nv).unwrap();
    eprintln!("doc_mat::nap: {:.0} ms; cảnh báo: {:?}", t0.elapsed().as_secs_f64() * 1e3, d.canh_bao);
    let luoi: Vec<Vec3> = nv.nen[nv.kieu_mac_dinh].iter().map(|p| doi_truc::diem(Vec3::from_array(*p))).collect();
    let tl = Nguong::tuyet_doi(1e-6);
    let mut bc = BaoCao::moi("nguon/mat");
    // (a) L3
    let ten_h: Vec<&str> = d.l3.iter().map(|h| h.ten.as_str()).collect();
    let mut ct = vec![0i64];
    d.l3.iter().for_each(|h| ct.push(ct.last().unwrap() + h.chi_so.len() as i64));
    let cs: Vec<u32> = d.l3.iter().flat_map(|h| h.chi_so.clone()).collect();
    let dl: Vec<Vec3> = d.l3.iter().flat_map(|h| h.delta.clone()).collect();
    bc.them(so::so_chuoi("l3.ten", &ten_h, &l3.chuoi("ra.ten").unwrap()));
    bc.them(so::so_nguyen("l3.con_tro", &ct, &l3.i64("ra.con_tro").unwrap()));
    bc.them(so::so_nguyen("l3.chi_so", &i(&cs), &l3.i64("ra.chi_so").unwrap()));
    bc.them(so::so_vec3("l3.delta", &dl, &l3.vec3("ra.delta").unwrap(), Nguong::tuyet_doi(0.0)));
    // (b) 93 nhóm
    bc.them(so::so_chuoi("nhom.ten", &d.nhom.ten, &nh.chuoi("ra.ten").unwrap()));
    bc.them(so::so_nguyen("nhom.con_tro", &i(&d.nhom.con_tro), &nh.i64("ra.con_tro").unwrap()));
    bc.them(so::so_nguyen("nhom.chi_so", &i(&d.nhom.dinh), &nh.i64("ra.chi_so").unwrap()));
    bc.them(so::so_f32("nhom.trong_so", &d.nhom.trong_so, &nh.f32("ra.trong_so").unwrap(), Nguong::tuyet_doi(0.0)));
    // (c) khớp
    let mut kct = vec![0i64];
    d.khop.khop.iter().for_each(|k| kct.push(kct.last().unwrap() + k.chi_so.len() as i64));
    let kcs: Vec<u32> = d.khop.khop.iter().flat_map(|k| k.chi_so.clone()).collect();
    let kw: Vec<f32> = d.khop.khop.iter().flat_map(|k| k.trong_so.clone()).collect();
    let klech: Vec<Vec3> = d.khop.khop.iter().map(|k| k.lech).collect();
    bc.them(so::so_chuoi("khop.ten", &d.khop.ten, &kh.chuoi("ra.ten").unwrap()));
    bc.them(so::so_nguyen("khop.con_tro", &kct, &kh.i64("ra.con_tro").unwrap()));
    bc.them(so::so_nguyen("khop.chi_so", &i(&kcs), &kh.i64("ra.chi_so").unwrap()));
    bc.them(so::so_f32("khop.trong_so", &kw, &kh.f32("ra.trong_so").unwrap(), Nguong::tuyet_doi(0.0)));
    bc.them(so::so_vec3("khop.lech", &klech, &kh.vec3("ra.lech").unwrap(), tl));
    bc.them(so::so_vec3("khop.vi_tri", &vi_tri(&d.khop.khop, &luoi), &kh.vec3("ra.vi_tri").unwrap(), tl));
    // (d) vật liệu suy
    let nl = &d.nhom_luoi;
    bc.them(so::so_nguyen("vl.thu_tu", &i(&d.thu_tu_tam), &vl.i64("ra.thu_tu").unwrap()));
    let bd: Vec<i64> = nl.iter().map(|g| g.tam.start as i64).collect();
    let kt: Vec<i64> = nl.iter().map(|g| g.tam.end as i64).collect();
    let loai: Vec<i64> = nl.iter().map(|g| g.loai as i64).collect();
    let o: Vec<i64> = nl.iter().map(|g| g.vat_lieu as i64).collect();
    bc.them(so::so_nguyen("vl.nhom.bat_dau", &bd, &vl.i64("ra.nhom.bat_dau").unwrap()));
    bc.them(so::so_nguyen("vl.nhom.ket_thuc", &kt, &vl.i64("ra.nhom.ket_thuc").unwrap()));
    bc.them(so::so_nguyen("vl.nhom.loai", &loai, &vl.i64("ra.nhom.loai").unwrap()));
    bc.them(so::so_nguyen("vl.nhom.vat_lieu", &o, &vl.i64("ra.nhom.vat_lieu").unwrap()));
    bc.them(so::so_chuoi("vl.o_vat_lieu", &d.ten_vat_lieu, &vl.chuoi("ra.o_vat_lieu").unwrap()));
    assert!(d.vat_lieu_suy);
    // (e) mốc
    let k_moc: Vec<KhopDinh> = d.moc.iter().map(|m| m.khop.clone()).collect();
    let k_uoc: Vec<KhopDinh> = d.moc_uoc.iter().map(|m| m.khop.clone()).collect();
    let ten_moc: Vec<&str> = d.moc.iter().map(|m| m.ten.as_str()).collect();
    let ten_uoc: Vec<&str> = d.moc_uoc.iter().map(|m| m.ten.as_str()).collect();
    let cs_moc: Vec<i64> = k_moc.iter().map(|k| k.chi_so[0] as i64).collect();
    bc.them(so::so_chuoi("moc.ten", &ten_moc, &mc.chuoi("ra.ten").unwrap()));
    bc.them(so::so_nguyen("moc.chi_so", &cs_moc, &mc.i64("ra.chi_so").unwrap()));
    bc.them(so::so_vec3("moc.vi_tri", &vi_tri(&k_moc, &luoi), &mc.vec3("ra.vi_tri").unwrap(), tl));
    bc.them(so::so_chuoi("moc.uoc.ten", &ten_uoc, &mc.chuoi("ra.uoc.ten").unwrap()));
    bc.them(so::so_vec3("moc.uoc.vi_tri", &vi_tri(&k_uoc, &luoi), &mc.vec3("ra.uoc.vi_tri").unwrap(), tl));
    eprintln!("{}", bc.bang());
    bc.kiem();
}

#[test]
fn nv_tu_dung_trung_doc_ncm() {
    let goc = goc_du_an();
    let (tep_nv, nguon) = (crate::doc_ncm::tep_mac_dinh(&goc), NguonMat::mac_dinh(&goc));
    if !(tep_nv.is_file() && nguon.thu_muc_cm.is_dir() && nguon.tep_moc.is_file()) {
        assert!(!vnap::bat_buoc_tu_moi_truong(), "thiếu tệp nguồn mặt dưới {}", goc.display());
        eprintln!("BỎ QUA nv_tu_dung_trung_doc_ncm: thiếu tệp nguồn");
        return;
    }
    let a = nap(&nguon, &crate::doc_ncm::nap(&tep_nv).unwrap()).unwrap();
    assert_eq!(a, nap(&nguon, &nv_antonia(&tep_nv)).unwrap());
}

#[test]
fn goc_ten_va_loc() {
    assert_eq!(goc_ten("DEF-lid.T.L.001"), "lid");
    assert_eq!(goc_ten("MCH-lip-handle.B.L"), "lip-handle");
    assert_eq!(goc_ten("jaw.L"), "jaw");
    assert!(la_nhom_mat("ORG-teeth.T") && la_nhom_mat("MCH-eye.L"));
    assert!(!la_nhom_mat("DEF-spine.006") && !la_nhom_mat("jaw") && !la_nhom_mat("corrective_smooth_inv"));
}
