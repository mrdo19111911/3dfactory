//! DA-5.2 đợt 13 "vai 150°": ứng viên `CauHinhPhu17` (= #16 + hình dời khớp cầu). Tắt = `them_theo_16` từng bit;
//! bật chỉ đổi `hinh` + `bang_k` của ghi khớp cầu (xương, trọng số, ghi bản lề/xoắn y nguyên); bảng K trong trần.

use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::CauHinhPhu;
use xuong_phu::cau_hinh_16::{them_theo_16, CauHinhPhu16, DE_XUAT_16};
use xuong_phu::cau_hinh_17::{them_theo_17, CauHinhPhu17, DE_XUAT_17};
use xuong_phu::kieu::GhiPhu;

fn nhan_vat_gia() -> Vec<NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

#[test]
fn mac_dinh_tat_trung_tung_bit() {
    assert!(CauHinhPhu17::default().la_tat());
    assert!(!DE_XUAT_17.la_tat());
    assert_eq!((DE_XUAT_17.co_so, DE_XUAT_17.rong_cau), (DE_XUAT_16, Some(3.0)));
    for nv in nhan_vat_gia() {
        assert_eq!(them_theo_17(&nv, &CauHinhPhu17::default()).unwrap(), them_theo_16(&nv, &CauHinhPhu16::default()).unwrap());
        assert_eq!(them_theo_17(&nv, &CauHinhPhu17::tat(DE_XUAT_16)).unwrap(), them_theo_16(&nv, &DE_XUAT_16).unwrap());
    }
}

const HINH: CauHinhPhu17 = CauHinhPhu17 { co_so: DE_XUAT_16, hinh_cau: Some([0.0, 0.5, 1.0]), rong_cau: None };

/// Cờ hình: chỉ đổi `hinh` + `bang_k` của ghi khớp cầu.
#[test]
fn hinh_chi_doi_ghi_khop_cau() {
    for nv in nhan_vat_gia() {
        let a = them_theo_16(&nv, &DE_XUAT_16).unwrap();
        let b = them_theo_17(&nv, &HINH).unwrap();
        assert_eq!((&a.khung, &a.da, &a.dinh), (&b.khung, &b.da, &b.dinh));
        let (ga, gb) = (GhiPhu::doc_tu(&a).unwrap(), GhiPhu::doc_tu(&b).unwrap());
        assert_eq!(ga.len(), gb.len());
        for (x, y) in ga.iter().zip(&gb) {
            assert_eq!((&x.loai, &x.ten, &x.he_so, x.ban_kinh, x.rong), (&y.loai, &y.ten, &y.he_so, y.ban_kinh, y.rong));
            if x.loai != "khop_cau" {
                assert_eq!((x.hinh, &x.bang_k), (y.hinh, &y.bang_k));
                continue;
            }
            assert_eq!(y.hinh, HINH.hinh_cau);
            let k = y.bang_k.as_ref().expect("bảng K khớp cầu");
            assert!(k.k.iter().all(|v| v.is_finite() && v.abs() <= CauHinhPhu::DE_XUAT_14.k_tran + 1e-9));
        }
    }
}

/// Cờ dải: = `them_theo_16` với `rong_cau` thay (cùng xương phụ, ghi khớp cầu có `rong` = x·r).
#[test]
fn rong_cau_bang_them_theo_16() {
    for nv in nhan_vat_gia() {
        let mut c = DE_XUAT_16;
        c.co_so.rong_cau = 3.0;
        assert_eq!(them_theo_17(&nv, &DE_XUAT_17).unwrap(), them_theo_16(&nv, &c).unwrap());
        for g in GhiPhu::doc_tu(&them_theo_17(&nv, &DE_XUAT_17).unwrap()).unwrap().iter().filter(|g| g.loai == "khop_cau") {
            assert!((g.rong - 3.0 * g.ban_kinh).abs() <= 1e-5 * g.ban_kinh.max(1.0));
        }
    }
}
