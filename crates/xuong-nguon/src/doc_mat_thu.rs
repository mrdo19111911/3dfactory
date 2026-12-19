//! Thử các đường lỗi của `doc_mat` bằng dữ liệu nhỏ dựng trong bộ nhớ (npz qua `xuong_npz::gia::npz_bytes`).

use super::goi::{doc_goi_npz, tach_vat_lieu, ten_nul, GoiCm};
use super::{moc, vl};
use crate::kieu::{BoXuongNguon, KhoMorph, LoiNguon, NcmNhanVat};
use glam::DVec3;
use xuong_npz::gia::npz_bytes;
use xuong_npz::kieu::{DuLieu, MangNd};
use xuong_npz::npz::Npz;

fn m(hinh: &[usize], d: DuLieu) -> MangNd {
    MangNd::moi(hinh.to_vec(), d).unwrap()
}

fn i32s(v: &[i32]) -> MangNd {
    m(&[v.len()], DuLieu::I32(v.to_vec()))
}

fn chuoi(v: &[&str]) -> MangNd {
    m(&[v.len()], DuLieu::Chuoi(v.iter().map(|s| s.to_string()).collect()))
}

fn npz(mang: Vec<(&str, MangNd)>) -> Npz {
    Npz::tu_bytes(npz_bytes(&mang, false)).unwrap()
}

/// Gói 2 mục ("a": 1 ô, "b": 2 ô), names u1, `w` giá trị weights.
fn goi(names: MangNd, idx: &[i32], w: &[f32]) -> Npz {
    npz(vec![("names", names), ("cnt", i32s(&[1, 2])), ("idx", i32s(idx)), ("weights", m(&[w.len()], DuLieu::F32(w.to_vec())))])
}

#[test]
fn goi_kiem_do_dai_va_names() {
    let ab = || i32s(&[97, 0, 98, 0]);
    let g = doc_goi_npz(&mut goi(ab(), &[0, 1, 2], &[0.1, 0.2, 0.3]), "t", "weights", 1, 3).unwrap();
    assert_eq!((g.ten, g.con_tro), (vec!["a".to_string(), "b".into()], vec![0, 1, 3]));
    for w in [&[][..], &[0.0; 6][..]] {
        let e = doc_goi_npz(&mut goi(ab(), &[0, 1, 2], w), "t", "weights", 1, 3);
        assert!(matches!(e, Err(LoiNguon::SaiCo { .. })), "weights dài {}", w.len());
    }
    assert!(matches!(doc_goi_npz(&mut goi(ab(), &[0, 1, 2], &[0.0; 3]), "t", "weights", 3, 3), Err(LoiNguon::SaiCo { .. })));
    assert!(matches!(doc_goi_npz(&mut goi(ab(), &[0, 1, 5], &[0.0; 3]), "t", "weights", 1, 3), Err(LoiNguon::Kieu(_))));
    assert!(matches!(ten_nul(&i32s(&[97, 300]), "t"), Err(LoiNguon::KhongHoTro(_))));
    assert!(matches!(ten_nul(&m(&[1], DuLieu::F32(vec![97.0])), "t"), Err(LoiNguon::KhongHoTro(_))));
    let s = m(&[], DuLieu::Chuoi(vec!["x\0y".into()]));
    assert_eq!(ten_nul(&s, "t").unwrap(), ["x", "y"]);
}

#[test]
fn yaml_vat_lieu() {
    let s = "title: A\nmaterials:\n  - a\n\n  # chú thích\n  - \"b\"  # ghi\n- c\nunderwear:\n  - u\n";
    assert_eq!(tach_vat_lieu(s, "t").unwrap(), ["a", "b", "c"]);
    assert!(matches!(tach_vat_lieu("title: A\n", "t"), Err(LoiNguon::ThieuKhoa { .. })));
    assert!(matches!(tach_vat_lieu("materials:\nkhac: 1\n", "t"), Err(LoiNguon::ThieuKhoa { .. })));
    assert!(matches!(tach_vat_lieu("materials:\n  con: 1\n", "t"), Err(LoiNguon::KhongHoTro(_))));
}

