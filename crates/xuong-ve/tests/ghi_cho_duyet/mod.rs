//! Ghi ảnh ứng viên chờ duyệt: CHỈ ghi khi tệp chưa có (không bao giờ ghi đè bản người dùng đang duyệt).
//! Ảnh của lần chạy này luôn được ghi vào `kiem/anh_moi/tam/<ten>.png` (ghi đè thoải mái, đây là ảnh tạm).
#![allow(dead_code)]

use std::path::PathBuf;

use xuong_ve::kieu::AnhRgba8;

/// `ten` = tên tệp có đuôi `.png` trong `kiem/anh_moi/cho_duyet/`. Trả `true` nếu vừa tạo mới, `false` nếu đã có (không đụng).
pub fn ghi_cho_duyet(ten: &str, a: &AnhRgba8) -> bool {
    let goc = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi");
    let png = xuong_anh::png::ghi_png(a).unwrap();
    let tam = goc.join("tam");
    std::fs::create_dir_all(&tam).unwrap();
    std::fs::write(tam.join(ten), &png).unwrap();
    let cd = goc.join("cho_duyet");
    std::fs::create_dir_all(&cd).unwrap();
    match std::fs::OpenOptions::new().write(true).create_new(true).open(cd.join(ten)) {
        Ok(mut f) => {
            std::io::Write::write_all(&mut f, &png).unwrap();
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => false,
        Err(e) => panic!("không ghi được ảnh chờ duyệt {ten}: {e}"),
    }
}
