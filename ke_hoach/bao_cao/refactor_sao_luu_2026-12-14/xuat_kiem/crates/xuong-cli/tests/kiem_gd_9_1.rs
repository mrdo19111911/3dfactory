//! Kiểm độc lập GD-9.1 (đợt 9): chạy bản dựng thật `xuong`, KHÔNG cửa sổ, KHÔNG mạng, dữ liệu GIẢ.
//! Đối kháng: đích có sẵn, `--dang` lạ, đuôi mâu thuẫn, vào không có/hỏng/rỗng, dự án thiếu nguồn, `--k` lạ,
//! đường dẫn có dấu cách + tiếng Việt, hai tiến trình cùng đích, không để tệp tạm. Thư mục thử: nhiệt thời (tự dọn).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

fn xuong(args: &[&str], cwd: Option<&Path>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_xuong"));
    c.args(args).env_remove("XUONG_NGUON_MAC_DINH").env_remove("XUONG_GOC");
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    c.output().expect("chạy được xuong")
}

fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem9_cli_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn ma(o: &Output) -> i32 {
    o.status.code().unwrap_or(-1)
}
fn chu(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}
fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// Mọi tệp trong thư mục (tên) — để khẳng định không còn `.tam`.
fn ten_tep(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn glb_doc_duoc(p: &Path) -> (usize, usize) {
    let (g, _b, _i) = gltf::import_slice(std::fs::read(p).expect("tệp phải có")).expect("crate gltf phải import được");
    (g.nodes().count(), g.skins().count())
}

fn loi_vrm(p: &Path) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(&std::fs::read(p).unwrap())
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .map(|l| format!("{l:?}"))
        .collect()
}

#[test]
fn ba_dang_xuat_doc_lai_duoc() {
    let d = thu("ba_dang");
    for dang in ["glb", "vrm", "web"] {
        let ra = d.join(format!("n.{}", if dang == "vrm" { "vrm" } else { "glb" }));
        let ra = if dang == "web" { d.join("w.glb") } else { ra };
        let o = xuong(&["xuat", "--dang", dang, "gia", s(&ra)], None);
        assert_eq!(ma(&o), 0, "{dang}: {}", chu(&o.stderr));
        let (nut, skin) = glb_doc_duoc(&ra);
        assert!(nut > 10 && skin >= 1, "{dang}: nút {nut} skin {skin}");
        if dang == "vrm" {
            assert!(loi_vrm(&ra).is_empty(), "kiem-vrm: {:?}", loi_vrm(&ra));
        }
    }
    assert_eq!(ten_tep(&d), ["n.glb", "n.vrm", "w.glb"], "không để tệp tạm");
}

#[test]
fn dich_co_san_khong_ghi_de_moi_dang() {
    let d = thu("co_san");
    for (dang, ten) in [("glb", "a.glb"), ("vrm", "a.vrm"), ("web", "w.glb")] {
        let cu = d.join(ten);
        std::fs::write(&cu, b"BYTE-CU-NGUYEN").unwrap();
        let o = xuong(&["xuat", "--dang", dang, "gia", s(&cu)], None);
        assert_eq!(ma(&o), 2, "{dang}: {}", chu(&o.stderr));
        assert_eq!(std::fs::read(&cu).unwrap(), b"BYTE-CU-NGUYEN", "{dang}: byte cũ phải nguyên");
    }
    assert_eq!(ten_tep(&d).len(), 3, "không có .tam: {:?}", ten_tep(&d));
    // đích là THƯ MỤC → cũng không ghi (đã tồn tại)
    let th = d.join("la_thu_muc.glb");
    std::fs::create_dir(&th).unwrap();
    assert_eq!(ma(&xuong(&["xuat", "--dang", "glb", "gia", s(&th)], None)), 2);
}

#[test]
fn dang_la_va_duoi_mau_thuan() {
    let d = thu("dang");
    for dang in ["fbx", "GLBX", "", "glb,vrm"] {
        let ra = d.join("x.glb");
        let o = xuong(&["xuat", "--dang", dang, "gia", s(&ra)], None);
        assert_eq!(ma(&o), 2, "--dang `{dang}`: {}", chu(&o.stderr));
        assert!(!ra.exists());
    }
    assert_eq!(ten_tep(&d).len(), 0);
    // đuôi mâu thuẫn: ghi nhận cách xử lý. Chấp nhận: từ chối (mã 2) HOẶC ghi đúng dạng của --dang. Không chấp nhận: lỗi 1/sập.
    let ra = d.join("mau_thuan.vrm");
    let o = xuong(&["xuat", "--dang", "glb", "gia", s(&ra)], None);
    let kq = format!("ma={} ra_ton_tai={} stderr={}", ma(&o), ra.exists(), chu(&o.stderr).trim());
    std::fs::write(d.join("ghi_nhan.txt"), &kq).unwrap();
    assert!(ma(&o) == 2 || ma(&o) == 0, "{kq}");
    if ma(&o) == 0 {
        let vl = loi_vrm(&ra);
        // --dang glb mà ra .vrm: khẳng định nội dung đúng là GLB (không có khối VRMC_vrm)
        let txt = String::from_utf8_lossy(&std::fs::read(&ra).unwrap()).into_owned();
        assert!(!txt.contains("VRMC_vrm"), "đuôi .vrm nhưng --dang glb: nội dung phải là GLB. {vl:?}");
    }
    let (_, ghi) = (0, std::fs::read_to_string(d.join("ghi_nhan.txt")).unwrap());
    let _ = std::fs::create_dir_all(r"D:\single-person-v4\xuong\kiem\anh_moi\kiem_dot9");
    let _ = std::fs::write(r"D:\single-person-v4\xuong\kiem\anh_moi\kiem_dot9\gd_9_1_duoi_mau_thuan.txt", ghi);
}

