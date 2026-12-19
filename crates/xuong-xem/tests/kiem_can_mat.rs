//! Kiểm độc lập đợt 14 cho máy quay cận mặt: (1) hàm thuần chiếu đầu qua `nhin_chieu` ở nhiều khung/cỡ/lệch/suy biến,
//! lệnh máy quay sau `CanMat`; (2) exe debug cửa sổ ẩn: can_mat tất định, góc lạ, góc cũ trùng byte ảnh chuẩn cũ.
//! In số đo ra stdout (chạy với --nocapture để ghi log). Không đụng target/release.
use glam::{Vec3, Vec4};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use xuong_xem::kieu::LenhCam;
use xuong_xem::ve::may_quay::MayQuay;

type Hop = (Vec3, Vec3);

fn hop_nguoi(cao: f32, d: Vec3) -> Hop {
    (Vec3::new(-0.24 * cao, 0.0, -0.12 * cao) + d, Vec3::new(0.24 * cao, cao, 0.12 * cao) + d)
}

/// Chiếu điểm → (ndc x, ndc y, ndc z) hoặc None nếu sau máy.
fn chieu(m: &MayQuay, p: Vec3) -> Option<Vec3> {
    let q = m.nhin_chieu() * Vec4::new(p.x, p.y, p.z, 1.0);
    (q.w > 0.0).then(|| Vec3::new(q.x / q.w, q.y / q.w, q.z / q.w))
}

/// 8 góc hộp đầu (nửa rộng = nua_rong × cao đầu, sâu 0,6 cao đầu) → (ndc x lớn nhất, ndc y lớn nhất, ndc z nhỏ nhất, lớn nhất).
fn do_dau(m: &MayQuay, hop: Hop, nua_rong: f32) -> Option<(f32, f32, f32, f32)> {
    let dau = (hop.1.y - hop.0.y) * 0.13;
    let (cx, cz) = ((hop.0.x + hop.1.x) * 0.5, (hop.0.z + hop.1.z) * 0.5);
    let (mut ax, mut ay, mut zmin, mut zmax) = (0f32, 0f32, f32::MAX, f32::MIN);
    for i in 0..8 {
        let p = Vec3::new(cx + if i & 1 == 0 { -1.0 } else { 1.0 } * nua_rong * dau, hop.1.y - if i & 2 == 0 { 0.0 } else { dau }, cz + if i & 4 == 0 { -1.0 } else { 1.0 } * 0.3 * dau);
        let n = chieu(m, p)?;
        (ax, ay, zmin, zmax) = (ax.max(n.x.abs()), ay.max(n.y.abs()), zmin.min(n.z), zmax.max(n.z));
    }
    Some((ax, ay, zmin, zmax))
}

const TI_LE: [(&str, f32); 5] = [("16:9", 16.0 / 9.0), ("4:3", 4.0 / 3.0), ("1:1", 1.0), ("9:16", 9.0 / 16.0), ("1.6", 1.6)];

#[test]
fn dau_vao_khung_nhieu_ti_le_cao_va_lech() {
    let mut hong = vec![];
    for (ten, tl) in TI_LE {
        for cao in [0.5, 1.7, 2.5, 100.0, 0.001] {
            for d in [Vec3::ZERO, Vec3::new(1000.0, -1000.0, 1000.0), Vec3::new(-1000.0, 1000.0, -1000.0)] {
                if cao == 0.001 && d != Vec3::ZERO {
                    continue; // 1 mm ở 1000 m: f32 không đủ (ghi riêng ở dưới)
                }
                let hop = hop_nguoi(cao, d);
                let m = MayQuay::can_mat(hop, tl);
                let r = do_dau(&m, hop, 0.325).expect("đầu sau máy");
                println!("DO {ten} cao={cao} lech={d}: |x|max={:.3} |y|max={:.3} z={:.5}..{:.5}", r.0, r.1, r.2, r.3);
                if !(r.0 <= 1.0 && r.1 <= 1.0 && r.2 >= 0.0 && r.3 <= 1.0) {
                    hong.push(format!("{ten} cao={cao} lech={d}: {r:?}"));
                }
            }
        }
    }
    assert!(hong.is_empty(), "đầu bị cắt: {hong:#?}");
}

