//! Test tác giả GD-9.2 — plugin Rust `khung_rs.nguoi` và luồng `luong/nguoi_khung.toml` (nguồn: NGƯỜI GIẢ, tầng giả):
//! - luồng thật `nguoi_khung.toml` (dùng `khung_rs.nguoi`) chạy ra GLB (crate gltf đọc được, có hoạt ảnh), VRM (kiem-vrm 0 lỗi)
//!   và báo cáo JSON có cảnh báo "người giả";
//! - tham số sai → mã 2 và không ra tệp; `dong_tac=nghi` không hoạt ảnh; `phu=0` bớt xương phụ; `dang_mesh=web` chạy;
//! - plugin Python `khung` vẫn có mặt song song (luồng `nguoi_khung_py.toml` kiểm hợp lệ); chạy Python thật chỉ khi đặt
//!   `XUONG_THU_PYTHON=1` (đọc dữ liệu Antonia mặc định của bo_xuong, ~10 s, 13 MB).
mod tac_gia_chung;

use std::path::{Path, PathBuf};
use tac_gia_chung::*;

fn goc_xuong() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn kiem_vrm_loi(duong: &Path) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(&std::fs::read(duong).unwrap())
        .into_iter()
        .filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi)
        .map(|l| format!("{l:?}"))
        .collect()
}

/// `xuong chay khung_rs.nguoi` với thư mục ra riêng; trả (output, thư mục).
fn chay_nguoi(ten: &str, ts: &[&str]) -> (std::process::Output, PathBuf) {
    let thu = thu_muc(ten);
    let (m, v, b) = (thu.join("m.glb"), thu.join("v.vrm"), thu.join("b.json"));
    let ra = [format!("mesh={}", m.display()), format!("vrm={}", v.display()), format!("bao_cao={}", b.display())];
    let mut a: Vec<&str> = vec!["chay", "khung_rs.nguoi"];
    ra.iter().for_each(|r| a.extend(["--ra", r]));
    ts.iter().for_each(|t| a.extend(["--ts", t]));
    (xuong(&a, Some(&thu)), thu)
}

fn bao_cao(thu: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(thu.join("b.json")).unwrap()).unwrap()
}

#[test]
fn luong_nguoi_khung_that_ra_glb_va_vrm() {
    let luong = goc_xuong().join("luong").join("nguoi_khung.toml");
    let text = std::fs::read_to_string(&luong).unwrap();
    assert!(text.lines().any(|d| d.trim_start().starts_with("dung = \"khung_rs.nguoi\"")), "luồng phải dùng khung_rs.nguoi");
    assert!(!text.lines().any(|d| d.trim_start().starts_with("dung") && d.contains("khung.nguoi")), "không còn bước dùng khung.nguoi (Python)");
    let thu = thu_muc("luong");
    // LUÔN truyền --ra: mặc định ra `luong/ra/nguoi_khung/` là dữ liệu của test khác, không được ghi đè.
    let o = xuong(&["luong", luong.to_str().unwrap(), "--ra", thu.to_str().unwrap()], None);
    assert_eq!(ma(&o), 0, "{} {}", chu(&o.stdout), chu(&o.stderr));
    let (nut, skin, hoat) = doc_gltf(&thu.join("nguoi_khung.glb"));
    assert!(nut > 10 && skin == 1 && hoat == 1, "nút {nut} skin {skin} hoạt ảnh {hoat} (đi bộ phải có 1)");
    let loi = kiem_vrm_loi(&thu.join("nguoi_khung.vrm"));
    assert!(loi.is_empty(), "kiem-vrm: {loi:?}");
    doc_gltf(&thu.join("nguoi_khung.vrm"));
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(thu.join("nguoi_khung.json")).unwrap()).unwrap();
    assert!(j["canh_bao_nguon"].as_str().unwrap().contains("NGƯỜI GIẢ"), "{j}");
}

