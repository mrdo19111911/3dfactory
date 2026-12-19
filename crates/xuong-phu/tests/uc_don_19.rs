//! DA-5.2 đợt 13 "da quanh xương đòn": ứng viên `CauHinhPhu19` (dải riêng khớp cầu ở xương ĐAI + xương phụ khớp gốc đai).
//! Tắt = `them_theo_18` từng bit (nhân vật giả + Antonia); đai nhận theo cấu trúc; số xương thêm; trọng số chuẩn hoá;
//! dải riêng chỉ đổi `rong` của khớp cầu ở đai.

mod chung_b;

use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18};
use xuong_phu::cau_hinh_19::{la_dai, luat_goc_dai, tach_dai, them_theo_19, CauHinhPhu19, DE_XUAT_19};
use xuong_phu::kieu::GhiPhu;
use xuong_phu::luat::luat_khop_mac_dinh;
use xuong_phu::trong_so::SO_MUI;

fn antonia() -> NhanVat {
    chung_b::nhan_vat(&chung_b::nap("phu_antonia_f32"), false)
}

fn nhan_vat_gia() -> Vec<NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

const RONG: CauHinhPhu19 = CauHinhPhu19 { rong_dai: Some(3.0), goc_dai: false, ..DE_XUAT_19 };
const GOC: CauHinhPhu19 = CauHinhPhu19 { rong_dai: None, goc_dai: true, ..DE_XUAT_19 };

#[test]
fn mac_dinh_tat_trung_tung_bit() {
    assert!(CauHinhPhu19::default().la_tat());
    assert!(!DE_XUAT_19.la_tat());
    for nv in nhan_vat_gia() {
        for c18 in [CauHinhPhu18::default(), DE_XUAT_19.co_so] {
            assert_eq!(them_theo_19(&nv, &CauHinhPhu19::tat(c18)).unwrap(), them_theo_18(&nv, &c18).unwrap());
        }
    }
    let nv = antonia();
    assert_eq!(them_theo_19(&nv, &CauHinhPhu19::default()).unwrap(), them_theo_18(&nv, &CauHinhPhu18::default()).unwrap());
}

/// Đai = `tren` của luật khớp cầu có cha + đúng một con Chính: vai giả có (ngực → vai → cánh tay), háng giả không (hông là
/// gốc); Antonia: hai đòn, không háng; khớp gốc đai = (cha của đòn, đòn).
#[test]
fn dai_theo_cau_truc() {
    let so_dai = |nv: &NhanVat| tach_dai(&nv.khung, &luat_khop_mac_dinh(&nv.khung)).0.len();
    assert_eq!(so_dai(&xuong_phu::gia_khop::vai_gia()), 1);
    assert_eq!(so_dai(&xuong_phu::gia_khop::hang_gia()), 0);
    let nv = antonia();
    let k = &nv.khung;
    let (dai, khac) = tach_dai(k, &luat_khop_mac_dinh(k));
    assert_eq!((dai.len(), khac.len()), (2, 2));
    for l in &dai {
        let g = k.vi_tri(&l.tren).unwrap();
        assert!(la_dai(k, g));
        assert!(k.vrm_cua(g).is_some_and(|t| t.ten().ends_with("Shoulder")), "{}", l.tren);
    }
    for l in &khac {
        assert!(!la_dai(k, k.vi_tri(&l.tren).unwrap()), "{}", l.tren);
    }
    let goc = luat_goc_dai(k);
    assert_eq!(goc.len(), 2);
    for (g, l) in goc.iter().zip(&dai) {
        let i = k.vi_tri(&l.tren).unwrap();
        assert_eq!((g.loai.as_str(), g.duoi.as_deref(), g.tren.as_str()),
                   ("khop_cau", Some(l.tren.as_str()), k.xuong[k.xuong[i].cha.unwrap()].ten.as_str()));
    }
}

fn kiem_chuan_hoa(nv: &NhanVat) {
    let da = nv.da.as_ref().unwrap();
    for v in 0..da.so_dinh() {
        let (x, w) = da.hang(v);
        assert!(x.iter().all(|&b| (b as usize) < nv.khung.so_xuong()));
        assert!(w.iter().all(|&a| a.is_finite() && a >= 0.0));
        let s: f64 = w.iter().map(|&a| a as f64).sum();
        assert!((s - 1.0).abs() < 1e-5, "đỉnh {v}: Σw = {s}");
    }
}

/// Số xương thêm: dải riêng = 0; gốc đai = so_vong × SO_MUI mỗi đai. Mọi đầu ra chuẩn hoá trọng số; dải riêng chỉ đổi
/// `rong` của khớp cầu ở đai (= x·r), khớp cầu khác giữ `rong_cau`·r.
#[test]
fn so_xuong_va_trong_so() {
    let mut ds = nhan_vat_gia();
    ds.push(antonia());
    for nv in &ds {
        let goc = them_theo_18(nv, &DE_XUAT_19.co_so).unwrap();
        let so_dai = luat_goc_dai(&goc.khung).len();
        let (a, b) = (them_theo_19(nv, &RONG).unwrap(), them_theo_19(nv, &GOC).unwrap());
        assert_eq!(a.khung.so_xuong(), goc.khung.so_xuong());
        assert_eq!(b.khung.so_xuong(), goc.khung.so_xuong() + so_dai * DE_XUAT_19.co_so.co_so.so_vong * SO_MUI);
        assert_eq!(GhiPhu::doc_tu(&b).unwrap().len(), GhiPhu::doc_tu(&goc).unwrap().len() + so_dai);
        [&goc, &a, &b].into_iter().for_each(kiem_chuan_hoa);
        let k = &a.khung;
        for g in GhiPhu::doc_tu(&a).unwrap().iter().filter(|g| g.loai == "khop_cau") {
            let x = if la_dai(k, k.vi_tri(&g.tren).unwrap()) { 3.0 } else { DE_XUAT_19.co_so.co_so.rong_cau as f32 };
            assert!((g.rong - x * g.ban_kinh).abs() <= 1e-5 * g.ban_kinh.max(1.0), "{} rong {} r {}", g.tren, g.rong, g.ban_kinh);
        }
    }
}
