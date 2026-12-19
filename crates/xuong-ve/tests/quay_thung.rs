//! Dãy ảnh thủng phải bị từ chối trước khi gọi ffmpeg (XEM-7.3). Không cần ffmpeg thật: đường ffmpeg giả chỉ
//! cần là một file có sẵn, vì kiểm dãy chạy trước khi chạy chương trình.
use std::path::Path;
use xuong_ve::quay_video::ghep_video_bang;

#[test]
fn day_anh_thung_bi_tu_choi() {
    let thu_muc = std::env::temp_dir().join(format!("xuong_quay_thung_{}", std::process::id()));
    std::fs::create_dir_all(&thu_muc).unwrap();
    for i in [1, 2, 4, 5] {
        std::fs::write(thu_muc.join(format!("anh_{i:05}.png")), b"x").unwrap();
    }
    let gia = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let ra = thu_muc.join("ra.mp4");
    let e = ghep_video_bang(Some(&gia), &thu_muc, 30.0, &ra).unwrap_err();
    assert!(e.contains("anh_00003.png") && e.contains("thủng"), "lỗi phải nêu ảnh thiếu: {e}");
    assert!(!ra.exists());
    let _ = std::fs::remove_dir_all(&thu_muc);
}
