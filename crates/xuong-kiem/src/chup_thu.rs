//! Test KIEM-1.6 độc lập: exe giả (.cmd) + ảnh giả từ `xuong_anh::gia`. KHÔNG chạy `xuong-xem.exe` thật.

use super::*;
use crate::kieu::GocChup;

fn thu_muc_rieng(ten: &str) -> PathBuf {
    let dau = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let d = std::env::temp_dir().join(format!("xuong_kiem_chup_{ten}_{}_{dau}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Exe giả: ghi các biến XUONG_XEM_* ra `<ra>.env.txt`, rồi (nếu `anh` có) chép ảnh giả vào `<ra>`, thoát `ma`.
fn exe_gia(dir: &Path, anh: Option<&Path>, ma: i32, ngu: bool) -> PathBuf {
    let p = dir.join("xuong_xem_gia.cmd");
    let mut s = String::from("@echo off\r\n");
    s += "echo %XUONG_XEM_GOC% %XUONG_XEM_CO% %XUONG_XEM_GIAY% %XUONG_XEM_AN_BANG% %XUONG_XEM_DT% %XUONG_XEM_THOAT_SAU% > \"%XUONG_XEM_CHUP%.env.txt\"\r\n";
    if ngu {
        s += "ping -n 6 127.0.0.1 >NUL\r\n";
    }
    if let Some(a) = anh {
        // `copy` giữ giờ sửa của nguồn → chạm lại cho file có giờ mới như exe thật.
        s += &format!("copy /Y \"{}\" \"%XUONG_XEM_CHUP%\" >NUL\r\ncopy /b \"%XUONG_XEM_CHUP%\"+,, >NUL\r\n", a.display());
    }
    s += &format!("exit /b {ma}\r\n");
    std::fs::write(&p, s).unwrap();
    p
}

fn anh_mau(dir: &Path, ten: &str, doi: usize) -> PathBuf {
    let mut a = xuong_anh::gia::ban_co(64, 64, 8);
    for i in 0..doi {
        a.dl[i * 4] = a.dl[i * 4].wrapping_add(100);
    }
    let p = dir.join(ten);
    xuong_anh::tep::ghi_tep(&p, &a).unwrap();
    p
}

#[test]
fn bien_moi_truong_day_du() {
    let tc = TuyChonChup { goc: GocChup::Ben, rong: 320, cao: 200, giay: 0.5, ..Default::default() };
    let v = bien_moi_truong(Path::new("a.bmp"), &tc);
    let lay = |k: &str| v.iter().find(|(x, _)| x == k).map(|(_, y)| y.as_str());
    assert_eq!(lay("XUONG_XEM_CHUP"), Some("a.bmp"));
    assert_eq!((lay("XUONG_XEM_GOC"), lay("XUONG_XEM_CO"), lay("XUONG_XEM_GIAY")), (Some("ben"), Some("320x200"), Some("0.5")));
    assert_eq!((lay("XUONG_XEM_AN_BANG"), lay("XUONG_XEM_DT"), lay("XUONG_XEM_THOAT_SAU")), (Some("1"), Some("1/60"), Some("10k")));
    let tc = TuyChonChup { an_bang: false, ..tc };
    assert!(bien_moi_truong(Path::new("a.bmp"), &tc).iter().all(|(k, _)| k != "XUONG_XEM_AN_BANG"));
}

#[test]
fn tim_exe_theo_thu_tu() {
    let dir = thu_muc_rieng("tim");
    let tc = TuyChonChup::default();
    if std::env::var_os("XUONG_XEM_EXE").is_none() {
        assert_eq!(tim_exe(&dir, &tc), None);
    }
    let rel = dir.join("target/release");
    std::fs::create_dir_all(&rel).unwrap();
    std::fs::write(rel.join("xuong-xem.exe"), b"x").unwrap();
    if std::env::var_os("XUONG_XEM_EXE").is_none() {
        assert_eq!(tim_exe(&dir, &tc), Some(rel.join("xuong-xem.exe")));
    }
    let rieng = dir.join("rieng.exe");
    std::fs::write(&rieng, b"x").unwrap();
    assert_eq!(tim_exe(&dir, &TuyChonChup { exe: Some(rieng.clone()), ..tc }), Some(rieng));
}

#[test]
fn chup_bang_exe_gia_ra_anh_va_bao_loi() {
    let dir = thu_muc_rieng("chup");
    let anh = anh_mau(&dir, "mau.bmp", 0);
    let tc = |exe: PathBuf, gio: u32| TuyChonChup { exe: Some(exe), rong: 64, cao: 64, giay: 0.25, qua_gio_giay: gio, ..Default::default() };
    // Đạt: ra ảnh, biến môi trường đến nơi.
    let ra = dir.join("ra.bmp");
    let giay = chup_do_giay(Path::new("x.glb"), &ra, &tc(exe_gia(&dir, Some(&anh), 0, false), 10)).unwrap();
    assert!(giay < 10.0 && ra.is_file());
    let env = std::fs::read_to_string(dir.join("ra.bmp.env.txt")).unwrap();
    assert_eq!(env.trim(), "truoc 64x64 0.25 1 1/60 10k");
    // Mã thoát ≠ 0.
    let e = chup(Path::new("x.glb"), &dir.join("b.bmp"), &tc(exe_gia(&dir, Some(&anh), 3, false), 10)).unwrap_err();
    assert!(e.to_string().contains("mã"), "{e}");
    // Không ra ảnh.
    let e = chup(Path::new("x.glb"), &dir.join("c.bmp"), &tc(exe_gia(&dir, None, 0, false), 10)).unwrap_err();
    assert!(e.to_string().contains("không ghi ảnh"), "{e}");
    // Ảnh cũ còn sót không được tính.
    let cu = dir.join("cu.bmp");
    std::fs::copy(&anh, &cu).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(chup(Path::new("x.glb"), &cu, &tc(exe_gia(&dir, None, 0, false), 10)).is_err());
    // Hết giờ.
    let e = chup(Path::new("x.glb"), &dir.join("d.bmp"), &tc(exe_gia(&dir, Some(&anh), 0, true), 1)).unwrap_err();
    assert!(e.to_string().contains("hết giờ"), "{e}");
}

#[test]
fn so_thu_muc_nguong_va_thieu_anh() {
    let dir = thu_muc_rieng("so");
    let (chuan, moi) = (dir.join("chuan"), dir.join("moi"));
    std::fs::create_dir_all(&chuan).unwrap();
    std::fs::create_dir_all(&moi).unwrap();
    let ghi = |d: &Path, t: &str, doi: usize| {
        let mut a = xuong_anh::gia::ban_co(100, 100, 10);
        for i in 0..doi {
            a.dl[i * 4] = a.dl[i * 4].wrapping_add(128);
        }
        xuong_anh::tep::ghi_tep(&d.join(t), &a).unwrap();
    };
    ghi(&chuan, "a_giong.png", 0);
    ghi(&moi, "a_giong.png", 0);
    ghi(&chuan, "b_lech02.png", 0);
    ghi(&moi, "b_lech02.png", 20); // 0,2 % ≤ 0,5 % và PSNR ≥ 35 → đạt
    ghi(&chuan, "c_lech1.png", 0);
    ghi(&moi, "c_lech1.png", 100); // 1 % > 0,5 % → trượt
    ghi(&chuan, "d_thieu.png", 0);
    let kq = so_thu_muc(&chuan, &moi).unwrap();
    let t = |i: usize| (kq[i].ten.as_str(), kq[i].dat);
    assert_eq!(kq.len(), 4);
    assert_eq!((t(0), t(1), t(2), t(3)), (("a_giong.png", true), ("b_lech02.png", true), ("c_lech1.png", false), ("d_thieu.png", false)));
    assert!(kq[0].psnr_db.is_infinite() && (kq[1].ti_le_lech - 0.002).abs() < 1e-9 && (kq[2].ti_le_lech - 0.01).abs() < 1e-9);
    // Ngưỡng 2 lần chụp chặt hơn: 0,2 % lệch trượt ở 0,1 %.
    let r = so_hai_anh("x", &chuan.join("b_lech02.png"), &moi.join("b_lech02.png"), TI_LE_HAI_LAN, PSNR_HAI_LAN_DB).unwrap();
    assert!(!r.dat);
    let r = so_hai_anh("x", &chuan.join("a_giong.png"), &moi.join("a_giong.png"), TI_LE_HAI_LAN, PSNR_HAI_LAN_DB).unwrap();
    assert!(r.dat);
    assert!(so_thu_muc(&dir.join("khong_co"), &moi).is_err());
}

/// Đo thật (CHỜ XEM-1.1): chụp 2 lần cùng GLB bằng xuong-xem.exe thật. Chạy tay khi miền XEM giao exe:
/// `XUONG_XEM_EXE=<exe> XUONG_GLB_CHUP=<file.glb> cargo test -p xuong-kiem chup_thu -- --ignored --nocapture`.
#[test]
#[ignore = "cần xuong-xem.exe thật (chờ miền XEM, XEM-1.1); không khởi chạy ở lượt code"]
fn hai_lan_chup_that_cung_glb() {
    let glb = PathBuf::from(std::env::var("XUONG_GLB_CHUP").expect("đặt XUONG_GLB_CHUP=<file.glb>"));
    let dir = thu_muc_rieng("that");
    let (kq, giay) = chup_hai_lan(&glb, &dir, &TuyChonChup::default()).unwrap();
    println!("DO chup_ti_le_lech={}", kq.ti_le_lech);
    println!("DO chup_psnr_db={}", kq.psnr_db);
    println!("DO chup_giay_max={giay:.2}");
    assert!(kq.dat && giay <= 10.0);
}