#[test]
fn mot_mm_lech_1000m_ghi_nhan() {
    let hop = hop_nguoi(0.001, Vec3::splat(1000.0));
    let m = MayQuay::can_mat(hop, 1.6);
    let r = do_dau(&m, hop, 0.375);
    println!("DO 1mm@1000m: {r:?} nhin_chieu_huu_han={}", m.nhin_chieu().is_finite());
    assert!(m.nhin_chieu().is_finite());
}

#[test]
fn near_far_bao_duoc_dau_gom_hop_sau() {
    // hộp rất sâu theo z (tay chìa ra trước 1 m): mũi nằm ở z = tâm + sâu/2
    for sau in [0.2, 0.5, 1.0, 2.0] {
        let hop = (Vec3::new(-0.3, 0.0, -sau * 0.5), Vec3::new(0.3, 1.7, sau * 0.5));
        let m = MayQuay::can_mat(hop, 1.6);
        let (gan, xa) = m.gan_xa();
        let mui = Vec3::new(0.0, 1.7 - 0.065 * 1.7, 0.1); // mũi/mặt ≈ 0,1 m trước tâm hộp... tâm z = 0
        let kc_mui = (m.mat() - mui).length();
        println!("DO sau={sau}: gan={gan:.4} xa={xa:.2} khoang_mui={kc_mui:.4}");
        assert!(gan < kc_mui && kc_mui < xa, "mũi bị cắt near/far (sau={sau})");
    }
}

#[test]
fn hop_dang_chu_t_doi_xung_va_lech() {
    let t = (Vec3::new(-1.0, 0.0, -0.1), Vec3::new(1.0, 1.7, 0.1));
    let m = MayQuay::can_mat(t, 1.6);
    assert!(m.tam.x.abs() < 1e-6, "T đối xứng: tâm x phải 0");
    let r = do_dau(&m, t, 0.375).unwrap();
    println!("DO chu T doi xung: {r:?}");
    assert!(r.0 <= 1.0 && r.1 <= 1.0);
    // một tay dang sang +x: hộp lệch 0,6 m, tâm x không còn là mặt → ghi nhận GIỚI HẠN (không assert)
    let le = (Vec3::new(-0.3, 0.0, -0.1), Vec3::new(1.5, 1.7, 0.1));
    let r2 = do_dau(&MayQuay::can_mat(le, 1.6), le, 0.0);
    println!("DO GIOI HAN 1 tay dang: mat o x=0 (hop tam x=0.6) -> |x|max ndc cua diem x=hop.tam: {r2:?}");
    let m2 = MayQuay::can_mat(le, 1.6);
    let mat_that = chieu(&m2, Vec3::new(0.0, 1.7 - 0.065 * 1.7, 0.0)).unwrap();
    println!("DO GIOI HAN: mat that (x=0) o ndc x={:.3} ({})", mat_that.x, if mat_that.x.abs() <= 1.0 { "con trong khung" } else { "RA NGOAI KHUNG" });
}

#[test]
fn suy_bien_khong_panic() {
    let n = f32::NAN;
    let xau: Vec<Hop> = vec![
        (Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        (Vec3::new(0.0, -5.0, 0.0), Vec3::new(1.0, -6.0, 1.0)),
        (Vec3::new(n, 0.0, 0.0), Vec3::ONE),
        (Vec3::ZERO, Vec3::new(1.0, f32::INFINITY, 1.0)),
        (Vec3::new(f32::NEG_INFINITY, 0.0, 0.0), Vec3::ONE),
        (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 1.0)), // chỉ min.x > max.x
    ];
    for h in xau {
        for tl in [1.6, 0.0, -1.0, n, f32::INFINITY] {
            let m = MayQuay::can_mat(h, tl);
            assert!(m.nhin_chieu().is_finite(), "hop {h:?} ti_le {tl}: ma trận không hữu hạn");
            assert!(m.tam.is_finite() && m.khoang_cach.is_finite() && m.khoang_cach > 0.0);
            let (g, x) = m.gan_xa();
            assert!(g > 0.0 && x > g, "gan/xa {g} {x}");
        }
    }
}

