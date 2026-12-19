//! XUAT-2.12: kho bộ xuất — tra theo tên/đuôi, trùng tên → Err, kho rỗng → None, gọi `xuat` qua `&dyn BoXuat`.

use xuong_xuat::dang_ky::KhoBoXuat;
use xuong_xuat::gia::{BoXuatGia, DuLieuGia, BYTE_GIA};
use xuong_xuat::kieu::*;

/// Bộ xuất thử: tên/đuôi tuỳ chọn, trả byte là tên của nó.
struct BoThu(&'static str, &'static str);

impl BoXuat for BoThu {
    fn ten(&self) -> &'static str {
        self.0
    }
    fn duoi(&self) -> &'static str {
        self.1
    }
    fn xuat(&self, _goi: &GoiXuat, _tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat> {
        Ok(KetQuaXuat { byte: self.0.as_bytes().to_vec(), ..Default::default() })
    }
}

fn kho_mau() -> KhoBoXuat {
    let mut kho = KhoBoXuat::moi();
    kho.dang_ky(Box::new(BoThu("glb", "glb"))).unwrap();
    kho.dang_ky(Box::new(BoThu("vrm", "vrm"))).unwrap();
    kho.dang_ky(Box::new(BoThu("web", "glb"))).unwrap();
    kho.dang_ky(Box::new(BoXuatGia)).unwrap();
    kho
}

#[test]
fn kho_rong_tra_none() {
    let kho = KhoBoXuat::moi();
    assert!(kho.theo_ten("glb").is_none());
    assert!(kho.theo_duoi("glb").is_none());
    assert!(kho.ten_tat_ca().is_empty());
    assert!(KhoBoXuat::default().theo_ten("gia").is_none());
}

#[test]
fn tim_theo_ten() {
    let kho = kho_mau();
    assert_eq!(kho.theo_ten("vrm").map(|b| b.ten()), Some("vrm"));
    assert_eq!(kho.theo_ten("WEB").map(|b| b.ten()), Some("web"));
    assert_eq!(kho.theo_ten(" gia ").map(|b| b.ten()), Some("gia"));
    assert!(kho.theo_ten("fbx").is_none());
    assert!(kho.theo_ten("").is_none());
}

#[test]
fn tim_theo_duoi_khong_phan_biet_hoa_thuong_va_dau_cham() {
    let kho = kho_mau();
    for d in ["glb", ".glb", ".GLB", "Glb"] {
        // glb và web cùng đuôi → bộ đăng ký trước ("glb").
        assert_eq!(kho.theo_duoi(d).map(|b| b.ten()), Some("glb"), "đuôi {d:?}");
    }
    assert_eq!(kho.theo_duoi(".VRM").map(|b| b.ten()), Some("vrm"));
    assert_eq!(kho.theo_duoi("gia").map(|b| b.ten()), Some("gia"));
    assert!(kho.theo_duoi("fbx").is_none());
    assert!(kho.theo_duoi(".").is_none());
    assert!(kho.theo_duoi("").is_none());
}

#[test]
fn cung_duoi_tra_bo_dang_ky_truoc() {
    let mut kho = KhoBoXuat::moi();
    kho.dang_ky(Box::new(BoThu("web", "glb"))).unwrap();
    kho.dang_ky(Box::new(BoThu("glb", "glb"))).unwrap();
    assert_eq!(kho.theo_duoi("glb").map(|b| b.ten()), Some("web"));
}

#[test]
fn trung_ten_bao_loi_va_kho_khong_doi() {
    let mut kho = kho_mau();
    let truoc = kho.ten_tat_ca();
    let r = kho.dang_ky(Box::new(BoThu("glb", "khac")));
    assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))), "{r:?}");
    let r = kho.dang_ky(Box::new(BoThu("VRM", "khac")));
    assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))), "trùng tên khác hoa thường: {r:?}");
    assert_eq!(kho.ten_tat_ca(), truoc);
    // Bộ cũ vẫn giữ nguyên (không bị ghi đè).
    assert_eq!(kho.theo_ten("glb").map(|b| b.duoi()), Some("glb"));
    assert!(kho.theo_duoi("khac").is_none());
}

#[test]
fn ten_tat_ca_theo_thu_tu_dang_ky() {
    assert_eq!(kho_mau().ten_tat_ca(), vec!["glb", "vrm", "web", "gia"]);
}

#[test]
fn goi_xuat_qua_dyn() {
    let kho = kho_mau();
    let dl = DuLieuGia::moi();
    let tc = TuyChonXuat::default();
    let bo: &dyn BoXuat = kho.theo_duoi(".GIA").expect("có bộ gia");
    let kq = bo.xuat(&dl.goi(), &tc).expect("xuất giả được");
    assert_eq!(kq.byte, BYTE_GIA);
    assert_eq!(kq.thong_ke.so_dinh as usize, dl.nhan_vat.dinh.len());
    let kq = kho.theo_ten("web").unwrap().xuat(&dl.goi(), &tc).unwrap();
    assert_eq!(kq.byte, b"web");
}
