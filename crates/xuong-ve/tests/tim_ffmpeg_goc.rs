//! Test tác giả: tìm ffmpeg theo gốc `xuong` (hàm thuần, gốc giả trong thư mục tạm; không đổi thư mục hiện hành).
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use xuong_ve::quay_video::{cac_goc_ung_vien, tim_ffmpeg, tim_trong_goc};

fn tao(goc: &Path, con: &str, ten: &str) -> PathBuf {
    let bin = goc.join("ngoai").join("ffmpeg").join(con).join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let f = bin.join(if cfg!(windows) { format!("{ten}.exe") } else { ten.to_string() });
    std::fs::write(&f, b"x").unwrap();
    f
}

fn tam(ten: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xuong_tim_ffmpeg_{ten}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn chon_thu_muc_con_dau_theo_ten_co_du_file() {
    let g = tam("a");
    std::fs::create_dir_all(g.join("ngoai/ffmpeg/aaa-rong/bin")).unwrap(); // thiếu file → bỏ qua
    let b = tao(&g, "bbb", "ffmpeg");
    tao(&g, "ccc", "ffmpeg");
    tao(&g, "bbb", "ffprobe");
    assert_eq!(tim_trong_goc("ffmpeg", &[g.clone()]), Some(b));
    assert!(tim_trong_goc("ffprobe", &[g.clone()]).is_some());
    let _ = std::fs::remove_dir_all(&g);
}

#[test]
fn goc_thu_tu_bien_roi_exe_roi_manifest() {
    let g = tam("b");
    let exe = g.join("target/debug/deps/x.exe");
    tao(&g, "v", "ffmpeg");
    let v = cac_goc_ung_vien(Some(OsStr::new("/bien")), Some(&exe), Path::new("/m"));
    assert_eq!(v[0], PathBuf::from("/bien"));
    assert_eq!(v[1], g);
    assert!(v[2].ends_with("..") && v.len() == 3);
    let khong = cac_goc_ung_vien(None, None, Path::new("/m"));
    assert_eq!(khong.len(), 1);
    let _ = std::fs::remove_dir_all(&g);
}

#[test]
fn goc_that_tim_ra_khi_khong_dat_bien() {
    if std::env::var_os("XUONG_FFMPEG").is_some() {
        return;
    }
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if tim_trong_goc("ffmpeg", &[goc]).is_some() {
        let f = tim_ffmpeg().expect("ngoai/ffmpeg có mà tim_ffmpeg() không ra");
        println!("[tim_ffmpeg] {}", f.display());
    }
}
