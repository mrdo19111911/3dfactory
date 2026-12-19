//! DA-5.2 đợt 13: ứng viên `CauHinhPhu18` (trần K bản lề theo góc gập). Tắt = `them_theo` từng bit; chỉ bảng K bản lề
//! đổi; hàng φ có phần cao 0 trùng bảng #14; ghép với #16 (`k_doan_chi`) không đụng nhau.

use xuong_phu::ban_le_tinh::{PHI_BANG_DO, SO_PSI};
use xuong_phu::cau_hinh::{them_theo, CauHinhPhu};
use xuong_phu::cau_hinh_16::{them_theo_16, DE_XUAT_16};
use xuong_phu::cau_hinh_18::{phan_cao, them_theo_18, CauHinhPhu18, DE_XUAT_18};
use xuong_phu::kieu::GhiPhu;

fn nhan_vat_gia() -> Vec<xuong_kieu::kieu::NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

#[test]
fn mac_dinh_tat_trung_tung_bit() {
    assert!(CauHinhPhu18::default().la_tat());
    assert!(!DE_XUAT_18.la_tat());
    for nv in nhan_vat_gia() {
        assert_eq!(them_theo_18(&nv, &CauHinhPhu18::default()).unwrap(), them_theo(&nv, &CauHinhPhu::default()).unwrap());
    }
}

#[test]
fn phan_cao_theo_goc() {
    assert_eq!(phan_cao(0.0, 3.0, 1.0), 1.0);
    assert_eq!(phan_cao(120.0, 3.0, 1.0), 1.0); // tan 60° = 1,73 < 3 − 1
    assert_eq!(phan_cao(150.0, 3.0, 1.0), 0.0); // tan 75° = 3,73 > 3
    assert_eq!(phan_cao(180.0, 3.0, f64::INFINITY), 0.0);
    let p = phan_cao(140.0, 3.0, 1.0); // tan 70° = 2,75 → 0,25
    assert!((p - 0.2525).abs() < 1e-3, "{p}");
}

/// Bật: xương, da, ghi khớp cầu y nguyên; bản lề chỉ đổi bảng K, hàng phần cao 0 trùng bảng #14, mọi |K| ≤ trần cao.
#[test]
fn chi_doi_bang_ban_le() {
    for nv in nhan_vat_gia() {
        let a = them_theo(&nv, &CauHinhPhu::default()).unwrap();
        let b = them_theo_18(&nv, &DE_XUAT_18).unwrap();
        assert_eq!((&a.khung, &a.da, &a.dinh), (&b.khung, &b.da, &b.dinh));
        let (ga, gb) = (GhiPhu::doc_tu(&a).unwrap(), GhiPhu::doc_tu(&b).unwrap());
        assert_eq!(ga.len(), gb.len());
        for (x, y) in ga.iter().zip(&gb) {
            if x.loai != "ban_le" {
                assert_eq!(x, y);
                continue;
            }
            assert_eq!((&x.ten, &x.he_so, x.ban_kinh, x.rong), (&y.ten, &y.he_so, y.ban_kinh, y.rong));
            let (p, q) = (x.bang_k.as_ref().unwrap(), y.bang_k.as_ref().unwrap());
            let h_r = x.rong as f64 / x.ban_kinh as f64;
            for (i, d) in PHI_BANG_DO.iter().enumerate() {
                for j in 0..SO_PSI {
                    let (c, n) = (p.o(i, j), q.o(i, j));
                    assert!(n.abs() <= DE_XUAT_18.k_tran_cao + 1e-9);
                    if phan_cao(*d as f64, h_r, 1.0) == 0.0 || c.abs() < CauHinhPhu::DE_XUAT_14.k_tran - 1e-6 {
                        assert_eq!(c, n, "hàng φ {d} ô {j}");
                    }
                }
            }
        }
    }
}

/// Ghép #16: chỉ cờ `k_doan_chi` = `them_theo_16(#16)` từng bit; bật cả hai = khớp cầu như #16, bản lề như #18.
#[test]
fn ghep_voi_16() {
    for nv in nhan_vat_gia() {
        let chi16 = CauHinhPhu18 { k_doan_chi: true, ..CauHinhPhu18::default() };
        let c16 = them_theo_16(&nv, &DE_XUAT_16).unwrap();
        assert_eq!(them_theo_18(&nv, &chi16).unwrap(), c16);
        let ca_hai = them_theo_18(&nv, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).unwrap();
        let c18 = them_theo_18(&nv, &DE_XUAT_18).unwrap();
        let (g2, g16, g18) = (GhiPhu::doc_tu(&ca_hai).unwrap(), GhiPhu::doc_tu(&c16).unwrap(), GhiPhu::doc_tu(&c18).unwrap());
        for ((x, a), b) in g2.iter().zip(&g16).zip(&g18) {
            assert_eq!(x, if x.loai == "ban_le" { b } else { a });
        }
    }
}
