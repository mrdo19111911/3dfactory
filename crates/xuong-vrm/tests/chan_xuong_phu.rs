//! Chặn xuất VRM khi thiếu/hỏng ghi luật xương phụ: người thật `nguoi_phu` (golden thô, không ghi) → Err đúng biến thể;
//! có ghi → Ok; người 54 xương không ghi → Ok, không cảnh báo xương phụ; ghi hỏng → Err (không quay về dời cứng).

mod chung_t;

use chung_t::{chuyen_dong, nguoi, nguoi_tho, vang};
use xuong_kieu::kieu::NhanVat;
use xuong_vrm::bo_vrm::BoXuatVrm;
use xuong_vrm::kieu::{BoXuat, GoiXuat, KetQuaXuat, LoiXuat, ThemVrm, TuyChonXuat};

fn xuat(nv: &NhanVat, v: &xuong_vang::kieu::Vang) -> Result<KetQuaXuat, LoiXuat> {
    let (cd, them) = (chuyen_dong(v), ThemVrm::default());
    let goi = GoiXuat { ten: "c", nhan_vat: nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
    BoXuatVrm.xuat(&goi, &TuyChonXuat::default())
}

#[test]
fn nguoi_phu_tho_khong_ghi_bi_chan() {
    let v = vang("nguoi_phu");
    match xuat(&nguoi_tho(&v, "nguoi_phu"), &v) {
        Err(e @ LoiXuat::ThieuGhiXuongPhu { .. }) => {
            let LoiXuat::ThieuGhiXuongPhu { so, mau } = &e else { unreachable!() };
            assert!(*so > 100 && !mau.is_empty(), "{so} {mau:?}");
            let t = e.to_string();
            assert!(t.contains("xuong_phu") && t.contains(&so.to_string()) && t.contains(&mau[0]), "{t}");
            println!("DO chan_thieu_ghi={t}");
        }
        r => panic!("mong ThieuGhiXuongPhu, được {:?}", r.map(|k| k.byte.len())),
    }
}

#[test]
fn nguoi_phu_co_ghi_xuat_duoc() {
    let v = vang("nguoi_phu");
    let kq = xuat(&nguoi(&v, "nguoi_phu"), &v).expect("có ghi thì xuất được");
    assert!(!kq.byte.is_empty());
}

#[test]
fn nguoi_54_khong_ghi_khong_canh_bao() {
    let v = vang("nguoi_k8");
    let kq = xuat(&nguoi_tho(&v, "nguoi_k8"), &v).expect("54 xương không cần ghi");
    assert!(!kq.canh_bao.iter().any(|c| c.contains("xương phụ")), "{:?}", kq.canh_bao);
}

#[test]
fn nguoi_phu_ghi_hong_bi_chan() {
    let v = vang("nguoi_phu");
    let mut nv = nguoi(&v, "nguoi_phu");
    nv.ghi_chu.insert("xuong_phu".into(), "không phải json {".into());
    assert!(matches!(xuat(&nv, &v), Err(LoiXuat::GhiXuongPhuHong(_))), "ghi không đọc được");
    nv.ghi_chu.insert("xuong_phu".into(), "[]".into());
    assert!(matches!(xuat(&nv, &v), Err(LoiXuat::GhiXuongPhuHong(_))), "ghi rỗng, bỏ sót xương phụ");
}
