//! Test NGUON-2.2: khứ hồi `ncm_gia()` qua npz trong bộ nhớ (ghi như `kho_tep.luu_nhan_vat`), lỗi dinh_dang /
//! phien_ban / thiếu khoá, đếm Antonia (antonia_d 385/385/36 030/71 980/54/250, antonia_e 709) + thời gian nạp.

use super::*;
use crate::gia::ncm_gia;
use std::time::Instant;
use xuong_npz::gia::npz_bytes;
use xuong_npz::kieu::{DuLieu, MangNd};

pub(super) fn nd(hinh: &[usize], d: DuLieu) -> MangNd {
    MangNd::moi(hinh.to_vec(), d).unwrap()
}
fn ds(v: &[String]) -> MangNd {
    nd(&[v.len()], DuLieu::Chuoi(v.to_vec()))
}
fn i64s<T: Copy + TryInto<i64>>(v: &[T]) -> MangNd {
    nd(&[v.len()], DuLieu::I64(v.iter().map(|&x| x.try_into().ok().unwrap()).collect()))
}
fn i32s<T: Copy + TryInto<i32>>(v: &[T]) -> MangNd {
    nd(&[v.len()], DuLieu::I32(v.iter().map(|&x| x.try_into().ok().unwrap()).collect()))
}
fn f64s(v: &[f64]) -> MangNd {
    nd(&[v.len()], DuLieu::F64(v.to_vec()))
}

/// Các khoá như `kho_tep.luu_nhan_vat` (dinh_dang, phien_ban, co_xuong + mọi trường).
pub(super) fn khoa_cua(nv: &NcmNhanVat) -> Vec<(String, MangNd)> {
    let (k, t, m, x) = (&nv.kho, &nv.thanh, &nv.meta, nv.xuong.as_ref().unwrap());
    let l = nv.kieu_ten.len();
    let v: Vec<(&str, MangNd)> = vec![
        ("dinh_dang", nd(&[], DuLieu::Chuoi(vec![DINH_DANG.into()]))),
        ("phien_ban", nd(&[], DuLieu::I64(vec![1]))),
        ("co_xuong", nd(&[], DuLieu::Bool(vec![true]))),
        ("ten", nd(&[], DuLieu::Chuoi(vec![nv.ten.clone()]))),
        ("tam", nd(&[nv.tam.len(), 3], DuLieu::I32(nv.tam.iter().flatten().map(|&c| c as i32).collect()))),
        ("kieu_ten", ds(&nv.kieu_ten)),
        ("nen", nd(&[l, k.n_dinh, 3], DuLieu::F32(nv.nen.iter().flatten().flatten().copied().collect()))),
        ("kieu_mac_dinh", nd(&[], DuLieu::I64(vec![nv.kieu_mac_dinh as i64]))),
        ("bat", nd(&[l, k.so_morph()], DuLieu::Bool(nv.bat.iter().flatten().copied().collect()))),
        ("canh_bao", ds(&nv.canh_bao)),
        ("kho.ten", ds(&k.ten)),
        ("kho.n_dinh", nd(&[], DuLieu::I64(vec![k.n_dinh as i64]))),
        ("kho.con_tro", i64s(&k.con_tro)),
        ("kho.chi_so", i32s(&k.chi_so)),
        ("kho.delta", nd(&[k.delta.len(), 3], DuLieu::F32(k.delta.iter().flatten().copied().collect()))),
        ("thanh.ten", ds(&t.ten)),
        ("thanh.nho_nhat", f64s(&t.nho_nhat)),
        ("thanh.lon_nhat", f64s(&t.lon_nhat)),
        ("thanh.mac_dinh", f64s(&t.mac_dinh)),
        ("thanh.nguon", ds(&t.nguon)),
        ("thanh.loai", nd(&[t.loai.len()], DuLieu::I8(t.loai.clone()))),
        ("thanh.tr_con_tro", i64s(&t.tr_con_tro)),
        ("thanh.tr_thanh", i32s(&t.tr_thanh)),
        ("thanh.tr_dau", f64s(&t.tr_dau)),
        ("meta.ten", ds(&m.ten)),
        ("meta.con_tro", i64s(&m.con_tro)),
        ("meta.thanh", i32s(&m.thanh)),
        ("meta.c0", f64s(&m.c0)),
        ("meta.c1", f64s(&m.c1)),
        ("xuong.ten", ds(&x.ten)),
        ("xuong.cha", i32s(&x.cha)),
        ("xuong.khop_dau", i32s(&x.khop_dau)),
        ("xuong.khop_duoi", i32s(&x.khop_duoi)),
        ("xuong.khop_ten", ds(&x.khop_ten)),
        ("xuong.k_con_tro", i64s(&x.k_con_tro)),
        ("xuong.k_chi_so", i32s(&x.k_chi_so)),
        ("xuong.k_trong_so", f64s(&x.k_trong_so)),
        ("xuong.k_lech", nd(&[x.k_lech.len(), 3], DuLieu::F64(x.k_lech.iter().flat_map(|p| p.to_array()).collect()))),
        ("xuong.d_con_tro", i64s(&x.d_con_tro)),
        ("xuong.d_xuong", i32s(&x.d_xuong)),
        ("xuong.d_trong_so", f64s(&x.d_trong_so)),
    ];
    v.into_iter().map(|(k, m)| (k.to_string(), m)).collect()
}

