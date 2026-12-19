//! Chạy tiến trình: stdout, van_ban_ra, môi trường, mã thoát, thiếu file ra, quá giờ, không thấy chương trình.

mod chung;

use std::fs;
use std::time::Instant;

use chung::{chu, nhap, plugin, yeu_cau};
use xuong_loi::{Loi, Plugin};

/// Plugin một lệnh `chay` = `python -c <ma>`; `them` là các dòng TOML thêm ở mức plugin, `ra` là mảng cổng ra.
fn toml(ma: &str, them: &str, ra: &str, lenh_them: &str) -> String {
    format!(
        "ten = \"thu\"\nchuong_trinh = \"python\"\n{them}\n[[lenh]]\nten = \"chay\"\ndoi_so = [\"-c\", '{ma}']\nra = {ra}\n{lenh_them}\n"
    )
}

#[test]
fn van_ban_moi_truong_va_thu_muc_chay() {
    let d = nhap("van ban");
    let ma = r#"import os; print(os.environ["XUONG_THU"]); print(os.getcwd())"#;
    let them = "thu_muc_chay = \"${plugin}\"\n[moi_truong]\nXUONG_THU = \"${ts.chu}-${env:XUONG_TT_KHONG_CO|md}\"\nPYTHONIOENCODING = \"utf-8\"";
    let p = plugin(&d, &toml(ma, them, "[]", "[lenh.tham_so]\nchu = \"xưởng\""));
    let kq = p.chay("chay", &yeu_cau(&d)).unwrap();
    let dong: Vec<&str> = kq.van_ban.lines().collect();
    assert_eq!(dong[0], "xưởng-md");
    assert_eq!(dong[1].to_lowercase(), chu(&d).to_lowercase());

    // mặc định thu_muc_chay = thư mục làm việc
    let p = plugin(&d, &toml("import os; print(os.getcwd())", "", "[]", ""));
    let kq = p.chay("chay", &yeu_cau(&d)).unwrap();
    assert_eq!(kq.van_ban.trim().to_lowercase(), chu(&d.join("lam viec")).to_lowercase());
}

