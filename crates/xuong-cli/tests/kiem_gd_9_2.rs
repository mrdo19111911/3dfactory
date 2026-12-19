//! Kiểm độc lập GD-9.2 (đợt 9): luồng `luong/nguoi_khung.toml` (dùng `khung_rs.nguoi`) chạy bằng bản dựng thật của `xuong`.
//! LUÔN `--ra <thư mục tạm>`: thư mục mặc định `luong/ra/nguoi_khung/` là dữ liệu test của crate khác, không ghi vào.
//! Dữ liệu GIẢ (người VRM giả, TẦNG GIẢ). Plugin Python `khung`: chỉ kiểm cấu trúc (`--kiem`), KHÔNG chạy Python.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};
use xuong_app::kieu::DuAn;
use xuong_app::xuat_cli::{self, DangCli, NguonCli};

const GOC: &str = r"D:\single-person-v4\xuong";

fn xuong(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xuong")).args(args).current_dir(cwd).env_remove("XUONG_NGUON_MAC_DINH").env_remove("XUONG_GOC").output().unwrap()
}
fn thu(ten: &str) -> PathBuf {
    static DEM: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!("kiem9_luong_{}_{}_{ten}", std::process::id(), DEM.fetch_add(1, Ordering::Relaxed)));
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
fn luong() -> String {
    format!(r"{GOC}\luong\nguoi_khung.toml")
}
fn loi_vrm(byte: &[u8]) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(byte).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).map(|l| format!("{l:?}")).collect()
}
fn chay(ten: &str, them: &[&str]) -> (Output, PathBuf) {
    let d = thu(ten);
    let l = luong();
    let mut a = vec!["luong", l.as_str(), "--ra", d.to_str().unwrap()];
    a.extend_from_slice(them);
    (xuong(&a, Path::new(GOC)), d)
}
fn json(d: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(d.join("nguoi_khung.json")).unwrap()).unwrap()
}

#[test]
fn luong_ra_glb_vrm_bao_cao_ghi_tang_gia() {
    let (o, d) = chay("chinh", &[]);
    assert_eq!(ma(&o), 0, "{} {}", chu(&o.stdout), chu(&o.stderr));
    let (g, _, _) = gltf::import_slice(std::fs::read(d.join("nguoi_khung.glb")).unwrap()).expect("GLB đọc được");
    assert!(g.nodes().count() > 10 && g.skins().count() == 1 && g.animations().count() == 1);
    let vrm = std::fs::read(d.join("nguoi_khung.vrm")).unwrap();
    assert!(loi_vrm(&vrm).is_empty(), "kiem-vrm: {:?}", loi_vrm(&vrm));
    gltf::import_slice(&vrm).expect("VRM cũng là glTF hợp lệ");
    let j = json(&d);
    assert!(j["canh_bao_nguon"].as_str().unwrap().contains("GIẢ"), "báo cáo phải ghi tầng giả: {j}");
    assert!(j["nguon"].as_str().unwrap().contains("tầng giả"));
    // chế độ chữ thường KHÔNG in van_ban của bước (cảnh báo tầng giả chỉ ở json) → ghi nhận ở biên bản; chế độ --json có:
    let (oj, _) = chay("json", &["--json"]);
    assert!(chu(&oj.stdout).contains("cảnh báo"), "--json phải có cảnh báo tầng giả: {}", chu(&oj.stdout));
    assert!(j["so_xuong"].as_u64().unwrap() > 54 && j["phu"] == true);
    let mut ten: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    ten.sort();
    assert_eq!(ten, ["_nhap", "nguoi_khung.glb", "nguoi_khung.json", "nguoi_khung.vrm"], "không tệp lạ/tệp .tam");
}

#[test]
fn tham_so_xau_ma_2_khong_ra_tep() {
    for them in [vec!["--bien", "k=5"], vec!["--bien", "k=0"], vec!["--bien", "dong_tac=khong_co"], vec!["--bien", "du_lieu=khong_co.npz"], vec!["--bien", "phu=yes"], vec!["--bien", "thanh=khong_co_thanh=1"], vec!["--bien", "thanh=x=NaN"]] {
        let (o, d) = chay("xau", &them);
        assert_eq!(ma(&o), 2, "{them:?}: {} {}", chu(&o.stdout), chu(&o.stderr));
        assert!(chu(&o.stderr).contains("khung_rs.nguoi") || chu(&o.stderr).contains("xuong:"), "{them:?}: {}", chu(&o.stderr));
        for t in ["nguoi_khung.glb", "nguoi_khung.vrm", "nguoi_khung.json"] {
            assert!(!d.join(t).exists(), "{them:?}: lỗi mà vẫn ra {t}");
        }
    }
}

#[test]
fn du_lieu_tro_tep_hong_roi_hoac_la_thu_muc() {
    let d0 = thu("hong");
    let hong = d0.join("hong.npz");
    let rong = d0.join("rong.npz");
    std::fs::write(&hong, b"day khong phai zip").unwrap();
    std::fs::write(&rong, b"").unwrap();
    for tep in [hong.as_path(), rong.as_path(), d0.as_path()] {
        let (o, d) = chay("du_lieu", &["--bien", &format!("du_lieu={}", tep.to_str().unwrap())]);
        assert!([1, 2].contains(&ma(&o)), "{}: mã {} {}", tep.display(), ma(&o), chu(&o.stderr));
        assert!(!chu(&o.stderr).contains("panicked") && !chu(&o.stderr).is_empty(), "{}", chu(&o.stderr));
        assert!(!d.join("nguoi_khung.glb").exists() && !d.join("nguoi_khung.vrm").exists(), "lỗi thì không ra tệp");
    }
}

