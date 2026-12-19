//! G3: dải trên phát đúng lệnh khi bấm, không tự phát lệnh, chữ trạng thái/lỗi; thẻ Quần áo bấm bộ/cởi hết.
mod chung;
use chung::*;
use xuong_bang::bo_cuc::BangBoCuc;
use xuong_bang::kieu::*;
use xuong_bang::quan_ao::{BangQuanAo, KHOA_BO};
use xuong_bang::thanh_tren::BangThanhTren;

fn mon(id: &str, dang_mac: bool) -> MonDoXem {
    MonDoXem { id: id.into(), ten: id.into(), lop: "ao".into(), dang_mac }
}

fn bam_tren(xem: &XemBoCuc, chu: &str) -> Vec<Lenh> {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangThanhTren::default();
    p.khung(&mut b, xem, vec![]);
    p.khung(&mut b, xem, vec![]);
    let c = b.vi_tri.lay(chu).unwrap_or_else(|| panic!("thiếu nút {chu}")).center();
    p.bam(&mut b, xem, c)
}

#[test]
fn bon_nut_phat_dung_lenh() {
    let x = XemBoCuc::default();
    assert_eq!(bam_tren(&x, "Mở…"), [Lenh::Xem(LenhXem::MoTep)]);
    assert_eq!(bam_tren(&x, "Lưu"), [Lenh::Xem(LenhXem::Luu)]);
    assert_eq!(bam_tren(&x, "Xuất GLB…"), [Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]);
    assert_eq!(bam_tren(&x, "Xuất VRM…"), [Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]);
}

#[test]
fn khong_bam_khong_lenh_va_mot_dong() {
    let mut x = XemBoCuc::default();
    x.de_dung = XemDeDung { trang_thai: "Đang mặc áo… 12 s".into(), dang_tinh: true, loi_moi: Some("Không tìm thấy bộ quần áo này\nchi tiết".into()), ..Default::default() };
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangBoCuc::default();
    for _ in 0..3 {
        assert!(p.khung(&mut b, &x, vec![]).lenh.is_empty());
    }
    let o = b.thanh_tren.vi_tri.lay("Lưu").unwrap();
    assert!(o.bottom() < 53.0, "dải trên phải một dòng, nút Lưu thấp nhất {}", o.bottom());
    assert!(b.vung_3d.area() >= 0.5 * 1280.0 * 800.0 * 0.5, "vùng 3D còn lớn");
}

#[test]
fn quan_ao_bam_bo_va_coi_het() {
    let mut x = XemBoCuc::default();
    x.chon_do.mon = vec![mon("a", true), mon("b", false), mon("c", false)];
    let mut p = Phien::moi(360.0, 800.0);
    let mut b = TrongDai(BangQuanAo::default());
    p.khung(&mut b, &x, vec![]);
    p.khung(&mut b, &x, vec![]);
    macro_rules! bam {
        ($k:expr) => {{
            let c = b.0.vi_tri.lay($k).unwrap().center();
            p.bam(&mut b, &x, c)
        }};
    }
    let l = bam!(KHOA_BO[1]);
    assert_eq!(l, [Lenh::BatDauKeo, Lenh::MacDo { id: "a".into(), mac: false }, Lenh::MacDo { id: "b".into(), mac: true }, Lenh::KetThucKeo]);
    assert_eq!(bam!(KHOA_BO[0]), [Lenh::MacDo { id: "a".into(), mac: false }]);
    let l = bam!("Cởi hết");
    assert_eq!(l, [Lenh::BatDauKeo, Lenh::MacDo { id: "a".into(), mac: false }, Lenh::KetThucKeo]);
    x.chon_do.mon[0].dang_mac = false;
    p.khung(&mut b, &x, vec![]);
    assert!(bam!("Cởi hết").is_empty(), "không mặc gì: Cởi hết tắt");
}
