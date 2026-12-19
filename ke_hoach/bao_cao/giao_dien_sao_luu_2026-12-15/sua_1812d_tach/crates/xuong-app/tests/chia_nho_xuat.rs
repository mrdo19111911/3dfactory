//! Chia nhỏ vào tệp xuất (đợt 1812d, X3). Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_XUAT.md`.
//! Ca TẮT: tệp GLB / VRM trùng từng byte với trước khi nối Chia nhỏ (hai hằng băm FNV-1a 64 ghi bằng mã cũ; KHÔNG sửa).
use std::path::PathBuf;
use std::time::Duration;
use xuong_app::ghep::xuat::{xuat_byte_voi, xuat_byte_voi_chia, CachXuat};
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;

/// Băm tệp GLB ca TẮT, đo bằng mã trước khi sửa.
const BAM_GLB_TAT: u64 = 0x754ebde284d5577;
/// Băm tệp VRM ca TẮT, đo bằng mã trước khi sửa.
const BAM_VRM_TAT: u64 = 0x69c08b642517f3d8;

fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
}

fn app(ten: &str) -> (UngDungXuong, PathBuf) {
    let tm = std::env::temp_dir().join(format!("chia_nho_xuat_{}_{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tm);
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả"), None);
    u.thu_muc_xuat = Some(tm.clone());
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
    (u, tm)
}

fn xuat(u: &mut UngDungXuong, dang: DangXuat) -> Vec<u8> {
    let p = u.xuat_dang(dang).unwrap_or_else(|e| panic!("{e:?}"));
    std::fs::read(p).unwrap()
}

#[test]
fn tat_thi_byte_nhu_cu() {
    let (mut u, _) = app("tat");
    let (g, v) = (fnv(&xuat(&mut u, DangXuat::Glb)), fnv(&xuat(&mut u, DangXuat::Vrm)));
    println!("BAM glb={g:#x} vrm={v:#x}");
    assert_eq!((g, v), (BAM_GLB_TAT, BAM_VRM_TAT));
}

fn dat_chia(u: &mut UngDungXuong, bat: bool) {
    u.xu_ly(&[Lenh::Xem(LenhXem::ChiaNho(bat))]);
    assert_eq!(u.canh.chia.bat, bat, "lệnh Chia nhỏ phải đổi trạng thái ngay");
}

#[test]
fn bat_roi_tat_van_nhu_cu() {
    let (mut u, _) = app("batroitat");
    dat_chia(&mut u, true);
    dat_chia(&mut u, false);
    let (g, v) = (fnv(&xuat(&mut u, DangXuat::Glb)), fnv(&xuat(&mut u, DangXuat::Vrm)));
    assert_eq!((g, v), (BAM_GLB_TAT, BAM_VRM_TAT));
    assert!(!u.thong_bao_xuat.as_deref().unwrap_or("").contains("chia nhỏ:"));
}

#[test]
fn cach_xuat_mac_dinh_khong_chia() {
    assert!(CachXuat::default().chia.is_none());
}

/// Số tam giác (tổng indices / 3) của mọi primitive trong GLB/VRM.
fn so_tam_glb(b: &[u8]) -> usize {
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let j: serde_json::Value = serde_json::from_slice(&b[20..20 + n]).unwrap();
    let prim = j["meshes"].as_array().unwrap().iter().flat_map(|m| m["primitives"].as_array().unwrap().clone());
    prim.map(|p| j["accessors"][p["indices"].as_u64().unwrap() as usize]["count"].as_u64().unwrap() as usize / 3).sum()
}

#[test]
fn bat_thi_goi_chia() {
    let nv = xuong_vrm::gia::nhan_vat_a();
    let ts = xuong_chia::ThamSo::default();
    for dang in ["glb", "vrm"] {
        let (kq, tk) = xuat_byte_voi_chia(dang, &nv, &[], None, 0, Some(&ts)).unwrap();
        let tk = tk.expect("bật → có thống kê");
        assert_eq!(so_tam_glb(&kq.byte), tk.tam.1, "{dang}: tệp đọc lại khớp thống kê");
        assert!(tk.tam.1 >= tk.tam.0);
        let (kq0, tk0) = xuat_byte_voi_chia(dang, &nv, &[], None, 0, None).unwrap();
        assert!(tk0.is_none());
        assert_eq!(kq0.byte, xuat_byte_voi(dang, &nv, &[], None, 0).unwrap().byte, "None ⇒ byte như cũ");
    }
}

#[test]
fn thong_bao_co_chu_chia_nho_khi_bat() {
    let (mut u, _) = app("thongbao");
    xuat(&mut u, DangXuat::Glb);
    assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"));
    dat_chia(&mut u, true);
    xuat(&mut u, DangXuat::Glb);
    assert!(u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"), "{:?}", u.thong_bao_xuat);
    dat_chia(&mut u, false);
    xuat(&mut u, DangXuat::Vrm);
    assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"));
}

/// Xuất nền: có chia nhỏ thì thông báo thành công vẫn về qua `nhan_xuat_nen` (phép chia chạy trong closure luồng xuất).
#[test]
fn nen_bat_thi_chia_trong_luong_nen() {
    let (mut u, _) = app("nen");
    u.xuat_nen.bat = true;
    dat_chia(&mut u, true);
    u.xuat_nen_bat_dau(DangXuat::Glb);
    assert!(u.dang_xuat_nen(), "đã giao cho luồng nền, giao diện không chờ");
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
    assert!(u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"), "{:?} {:?}", u.thong_bao_xuat, u.nhat_ky.xem());
}
