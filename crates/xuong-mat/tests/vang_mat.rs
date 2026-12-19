//! MAT-1.2: công thức lái ngay + áp, so đáp án Python `xuong/vang/mat/vang_mat.npz` (MAT-0.3):
//! 37 núm × {0,5; 1} × 5 dáng = 370 lưới, lệch max < 1e-6 m ở cả đường f64 (`ap_f64`) và đường f32 (`ap`).
//! `vao.ct.*` chỉ dùng để ĐỐI CHIẾU bảng công thức Rust (không lái từ nó).

mod chung;

use std::sync::OnceLock;

use xuong_kieu::kieu::{DVec3, Vec3};
use xuong_mat::ap::{ap, ap_f64, tam_khoi};
use xuong_mat::cong_thuc::{cong_thuc, cong_thuc_goc, CongThuc};
use xuong_mat::kieu::NutArkit;
use xuong_vang::kieu::{BaoCao, Nguong};
use xuong_vang::so;

const NGUONG_M: f64 = 1e-6;

fn dap_an() -> Option<&'static chung::DapAn> {
    static DA: OnceLock<Option<chung::DapAn>> = OnceLock::new();
    DA.get_or_init(chung::nap).as_ref()
}

fn nut(t: &str) -> NutArkit {
    NutArkit::tu_ten(t).unwrap_or_else(|| panic!("tên lạ {t}"))
}

/// Bảng công thức Rust trùng `vao.ct.*` (loại, xương, hình, nhóm, tâm, độ, tịnh tiến) và đủ 37 núm.
#[test]
fn cong_thuc_trung_bang_python() {
    let Some(da) = dap_an() else { return };
    let v = &da.vang;
    let ten52: Vec<&str> = NutArkit::tat_ca().map(|n| n.ten()).collect();
    assert_eq!(da.ten_arkit, ten52);
    let co: Vec<&str> = NutArkit::tat_ca().filter(|n| cong_thuc(*n, 1.0, &da.l3, &da.khop).is_some()).map(|n| n.ten()).collect();
    assert_eq!(co, da.ten_lai, "núm lái ngay được trên dữ liệu thật");
    let (loai, xuong) = (v.chuoi("vao.ct.loai").unwrap(), v.chuoi("vao.ct.xuong").unwrap());
    let (do_, tt) = (v.f64("vao.ct.do").unwrap(), v.f64("vao.ct.tinh_tien").unwrap());
    let ds = |b: &str, i: usize| -> Vec<(String, f64)> {
        let ct = v.i64(&format!("vao.ct.{b}_con_tro")).unwrap();
        let (ten, w) = (v.chuoi(&format!("vao.ct.{b}_ten")).unwrap_or_default(), v.f64(&format!("vao.ct.{b}_he_so")).unwrap());
        (ct[i] as usize..ct[i + 1] as usize).map(|j| (ten[j].clone(), w[j])).collect()
    };
    for (i, t) in da.ten_lai.iter().enumerate() {
        match cong_thuc_goc(nut(t)).unwrap() {
            CongThuc::Hinh(h) => assert_eq!((loai[i].as_str(), h), ("hinh", ds("hinh", i)), "{t}"),
            CongThuc::Xuong(k) => {
                assert_eq!((loai[i].as_str(), k.xuong.as_str()), ("xuong", xuong[i].as_str()), "{t}");
                assert_eq!((k.nhom, k.tam), (ds("nhom", i), ds("tam", i)), "{t}");
                let do_gltf = chung::doi_truc([0, 1, 2].map(|c| do_[i * 3 + c].to_radians()));
                assert!((k.truc_goc - do_gltf).length() < 1e-15, "{t}: trục-góc");
                assert_eq!(k.doi, chung::doi_truc([0, 1, 2].map(|c| tt[i * 3 + c])), "{t}: tịnh tiến");
            }
        }
    }
}

