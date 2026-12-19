//! Test tác giả (sửa gom sau kiểm đợt 10): xuất không đè khi đua tên, tên có ký tự cấm, thoát chờ luồng xuất, đối số trần.
mod tac_gia_nut;

use std::sync::{Arc, Barrier};
use tac_gia_nut::{app_voi, thu_muc};
use xuong_app::ghep::xuat::{ghi_tep, ten_co_ky_tu_cam, CachXuat};
use xuong_app::ghep::xuat_moi::xuat_tep_moi;
use xuong_app::ung_dung::{doi_so, UngDungXuong};
use xuong_app::xuat_cli::{xuat, DangCli, LoiXuatCli, YeuCauXuat};
use xuong_bang::kieu::DangXuat;

/// Thư mục gói TRỐNG có thật cho exe con (`XUONG_GOI`): không đọc `xuong/goi/` của người dùng.
fn goi_trong() -> std::path::PathBuf {
    let p = std::env::temp_dir().join("xuong_goi_trong_kiem");
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn so_glb(t: &std::path::Path) -> usize {
    std::fs::read_dir(t).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".glb")).count()
}

#[test]
fn nhieu_luong_cung_ten_khong_de_nhau() {
    let t = thu_muc("dua_ten");
    let nv = Arc::new(xuong_vrm::gia::nhan_vat_a());
    let bar = Arc::new(Barrier::new(8));
    let hs: Vec<_> = (0..8)
        .map(|_| {
            let (t, nv, bar) = (t.clone(), nv.clone(), bar.clone());
            std::thread::spawn(move || {
                bar.wait();
                xuat_tep_moi(&t, "dua", "glb", &nv, &[], &CachXuat::default()).map(|(p, _)| p)
            })
        })
        .collect();
    let mut ten: Vec<_> = hs.into_iter().map(|h| h.join().unwrap().expect("mỗi luồng phải ghi được")).collect();
    ten.sort();
    ten.dedup();
    assert_eq!(ten.len(), 8, "tên trả về phải khác nhau");
    assert_eq!(so_glb(&t), 8, "phải đủ 8 tệp, không mất tệp nào");
    let rac = std::fs::read_dir(&t).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".tam")).count();
    assert_eq!(rac, 0, "không để lại .tam");
}

#[test]
fn ten_co_ky_tu_cam_bi_tu_choi_truoc_khi_ghi() {
    let t = thu_muc("ky_tu_cam");
    for ten in ["ab:c.glb", "a*b.glb", "a?b.glb", "a\"b.glb", "a<b.glb", "a>b.glb", "a|b.glb", "a\u{1}b.glb"] {
        let p = t.join(ten);
        assert!(ten_co_ky_tu_cam(&p).is_some(), "{ten}");
        assert!(ghi_tep(&p, b"x", false).is_err(), "{ten}");
    }
    assert_eq!(std::fs::read_dir(&t).unwrap().count(), 0, "không tạo tệp (kể cả luồng NTFS rỗng)");
    assert!(ten_co_ky_tu_cam(&t.join("ok_1-2.glb")).is_none());
    // CLI: mã DauVaoSai (→ mã thoát 2) và không tạo gì
    let yc = YeuCauXuat { dang: DangCli::Glb, vao: "gia".into(), ra: t.join("ab:c.glb"), nguon: None, gia: true, clip: None, k: 0 };
    assert!(matches!(xuat(&yc), Err(LoiXuatCli::DauVaoSai(_))));
    assert_eq!(std::fs::read_dir(&t).unwrap().count(), 0);
}

#[test]
fn thoat_cho_luong_xuat_xong_khong_de_tam() {
    let t = thu_muc("thoat");
    let mut u: UngDungXuong = app_voi(xuong_vrm::gia::nhan_vat_a(), t.clone());
    u.xuat_nen.bat = true;
    u.bam_xuat(DangXuat::Glb);
    assert!(u.dang_xuat_nen());
    drop(u); // Drop → thoat: phải chờ luồng
    assert_eq!(so_glb(&t), 1, "luồng xuất phải xong trước khi thoát");
    let rac = std::fs::read_dir(&t).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".tam")).count();
    assert_eq!(rac, 0);
}

#[test]
fn doi_so_tran_glb_bao_loi_xuong_json_nhu_mo() {
    let a = |s: &str| doi_so(&[s.to_string()]);
    assert!(a("x.glb").loi.as_deref().unwrap().contains("xuong-xem"));
    assert!(a("X.VRM").loi.is_some());
    assert!(a("x.glb").glb.is_none());
    let d = a("p.xuong.json");
    assert_eq!((d.loi, d.du_an), (None, Some("p.xuong.json".into())));
    assert_eq!(doi_so(&["--mo".into(), "q.xuong.json".into()]).du_an, Some("q.xuong.json".into()));
    // chạy thật: mã thoát 2, không mở cửa sổ
    let st = std::process::Command::new(env!("CARGO_BIN_EXE_xuong-app")).arg("x.glb").env("XUONG_GOI", goi_trong()).output().unwrap();
    assert_eq!(st.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&st.stderr).contains("xuong-xem"));
}
