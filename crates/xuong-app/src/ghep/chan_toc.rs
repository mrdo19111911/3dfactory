//! Mức nền chân tóc theo kiểu (P-4): tệp `chan_toc.toml` nằm CẠNH tệp danh mục tóc (`toc_tep/chan_toc.toml`), nạp cùng
//! danh mục (`ung_dung_chay::dung_app`) rồi đi kèm `BangTocTep::chan_toc` qua kênh tới kho tóc.
//! ```toml
//! dich_mm = 50.0     # mục tiêu lúc sinh bảng (app không dùng)
//! [muc]              # id kiểu → mm, hữu hạn, trong −60..=80
//! mh_long01 = 25.7
//! ```
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// Tên tệp, cạnh tệp danh mục.
pub const TEN_TEP: &str = "chan_toc.toml";
/// Khoảng hợp lệ của một mục (mm).
pub const KHOANG: std::ops::RangeInclusive<f64> = -60.0..=80.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tep {
    #[serde(default)]
    #[allow(dead_code)]
    dich_mm: Option<f64>,
    #[serde(default)]
    muc: BTreeMap<String, f64>,
}

/// Bảng mức nền: id → mm.
pub type BangChanToc = HashMap<String, f32>;

/// Đường `chan_toc.toml` cạnh tệp danh mục `danh_muc`.
pub fn duong(danh_muc: &Path) -> PathBuf {
    danh_muc.with_file_name(TEN_TEP)
}

/// Đọc nội dung: (bảng, lỗi). Mục không hữu hạn / ngoài `KHOANG` ⇒ bỏ RIÊNG mục đó + một dòng lỗi; tệp hỏng ⇒ rỗng + lỗi.
pub fn doc(noi_dung: &str) -> (BangChanToc, Vec<String>) {
    let t: Tep = match xuong_goi::doc_toml(noi_dung) {
        Ok(t) => t,
        Err(e) => return (BangChanToc::new(), vec![e]),
    };
    let (mut b, mut loi) = (BangChanToc::new(), Vec::new());
    for (id, mm) in t.muc {
        if mm.is_finite() && KHOANG.contains(&mm) {
            b.insert(id, mm as f32);
        } else {
            loi.push(format!("mức nền \"{id}\" = {mm} không hữu hạn hoặc ngoài −60..=80 mm: bỏ mục này"));
        }
    }
    (b, loi)
}

/// Đọc tệp `p`: thiếu ⇒ bảng rỗng + một dòng nhật ký; lỗi trả về để app ghi (mỗi lỗi một dòng, kèm đường).
pub fn doc_tep(p: &Path) -> (BangChanToc, Vec<String>) {
    let (b, loi) = match std::fs::read_to_string(p) {
        Ok(s) => doc(&s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            xuong_nhat_ky::buoc!("toc", "mức nền chân tóc {}: không có tệp, mọi kiểu nền 0 mm", p.display());
            return (BangChanToc::new(), Vec::new());
        }
        Err(e) => (BangChanToc::new(), vec![e.to_string()]),
    };
    let loi: Vec<String> = loi.into_iter().map(|e| format!("mức nền chân tóc {}: {e}", p.display())).collect();
    xuong_nhat_ky::buoc!("toc", "mức nền chân tóc {}: {} kiểu, {} lỗi", p.display(), b.len(), loi.len());
    (b, loi)
}
