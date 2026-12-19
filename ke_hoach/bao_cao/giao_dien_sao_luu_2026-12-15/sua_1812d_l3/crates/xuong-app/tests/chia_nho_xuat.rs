//! Chia nhỏ vào tệp xuất (đợt 1812d, X3). Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_XUAT.md`.
//! Ca TẮT: tệp GLB / VRM trùng từng byte với trước khi nối Chia nhỏ (hai hằng băm FNV-1a 64 ghi bằng mã cũ; KHÔNG sửa).
use std::path::PathBuf;
use std::time::Duration;
use xuong_app::ghep::xuat::{xuat_byte_voi, xuat_byte_voi_chia, CachXuat};
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, NguongTach};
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

/// Nhân vật tách được thật: lưới ống cánh tay của `NguonGhep::gia` (có da, pháp tuyến, cạnh chung) gắn vào bộ khung đủ
/// xương VRM của `nhan_vat_a` (`nhan_vat_a` giả chỉ là 57 tam giác rời, không cạnh chung: không tách được).
fn nv_ong_vrm() -> xuong_kieu::kieu::NhanVat {
    let u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut u = u;
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
    let mut nv = u.nhan_vat_hien_tai().unwrap().clone();
    nv.khung = xuong_vrm::gia::nhan_vat_a().khung;
    nv.hinh.clear();
    nv.kiem().expect("ống + khung VRM hợp lệ");
    nv
}

fn app_ong(ten: &str) -> (UngDungXuong, PathBuf) {
    let tm = std::env::temp_dir().join(format!("chia_nho_xuat_{}_{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tm);
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv_ong_vrm())), "giả: ống + khung VRM"), None);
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

/// Ngưỡng thấp: chắc chắn tách thêm tam giác trên nhân vật giả.
const NHO: NguongTach = NguongTach { canh_mm: 1.0, goc_do: 2.0 };

fn dat_chia(u: &mut UngDungXuong, bat: bool) {
    u.xu_ly(&[Lenh::DatTach { cu: u.du_an.tach, moi: bat.then_some(NHO) }]);
    assert_eq!(u.du_an.tach.is_some(), bat, "lệnh Tách phải đổi dự án ngay");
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
    let nv = nv_ong_vrm();
    let ts = xuong_app::tach::tham_so_tach(NHO);
    for dang in ["glb", "vrm"] {
        let (kq, tk) = xuat_byte_voi_chia(dang, &nv, &[], None, 0, Some(&ts)).unwrap();
        let tk = tk.expect("bật → có thống kê");
        assert_eq!(so_tam_glb(&kq.byte), tk.tam.1, "{dang}: tệp đọc lại khớp thống kê");
        assert!(tk.tam.1 > tk.tam.0, "{dang}: tách phải thêm tam giác: {:?}", tk.tam);
        assert_eq!(so_tam_glb(&xuat_byte_voi(dang, &nv, &[], None, 0).unwrap().byte), tk.tam.0, "{dang}: A = số tam giác của tệp không tách");
        assert_eq!(so_tam_glb(&kq.byte) - tk.tam.0, tk.tam.1 - tk.tam.0, "{dang}: tăng đúng bằng thống kê");
        let (kq0, tk0) = xuat_byte_voi_chia(dang, &nv, &[], None, 0, None).unwrap();
        assert!(tk0.is_none());
        assert_eq!(kq0.byte, xuat_byte_voi(dang, &nv, &[], None, 0).unwrap().byte, "None ⇒ byte như cũ");
    }
}

#[test]
fn thong_bao_co_chu_chia_nho_khi_bat() {
    let (mut u, _) = app_ong("thongbao");
    xuat(&mut u, DangXuat::Glb);
    assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"));
    dat_chia(&mut u, true);
    xuat(&mut u, DangXuat::Glb);
    assert!(u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"), "{:?}", u.thong_bao_xuat);
    dat_chia(&mut u, false);
    xuat(&mut u, DangXuat::Vrm);
    assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"));
}

/// Chữ "chia nhỏ: A → B tam giác" của thông báo → (A, B) (bỏ dấu chấm ngăn nghìn).
fn doc_ab(tb: &str) -> (usize, usize) {
    let t = tb.split("chia nhỏ: ").nth(1).unwrap_or_else(|| panic!("thiếu 'chia nhỏ': {tb}"));
    let so = |x: &str| x.replace('.', "").parse::<usize>().unwrap_or_else(|_| panic!("{tb}"));
    let (a, r) = t.split_once(" → ").unwrap();
    (so(a), so(r.split(' ').next().unwrap()))
}

/// Xuất nền: có chia nhỏ thì thông báo thành công vẫn về qua `nhan_xuat_nen` (phép chia chạy trong closure luồng xuất).
#[test]
fn nen_bat_thi_chia_trong_luong_nen() {
    let (mut u, tm) = app_ong("nen");
    u.xuat_nen.bat = true;
    u.xuat_nen_bat_dau(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
    assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"), "None → không chia");
    dat_chia(&mut u, true);
    u.xuat_nen_bat_dau(DangXuat::Glb);
    assert!(u.dang_xuat_nen(), "đã giao cho luồng nền, giao diện không chờ");
    assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
    let tb = u.thong_bao_xuat.clone().unwrap();
    let (a, b) = doc_ab(&tb);
    assert!(b > a, "{tb} {:?}", u.nhat_ky.xem());
    let moi = std::fs::read_dir(&tm).unwrap().map(|e| e.unwrap().path()).filter(|p| p.to_string_lossy().ends_with("_2.glb")).next().expect("tệp thứ hai");
    assert_eq!(so_tam_glb(&std::fs::read(moi).unwrap()), b, "tệp nền khớp B");
}

/// Đường "Xuất GLB…/VRM…" có hộp lưu: `xuat_nen_vao` (đưa thẳng đường dẫn, không cần hộp thoại), cả None lẫn Some.
#[test]
fn nen_vao_none_va_some() {
    let (mut u, tm) = app_ong("nenvao");
    std::fs::create_dir_all(&tm).unwrap();
    for dang in [DangXuat::Glb, DangXuat::Vrm] {
        let (p0, p1) = (tm.join(format!("khong.{}", dang.duoi())), tm.join(format!("co.{}", dang.duoi())));
        u.xuat_nen_vao(dang, p0.clone());
        assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
        assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"), "{:?} {:?}", u.thong_bao_xuat, u.nhat_ky.xem());
        let g = std::fs::read(&p0).unwrap();
        let nv = u.nhan_vat_hien_tai().unwrap().clone();
        assert_eq!(g, xuat_byte_voi(dang.duoi(), &nv, &[], None, 0).unwrap().byte, "None → byte như cũ");
        dat_chia(&mut u, true);
        u.xuat_nen_vao(dang, p1.clone());
        assert!(u.cho_xuat_nen_xong(Duration::from_secs(60)));
        let (a, b) = doc_ab(u.thong_bao_xuat.as_deref().unwrap());
        assert!(b > a && a == so_tam_glb(&g), "A = tệp không tách: {a} {b}");
        assert_eq!(so_tam_glb(&std::fs::read(&p1).unwrap()), b, "tệp Some khớp B");
        dat_chia(&mut u, false);
    }
}
