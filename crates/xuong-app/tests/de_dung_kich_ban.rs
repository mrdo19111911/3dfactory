//! Kịch bản kiểm giao diện không cửa sổ (`kich_ban.rs`): bấm thẻ/nút theo chữ qua egui, chụp PNG có giao diện,
//! dòng sai → mã lỗi. Nguồn giả (`--gia`); mọi lần chạy bin đều có `XUONG_XEM_AN_CUA_SO=1` (không mở cửa sổ).
use std::path::PathBuf;
use std::process::Command;
use xuong_app::kich_ban::{chay_van_ban, doc_dong, Buoc};
use xuong_app::ung_dung::{dung_app_tai, DoiSo};

/// Thư mục gói TRỐNG có thật cho exe con (`XUONG_GOI`): không đọc `xuong/goi/` của người dùng.
fn goi_trong() -> std::path::PathBuf {
    let p = std::env::temp_dir().join("xuong_goi_trong_kiem");
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn tam(ten: &str) -> PathBuf {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let p = std::env::temp_dir().join(format!("xuong_kich_ban_{ten}_{}_{s}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn doc_dong_dung_cu_phap() {
    assert_eq!(doc_dong("the Quần áo"), Ok(Buoc::Bam("Quần áo".into())));
    assert_eq!(doc_dong("keo Bụng phẳng 0.5"), Ok(Buoc::Keo("Bụng phẳng".into(), 0.5)));
    assert_eq!(doc_dong("bam_tai 10 20.5"), Ok(Buoc::BamTai(10.0, 20.5)));
    assert_eq!(doc_dong("cho_xong"), Ok(Buoc::ChoXong(120.0)));
    assert_eq!(doc_dong("chup a b.png"), Ok(Buoc::Chup("a b.png".into())));
    assert!(doc_dong("bam").is_err() && doc_dong("cho x").is_err() && doc_dong("nhay 1").is_err());
}

#[test]
fn bam_quan_ao_bieu_cam_roi_chup() {
    let goc = tam("app");
    let mut u = dung_app_tai(&DoiSo { gia: true, ..Default::default() }, &goc);
    let mon = u.xem.chon_do.mon.first().expect("nguồn giả phải có món đồ").id.clone();
    let ten_mon = xuong_bang::ten_viet::ten(&mon).to_string();
    let bc = xuong_bang::ten_viet::bieu_cam().iter().find(|b| !b.num.is_empty()).expect("có biểu cảm").ten.clone();
    let mat_truoc = u.du_an.mat.clone();
    let anh = goc.join("anh.png");
    let kb = format!("cho_xong 20\nthe Quần áo\nbam {ten_mon}\ncho_xong 20\nthe Biểu cảm\nbam {bc}\ncho_xong 20\nchup {}\n", anh.display());
    let loi = chay_van_ban(&mut u, &kb, &goc);
    assert_eq!(loi, 0, "kịch bản phải chạy hết không lỗi");
    assert!(u.du_an.do_mac.contains(&mon), "phải mặc {mon}: {:?}", u.du_an.do_mac);
    assert_ne!(u.du_an.mat, mat_truoc, "bấm biểu cảm {bc} phải đổi mặt");
    let a = xuong_anh::png::doc_png(&std::fs::read(&anh).unwrap()).unwrap();
    assert_eq!((a.rong, a.cao), (1280, 800));
    let mau: std::collections::HashSet<&[u8]> = a.dl.chunks_exact(4).step_by(97).collect();
    assert!(mau.len() > 20, "ảnh phải có giao diện (chỉ {} màu)", mau.len());
}

#[test]
fn bin_dong_sai_tra_ma_loi() {
    let goc = tam("bin");
    let kb = goc.join("kb.txt");
    std::fs::write(&kb, "the Quần áo\nbam KhôngCóNútNày\nnhay 3\nthoat\nbam Tóc\n").unwrap();
    let ra = Command::new(env!("CARGO_BIN_EXE_xuong-app"))
        .arg("--gia")
        .env("XUONG_XEM_AN_CUA_SO", "1")
        .env("XUONG_KICH_BAN", &kb)
        .env("XUONG_GOI", goi_trong())
        .env("USERPROFILE", &goc) // dữ liệu app ngoài ~/.xuong thật (kịch bản không `chup` → không đụng GPU)
        .env("HOME", &goc)
        .output()
        .unwrap();
    let loi = String::from_utf8_lossy(&ra.stderr);
    assert_eq!(ra.status.code(), Some(1), "{loi}");
    assert!(loi.contains("kich_ban: OK dòng 1"), "{loi}");
    assert!(loi.contains("kich_ban: LOI dòng 2") && loi.contains("kich_ban: LOI dòng 3"), "{loi}");
    assert!(loi.contains("kich_ban: OK dòng 4") && !loi.contains("dòng 5"), "thoat phải dừng: {loi}");
}
