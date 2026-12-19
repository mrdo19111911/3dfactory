//! DA-5.2 đợt 11: ứng viên `CauHinhPhu15` (trần K riêng bản lề / khớp cầu). Tắt = `them_theo` từng bit; đường mã mới
//! với trần bằng cơ sở + hình mặc định cũng trùng từng bit; trần nâng chỉ đổi bảng K của bản lề, không đổi xương.

use xuong_phu::ban_le_tinh::HINH_DAY;
use xuong_phu::cau_hinh::{them_theo, CauHinhPhu};
use xuong_phu::cau_hinh_15::{them_theo_15, CauHinhPhu15, DE_XUAT_15};
use xuong_phu::kieu::GhiPhu;

fn nhan_vat_gia() -> Vec<xuong_kieu::kieu::NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

#[test]
fn mac_dinh_tat_trung_tung_bit() {
    assert!(CauHinhPhu15::default().la_tat());
    for nv in nhan_vat_gia() {
        assert_eq!(them_theo_15(&nv, &CauHinhPhu15::default()).unwrap(), them_theo(&nv, &CauHinhPhu::default()).unwrap());
    }
}

/// Đi qua đường mã mới (không tắt) nhưng cùng giá trị cũ → vẫn trùng từng bit.
#[test]
fn duong_moi_cung_gia_tri_trung_bit() {
    let c = CauHinhPhu15 { hinh_ban_le: Some(HINH_DAY), ..CauHinhPhu15::default() };
    assert!(!c.la_tat());
    for nv in nhan_vat_gia() {
        assert_eq!(them_theo_15(&nv, &c).unwrap(), them_theo(&nv, &CauHinhPhu::default()).unwrap());
    }
}

/// Nâng trần bản lề: cùng số xương/tên, bảng K bản lề đổi (nếu chạm trần), bảng K khớp cầu y nguyên.
#[test]
fn nang_tran_chi_doi_bang_ban_le() {
    for nv in nhan_vat_gia() {
        let a = them_theo(&nv, &CauHinhPhu::default()).unwrap();
        let b = them_theo_15(&nv, &DE_XUAT_15).unwrap();
        assert_eq!(a.khung.so_xuong(), b.khung.so_xuong());
        let (ga, gb) = (GhiPhu::doc_tu(&a).unwrap(), GhiPhu::doc_tu(&b).unwrap());
        for (x, y) in ga.iter().zip(&gb) {
            assert_eq!((&x.loai, &x.ten), (&y.loai, &y.ten));
            if x.loai == "khop_cau" {
                assert_eq!(x.bang_k, y.bang_k);
            } else if let (Some(p), Some(q)) = (&x.bang_k, &y.bang_k) {
                assert!(q.k.iter().zip(&p.k).all(|(n, c)| n.abs() >= c.abs() - 1e-9 || n.signum() == c.signum()));
            }
        }
    }
}