#[test]
fn hop_khong_lo_ghi_nhan_so_voi_vua_khung() {
    let h = (Vec3::splat(-f32::MAX), Vec3::splat(f32::MAX));
    let mut v = MayQuay::default();
    v.vua_khung(h);
    println!("DO hop f32::MAX: can_mat huu han={} | vua_khung (cu) huu han={}", MayQuay::can_mat(h, 1.6).nhin_chieu().is_finite(), v.nhin_chieu().is_finite());
}

fn bang(m: &MayQuay) -> (Vec3, f32, f32, f32, f32, f32) {
    (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh, m.ti_le)
}

#[test]
fn lenh_sau_can_mat_van_chay_va_ve_dung_goc_cu() {
    let hop = hop_nguoi(1.7, Vec3::new(3.0, 0.0, -2.0));
    for lenh in [LenhCam::Truoc, LenhCam::Ben, LenhCam::Sau, LenhCam::VuaKhung] {
        let mut a = MayQuay::default();
        a.ti_le = 1.3;
        a.lenh(lenh, hop); // đường cũ: không qua cận mặt
        let mut b = MayQuay::default();
        b.ti_le = 1.3;
        b.lenh(LenhCam::CanMat, hop);
        b.lenh(lenh, hop);
        // VuaKhung giữ hướng nhìn hiện có: sau CanMat hướng = 0/0 = giống máy mặc định → trùng
        assert_eq!(bang(&a), bang(&b), "{lenh:?} sau CanMat khác đường cũ");
    }
    let mut m = MayQuay::default();
    m.lenh(LenhCam::CanMat, hop);
    let (k0, t0) = (m.khoang_cach, m.tam);
    m.xoay(100.0, 30.0);
    assert!(m.huong != 0.0 && m.nghieng != 0.0, "xoay không tác dụng sau CanMat");
    m.phong(3.0);
    assert!(m.khoang_cach < k0, "phóng vào không tác dụng");
    m.doi(10.0, 10.0, 400.0);
    assert!(m.tam != t0, "dời không tác dụng");
    assert!(m.nhin_chieu().is_finite());
    assert_eq!(m.ti_le, 1.6, "CanMat không được đổi ti_le");
    m.lenh(LenhCam::Truoc, hop);
    assert_eq!((m.huong, m.nghieng), (0.0, 0.0));
}

