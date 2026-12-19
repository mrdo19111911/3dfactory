//! Test tác giả GD-9.1 — xuất không cửa sổ (`xuong_app::xuat_cli`, dùng cho `xuong xuat` và `khung_rs.nguoi`):
//! - người giả → glb/vrm/web: đọc lại được (xuong-glb), vrm qua kiem-vrm 0 lỗi;
//! - tệp dự án `.xuong.json` + clip: glb có hoạt ảnh; `--clip` ghi đè clip của dự án;
//! - không bao giờ ghi đè (kể cả ghi_tep trực tiếp); lỗi có kiểu cho từng kiểu đầu vào sai;
//! - chọn nguồn: --nguon thắng mặc định, không nguồn thì lỗi trừ khi cho giả.
mod tac_gia_nut;

use std::path::PathBuf;
use tac_gia_nut::{dem_tep, thu_muc};
use xuong_app::kieu::DuAn;
use xuong_app::xuat_cli::{chon_nguon, xuat, DangCli, LoiXuatCli, NguonCli, YeuCauXuat};

fn yc(dang: DangCli, vao: &str, ra: PathBuf) -> YeuCauXuat {
    YeuCauXuat { dang, vao: vao.into(), ra, nguon: None, gia: false, clip: None, k: 0 }
}

fn loi_vrm(byte: &[u8]) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(byte)
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .map(|l| format!("{l:?}"))
        .collect()
}

#[test]
fn nguoi_gia_ra_ca_ba_dang_doc_lai_duoc() {
    let thu = thu_muc("cli_ba_dang");
    for (dang, ten) in [(DangCli::Glb, "a.glb"), (DangCli::Vrm, "a.vrm"), (DangCli::Web, "a_web.glb")] {
        let r = xuat(&yc(dang, "gia", thu.join(ten))).unwrap_or_else(|e| panic!("{dang:?}: {e}"));
        let byte = std::fs::read(&r.ra).expect("tệp phải có");
        assert_eq!(byte.len(), r.so_byte);
        assert!(r.nguon.starts_with("giả"), "{}", r.nguon);
        let doc = xuong_glb::kieu::doc(&byte).unwrap_or_else(|e| panic!("{dang:?} đọc lại: {e}"));
        assert!(doc.nhan_vat.khung.so_xuong() > 0);
        if dang == DangCli::Vrm {
            let loi = loi_vrm(&byte);
            assert!(loi.is_empty(), "kiem-vrm: {loi:?}");
        }
        println!("TG cli {dang:?} {} byte, {} xương", r.so_byte, doc.nhan_vat.khung.so_xuong());
    }
    assert_eq!(dem_tep(&thu), 3, "không để lại tệp tạm");
}

#[test]
fn du_an_co_clip_glb_co_hoat_anh_va_clip_ghi_de() {
    let thu = thu_muc("cli_clip");
    let da = thu.join("a.xuong.json");
    let mut du_an = DuAn::default();
    du_an.clip = Some("di_bo".into());
    xuong_app::tep::luu(&du_an, &da).unwrap();
    let mut y = yc(DangCli::Glb, da.to_str().unwrap(), thu.join("co_clip.glb"));
    y.gia = true;
    xuat(&y).unwrap_or_else(|e| panic!("{e}"));
    let doc = xuong_glb::kieu::doc_tep(&thu.join("co_clip.glb")).unwrap();
    assert_eq!(doc.hoat_anh.len(), 1, "dự án chọn clip di_bo → phải có 1 hoạt ảnh");
    // không clip → không hoạt ảnh; --clip thắng dự án
    let mut y = yc(DangCli::Glb, "gia", thu.join("khong_clip.glb"));
    xuat(&y).unwrap();
    assert!(xuong_glb::kieu::doc_tep(&thu.join("khong_clip.glb")).unwrap().hoat_anh.is_empty());
    y = yc(DangCli::Glb, "gia", thu.join("clip_co.glb"));
    y.clip = Some("tho".into());
    xuat(&y).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(xuong_glb::kieu::doc_tep(&thu.join("clip_co.glb")).unwrap().hoat_anh.len(), 1);
}