pub(super) fn mo(khoa: &[(String, MangNd)]) -> Npz {
    let v: Vec<(&str, MangNd)> = khoa.iter().map(|(k, m)| (k.as_str(), m.clone())).collect();
    Npz::tu_bytes(npz_bytes(&v, false)).unwrap()
}

#[test]
fn khu_hoi_gia_va_loi() {
    let goc = khoa_cua(&ncm_gia());
    assert_eq!(goc.len(), 41, "kho_tep ghi 41 khoá");
    assert_eq!(tu_npz(&mut mo(&goc), "gia").unwrap(), ncm_gia());
    let doi = |k: &str, m: Option<MangNd>| -> Vec<(String, MangNd)> {
        let mut v: Vec<_> = goc.iter().filter(|(x, _)| x != k).cloned().collect();
        v.extend(m.map(|m| (k.to_string(), m)));
        v
    };
    let sai_dd = doi("dinh_dang", Some(nd(&[], DuLieu::Chuoi(vec!["khac".into()]))));
    assert!(matches!(tu_npz(&mut mo(&sai_dd), "t"), Err(LoiNguon::DinhDang { co, .. }) if co == "khac"));
    assert!(matches!(tu_npz(&mut mo(&doi("dinh_dang", None)), "t"), Err(LoiNguon::DinhDang { .. })));
    let pb2 = doi("phien_ban", Some(nd(&[], DuLieu::I64(vec![2]))));
    assert!(matches!(tu_npz(&mut mo(&pb2), "t"), Err(LoiNguon::PhienBan { co: Some(2), can: 1, .. })));
    assert!(matches!(tu_npz(&mut mo(&doi("phien_ban", None)), "t"), Err(LoiNguon::PhienBan { co: None, .. })));
    let r = tu_npz(&mut mo(&doi("kho.delta", None)), "t");
    assert!(matches!(&r, Err(LoiNguon::ThieuKhoa { khoa, .. }) if khoa == "kho.delta"), "{r:?}");
    // co_xuong = False → không đọc xuong.* (kể cả khi thiếu).
    let mut khong = doi("co_xuong", Some(nd(&[], DuLieu::Bool(vec![false]))));
    khong.retain(|(k, _)| !k.starts_with("xuong."));
    assert_eq!(tu_npz(&mut mo(&khong), "t").unwrap().xuong, None);
}

/// Gốc dự án (`SP4_GOC` hoặc 3 tầng trên crate).
fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

fn nap_hoac_bo_qua(tuong_doi: &str) -> Option<(NcmNhanVat, f64)> {
    let p = goc_du_an().join(tuong_doi);
    if !p.is_file() {
        assert!(!xuong_vang::nap::bat_buoc_tu_moi_truong(), "thiếu nguồn bắt buộc {}", p.display());
        println!("BỎ QUA: thiếu {}", p.display());
        return None;
    }
    let t = Instant::now();
    let nv = nap(&p).unwrap();
    Some((nv, t.elapsed().as_secs_f64() * 1e3))
}

#[test]
fn dem_antonia() {
    if let Some((nv, ms)) = nap_hoac_bo_qua("newcharmorph/du_lieu/antonia_d.npz") {
        let x = nv.xuong.as_ref().unwrap();
        let so = (nv.thanh.so_thanh(), nv.kho.so_morph(), nv.n_dinh(), nv.tam.len(), x.so_xuong(), x.so_khop());
        assert_eq!(so, (385, 385, 36030, 71980, 54, 250));
        assert_eq!((nv.kieu_ten.len(), nv.nen[0].len(), nv.meta.ten.len(), x.n_dinh()), (1, 36030, 0, 36030));
        println!("antonia_d: {so:?}, nạp {ms:.1} ms");
    }
    if let Some((nv, ms)) = nap_hoac_bo_qua(TEP_MAC_DINH) {
        assert_eq!((nv.thanh.so_thanh(), nv.kho.so_morph(), nv.n_dinh()), (709, 709, 36030));
        assert_eq!(nv.kho.delta.len(), 2_235_879);
        println!("antonia_e: 709 thanh, nạp {ms:.1} ms");
    }
}

/// `cargo test --release -p xuong-nguon -- --ignored do_` — tiêu chí ≤ 300 ms.
#[test]
#[ignore]
fn do_nap_antonia_e() {
    let mut tot = f64::MAX;
    for _ in 0..5 {
        if let Some((_, ms)) = nap_hoac_bo_qua(TEP_MAC_DINH) {
            tot = tot.min(ms);
        }
    }
    println!("do_nap_antonia_e: tốt nhất {tot:.1} ms (5 lần)");
    if cfg!(debug_assertions) {
        println!("(bản debug: chỉ in, không so ngưỡng 300 ms)");
    } else if tot < f64::MAX {
        assert!(tot <= 300.0, "nạp antonia_e {tot:.1} ms > 300 ms");
    }
}