// ---- phần exe ----
fn chay(bien: &[(&str, &str)], glb: Option<&Path>, ra: &Path) -> Option<(i32, String)> {
    let _ = std::fs::remove_file(ra);
    let mut c = Command::new(env!("CARGO_BIN_EXE_xuong-xem"));
    for (k, _) in std::env::vars() {
        if k.starts_with("XUONG_XEM_") {
            c.env_remove(k);
        }
    }
    c.env("XUONG_XEM_AN_CUA_SO", "1").env("XUONG_XEM_KHONG_VSYNC", "1").env("XUONG_XEM_AN_BANG", "1").env("XUONG_XEM_DT", "1/60");
    c.env("XUONG_XEM_GIAY", "0.25").env("XUONG_XEM_THOAT_SAU", "10k").env("XUONG_XEM_CHUP", ra);
    c.stdout(Stdio::null()).stderr(Stdio::piped());
    for (k, v) in bien {
        c.env(format!("XUONG_XEM_{k}"), v);
    }
    if let Some(g) = glb {
        c.arg(g);
    }
    let mut con = c.spawn().expect("không chạy được xuong-xem");
    let den = Instant::now() + Duration::from_secs(120);
    let ma = loop {
        match con.try_wait().unwrap() {
            Some(st) => break st.code().unwrap_or(-1),
            None if Instant::now() > den => {
                let _ = con.kill(); // chỉ tiến trình do test này mở
                panic!("quá hạn 120 s");
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    };
    let mut s = String::new();
    if let Some(mut e) = con.stderr.take() {
        use std::io::Read;
        let _ = e.read_to_string(&mut s);
    }
    ra.exists().then_some((ma, s))
}

fn goc_xuong() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tam(t: &str) -> PathBuf {
    std::env::temp_dir().join(format!("kiem14_{}_{t}.bmp", std::process::id()))
}

#[test]
fn exe_can_mat_tat_dinh_goc_la_va_goc_cu_trung_anh_chuan() {
    let (a, b, t, la, khong) = (tam("a"), tam("b"), tam("t"), tam("la"), tam("khong"));
    let co = ("CO", "640x400");
    if chay(&[co, ("GOC", "truoc")], None, &t).is_none() {
        return println!("BỎ QUA: không có GPU/ống dẫn hình");
    }
    let (ma_a, _) = chay(&[co, ("GOC", "can_mat")], None, &a).expect("can_mat không ra ảnh");
    chay(&[co, ("GOC", "CAN_MAT")], None, &b).expect("CAN_MAT không ra ảnh");
    assert_eq!(ma_a, 0);
    let (da, db, dt) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap(), std::fs::read(&t).unwrap());
    assert_eq!(da, db, "hai lần can_mat (một lần viết hoa) không trùng byte");
    assert_ne!(da, dt, "can_mat = góc trước");
    // giá trị lạ: xử lý như `xau_la` (cảnh báo, bỏ biến → như không đặt GOC)
    let (ma_la, err) = chay(&[co, ("GOC", "can_mat2")], None, &la).expect("can_mat2 không ra ảnh");
    let (_, err_x) = chay(&[co, ("GOC", "xau_la")], None, &tam("la2")).unwrap();
    chay(&[co], None, &khong).unwrap();
    println!("DO can_mat2: ma={ma_la} stderr={:?} | xau_la stderr={:?}", err.trim(), err_x.trim());
    assert_eq!(ma_la, 0);
    assert!(err.contains("XUONG_XEM_GOC") && err_x.contains("XUONG_XEM_GOC"), "thiếu cảnh báo nêu tên biến");
    assert_eq!(std::fs::read(&la).unwrap(), std::fs::read(&khong).unwrap(), "can_mat2 không như không đặt GOC");
    // góc cũ: trùng byte ảnh chuẩn cũ (kiem/anh_chuan/xem, lệnh trong LENH.md)
    let chuan = goc_xuong().join("kiem/anh_chuan/xem");
    let nguoi = goc_xuong().join("luong/ra/nguoi_khung/nguoi_khung.glb");
    let mut lech = vec![];
    for (ten, goc, glb) in [("xem_gia_truoc", "truoc", None), ("xem_gia_ben", "ben", None), ("xem_nguoi_truoc", "truoc", Some(&nguoi)), ("xem_nguoi_ben", "ben", Some(&nguoi))] {
        if glb.is_some_and(|g| !g.exists()) {
            continue;
        }
        let ra = tam(ten);
        chay(&[co, ("GOC", goc)], glb.map(|p| p.as_path()), &ra).expect("không ra ảnh");
        let moi = std::fs::read(&ra).unwrap();
        let cu = std::fs::read(chuan.join(format!("{ten}.bmp"))).unwrap();
        println!("DO {ten}: {}", if moi == cu { "TRÙNG BYTE" } else { "LỆCH" });
        if moi != cu {
            lech.push(ten);
        }
        let _ = std::fs::remove_file(ra);
    }
    assert!(lech.is_empty(), "ảnh chuẩn cũ lệch: {lech:?}");
    // ảnh để người kiểm xem (PNG), model giả và người khung
    let ra = goc_xuong().join("kiem/anh_moi/kiem_dot14");
    let _ = std::fs::create_dir_all(&ra);
    let png = |ten: &str, goc: &str, glb: Option<&Path>| {
        let p = ra.join(ten);
        chay(&[("CO", "640x400"), ("GOC", goc)], glb, &p).expect("không ra png");
    };
    png("can_mat_gia.png", "can_mat", None);
    png("truoc_gia.png", "truoc", None);
    if nguoi.exists() {
        png("can_mat_nguoi_khung.png", "can_mat", Some(&nguoi));
        png("truoc_nguoi_khung.png", "truoc", Some(&nguoi));
    }
    for p in [a, b, t, la, khong, tam("la2")] {
        let _ = std::fs::remove_file(p);
    }
}
