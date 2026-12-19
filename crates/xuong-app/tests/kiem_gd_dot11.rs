//! Kiểm độc lập (đợt 11): nút Xuất không đè, thoát chờ luồng xuất, ký tự cấm trong tên, đối số trần của `xuong-app`.
//! Dữ liệu GIẢ. Thư mục thử: nhiệt thời hệ thống. Số đo ra stdout (`[dot11] …`).
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Thư mục gói TRỐNG có thật cho exe con (`XUONG_GOI`): không đọc `xuong/goi/` của người dùng.
fn goi_trong() -> std::path::PathBuf {
    let p = std::env::temp_dir().join("xuong_goi_trong_kiem");
    std::fs::create_dir_all(&p).unwrap();
    p
}
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};
use xuong_app::ghep::xuat::{ghi_tep, CachXuat};
use xuong_app::ghep::xuat_moi::{xuat_tep_moi, TRAN_THU};
use xuong_app::ung_dung::{doi_so, UngDungXuong};
use xuong_bang::kieu::DangXuat;

fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem11_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ds(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(p).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn muoi_sau_luong(dang: &'static str) {
    let t = thu(dang);
    let nv = Arc::new(xuong_vrm::gia::nhan_vat_a());
    let rao = Arc::new(Barrier::new(16));
    let ts: Vec<_> = (0..16)
        .map(|_| {
            let (t, nv, rao) = (t.clone(), nv.clone(), rao.clone());
            std::thread::spawn(move || {
                rao.wait();
                xuat_tep_moi(&t, "x", dang, &nv, &[], &CachXuat::default()).map(|(p, kq)| (p, kq.byte))
            })
        })
        .collect();
    let kq: Vec<_> = ts.into_iter().map(|h| h.join().unwrap().expect("một luồng báo lỗi")).collect();
    let mut duong: Vec<_> = kq.iter().map(|(p, _)| p.clone()).collect();
    duong.sort();
    duong.dedup();
    assert_eq!(duong.len(), 16, "16 luồng phải ra 16 đường khác nhau: {duong:?}");
    let tren_dia = ds(&t);
    assert_eq!(tren_dia.len(), 16, "{tren_dia:?}");
    assert!(tren_dia.iter().all(|n| n.ends_with(&format!(".{dang}"))), "còn tệp lạ/.tam: {tren_dia:?}");
    for (p, byte) in &kq {
        assert_eq!(&std::fs::read(p).unwrap(), byte, "tệp {p:?} không khớp byte đã dựng");
        if dang == "vrm" {
            assert!(xuong_kiem_vrm::chay::kiem_byte(byte).iter().all(|l| l.muc != xuong_kiem_vrm::kieu::Muc::Loi), "{p:?}");
        } else {
            assert_eq!(&byte[..4], b"glTF");
        }
    }
    println!("[dot11] 16 luồng {dang}: 16 tệp khác nhau, đọc được, không .tam");
}

#[test]
fn muoi_sau_luong_cung_ten_glb_ra_muoi_sau_tep() {
    muoi_sau_luong("glb");
}

#[test]
fn muoi_sau_luong_cung_ten_vrm_ra_muoi_sau_tep_hop_le() {
    muoi_sau_luong("vrm");
}

/// Trần 64 lần thử: dựng tên bị chiếm "vô hình" — đường nối (junction) trỏ vào thư mục đã xoá: `exists()` = false nhưng
/// liên kết cứng báo AlreadyExists → vòng thử không bao giờ thoát bằng tên khác.
#[test]
fn tran_sau_muoi_bon_lan_thu_bao_loi_ro() {
    let t = thu("tran");
    let ao = t.join("ao");
    std::fs::create_dir_all(&ao).unwrap();
    let nho = t.join("x.glb");
    let st = Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&nho).arg(&ao).stdout(Stdio::null()).status().unwrap();
    if !st.success() {
        return println!("[dot11] BỎ QUA trần 64: không tạo được junction");
    }
    std::fs::remove_dir(&ao).unwrap();
    assert!(!nho.exists(), "junction treo phải có exists()=false");
    let nv = xuong_vrm::gia::nhan_vat_a();
    let loi = xuat_tep_moi(&t, "x", "glb", &nv, &[], &CachXuat::default()).expect_err("phải lỗi sau trần");
    println!("[dot11] trần {TRAN_THU}: {loi}");
    assert!(loi.contains(&TRAN_THU.to_string()) && loi.contains("bị chiếm"), "{loi}");
    let con = ds(&t);
    assert!(con.iter().all(|n| !n.ends_with(".tam")), "còn tệp tạm: {con:?}");
    let _ = std::fs::remove_dir(&nho); // gỡ junction (không đụng tệp nào khác)
}

#[test]
fn thoat_cho_luong_xuat_xong_khong_de_tam() {
    let t = thu("thoat");
    let mut u = UngDungXuong::moi_ghep(xuong_app::xuat_cli::nguon_gia(), None);
    assert!(u.cho_tinh_xong(Duration::from_secs(10)));
    u.xuat_nen.bat = true;
    let ra = t.join("ra");
    u.thu_muc_xuat = Some(ra.clone());
    u.bam_xuat(DangXuat::Vrm);
    let t0 = Instant::now();
    u.thoat(); // phải CHỜ luồng nền xong rồi mới trả về
    let con = ds(&ra);
    println!("[dot11] thoat() chờ {:.1} ms, thư mục: {con:?}", t0.elapsed().as_secs_f64() * 1e3);
    assert!(con.iter().any(|n| n.ends_with(".vrm")), "thoat() trả về khi tệp chưa ra: {con:?}");
    assert!(con.iter().all(|n| !n.ends_with(".tam")), "{con:?}");
    assert!(!u.dang_xuat_nen());
}