/// Lệnh trung gian (tâm quay từng dáng, trục-góc, tịnh tiến) trùng `ra.tam` / `ra.truc_goc` / `ra.tinh_tien`.
#[test]
fn lenh_trung_gian_trung_python() {
    let Some(da) = dap_an() else { return };
    let sn = da.ten_lai.len();
    assert_eq!(da.gia_tri, vec![0.5, 1.0]);
    let mut lech: f64 = 0.0;
    for (n, t) in da.ten_lai.iter().enumerate() {
        for (g, &gt) in da.gia_tri.iter().enumerate() {
            let l = cong_thuc(nut(t), gt as f32, &da.l3, &da.khop).unwrap();
            let (tg, tt) = l.khoi.first().map_or((DVec3::ZERO, DVec3::ZERO), |k| (k.truc_goc, k.doi));
            lech = lech.max((tg - da.truc_goc[g * sn + n]).length()).max((tt - da.tinh_tien[g * sn + n]).length());
            for (d, nen) in da.nen.iter().enumerate() {
                let tam = l.khoi.first().map_or(DVec3::ZERO, |k| tam_khoi(k, &da.khop, nen).unwrap());
                lech = lech.max((tam - da.tam[d * sn + n]).length());
            }
        }
    }
    println!("lệch max lệnh trung gian (tâm m, trục-góc rad, tịnh tiến m): {lech:.3e}");
    assert!(lech < 1e-12, "{lech:e}");
}

/// 370 lưới: lệch Euclid max từng dáng, hai đường f64 / f32; in bảng; cả hai < 1e-6 m.
#[test]
fn ba_tram_bay_muoi_luoi() {
    let Some(da) = dap_an() else { return };
    let (sn, sg) = (da.ten_lai.len(), da.gia_tri.len());
    let mut bc = BaoCao::moi("mat/vang_mat (MAT-1.2)");
    let (mut out64, mut out32) = (Vec::new(), Vec::new());
    let mut so_luoi = 0;
    println!("{:<14} {:>6} {:>14} {:>14}", "dáng", "lưới", "lệch max f64", "lệch max f32");
    for (d, nen) in da.nen.iter().enumerate() {
        let nen32: Vec<Vec3> = nen.iter().map(|p| p.as_vec3()).collect();
        let (mut l64, mut l32) = (Vec::new(), Vec::new());
        for (n, t) in da.ten_lai.iter().enumerate() {
            for (g, &gt) in da.gia_tri.iter().enumerate() {
                let vang = &da.luoi[(d * sn + n) * sg + g];
                let l = cong_thuc(nut(t), gt as f32, &da.l3, &da.khop).unwrap();
                ap_f64(nen, &l, &da.l3, &da.nhom, &da.khop, &mut out64).unwrap();
                ap(&nen32, &l, &da.l3, &da.nhom, &da.khop, &mut out32).unwrap();
                l64.push(out64.iter().zip(vang).map(|(a, b)| (*a - *b).length()).fold(0.0, f64::max));
                l32.push(out32.iter().zip(vang).map(|(a, b)| (a.as_dvec3() - *b).length()).fold(0.0, f64::max));
                so_luoi += 1;
            }
        }
        let (m64, m32) = (l64.iter().cloned().fold(0.0, f64::max), l32.iter().cloned().fold(0.0, f64::max));
        println!("{:<14} {:>6} {:>14.3e} {:>14.3e}", da.dang[d], l64.len(), m64, m32);
        let khong = vec![0.0; l64.len()];
        bc.them(so::so_so(&format!("{} f64 (m, max/lưới)", da.dang[d]), &l64, &khong, Nguong::tuyet_doi(NGUONG_M)));
        bc.them(so::so_so(&format!("{} f32 (m, max/lưới)", da.dang[d]), &l32, &khong, Nguong::tuyet_doi(NGUONG_M)));
    }
    println!("tổng số lưới đã so: {so_luoi}");
    assert_eq!(so_luoi, 370);
    bc.kiem();
}
