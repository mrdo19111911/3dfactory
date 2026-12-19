//! Gốc dự án dùng chung cho test và công cụ.

use std::path::{Path, PathBuf};

/// Gốc dự án (thư mục chứa `xuong/`, `newcharmorph/`...).
///
/// Thứ tự ưu tiên: (1) biến môi trường `SP4_GOC` (`var_os`, không kiểm rỗng); (2) ba tầng trên
/// `CARGO_MANIFEST_DIR` của crate này (`xuong/crates/xuong-vang` → gốc dự án).
///
/// Lưu ý: chỉ dùng trong test/công cụ (dev-dependency), vì đường dự phòng dựa vào
/// `CARGO_MANIFEST_DIR` lúc biên dịch. Khác nghĩa với `XUONG_GOC` (thư mục `xuong/`) và
/// `XUONG_VANG` (thư mục golden, xem [`crate::nap`]).
pub fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Một test duy nhất đụng biến môi trường (tránh đua giữa các test song song).
    #[test]
    fn goc_du_an_uu_tien_sp4_goc_roi_manifest() {
        let cu = std::env::var_os("SP4_GOC");
        std::env::remove_var("SP4_GOC");
        let dung_tay = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        assert_eq!(goc_du_an(), dung_tay);
        std::env::set_var("SP4_GOC", "/da/dat/goc");
        assert_eq!(goc_du_an(), PathBuf::from("/da/dat/goc"));
        match cu {
            Some(v) => std::env::set_var("SP4_GOC", v),
            None => std::env::remove_var("SP4_GOC"),
        }
    }
}
