//! DA-5.2: cấu hình có tên của xương phụ (`CauHinhPhu::V1`, `CauHinhPhu::DE_XUAT_14`).
//! - `V1` = Python `bo_xuong` vòng 1 (K 0,15 · R 2 · V 3 · nới tắt): dựng TRÙNG TỪNG BIT chuỗi cũ `ba_loai()`.
//! - `DE_XUAT_14` (DA-2.9 #14): K 0,10 · R 2 · V 3 · nới 1 (= `CauHinhNoi::tu_he_so(1.0)`); mỗi khớp bản lề +8 xương vành.
//! Số 206 xương trên Antonia thật: `xuong-do-da/tests/chot_da.rs`.

use xuong_phu::cau_hinh::{them_theo, CauHinhPhu};
use xuong_phu::chuoi::{ba_loai, them_chuoi};
use xuong_phu::kieu::GhiPhu;
use xuong_phu::vung_tron::CauHinhNoi;

fn nhan_vat_gia() -> Vec<xuong_kieu::kieu::NhanVat> {
    vec![xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()]
}

#[test]
fn hang_so_dung_gia_tri() {
    let v1 = CauHinhPhu::V1;
    assert_eq!((v1.k_tran, v1.rong_ban_le, v1.rong_cau, v1.so_vong, v1.noi.tat()), (0.15, 2.0, 2.0, 3, true));
    assert_eq!(v1.noi, CauHinhNoi::default());
    let d = CauHinhPhu::DE_XUAT_14;
    assert_eq!((d.k_tran, d.rong_ban_le, d.rong_cau, d.so_vong), (0.10, 2.0, 2.0, 3));
    assert_eq!(d.noi, CauHinhNoi::tu_he_so(1.0));
    assert_ne!(v1, d);
}

/// V1 trùng từng bit chuỗi cũ (nền v4 dựa trên đó) trên 3 nhân vật giả.
#[test]
fn v1_trung_tung_bit_chuoi_cu() {
    for nv in nhan_vat_gia() {
        assert_eq!(them_theo(&nv, &CauHinhPhu::V1).unwrap(), them_chuoi(&nv, &ba_loai()).unwrap());
    }
}

/// #14: thêm đúng 8 xương vành cho mỗi khớp bản lề, ghi nới ở mọi khớp bản lề, không đổi lưới nghỉ.
#[test]
fn de_xuat_14_them_vanh_moi_ban_le() {
    for nv in nhan_vat_gia() {
        let a = them_theo(&nv, &CauHinhPhu::V1).unwrap();
        let b = them_theo(&nv, &CauHinhPhu::DE_XUAT_14).unwrap();
        let ban_le = GhiPhu::doc_tu(&a).unwrap().iter().filter(|g| g.loai == "ban_le").count();
        assert_eq!(b.khung.so_xuong(), a.khung.so_xuong() + 8 * ban_le, "{}", nv.ten);
        assert_eq!(b.dinh, nv.dinh);
        let gb = GhiPhu::doc_tu(&b).unwrap();
        assert!(gb.iter().filter(|g| g.loai == "ban_le").all(|g| g.bo_sung.contains_key("noi_vung")));
    }
}
