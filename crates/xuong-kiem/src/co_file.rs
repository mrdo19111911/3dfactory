//! KIEM-1.8 — kiểm cỡ file/hàm theo quy ước.
//! Tiêu chuẩn pass KIEM-1.8: 6 file giả (`gia::tep_rust_gia`) báo đúng `mong_doi`; quét `xuong/crates` ≤ 2 s;
//! > 300 dòng hoặc hàm > 100 dòng = trượt (Loi), > 200 dòng = cảnh báo; `lib.rs` chỉ `pub mod`/`pub use`/`//!`.
//! Ngưỡng: [`crate::kieu::nguong`]. Đếm độ dài hàm: module con `co_tach.rs` (chỉ std, không `regex`/`syn`).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::kieu::{nguong, LoaiCo, LoiCo, LoiKiem, MucCo};

#[path = "co_tach.rs"]
mod tach;

pub use tach::ham_dai;

/// Bỏ các thuộc tính `#[…]`/`#![…]` đứng đầu dòng; trả phần còn lại (đã trim).
fn bo_thuoc_tinh(mut d: &str) -> &str {
    while d.starts_with("#[") || d.starts_with("#![") {
        let mut sau = 0i32;
        let het = d.char_indices().find(|&(_, c)| {
            sau += i32::from(c == '[') - i32::from(c == ']');
            c == ']' && sau == 0
        });
        d = het.map_or("", |(j, _)| d[j + 1..].trim_start());
    }
    d
}

/// Dòng `lib.rs` (đã trim, không rỗng, không phải chú thích): `Some(true)` = hợp lệ, `Some(false)` = mở
/// `use …` nhiều dòng, `None` = có logic.
fn dong_lib(d: &str) -> Option<bool> {
    let d = bo_thuoc_tinh(d).split("//").next().unwrap_or("").trim_end();
    if d.is_empty() {
        return Some(true);
    }
    let d = match d.strip_prefix("pub") {
        Some(r) if r.starts_with('(') => r.split_once(')').map_or("", |x| x.1).trim_start(),
        Some(r) if r.starts_with(' ') => r.trim_start(),
        _ => d,
    };
    let khai_bao = ["mod ", "use ", "extern crate "].iter().any(|t| d.starts_with(t));
    match (khai_bao, d.ends_with(';')) {
        (true, true) => Some(true),
        (true, false) if d.starts_with("use ") => Some(false),
        _ => None,
    }
}

/// Dòng đầu tiên (từ 1) của `lib.rs` có logic, nếu có.
fn dong_logic_lib(s: &str) -> Option<(usize, String)> {
    let (mut trong_khoi, mut noi_use) = (false, false);
    for (i, dong) in s.lines().enumerate() {
        let d = dong.trim();
        if trong_khoi {
            trong_khoi = !d.contains("*/");
        } else if noi_use {
            noi_use = !d.ends_with(';');
        } else if d.starts_with("/*") {
            trong_khoi = !d.contains("*/");
        } else if !d.is_empty() && !d.starts_with("//") {
            match dong_lib(d) {
                Some(hop_le) => noi_use = !hop_le,
                None => return Some((i + 1, d.chars().take(60).collect())),
            }
        }
    }
    None
}

/// KIEM-1.8: kiểm một file `.rs` từ nội dung. `duong` dùng để ghi vào `LoiCo.tep` và nhận `lib.rs`
/// (tên file cuối = `lib.rs`). Trả mọi vi phạm: QuaDong / GanTranDong / HamDai (mỗi hàm một lỗi, `dong` = dòng
/// bắt đầu hàm) / LibCoLogic (`dong` = dòng đầu tiên có logic).
pub fn kiem_tep(duong: &str, noi_dung: &str) -> Vec<LoiCo> {
    let loi = |dong, loai, muc, mo_ta| LoiCo { tep: duong.to_string(), dong, loai, muc, mo_ta };
    let mut ra = Vec::new();
    let n = noi_dung.lines().count();
    if n > nguong::TRAN_DONG {
        ra.push(loi(0, LoaiCo::QuaDong, MucCo::Loi, format!("{n} dòng > {}", nguong::TRAN_DONG)));
    } else if n > nguong::CANH_BAO_DONG {
        ra.push(loi(0, LoaiCo::GanTranDong, MucCo::CanhBao, format!("{n} dòng > {}", nguong::CANH_BAO_DONG)));
    }
    for (ten, dau, so) in ham_dai(noi_dung) {
        if so > nguong::TRAN_HAM {
            ra.push(loi(dau, LoaiCo::HamDai, MucCo::Loi, format!("hàm `{ten}` dài {so} dòng > {}", nguong::TRAN_HAM)));
        }
    }
    let la_lib = duong.rsplit(['/', '\\']).next() == Some("lib.rs");
    if let Some((dong, noi)) = dong_logic_lib(noi_dung).filter(|_| la_lib) {
        ra.push(loi(dong, LoaiCo::LibCoLogic, MucCo::Loi, format!("lib.rs có logic: `{noi}`")));
    }
    ra
}