#[test]
fn dau_vao_khong_co_hong_rong() {
    let d = thu("vao");
    let ra = d.join("o.glb");
    let r = s(&ra);
    let rong_npz = d.join("rong.npz");
    let hong_npz = d.join("hong.npz");
    let rong_json = d.join("rong.xuong.json");
    let hong_json = d.join("hong.xuong.json");
    std::fs::write(&rong_npz, b"").unwrap();
    std::fs::write(&hong_npz, b"khong phai zip").unwrap();
    std::fs::write(&rong_json, b"").unwrap();
    std::fs::write(&hong_json, b"{\"phien_ban\": ").unwrap();
    let khong = d.join("khong_co.npz");
    for (vao, mong) in [(s(&khong), vec![2]), (s(&rong_npz), vec![1, 2]), (s(&hong_npz), vec![1, 2]), (s(&rong_json), vec![1, 2]), (s(&hong_json), vec![1, 2]), (s(&d), vec![2])] {
        let o = xuong(&["xuat", "--dang", "glb", vao, r, "--gia"], None);
        assert!(mong.contains(&ma(&o)), "vào `{vao}`: mã {} {}", ma(&o), chu(&o.stderr));
        assert!(!chu(&o.stderr).is_empty() && !chu(&o.stderr).contains("panicked"), "{vao}: {}", chu(&o.stderr));
        assert!(!ra.exists(), "{vao}: lỗi thì không ra tệp");
    }
    assert_eq!(ten_tep(&d).len(), 4, "không để tệp tạm: {:?}", ten_tep(&d));
}

#[test]
fn tep_du_an_can_nguon_hoac_gia() {
    let d = thu("du_an");
    let da = d.join("a.xuong.json");
    xuong_app::tep::luu(&xuong_app::kieu::DuAn::default(), &da).unwrap();
    let ra = d.join("o.glb");
    let o = xuong(&["xuat", "--dang", "glb", s(&da), s(&ra)], None);
    assert_eq!(ma(&o), 2, "thiếu --nguon/--gia: {}", chu(&o.stderr));
    assert!(chu(&o.stderr).contains("nguồn") && !ra.exists());
    let o = xuong(&["xuat", "--dang", "glb", s(&da), s(&ra), "--gia"], None);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert!(glb_doc_duoc(&ra).0 > 10);
    // --nguon trỏ tệp không có → 2
    let ra2 = d.join("o2.glb");
    let o = xuong(&["xuat", "--dang", "glb", s(&da), s(&ra2), "--nguon", s(&d.join("khong.npz"))], None);
    assert_eq!(ma(&o), 2, "{}", chu(&o.stderr));
    assert!(!ra2.exists());
}

#[test]
fn k_la() {
    let d = thu("k");
    for (dang, k, ok) in [("glb", "abc", false), ("glb", "300", false), ("glb", "-1", false), ("glb", "", false), ("glb", "4", true), ("glb", "5", false), ("web", "8", true), ("web", "6", false), ("vrm", "0", true)] {
        let ra = d.join(format!("k_{dang}_{k}.{}", if dang == "vrm" { "vrm" } else { "glb" }));
        let o = xuong(&["xuat", "--dang", dang, "--k", k, "gia", s(&ra)], None);
        let m = ma(&o);
        assert!([0, 1, 2].contains(&m), "{dang} k={k}: mã {m}");
        assert_eq!(m == 0, ok, "{dang} --k {k}: mã {m} {}", chu(&o.stderr));
        assert_eq!(ra.exists(), ok, "{dang} --k {k}: tệp ra");
    }
    assert!(ten_tep(&d).iter().all(|t| !t.ends_with(".tam")), "{:?}", ten_tep(&d));
}

#[test]
fn duong_dan_dau_cach_tieng_viet() {
    let d = thu("duong dan có dấu").join("thư mục con có cách");
    std::fs::create_dir_all(&d).unwrap();
    let ra = d.join("người đẹp số 1.glb");
    let o = xuong(&["xuat", "--dang", "glb", "gia", s(&ra)], None);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert!(glb_doc_duoc(&ra).0 > 10);
    // đường dẫn tương đối từ cwd có dấu cách
    let o = xuong(&["xuat", "--dang", "vrm", "gia", "bản vrm.vrm"], Some(&d));
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert!(loi_vrm(&d.join("bản vrm.vrm")).is_empty());
    // thư mục đích không có → lỗi, không sập
    let o = xuong(&["xuat", "--dang", "glb", "gia", s(&d.join("khong_co_thu_muc").join("x.glb"))], None);
    assert!([1, 2].contains(&ma(&o)), "mã {}: {}", ma(&o), chu(&o.stderr));
    assert!(!chu(&o.stderr).contains("panicked"));
}