fn mau(meta: &str) -> Npz {
    npz(vec![
        ("moc_ten", chuoi(&["m"])),
        ("moc_chi_so", i32s(&[0])),
        ("meta.dinh_goc", i32s(&[2, 1])),
        ("meta", m(&[], DuLieu::Chuoi(vec![meta.into()]))),
    ])
}

#[test]
fn moc_uoc_bat_buoc() {
    let (a, b) = moc::doc_moc_npz(&mut mau(r#"{"moc_uoc_luong": {"u": 1}}"#), "t", 3).unwrap();
    assert_eq!((a[0].khop.chi_so[0], b[0].khop.chi_so[0], b[0].ten.as_str()), (2, 1, "u"));
    assert!(matches!(moc::doc_moc_npz(&mut mau("{}"), "t", 3), Err(LoiNguon::ThieuKhoa { .. })));
    assert!(matches!(moc::doc_moc_npz(&mut mau(r#"{"moc_uoc_luong": {"u": "x"}}"#), "t", 3), Err(LoiNguon::KhongHoTro(_))));
    assert!(matches!(moc::doc_moc_npz(&mut mau(r#"{"moc_uoc_luong": {}}"#), "t", 2), Err(LoiNguon::Kieu(_))));
}

fn nv_nho(bx: Option<BoXuongNguon>, so_nen: usize) -> NcmNhanVat {
    NcmNhanVat {
        tam: vec![[0, 1, 2]],
        nen: vec![vec![[0.0; 3]; so_nen]],
        kho: KhoMorph { n_dinh: 3, ..Default::default() },
        xuong: bx,
        ..Default::default()
    }
}

#[test]
fn khop_kiem_bang() {
    let bx = BoXuongNguon {
        khop_ten: vec!["joint_jaw_head".into(), "joint_thigh.L_head".into()],
        k_con_tro: vec![0, 1, 2],
        k_chi_so: vec![0, 1],
        k_trong_so: vec![1.0, 1.0],
        k_lech: vec![DVec3::ZERO, DVec3::new(0.0, -1.0, 0.0)],
        ..Default::default()
    };
    let k = moc::khop_mat(&nv_nho(Some(bx.clone()), 3)).unwrap();
    assert_eq!(k.ten, ["joint_jaw_head"]);
    assert!(matches!(moc::khop_mat(&nv_nho(None, 3)), Err(LoiNguon::KhongCoXuong(_))));
    for hong in [
        BoXuongNguon { k_con_tro: vec![0, 1], ..bx.clone() },
        BoXuongNguon { k_chi_so: vec![0], ..bx.clone() },
        BoXuongNguon { k_trong_so: vec![1.0], ..bx.clone() },
        BoXuongNguon { k_lech: vec![], ..bx.clone() },
        BoXuongNguon { k_con_tro: vec![0, 2, 1], ..bx.clone() },
    ] {
        assert!(matches!(moc::khop_mat(&nv_nho(Some(hong), 3)), Err(LoiNguon::SaiCo { .. })));
    }
}

#[test]
fn vat_lieu_kiem_nen() {
    let w = GoiCm { ten: vec![], con_tro: vec![0], chi_so: vec![], gia_tri: vec![] };
    let (thu_tu, nhom) = vl::suy(&nv_nho(None, 3), &w).unwrap();
    assert_eq!((thu_tu, nhom.len(), nhom[0].tam.clone()), (vec![0], 8, 0..1));
    assert!(matches!(vl::suy(&nv_nho(None, 2), &w), Err(LoiNguon::SaiCo { .. })));
    let mut nv = nv_nho(None, 3);
    nv.tam = vec![[0, 1, 3]];
    assert!(matches!(vl::suy(&nv, &w), Err(LoiNguon::Kieu(_))));
}
