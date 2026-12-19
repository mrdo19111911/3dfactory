//! Dựng chung cho các bài dữ liệu thật: danh mục, nhân vật (Antonia; `OM_THAN` = "thanh=giá,thanh=giá" đổi dáng),
//! trường da, đầu mẫu đã đặt bằng ĐÚNG ma trận app dùng (`ma_tran_dau_mau`) + trường khoảng cách của nó.
use std::path::PathBuf;
use xuong_app::ghep::toc_tep::{self, BangTocTep};
use xuong_app::ghep::toc_that::hop_dau;
use xuong_kieu::kieu::{NhanVat, TuyChonDung, Vec3};
use xuong_toc::can_dau_mau::ma_tran_dau_mau;
use xuong_toc::kieu::{LuoiToc, Mat4};
use xuong_toc::nguon_toc::{ap_ma_tran, the_tu_nhom};
use xuong_va_cham::kc_hop::KcHop;

use super::nan::{truong_lech, ThamSoNan, TruongLech};

pub struct Chung {
    pub goc: PathBuf,
    pub b: BangTocTep,
    pub nv: NhanVat,
    pub hop: (Vec3, Vec3),
    pub kc: KcHop,
    pub m: Mat4,
    pub dm_m: LuoiToc,
    pub kc_m: KcHop,
    pub y_dinh: f32,
    /// ms dựng trường đầu mẫu (app làm MỘT lần cho mỗi thân).
    pub ms_kc_m: f64,
}

pub fn bien(t: &str) -> Option<String> {
    std::env::var(t).ok()
}

/// `OM_GAN`, `OM_XA`, `OM_KEP`, `OM_KHOP_GAN`, `OM_KHOP_XA`, `OM_SIGMA` (mm) ghi đè mặc định.
pub fn tham_so() -> ThamSoNan {
    let d = ThamSoNan::default();
    let g = |n: &str, v: f32| bien(n).map_or(v, |s| s.parse::<f32>().unwrap() * 1e-3);
    ThamSoNan { gan: g("OM_GAN", d.gan), xa: g("OM_XA", d.xa), kep: g("OM_KEP", d.kep), khop_gan: g("OM_KHOP_GAN", d.khop_gan), khop_xa: g("OM_KHOP_XA", d.khop_xa), sigma: g("OM_SIGMA", d.sigma) }
}

/// Trường lệch (một lần cho mỗi thân + ma trận) + ms dựng.
pub fn lech(c: &Chung, ts: &ThamSoNan) -> (TruongLech, f64) {
    let t0 = std::time::Instant::now();
    let d = &c.dm_m.dinh;
    let hop = (d.iter().fold(Vec3::INFINITY, |a, p| a.min(*p)), d.iter().fold(Vec3::NEG_INFINITY, |a, p| a.max(*p)));
    let tl = truong_lech(&c.kc_m, hop, &c.nv.dinh, ts);
    (tl, t0.elapsed().as_secs_f64() * 1e3)
}

pub fn chuan_bi() -> Chung {
    let goc = xuong_app::ghep::goc_du_an();
    let (b, loi) = toc_tep::doc_tep(&toc_tep::duong(&goc).expect("danh mục"));
    assert!(loi.is_none(), "{loi:?}");
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let mut ts = xuong_nguon::kieu::ThamSo::default();
    if bien("OM_LIET_KE").is_some() {
        let ds: Vec<_> = ncm.thanh.ten.iter().enumerate().filter(|(_, t)| t.to_lowercase().contains("head")).map(|(i, t)| format!("{t} [{}..{}]", ncm.thanh.nho_nhat[i], ncm.thanh.lon_nhat[i])).collect();
        println!("thanh có 'head': {ds:?}");
    }
    for kv in bien("OM_THAN").unwrap_or_default().split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').expect("thanh=giá");
        assert!(ncm.thanh.ten.iter().any(|t| t == k), "không có thanh {k}");
        ts.gia_tri.insert(k.into(), v.parse().unwrap());
    }
    let nv = xuong_nguon::dung::tu_newcharmorph(&ncm, &ts, &TuyChonDung::default()).expect("dựng").nv;
    let hop = hop_dau(&nv).unwrap();
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let y_dinh = nv.dinh.iter().filter(|p| p.y > hop.0.y && p.x.abs() < 0.12).fold(f32::MIN, |a, p| a.max(p.y));
    let p = b.toc.iter().find_map(|t| t.dau_mau.clone()).expect("danh mục có đầu mẫu");
    let dm = the_tu_nhom(&xuong_glb::kieu::doc_tep(&goc.join(p)).unwrap().nhan_vat, |_| true).luoi;
    let m = ma_tran_dau_mau(&dm, hop, &kc).0;
    let dm_m = ap_ma_tran(&dm, m);
    let t0 = std::time::Instant::now();
    let kc_m = KcHop::moi(&dm_m.dinh, &dm_m.tam, 1e-6);
    let ms_kc_m = t0.elapsed().as_secs_f64() * 1e3;
    println!("hộp đầu {:?}–{:?}, đỉnh đầu y {y_dinh:.4}; đầu mẫu {} đỉnh {} tam giác, {} thành phần, trường {ms_kc_m:.1} ms; co {:.4}", hop.0, hop.1, dm_m.dinh.len(), dm_m.tam.len(), kc_m.so_thanh_phan(), m.to_scale_rotation_translation().0.x);
    Chung { goc, b, nv, hop, kc, m, dm_m, kc_m, y_dinh, ms_kc_m }
}
