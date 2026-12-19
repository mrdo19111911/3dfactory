//! KIEM-1.4 — báo đáp án cũ (`xuong-kiem vang-cu`): so mã băm file nguồn ghi trong `_mo_ta.tep_nguon`
//! của `xuong/vang/<mien>/<ca>.npz` với file Python hiện tại.
//! Tiêu chuẩn pass KIEM-1.4: sửa 1 byte file Python nguồn → liệt kê đúng các ca bị ảnh hưởng; không đổi → 0 ca.
//! `_mo_ta.tep_nguon` = `[{duong_dan, kich_thuoc, bam}]`, `bam` = `"sha256=<hex> md5=<hex>"` (xem `vang_py/chung.py`).
//! Chỉ so SHA-256 (có mặt ở mọi ca); md5 không cần. Tốc độ: chỉ đọc mục `_mo_ta.npy` trong zip (không nạp cả npz),
//! mỗi file nguồn băm đúng một lần dù nhiều ca dùng chung.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::kieu::{CaCu, LoiKiem, ThongKeVang};
use crate::sha256;

/// Một mục `tep_nguon` đã đọc: đường dẫn như ghi, băm sha256 cũ.
struct MucNguon {
    duong_dan: String,
    sha_cu: String,
}

/// Lấy phần `sha256=<hex>` trong chuỗi `bam` (hoặc cả chuỗi nếu là 64 ký tự hex trần).
fn sha_trong(bam: &str) -> Option<String> {
    let la_hex = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    bam.split_whitespace()
        .find_map(|t| t.strip_prefix("sha256=").or(Some(t).filter(|t| la_hex(t))))
        .filter(|h| la_hex(h))
        .map(str::to_ascii_lowercase)
}

/// Đọc `_mo_ta` của một npz (chỉ mục đó) → danh sách nguồn. `Ok(None)` = ca không có `_mo_ta` / không có `tep_nguon`.
fn doc_nguon(npz: &Path) -> Result<Option<Vec<MucNguon>>, LoiKiem> {
    let sai = |m: String| LoiKiem::DinhDang { nguon: npz.display().to_string(), mo_ta: m };
    let f = std::fs::File::open(npz).map_err(|loi| LoiKiem::Io { duong: npz.to_path_buf(), loi })?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| sai(format!("zip: {e}")))?;
    let mut b = Vec::new();
    match z.by_name("_mo_ta.npy") {
        Ok(mut m) => std::io::Read::read_to_end(&mut m, &mut b).map_err(|e| sai(format!("đọc _mo_ta: {e}")))?,
        Err(_) => return Ok(None),
    };
    let chuoi = xuong_npz::npy::doc_npy(&b).and_then(|m| m.mot_chuoi()).map_err(|e| sai(format!("_mo_ta: {e}")))?;
    let j: serde_json::Value = serde_json::from_str(&chuoi).map_err(|e| sai(format!("_mo_ta không phải JSON: {e}")))?;
    let Some(ds) = j.get("tep_nguon").and_then(|t| t.as_array()) else { return Ok(None) };
    let mut ra = Vec::new();
    for m in ds {
        let dd = m.get("duong_dan").and_then(|x| x.as_str());
        let sha = m.get("bam").and_then(|x| x.as_str()).and_then(sha_trong);
        if let (Some(d), Some(s)) = (dd, sha) {
            ra.push(MucNguon { duong_dan: d.to_string(), sha_cu: s });
        }
    }
    Ok(Some(ra))
}

/// KIEM-1.4: duyệt `goc/vang/*/*.npz`, kèm thống kê. Đường dẫn nguồn tương đối tính từ cha của `goc`.
/// Ca lỗi định dạng npz → `Err` nêu tên file (golden hỏng là lỗi thật). Không có thư mục `vang` → rỗng.
pub fn quet(goc: &Path) -> Result<(Vec<CaCu>, ThongKeVang), LoiKiem> {
    let (mut ra, mut tk) = (Vec::new(), ThongKeVang::default());
    let vang = goc.join("vang");
    if !vang.is_dir() {
        return Ok((ra, tk));
    }
    let du_an = std::path::absolute(goc).ok().and_then(|g| g.parent().map(Path::to_path_buf)).unwrap_or_default();
    let ds_dir = |p: &Path| -> Result<Vec<PathBuf>, LoiKiem> {
        let io = |loi| LoiKiem::Io { duong: p.to_path_buf(), loi };
        let mut v = Vec::new();
        for m in std::fs::read_dir(p).map_err(io)? {
            v.push(m.map_err(io)?.path());
        }
        v.sort();
        Ok(v)
    };
    let mut nho: HashMap<PathBuf, Option<String>> = HashMap::new();
    for mien in ds_dir(&vang)?.into_iter().filter(|p| p.is_dir()) {
        let ten_mien = mien.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        for npz in ds_dir(&mien)?.into_iter().filter(|p| p.extension().is_some_and(|e| e == "npz")) {
            tk.so_ca += 1;
            let Some(nguon) = doc_nguon(&npz)? else {
                tk.so_khong_mo_ta += 1;
                continue;
            };
            let ca = npz.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            for m in nguon {
                let duong = du_an.join(&m.duong_dan);
                let moi = nho.entry(duong.clone()).or_insert_with(|| sha256::bam_tep(&duong).ok());
                if moi.as_deref() != Some(m.sha_cu.as_str()) {
                    ra.push(CaCu { mien: ten_mien.clone(), ca: ca.clone(), tep_nguon: m.duong_dan, bam_cu: m.sha_cu, bam_moi: moi.clone() });
                }
            }
        }
    }
    tk.so_tep_bam = nho.len();
    Ok((ra, tk))
}

/// KIEM-1.4: như [`quet`] nhưng chỉ trả danh sách `CaCu` (mỗi ca × mỗi file nguồn có băm khác hoặc file mất).
pub fn vang_cu(goc: &Path) -> Result<Vec<CaCu>, LoiKiem> {
    quet(goc).map(|(ds, _)| ds)
}

/// KIEM-1.4: băm một file, trả hex chữ thường. `kieu` = `"sha256"`; `"md5"` chưa hỗ trợ (không cần: mọi ca đều có sha256).
pub fn bam_tep(duong: &Path, kieu: &str) -> Result<String, LoiKiem> {
    match kieu {
        "sha256" => sha256::bam_tep(duong).map_err(|loi| LoiKiem::Io { duong: duong.to_path_buf(), loi }),
        k => Err(LoiKiem::ThamSo(format!("kiểu băm '{k}' chưa hỗ trợ (chỉ sha256)"))),
    }
}

/// KIEM-1.4: bảng chữ `miền/ca  file nguồn  (đổi|mất)`, dòng cuối `n ca cũ` (n = số ca khác nhau).
pub fn in_ca_cu(ds: &[CaCu]) -> String {
    let mut ra = String::new();
    let mut ca = std::collections::BTreeSet::new();
    for c in ds {
        ra.push_str(&format!("{}/{}  {}  ({})\n", c.mien, c.ca, c.tep_nguon, if c.bam_moi.is_some() { "đổi" } else { "mất" }));
        ca.insert((&c.mien, &c.ca));
    }
    ra.push_str(&format!("{} ca cũ\n", ca.len()));
    ra
}

#[cfg(test)]
#[path = "dap_an_thu.rs"]
mod thu;