#[test]
fn khong_ghi_de_tep_co_san() {
    let thu = thu_muc("cli_khong_de");
    let cu = thu.join("cu.glb");
    std::fs::write(&cu, b"CU-KHONG-DUOC-DE").unwrap();
    let e = xuat(&yc(DangCli::Glb, "gia", cu.clone())).expect_err("đích có sẵn phải lỗi");
    assert_eq!(e, LoiXuatCli::DaCoTep(cu.clone()));
    assert_eq!(std::fs::read(&cu).unwrap(), b"CU-KHONG-DUOC-DE");
    assert_eq!(dem_tep(&thu), 1);
    // ghi_tep trực tiếp cũng không đè và không để tệp tạm
    let e = xuong_app::ghep::xuat::ghi_tep(&cu, b"MOI", false).expect_err("không đè");
    assert!(e.contains("không ghi đè"), "{e}");
    assert_eq!(std::fs::read(&cu).unwrap(), b"CU-KHONG-DUOC-DE");
    assert_eq!(dem_tep(&thu), 1);
    // cho_de = true (nút giao diện) vẫn đè như cũ
    xuong_app::ghep::xuat::ghi_tep(&cu, b"MOI", true).unwrap();
    assert_eq!(std::fs::read(&cu).unwrap(), b"MOI");
}

#[test]
fn loi_co_kieu_cho_dau_vao_sai() {
    let thu = thu_muc("cli_loi");
    let ra = |t: &str| thu.join(t);
    let e = xuat(&yc(DangCli::Glb, thu.join("khong_co.npz").to_str().unwrap(), ra("x.glb"))).unwrap_err();
    assert!(matches!(e, LoiXuatCli::KhongThay(_)), "{e:?}");
    let la = thu.join("la.txt");
    std::fs::write(&la, "x").unwrap();
    let e = xuat(&yc(DangCli::Glb, la.to_str().unwrap(), ra("x.glb"))).unwrap_err();
    assert!(matches!(e, LoiXuatCli::DauVaoSai(_)), "{e:?}");
    // tệp dự án hỏng
    let hong = thu.join("hong.xuong.json");
    std::fs::write(&hong, "{ không phải json").unwrap();
    let mut y = yc(DangCli::Glb, hong.to_str().unwrap(), ra("x.glb"));
    y.gia = true;
    assert!(matches!(xuat(&y).unwrap_err(), LoiXuatCli::Nap(_)));
    // tệp dự án tốt nhưng không có nguồn và không --gia
    let tot = thu.join("tot.xuong.json");
    xuong_app::tep::luu(&DuAn::default(), &tot).unwrap();
    let e = xuat(&yc(DangCli::Glb, tot.to_str().unwrap(), ra("x.glb"))).unwrap_err();
    assert!(matches!(&e, LoiXuatCli::DauVaoSai(s) if s.contains("--nguon")), "{e:?}");
    // clip lạ → lỗi tầng, không ra tệp
    let mut y = yc(DangCli::Glb, "gia", ra("y.glb"));
    y.clip = Some("khong_co_clip_nay".into());
    assert!(matches!(xuat(&y).unwrap_err(), LoiXuatCli::Tinh(_)));
    assert!(!ra("y.glb").exists());
    // nguồn npz không có
    let mut y = yc(DangCli::Glb, tot.to_str().unwrap(), ra("z.glb"));
    y.nguon = Some(thu.join("khong_co.npz"));
    assert!(matches!(xuat(&y).unwrap_err(), LoiXuatCli::KhongThay(_)));
    assert!(!ra("z.glb").exists() && !ra("x.glb").exists());
}

#[test]
fn chon_nguon_theo_thu_tu_uu_tien() {
    let a = std::path::Path::new("a.npz");
    let b = std::path::Path::new("b.npz");
    assert_eq!(chon_nguon(Some(a), Some(b), true), Ok(NguonCli::Tep(a.into())));
    assert_eq!(chon_nguon(None, Some(b), false), Ok(NguonCli::Tep(b.into())));
    assert_eq!(chon_nguon(None, None, true), Ok(NguonCli::Gia));
    assert!(matches!(chon_nguon(None, None, false), Err(LoiXuatCli::DauVaoSai(_))));
    assert_eq!(DangCli::tu_chu(" VRM "), Some(DangCli::Vrm));
    assert_eq!(DangCli::tu_chu("fbx"), None);
}