#[test]
fn hai_tien_trinh_cung_dich_dung_mot_thang() {
    for lan in 0..3 {
        let d = thu("song_song");
        let ra = d.join("x.glb");
        let con: Vec<_> = (0..3)
            .map(|_| Command::new(env!("CARGO_BIN_EXE_xuong")).args(["xuat", "--dang", "glb", "gia", s(&ra)]).env_remove("XUONG_NGUON_MAC_DINH").stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap())
            .collect();
        let kq: Vec<Output> = con.into_iter().map(|c| c.wait_with_output().unwrap()).collect();
        let ma_tat: Vec<i32> = kq.iter().map(ma).collect();
        let thang = ma_tat.iter().filter(|m| **m == 0).count();
        assert_eq!(thang, 1, "lần {lan}: mã {ma_tat:?} stderr {:?}", kq.iter().map(|o| chu(&o.stderr)).collect::<Vec<_>>());
        assert!(ma_tat.iter().all(|m| *m == 0 || *m == 2), "kẻ thua phải thoát 2 (đã có): {ma_tat:?}");
        assert!(glb_doc_duoc(&ra).0 > 10, "tệp thắng phải nguyên vẹn");
        assert_eq!(ten_tep(&d), ["x.glb"], "lần {lan}: không để tệp tạm");
    }
}

#[test]
fn lenh_cu_va_kiem_van_chay() {
    let d = thu("cu");
    assert_eq!(ma(&xuong(&["plugin"], Some(&d))), 0);
    assert_eq!(ma(&xuong(&["xuat", "--help"], None)), 0);
    assert_eq!(ma(&xuong(&["kiem", "--help"], None)), 0);
    assert_eq!(ma(&xuong(&["kiem", "khong-co-lenh"], None)), 2);
    // `kiem cong --muc <ID không có>` chạy tới xuong-kiem (không cần cargo): mã 2 hoặc 1, không sập
    let goc = Path::new(r"D:\single-person-v4\xuong");
    let o = xuong(&["kiem", "cong", "--muc", "KHONG-CO-9.9", "--goc", s(goc)], Some(&d));
    assert!([1, 2].contains(&ma(&o)), "mã {} {}", ma(&o), chu(&o.stdout));
}

/// Đợt 10: `--dang` mâu thuẫn đuôi → mã 2 "mâu thuẫn"; `--dang web x.glb` hợp lệ; đuôi hoa `X.GLB`; tên thiết bị Windows
/// → mã 2 nhanh (< 5 s) và không tạo tệp; đuôi `.VRM` + `--dang vrm`.
#[test]
fn dot10_dang_mau_thuan_duoi_hoa_va_ten_thiet_bi() {
    let d = thu("dot10");
    let ra = d.join("x.vrm");
    let o = xuong(&["xuat", "--dang", "glb", "gia", s(&ra)], None);
    assert_eq!(ma(&o), 2, "{}", chu(&o.stderr));
    assert!(chu(&o.stderr).contains("mâu thuẫn"), "phải nêu 'mâu thuẫn': {}", chu(&o.stderr));
    assert!(!ra.exists());
    let o = xuong(&["xuat", "--dang", "vrm", "gia", s(&d.join("y.glb"))], None);
    assert_eq!(ma(&o), 2, "{}", chu(&o.stderr));
    let w = d.join("w.glb");
    let o = xuong(&["xuat", "--dang", "web", "gia", s(&w)], None);
    assert_eq!(ma(&o), 0, "web x.glb: {}", chu(&o.stderr));
    glb_doc_duoc(&w);
    for (dang, ten) in [("glb", "X.GLB"), ("vrm", "V.VRM"), ("glb", "m.GlB")] {
        let p = d.join(ten);
        let o = xuong(&["xuat", "--dang", dang, "gia", s(&p)], None);
        assert_eq!(ma(&o), 0, "{ten}: {}", chu(&o.stderr));
        glb_doc_duoc(&p);
    }
    for ten in ["AUX.glb", "con.glb", "NUL.tar.glb", "COM1.vrm", "LPT9 .glb", "aux..glb"] {
        let t0 = std::time::Instant::now();
        let o = xuong(&["xuat", "gia", &format!("{}\\{ten}", s(&d))], None);
        assert_eq!(ma(&o), 2, "{ten}: mã {} {}", ma(&o), chu(&o.stderr));
        assert!(t0.elapsed().as_secs() < 5, "{ten} chậm {:?}", t0.elapsed());
    }
    let ds = ten_tep(&d);
    assert!(ds.iter().all(|n| !n.ends_with(".tam") && !n.to_lowercase().starts_with("aux") && !n.to_lowercase().starts_with("con.")), "{ds:?}");
}
