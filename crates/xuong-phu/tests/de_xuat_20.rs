//! DA-5.2 đợt 14 "bẹp đùi ngồi xổm": ứng viên `CauHinhPhu20` (dải / vòng / trần K riêng của khớp cầu GỐC).
//! Tắt = `them_theo_18` từng bit (nhân vật giả + Antonia; `default()` = `them_mac_dinh`); gốc nhận theo cấu trúc; số xương;
//! trọng số chuẩn hoá; dải riêng chỉ đổi `rong` của khớp cầu gốc (kẹp theo dài `duoi`).

mod chung_b;

use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18, MAC_DINH};
use xuong_phu::cau_hinh_20::{la_goc, tach_goc, them_theo_20, CauHinhPhu20, DE_XUAT_20};
use xuong_phu::kieu::GhiPhu;
use xuong_phu::luat::luat_khop_mac_dinh;

fn antonia() -> NhanVat {
    chung_b::nhan_vat(&chung_b::nap("phu_antonia_f32"), false)
}

fn nhan_vat_gia() -> Vec<NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

#[test]
fn mac_dinh_tat_trung_tung_bit() {
    assert!(CauHinhPhu20::default().la_tat());
    assert!(!DE_XUAT_20.la_tat());
    assert_eq!(CauHinhPhu20::default().co_so, MAC_DINH);
    for nv in nhan_vat_gia() {
        for c18 in [CauHinhPhu18::default(), MAC_DINH] {
            assert_eq!(them_theo_20(&nv, &CauHinhPhu20::tat(c18)).unwrap(), them_theo_18(&nv, &c18).unwrap());
        }
    }
    let nv = antonia();
    assert_eq!(them_theo_20(&nv, &CauHinhPhu20::default()).unwrap(), xuong_phu::cau_hinh::them_mac_dinh(&nv).unwrap());
}

/// Gốc = `tren` của luật khớp cầu là gốc khung: háng giả có (hông là gốc), vai giả không; Antonia: hai háng (UpperLeg).
#[test]
fn goc_theo_cau_truc() {
    let so_goc = |nv: &NhanVat| tach_goc(&nv.khung, &luat_khop_mac_dinh(&nv.khung)).0.len();
    assert_eq!(so_goc(&xuong_phu::gia_khop::hang_gia()), 1);
    assert_eq!(so_goc(&xuong_phu::gia_khop::vai_gia()), 0);
    let nv = antonia();
    let k = &nv.khung;
    let (goc, khac) = tach_goc(k, &luat_khop_mac_dinh(k));
    assert_eq!((goc.len(), khac.len()), (2, 2));
    for l in &goc {
        assert!(la_goc(k, k.vi_tri(&l.tren).unwrap()));
        let d = k.vi_tri(l.duoi.as_deref().unwrap()).unwrap();
        assert!(k.vrm_cua(d).is_some_and(|t| t.ten().ends_with("UpperLeg")), "{:?}", l.duoi);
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

/// `DE_XUAT_20` (và biến thể đủ cờ): trọng số chuẩn hoá; dải gốc = min(x, kẹp·dài duoi / r)·r, khớp cầu khác giữ
/// `rong_cau`·r; số xương = mặc định + (vòng gốc − vòng)·4 mỗi háng.
#[test]
fn trong_so_va_dai() {
    let du = CauHinhPhu20 { rong_goc: Some(3.0), vong_goc: Some(5), k_tran_goc: Some(0.2), ..DE_XUAT_20 };
    let mut ds = nhan_vat_gia();
    ds.push(antonia());
    for nv in &ds {
        let goc = them_theo_18(nv, &MAC_DINH).unwrap();
        // số khớp cầu gốc THẬT có xương phụ (luật không có vùng trộn thì bị bỏ, vd háng giả)
        let la_ghi_goc = |n: &NhanVat, g: &GhiPhu| g.loai == "khop_cau" && la_goc(&n.khung, n.khung.vi_tri(&g.tren).unwrap());
        let so_goc = GhiPhu::doc_tu(&goc).unwrap().iter().filter(|g| la_ghi_goc(&goc, g)).count();
        assert!(so_goc <= tach_goc(&nv.khung, &luat_khop_mac_dinh(&nv.khung)).0.len());
        if nv.dinh.len() > 10_000 {
            assert_eq!(so_goc, 2, "Antonia: hai háng");
        }
        for ch in [DE_XUAT_20, du] {
            let a = them_theo_20(nv, &ch).unwrap();
            kiem_chuan_hoa(&a);
            let them = (ch.vong_goc.unwrap_or(MAC_DINH.co_so.so_vong) as isize - MAC_DINH.co_so.so_vong as isize) * 4;
            assert_eq!(a.khung.so_xuong() as isize, goc.khung.so_xuong() as isize + them * so_goc as isize);
            let k = &a.khung;
            let mut ti_goc = Vec::new(); // rong/r của các khớp gốc: như nhau, ≤ rong_goc và ≤ kẹp·dài/r
            for g in GhiPhu::doc_tu(&a).unwrap().iter().filter(|g| g.loai == "khop_cau") {
                let ti = g.rong as f64 / g.ban_kinh as f64;
                if la_goc(k, k.vi_tri(&g.tren).unwrap()) {
                    let d = k.xuong[k.vi_tri(g.duoi.as_deref().unwrap()).unwrap()].dai as f64;
                    let rong = ch.rong_goc.unwrap_or(MAC_DINH.co_so.rong_cau);
                    assert!(ti <= rong + 1e-4 && ti <= ch.tran_dai_goc * d / g.ban_kinh as f64 + 1e-4, "{} {ti}", g.tren);
                    if let Some(h) = ch.hinh_goc {
                        assert_eq!(g.hinh, Some(h));
                    }
                    ti_goc.push(ti);
                } else {
                    assert!((ti - MAC_DINH.co_so.rong_cau).abs() <= 1e-4, "{} rong/r {ti}", g.tren);
                }
            }
            assert_eq!(ti_goc.len(), so_goc);
            assert!(ti_goc.iter().all(|t| (t - ti_goc[0]).abs() <= 1e-4), "{ti_goc:?}");
        }
    }
}