#[test]
fn ky_tu_cam_trong_ten_khong_tao_tep_nao() {
    let t = thu("cam");
    let xau = ["ab:c.glb", "a*b.glb", "a?.vrm", "a\u{1}b.glb", "a\u{1f}.vrm", "a\"b.glb", "a<b.glb", "a>b.glb", "a|b.glb", "a\tb.glb", "a\nb.glb"];
    for ten in xau {
        for de in [false, true] {
            let r = ghi_tep(&t.join(ten), b"x", de);
            assert!(r.as_ref().is_err_and(|e| e.contains("ký tự cấm")), "{ten:?} cho_de={de}: {r:?}");
        }
    }
    // cả ở thư mục giữa đường
    let r = ghi_tep(&t.join("th:u").join("a.glb"), b"x", false);
    assert!(r.is_err(), "{r:?}");
    assert!(ds(&t).is_empty(), "đã tạo tệp/luồng: {:?}", ds(&t));
    // tên thường (có dấu, khoảng trắng) và đường tuyệt đối vẫn ghi được; ổ đĩa `C:\` ở đầu không bị coi là ký tự cấm
    assert!(t.is_absolute());
    let tot = t.join("tên có dấu và cách.glb");
    ghi_tep(&tot, b"ok", false).unwrap();
    assert_eq!(std::fs::read(&tot).unwrap(), b"ok");
    assert!(ghi_tep(&tot, b"lan2", false).is_err(), "không được đè");
    assert_eq!(std::fs::read(&tot).unwrap(), b"ok");
    assert_eq!(ds(&t).len(), 1);
}

/// Chạy `xuong-app` ẩn cửa sổ. Cửa sổ ẩn đôi khi KHÔNG khởi động xong (~20 % lần, đo tay: stderr trống, treo trước khi chọn GPU):
/// thử tối đa 5 lần, mỗi lần hạn 20 s; trả lần đầu thoát được (hoặc lần cuối nếu treo cả 5).
fn chay_app(args: &[&str]) -> (Option<i32>, String, String) {
    let mut kq = (None, String::new(), String::new());
    for lan in 1..=5 {
        let (ma, o, e, treo) = chay_mot_lan(args);
        kq = (ma, o, e);
        if !treo {
            println!("[dot11] lần {lan}/5 thoát được");
            return kq;
        }
        println!("[dot11] lần {lan}/5 TREO (bị giết sau 20 s)");
    }
    kq
}

fn chay_mot_lan(args: &[&str]) -> (Option<i32>, String, String, bool) {
    // thư mục nhà GIẢ cố định: nhà mới tinh làm lần chạy đầu treo (đo tay), các lần sau thoát ~2 s
    let nha = std::env::temp_dir().join("kiem11_nha_co_dinh");
    let _ = std::fs::create_dir_all(&nha);
    let mut con = Command::new(env!("CARGO_BIN_EXE_xuong-app"))
        .args(args)
        .env("USERPROFILE", &nha)
        .env("HOME", &nha)
        .env("XUONG_XEM_AN_CUA_SO", "1")
        .env("XUONG_GOI", goi_trong())
        .env("XUONG_XEM_THOAT_SAU", "30k")
        .env("XUONG_XEM_DT", "1/60")
        .env("XUONG_XEM_KHONG_VSYNC", "1") // cửa sổ ẩn + vsync = treo
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("không chạy được xuong-app");
    let han = Instant::now() + Duration::from_secs(20);
    let mut treo = false;
    while con.try_wait().unwrap().is_none() {
        if Instant::now() > han {
            let _ = con.kill(); // chỉ tiến trình do test này mở
            treo = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let o = con.wait_with_output().unwrap();
    (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned(), treo)
}

#[test]
fn doi_so_tran_glb_vrm_ma_2_va_help_het_tep_glb() {
    for t in ["x.glb", "x.vrm", "X.GLB", "C:\\a b\\x.VRM"] {
        let (ma, _o, e) = chay_app(&[t]);
        println!("[dot11] xuong-app {t}: mã {ma:?}, stderr {e:?}");
        assert_eq!(ma, Some(2), "{t}");
        assert!(e.contains("xuong-app") && e.contains("xuong-xem"), "thông báo thiếu: {e}");
    }
    let (ma, o, _e) = chay_app(&["--help"]);
    assert_eq!(ma, Some(0));
    assert!(!o.contains("[tệp.glb]") && !o.contains(".glb]"), "--help còn [tệp.glb]: {o}");
    assert!(o.contains("--mo"), "{o}");
}

#[test]
fn doi_so_tep_du_an_tran_nhu_mo() {
    for t in ["x.xuong.json", "X.XUONG.JSON", "D:\\a b\\x.xuong.json"] {
        let a = doi_so(&[t.to_string()]);
        let b = doi_so(&["--mo".to_string(), t.to_string()]);
        assert_eq!(a, b, "{t}");
        assert!(a.loi.is_none() && a.glb.is_none() && a.du_an.is_some());
    }
    // chạy thật (cửa sổ ẩn): tệp không có → vào bảng lỗi, vẫn chạy/thoát giống `--mo`
    let (m1, _, e1) = chay_app(&["--gia", "khong_co_dau.xuong.json"]);
    let (m2, _, e2) = chay_app(&["--gia", "--mo", "khong_co_dau.xuong.json"]);
    println!("[dot11] bare: {m1:?} {e1:?}; --mo: {m2:?} {e2:?}");
    assert_eq!((m1, m2), (Some(0), Some(0)), "cả hai phải thoát sạch (mã 0)");
    assert_ne!(m1, Some(2), "tệp dự án trần không được bị từ chối như .glb");
}
