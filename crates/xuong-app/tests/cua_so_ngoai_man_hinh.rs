//! Đường cửa sổ THẬT (hiện, mặt vẽ + present thật) đặt ngoài mọi màn hình (`XUONG_XEM_NGOAI_MAN_HINH=1`):
//! chạy exe 20 s, đòi mã thoát 0 (trước đây Vulkan mất thiết bị → panic egui-wgpu renderer.rs:1095).
//! Chạy: `cargo test -p xuong-app --offline --test cua_so_ngoai_man_hinh -- --ignored`.
use std::path::Path;
use std::process::Command;

/// Thư mục gói TRỐNG có thật cho exe con (`XUONG_GOI`): không đọc `xuong/goi/` của người dùng.
fn goi_trong() -> std::path::PathBuf {
    let p = std::env::temp_dir().join("xuong_goi_trong_kiem");
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
#[ignore = "mở cửa sổ thật (ngoài màn hình) 20 s, cần GPU"]
fn cua_so_that_ngoai_man_hinh_song_20s() {
    let nguon = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../newcharmorph/du_lieu/antonia_e.npz");
    let mut lenh = Command::new(env!("CARGO_BIN_EXE_xuong-app"));
    if nguon.exists() {
        lenh.arg("--nguon").arg(&nguon);
    } else {
        lenh.arg("--gia");
    }
    let ra = lenh.env("XUONG_GOI", goi_trong()).env("XUONG_XEM_NGOAI_MAN_HINH", "1").env("XUONG_XEM_THOAT_SAU", "20").env_remove("XUONG_XEM_AN_CUA_SO").output().expect("chạy xuong-app");
    let loi = String::from_utf8_lossy(&ra.stderr);
    assert!(ra.status.success(), "mã {:?}\n{loi}", ra.status.code());
    assert!(!loi.contains("MẤT THIẾT BỊ") && !loi.contains("panicked"), "{loi}");
}