#[test]
fn van_ban_ra_ghi_stdout_vao_cong() {
    let d = nhap("van ban ra");
    let ra = r#"[{ ten = "bao_cao", loai = "txt" }]"#;
    let p = plugin(&d, &toml(r#"print("so do: 42")"#, "", ra, "van_ban_ra = \"bao_cao\""));
    let mut yc = yeu_cau(&d);
    let tep = d.join("moi").join("bao cao.txt");
    yc.ra.insert("bao_cao".into(), tep.clone());
    let kq = p.chay("chay", &yc).unwrap();
    assert_eq!(kq.van_ban.trim(), "so do: 42");
    assert_eq!(fs::read_to_string(&tep).unwrap().trim(), "so do: 42");
}

#[test]
fn ma_thoat_khac_0_kem_duoi_stderr() {
    let d = nhap("ma thoat");
    let ma = r#"import sys; print("da in"); sys.stderr.write("A" * 5000 + " hỏng rồi"); sys.exit(3)"#;
    let ra = r#"[{ ten = "bao_cao", loai = "txt" }]"#;
    let them = "[moi_truong]\nPYTHONIOENCODING = \"utf-8\"";
    let p = plugin(&d, &toml(ma, them, ra, "van_ban_ra = \"bao_cao\""));
    let mut yc = yeu_cau(&d);
    yc.ra.insert("bao_cao".into(), d.join("bc.txt"));
    match p.chay("chay", &yc) {
        Err(Loi::ChayLoi(t)) => {
            assert!(t.contains("thu.chay") && t.contains("mã 3"), "{t}");
            assert!(t.contains("hỏng rồi") && t.contains("da in"), "{t}");
            let so_a = t.chars().filter(|c| *c == 'A').count();
            assert_eq!(so_a, 2000 - " hỏng rồi".chars().count(), "phải cắt còn 2000 ký tự cuối");
        }
        khac => panic!("muốn ChayLoi, được {khac:?}"),
    }
    assert!(!d.join("bc.txt").exists(), "lỗi thì không ghi van_ban_ra");
}

#[test]
fn thieu_file_ra_la_loi() {
    let d = nhap("thieu ra");
    let ra = r#"[{ ten = "mesh", loai = "glb" }]"#;
    let p = plugin(&d, &toml(r#"print("xong ma khong ghi gi")"#, "", ra, ""));
    let mut yc = yeu_cau(&d);
    yc.ra.insert("mesh".into(), d.join("khong co.glb"));
    match p.chay("chay", &yc) {
        Err(Loi::ChayLoi(t)) => {
            assert!(t.contains("`mesh`") && t.contains("khong co.glb") && t.contains("xong ma khong ghi gi"), "{t}")
        }
        khac => panic!("muốn ChayLoi, được {khac:?}"),
    }
}

#[test]
fn qua_gio_thi_giet() {
    let d = nhap("qua gio");
    let ma = r#"import time, sys; print("bat dau"); sys.stdout.flush(); time.sleep(60)"#;
    let p = plugin(&d, &toml(ma, "qua_gio_giay = 1", "[]", ""));
    let t0 = Instant::now();
    match p.chay("chay", &yeu_cau(&d)) {
        Err(Loi::ChayLoi(t)) => assert!(t.contains("quá giờ") && t.contains("bat dau"), "{t}"),
        khac => panic!("muốn ChayLoi quá giờ, được {khac:?}"),
    }
    assert!(t0.elapsed().as_secs() < 20, "phải dừng sớm sau khi giết: {:?}", t0.elapsed());
}

#[test]
fn khong_thay_chuong_trinh() {
    let d = nhap("khong thay");
    let p = plugin(&d, "ten = \"thu\"\nchuong_trinh = \"${plugin}/khong_co_that.exe\"\n[[lenh]]\nten = \"chay\"\n");
    match p.chay("chay", &yeu_cau(&d)) {
        Err(Loi::KhongThay(t)) => assert!(t.contains("khong_co_that.exe") && t.contains("thu.chay"), "{t}"),
        khac => panic!("muốn KhongThay, được {khac:?}"),
    }
    // thư mục chạy không có → cũng KhongThay, nêu thư mục
    let p = plugin(&d, "ten = \"thu\"\nchuong_trinh = \"python\"\nthu_muc_chay = \"${plugin}/khong_co_tm\"\n[[lenh]]\nten = \"chay\"\n");
    match p.chay("chay", &yeu_cau(&d)) {
        Err(Loi::KhongThay(t)) => assert!(t.contains("khong_co_tm"), "{t}"),
        khac => panic!("muốn KhongThay, được {khac:?}"),
    }
}

#[test]
fn yeu_cau_sai_bi_chan_truoc_khi_chay() {
    let d = nhap("yeu cau");
    let ra = r#"[{ ten = "tep", loai = "txt" }]"#;
    let p = plugin(&d, &toml("pass", "", ra, "[lenh.tham_so]\ncode = \"\""));
    let mut yc = yeu_cau(&d);
    assert!(matches!(p.chay("chay", &yc), Err(Loi::YeuCauSai(_)))); // thiếu nơi ghi cổng ra
    yc.ra.insert("tep".into(), d.join("kq.txt"));
    assert!(matches!(p.chay("chay", &yc), Err(Loi::YeuCauSai(_)))); // thiếu tham số bắt buộc
    assert!(matches!(p.chay("khong_co", &yc), Err(Loi::KhongThay(_))));
}

#[test]
fn dau_ra_lon_khong_ket_ong_va_khong_can_utf8() {
    let d = nhap("lon");
    let ma = r#"import sys; sys.stderr.write("e" * 300000); sys.stdout.buffer.write(b"\xff\xfe" + b"o" * 300000 + b"HET")"#;
    let ra = r#"[{ ten = "tho", loai = "bin" }]"#;
    let p = plugin(&d, &toml(ma, "qua_gio_giay = 60", ra, "van_ban_ra = \"tho\""));
    let mut yc = yeu_cau(&d);
    yc.ra.insert("tho".into(), d.join("tho.bin"));
    let kq = p.chay("chay", &yc).unwrap();
    assert_eq!(kq.van_ban.chars().count(), 20_000);
    assert!(kq.van_ban.ends_with("oHET"));
    let tho = fs::read(d.join("tho.bin")).unwrap();
    assert_eq!(tho.len(), 2 + 300_000 + 3, "van_ban_ra ghi nguyên byte stdout");
    assert_eq!(&tho[..2], b"\xff\xfe");
}
