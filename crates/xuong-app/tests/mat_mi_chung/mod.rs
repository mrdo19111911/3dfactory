//! Trợ giúp chung cho test mắt, lông mi: nạp Antonia thật (có hình ARKit), đặt thanh, gạt nút.
#![allow(dead_code)]
use std::sync::Arc;
use xuong_app::ghep::mat_mi::PhanMat;
use xuong_app::kieu_ghep::NguonGhep;
use xuong_kieu::kieu::{phap_tuyen, NhanVat, TuyChonDung, Vec3};

/// Năm dáng mặt người lớn khác nhau rõ ở vùng mắt (tên thanh, giá trị).
pub const DANG: [(&str, &[(&str, f32)]); 5] = [
    ("gốc", &[]),
    ("mặt rộng, mắt to", &[("Face wide", 1.0), ("Eyes big", 1.0)]),
    ("mặt dài, mắt sâu", &[("Face long", 1.0), ("Eyes depth", 1.0)]),
    ("mắt xếch, dời ngoài", &[("Eyes slanted to outer", 1.0), ("Eyes move outside", 1.0)]),
    ("mặt già, mí trùm", &[("Face old", 1.0), ("Eyes hooded", 1.0)]),
];

pub fn nguon() -> (NguonGhep, Arc<PhanMat>) {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let p = n.phan_mat.clone().expect("phải chia được bộ phận");
    (n, p)
}

/// Dựng nhân vật với các thanh `ds` (thanh khác về 0).
pub fn dung(n: &mut NguonGhep, ds: &[(&str, f32)]) -> NhanVat {
    let ten: Vec<String> = n.may_nguoi.thanh().iter().map(|t| t.ten.clone()).collect();
    for (k, t) in ten.iter().enumerate() {
        n.may_nguoi.dat_thanh(k, ds.iter().find(|d| d.0 == t).map_or(0.0, |d| d.1));
    }
    for d in ds {
        assert!(ten.iter().any(|t| t == d.0), "nguồn không có thanh {:?}", d.0);
    }
    n.may_nguoi.dung_nhan_vat(&TuyChonDung::default()).expect("dựng")
}

/// Đỉnh sau khi gạt các nút `(tên, mức)` + pháp tuyến cả thân.
pub fn gat(nv: &NhanVat, nut: &[(&str, f32)]) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut dinh = nv.dinh.clone();
    for (t, w) in nut {
        let h = &nv.hinh[nv.vi_tri_hinh(t).unwrap_or_else(|| panic!("thiếu hình {t}"))];
        h.chi_so.iter().zip(&h.delta).for_each(|(&i, d)| dinh[i as usize] += *d * *w);
    }
    let mut phap = Vec::new();
    phap_tuyen(&dinh, &nv.tam, &mut phap);
    (dinh, phap)
}

/// Tâm + bán kính cầu khớp bình phương tối thiểu.
pub fn khop_cau(p: &[Vec3]) -> (Vec3, f32) {
    let g = p.iter().sum::<Vec3>() / p.len() as f32;
    let (mut tam, mut r) = (g, 0.0);
    for _ in 0..2000 {
        r = p.iter().map(|q| q.distance(tam)).sum::<f32>() / p.len() as f32;
        tam = g + p.iter().map(|q| (tam - *q).normalize_or(Vec3::Z) * r).sum::<Vec3>() / p.len() as f32;
    }
    (tam, r)
}