#[test]
fn bien_the_dong_tac_nghi_phu_0_va_web() {
    let (o, d) = chay("nghi", &["--bien", "dong_tac=nghi", "--bien", "phu=0", "--bien", "k=4"]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let j = json(&d);
    assert_eq!((j["co_chuyen_dong"].as_bool(), j["so_xuong"].as_u64()), (Some(false), Some(57)));
    assert!(loi_vrm(&std::fs::read(d.join("nguoi_khung.vrm")).unwrap()).is_empty());
    let (g, _, _) = gltf::import_slice(std::fs::read(d.join("nguoi_khung.glb")).unwrap()).unwrap();
    assert_eq!(g.animations().count(), 0);
}

#[test]
fn phu_1_xuat_vrm_co_ghi_chu() {
    let nguon = xuat_cli::nguon_ghep(&NguonCli::Gia, None).unwrap();
    let mut nguoi = xuat_cli::dung_nguoi(nguon, DuAn::default()).unwrap();
    assert!(!nguoi.nhan_vat.ghi_chu.contains_key("xuong_phu") && nguoi.nhan_vat.khung.so_xuong() == 57, "ghi_chu {:?} so_xuong {}", nguoi.nhan_vat.ghi_chu.keys().collect::<Vec<_>>(), nguoi.nhan_vat.khung.so_xuong());
    nguoi.nhan_vat = xuong_phu::cau_hinh::them_mac_dinh(&nguoi.nhan_vat).unwrap();
    let so_phu_xuong = nguoi.nhan_vat.khung.so_xuong();
    assert!(so_phu_xuong > 57, "người giả 57 xương + phụ mặc định → {so_phu_xuong} (174 chỉ có với nhân vật thật 54+120: không nạp ở đây)");
    assert!(nguoi.nhan_vat.ghi_chu.contains_key("xuong_phu"));
    let kq = xuat_cli::xuat_byte(DangCli::Vrm, &nguoi, 0, None).expect("VRM 174 xương phải xuất được");
    assert!(loi_vrm(&kq.byte).is_empty(), "{:?}", loi_vrm(&kq.byte));
    // thiếu ghi chú → lỗi có kiểu, không xuất âm thầm gãy bậc
    nguoi.nhan_vat.ghi_chu.remove("xuong_phu");
    let e = xuat_cli::xuat_byte(DangCli::Vrm, &nguoi, 0, None).unwrap_err();
    assert!(e.to_string().contains("xuong_phu"), "{e}");
    // luồng thật cũng báo 174
    let (o, d) = chay("phu1", &["--bien", "phu=1"]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert_eq!(json(&d)["so_xuong"].as_u64(), Some(so_phu_xuong as u64));
}

#[test]
fn plugin_python_khung_con_dang_ky_chi_kiem_cau_truc() {
    let g = Path::new(GOC);
    let pl = g.join("plugins");
    let o = xuong(&["--plugins", pl.to_str().unwrap(), "plugin"], g);
    let ds = chu(&o.stdout);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let co_khung = ds.lines().any(|d| d.split_whitespace().next() == Some("khung"));
    assert!(co_khung && ds.contains("khung_rs"), "{ds}");
    let l = g.join("luong").join("nguoi_khung_py.toml");
    let o = xuong(&["--plugins", pl.to_str().unwrap(), "luong", l.to_str().unwrap(), "--kiem"], g);
    assert_eq!(ma(&o), 0, "{} {}", chu(&o.stdout), chu(&o.stderr));
    // luồng mới kiểm hợp lệ, chỉ 1 bước
    let o = xuong(&["luong", &luong(), "--kiem"], g);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stdout));
    assert!(chu(&o.stdout).contains("1 bước"), "{}", chu(&o.stdout));
}

#[test]
fn doi_luong_khong_pha_du_lieu_cua_crate_khac() {
    // Dữ liệu mà test crate khác đọc: luong/ra/nguoi_khung/nguoi_khung.glb phải còn nguyên (không bị test này ghi đè).
    let p = Path::new(GOC).join(r"luong\ra\nguoi_khung\nguoi_khung.glb");
    let m = std::fs::metadata(&p).expect("tệp dữ liệu mà test xuong-xem/xuong-glb đọc");
    let tuoi = std::time::SystemTime::now().duration_since(m.modified().unwrap()).unwrap().as_secs();
    assert!(m.len() > 10_000_000 && tuoi > 3600, "tệp dữ liệu bị ghi mới trong 1 giờ qua? len {} tuổi {tuoi}s", m.len());
}

/// Đợt 10: bản in THƯỜNG (không `--json`) của `xuong luong` có dòng cảnh báo người giả.
#[test]
fn dot10_ban_in_thuong_co_canh_bao_nguoi_gia() {
    let (o, _) = chay("in_thuong", &[]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let (out, err) = (chu(&o.stdout), chu(&o.stderr));
    let tat_ca = format!("{out}\n{err}");
    let dong = tat_ca.lines().find(|l| l.contains("cảnh báo") && (l.contains("GIẢ") || l.contains("giả")));
    assert!(dong.is_some(), "bản in thường thiếu dòng cảnh báo người giả:\n{tat_ca}");
    assert!(!out.trim_start().starts_with('{'), "bản in thường không phải JSON");
}