#[test]
fn bao_cao_noi_ro_tang_gia_va_dem_xuong() {
    let (o, thu) = chay_nguoi("bao_cao", &[]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let j = bao_cao(&thu);
    assert!(j["canh_bao_nguon"].as_str().unwrap().contains("NGƯỜI GIẢ"), "{j}");
    assert!(j["nguon"].as_str().unwrap().starts_with("giả"));
    assert_eq!(j["phu"], true);
    assert!(j["so_xuong"].as_u64().unwrap() > 54, "phải có xương phụ: {j}");
    assert_eq!(j["co_chuyen_dong"], true);
    assert!(chu(&o.stdout).contains("khung_rs.nguoi xong") || chu(&o.stdout).contains("xương"), "{}", chu(&o.stdout));
}

#[test]
fn bien_the_tham_so() {
    let (o, thu) = chay_nguoi("nghi", &["dong_tac=nghi"]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert_eq!(doc_gltf(&thu.join("m.glb")).2, 0, "nghỉ → không hoạt ảnh");
    let (o, thu_khong_phu) = chay_nguoi("khong_phu", &["phu=0"]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let (o2, thu_phu) = chay_nguoi("co_phu", &["phu=1"]);
    assert_eq!(ma(&o2), 0, "{}", chu(&o2.stderr));
    assert!(bao_cao(&thu_khong_phu)["so_xuong"].as_u64() < bao_cao(&thu_phu)["so_xuong"].as_u64());
    assert!(kiem_vrm_loi(&thu_khong_phu.join("v.vrm")).is_empty());
    let (o, thu) = chay_nguoi("web", &["dang_mesh=web", "k=8"]);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    assert_eq!(bao_cao(&thu)["dang_mesh"], "web");
    doc_gltf(&thu.join("m.glb"));
}

#[test]
fn tham_so_sai_ma_2_va_khong_ra_tep() {
    for ts in [
        vec!["k=6"],
        vec!["phu=2"],
        vec!["dong_tac=nhay_mua"],
        vec!["thanh=khong_co_thanh_nay=1"],
        vec!["thanh=loi_cu_phap"],
        vec!["ha_tay=abc"],
        vec!["dang_mesh=vrm"],
        vec!["du_lieu=khong_co_tep.npz"],
    ] {
        let (o, thu) = chay_nguoi("sai", &ts);
        assert_eq!(ma(&o), 2, "{ts:?}: {}", chu(&o.stderr));
        assert!(chu(&o.stderr).starts_with("xuong:"), "{ts:?}: phải báo lỗi: {}", chu(&o.stderr));
        for t in ["m.glb", "v.vrm", "b.json"] {
            assert!(!thu.join(t).exists(), "{ts:?}: không được ra {t}");
        }
    }
}

#[test]
fn plugin_python_khung_van_co_mat_song_song() {
    let g = goc_xuong();
    let plugins = g.join("plugins");
    let o = xuong(&["--plugins", plugins.to_str().unwrap(), "plugin"], None);
    assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
    let ds = chu(&o.stdout);
    assert!(ds.contains("khung_rs") && ds.lines().any(|d| d.trim_start().starts_with("khung ") || d.trim_start().starts_with("khung\t") || d.trim_start() == "khung"), "{ds}");
    let o = xuong(&["--plugins", plugins.to_str().unwrap(), "luong", g.join("luong").join("nguoi_khung_py.toml").to_str().unwrap(), "--kiem"], None);
    assert_eq!(ma(&o), 0, "{} {}", chu(&o.stdout), chu(&o.stderr));
    assert!(chu(&o.stdout).contains("nguoi"), "{}", chu(&o.stdout));
    if std::env::var("XUONG_THU_PYTHON").as_deref() == Ok("1") {
        let thu = thu_muc("python");
        let (m, b) = (thu.join("p.glb"), thu.join("p.json"));
        let o = xuong(&["--plugins", plugins.to_str().unwrap(), "chay", "khung.nguoi", "--ra", &format!("mesh={}", m.display()), "--ra", &format!("bao_cao={}", b.display())], None);
        assert_eq!(ma(&o), 0, "{}", chu(&o.stderr));
        doc_gltf(&m);
    }
}

#[test]
fn luong_in_thuong_hien_canh_bao_nguoi_gia() {
    let luong = goc_xuong().join("luong").join("nguoi_khung.toml");
    let thu = thu_muc("luong_canh_bao");
    let o = xuong(&["luong", luong.to_str().unwrap(), "--ra", thu.to_str().unwrap()], None);
    assert_eq!(ma(&o), 0, "{} {}", chu(&o.stdout), chu(&o.stderr));
    let c = chu(&o.stdout);
    assert!(c.contains("cảnh báo") && c.contains("GIẢ"), "bản in thường phải có cảnh báo người giả: {c}");
}