/// Đường dẫn tương đối so với `goc`, phân cách `/`.
fn tuong_doi(goc: &Path, p: &Path) -> String {
    p.strip_prefix(goc).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// Lỗi cấp crate: thiếu `src/kieu.rs` / `src/gia.rs`.
fn kiem_crate(goc: &Path, dir: &Path, ra: &mut Vec<LoiCo>) {
    for (tep, loai) in [("kieu.rs", LoaiCo::ThieuKieu), ("gia.rs", LoaiCo::ThieuGia)] {
        if !dir.join("src").join(tep).is_file() {
            let mo_ta = format!("crate có lib.rs nhưng thiếu src/{tep}");
            ra.push(LoiCo { tep: tuong_doi(goc, dir), dong: 0, loai, muc: MucCo::CanhBao, mo_ta });
        }
    }
}

/// Duyệt đệ quy `dir`. Trong thư mục crate (có `Cargo.toml`) chỉ vào `src`, `tests`, `examples`, `benches`.
fn duyet(goc: &Path, dir: &Path, ra: &mut Vec<LoiCo>) -> Result<(), LoiKiem> {
    let io = |loi| LoiKiem::Io { duong: dir.to_path_buf(), loi };
    let mut ds: Vec<_> = fs::read_dir(dir).map_err(io)?.filter_map(Result::ok).collect();
    ds.sort_by_key(|e| e.file_name());
    let la_crate = dir.join("Cargo.toml").is_file();
    if la_crate && dir.join("src").join("lib.rs").is_file() {
        kiem_crate(goc, dir, ra);
    }
    for e in ds {
        let ten = e.file_name().to_string_lossy().into_owned();
        let Ok(kieu) = e.file_type() else { continue };
        if kieu.is_dir() {
            let bo = ten.starts_with('.') || ten.starts_with("target");
            if !bo && (!la_crate || matches!(ten.as_str(), "src" | "tests" | "examples" | "benches")) {
                duyet(goc, &e.path(), ra)?;
            }
        } else if kieu.is_file() && ten.ends_with(".rs") {
            let p = e.path();
            let byte = fs::read(&p).map_err(|loi| LoiKiem::Io { duong: p.clone(), loi })?;
            ra.extend(kiem_tep(&tuong_doi(goc, &p), &String::from_utf8_lossy(&byte)));
        }
    }
    Ok(())
}

/// KIEM-1.8: quét đệ quy mọi `*.rs` dưới `thu_muc` (bỏ `target*`, thư mục bắt đầu bằng `.`, liên kết), cộng lỗi
/// cấp crate (ThieuKieu, ThieuGia cho thư mục có `Cargo.toml` + `src/lib.rs`). Thư mục không có → `LoiKiem::Io`.
pub fn quet(thu_muc: &Path) -> Result<Vec<LoiCo>, LoiKiem> {
    let mut ra = Vec::new();
    duyet(thu_muc, thu_muc, &mut ra).map(|_| ra)
}

/// KIEM-1.8: bảng chữ `tệp:dòng  MỨC  loại  mô tả` (lỗi trước, cảnh báo sau), dòng cuối `n lỗi, m cảnh báo`.
pub fn in_loi(ds: &[LoiCo]) -> String {
    let mut v: Vec<&LoiCo> = ds.iter().collect();
    v.sort_by(|a, b| (a.muc != MucCo::Loi, &a.tep, a.dong).cmp(&(b.muc != MucCo::Loi, &b.tep, b.dong)));
    let vi_tri: Vec<String> = v.iter().map(|l| format!("{}:{}", l.tep, l.dong)).collect();
    let rong = vi_tri.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let mut s = String::new();
    for (l, vt) in v.iter().zip(&vi_tri) {
        let muc = if l.muc == MucCo::Loi { "LỖI" } else { "CẢNH BÁO" };
        let loai = serde_json::to_string(&l.loai).unwrap_or_default().replace('"', "");
        let _ = writeln!(s, "{vt:<rong$}  {muc:<8}  {loai:<13}  {}", l.mo_ta);
    }
    let n = ds.iter().filter(|l| l.muc == MucCo::Loi).count();
    let _ = writeln!(s, "{n} lỗi, {} cảnh báo", ds.len() - n);
    s
}
