//! Danh mục tóc tệp (G-3''): MỘT tệp `<SP4_GOC>/xuong/toc_tep/danh_muc.toml` khai các kiểu tóc nạp từ GLB.
//! ```toml
//! an = ["sinh_dai_thang"]          # mã KHÔNG lên bảng Tóc (dự án đang dùng vẫn dựng được)
//! [[toc]]
//! id = "mh_long01"                 # `xuong_goi::ma_hop_le`; không trùng nhau / trùng 2 kiểu cũ
//! ten = "Dài thẳng"                # bắt buộc (`xuong_goi::kiem_ten`)
//! tep = "xuong/ngoai/…/mh_long01.glb"   # tương đối từ SP4_GOC, kết thúc .glb, không ".."
//! anh = "xuong/ngoai/…/mh_long01.png"   # tuỳ chọn: ảnh nhỏ
//! dau_mau = "xuong/ngoai/…/dau.glb"     # tuỳ chọn: đầu mẫu để căn (G-5; chưa dùng)
//! tac_gia = "…"                    # tuỳ chọn
//! giay_phep = "…"                  # tuỳ chọn
//! ```
//! Thứ tự trên bảng = thứ tự trong tệp. Thuần: không đọc GLB / ảnh ở đây.
use serde::Deserialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Biến môi trường chỉ tệp danh mục khác; `0` = tắt danh mục.
pub const BIEN: &str = "XUONG_TOC_TEP";
/// Đường danh mục mặc định, tương đối từ gốc dự án.
pub const DUONG_MAC_DINH: &str = "xuong/toc_tep/danh_muc.toml";

/// Một kiểu tóc nạp từ tệp.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TocTep {
    pub id: String,
    pub ten: String,
    pub tep: String,
    #[serde(default)]
    pub anh: Option<String>,
    #[serde(default)]
    pub dau_mau: Option<String>,
    #[serde(default)]
    pub tac_gia: String,
    #[serde(default)]
    pub giay_phep: String,
}

/// Cả danh mục; `Default` = rỗng (app dựng trong test, danh mục tắt / thiếu / hỏng).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BangTocTep {
    #[serde(default)]
    pub toc: Vec<TocTep>,
    #[serde(default)]
    pub an: Vec<String>,
    /// Mức nền chân tóc theo kiểu (P-4), đọc từ `chan_toc.toml` cạnh danh mục (`ghep::chan_toc`), KHÔNG phải khoá của
    /// `danh_muc.toml`.
    #[serde(skip)]
    pub chan_toc: super::chan_toc::BangChanToc,
}

impl BangTocTep {
    pub fn tim(&self, id: &str) -> Option<&TocTep> {
        self.toc.iter().find(|t| t.id == id)
    }

    /// Mã `ma` không lên bảng Tóc.
    pub fn an(&self, ma: &str) -> bool {
        self.an.iter().any(|a| a == ma)
    }
}

/// Đường tương đối hợp lệ: không rỗng, không tuyệt đối, không ".."; `glb` = phải kết thúc `.glb`.
fn kiem_duong(id: &str, khoa: &str, d: &str, glb: bool) -> Result<(), String> {
    let loi = |vi_sao: &str| Err(format!("kiểu \"{id}\": khoá `{khoa}` = \"{d}\" {vi_sao}"));
    if d.is_empty() || d.starts_with(['/', '\\']) || d.contains(':') {
        return loi("phải là đường tương đối từ gốc dự án");
    }
    if d.split(['/', '\\']).any(|p| p == "..") {
        return loi("không được chứa \"..\"");
    }
    if glb && !d.to_ascii_lowercase().ends_with(".glb") {
        return loi("phải kết thúc .glb");
    }
    Ok(())
}

/// Đọc nội dung danh mục. Khoá lạ / id sai hoặc trùng (kể cả trùng 2 kiểu cũ) / thiếu `ten` / đường sai ⇒ lỗi một dòng.
pub fn doc(noi_dung: &str) -> Result<BangTocTep, String> {
    let b: BangTocTep = xuong_goi::doc_toml(noi_dung)?;
    let cu: Vec<&str> = xuong_toc::kieu::NGUON_TOC_DA_CHOT.iter().map(super::toc_that::id_cua).collect();
    let mut da_co = HashSet::new();
    for t in &b.toc {
        let id = t.id.as_str();
        if !xuong_goi::ma_hop_le(id) {
            return Err(format!("id \"{id}\" không hợp lệ (chỉ a-z, 0-9, _)"));
        }
        if !da_co.insert(id) {
            return Err(format!("id \"{id}\" bị trùng"));
        }
        if cu.contains(&id) {
            return Err(format!("id \"{id}\" trùng kiểu tóc có sẵn"));
        }
        xuong_goi::kiem_ten(&t.ten).map_err(|e| format!("kiểu \"{id}\": {e}"))?;
        kiem_duong(id, "tep", &t.tep, true)?;
        if let Some(a) = &t.anh {
            kiem_duong(id, "anh", a, false)?;
        }
        if let Some(d) = &t.dau_mau {
            kiem_duong(id, "dau_mau", d, true)?;
        }
    }
    Ok(b)
}

/// Đọc tệp danh mục `duong`: thiếu tệp ⇒ rỗng, không lỗi; đọc / phân tích hỏng ⇒ rỗng + lỗi một dòng.
pub fn doc_tep(duong: &Path) -> (BangTocTep, Option<String>) {
    let kq = match std::fs::read_to_string(duong) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (BangTocTep::default(), None),
        Err(e) => Err(e.to_string()),
        Ok(s) => doc(&s),
    };
    match kq {
        Ok(b) => (b, None),
        Err(e) => (BangTocTep::default(), Some(format!("danh mục tóc {}: {e}", duong.display()))),
    }
}

/// Tệp danh mục dùng với gốc dự án `goc`: `XUONG_TOC_TEP` (`0` = tắt ⇒ None), vắng ⇒ `goc/DUONG_MAC_DINH`.
pub fn duong(goc: &Path) -> Option<PathBuf> {
    match std::env::var_os(BIEN).filter(|v| !v.is_empty()) {
        Some(v) if v == "0" => None,
        Some(v) => Some(PathBuf::from(v)),
        None => Some(goc.join(DUONG_MAC_DINH)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOP_LE: &str = r#"
an = ["sinh_dai_thang", "sinh_bui_cao"]

[[toc]]
id = "mh_long01"
ten = "Dài thẳng"
tep = "xuong/ngoai/makehuman_toc/glb/mh_long01.glb"
anh = "xuong/ngoai/makehuman_toc/glb/mh_long01.png"
tac_gia = "A"
giay_phep = "CC0-1.0"

[[toc]]
id = "mh_bob"
ten = "Ngang vai"
tep = "xuong/ngoai/mh_bob.GLB"
dau_mau = "xuong/ngoai/dau_mh.glb"
"#;

    fn loi(s: &str) -> String {
        doc(s).expect_err(s)
    }

    fn mot(dong: &str) -> String {
        format!("[[toc]]\nid = \"mh_a\"\nten = \"A\"\n{dong}\n")
    }

    #[test]
    fn hop_le_giu_thu_tu() {
        let b = doc(HOP_LE).unwrap();
        assert_eq!(b.toc.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["mh_long01", "mh_bob"]);
        assert_eq!(b.an, ["sinh_dai_thang", "sinh_bui_cao"]);
        assert_eq!(b.toc[0].anh.as_deref(), Some("xuong/ngoai/makehuman_toc/glb/mh_long01.png"));
        assert_eq!((b.toc[0].tac_gia.as_str(), b.toc[0].giay_phep.as_str()), ("A", "CC0-1.0"));
        assert_eq!((b.toc[1].anh.as_deref(), b.toc[1].tac_gia.as_str()), (None, ""));
        assert_eq!((b.toc[0].dau_mau.as_deref(), b.toc[1].dau_mau.as_deref()), (None, Some("xuong/ngoai/dau_mh.glb")));
        assert!(b.an("sinh_bui_cao") && !b.an("mh_long01"));
        assert_eq!(b.tim("mh_bob").map(|t| t.ten.as_str()), Some("Ngang vai"));
    }

    #[test]
    fn rong_la_bang_rong() {
        assert_eq!(doc("").unwrap(), BangTocTep::default());
        assert_eq!(doc("# chỉ chú thích\n").unwrap(), BangTocTep::default());
    }

    #[test]
    fn khoa_la() {
        assert!(loi("la = 1").contains("la"), "{}", loi("la = 1"));
        let e = loi(&mot("tep = \"a.glb\"\nmau = 1"));
        assert!(e.contains("mau") && !e.contains('\n'), "{e}");
    }

    #[test]
    fn id_trung_va_sai() {
        let hai = format!("{}{}", mot("tep = \"a.glb\""), mot("tep = \"b.glb\""));
        assert!(loi(&hai).contains("trùng"), "{}", loi(&hai));
        let cu = "[[toc]]\nid = \"white_hair_arraged_to_one_side_with_bones\"\nten = \"A\"\ntep = \"a.glb\"\n";
        assert!(loi(cu).contains("có sẵn"), "{}", loi(cu));
        let hoa = "[[toc]]\nid = \"Mh-A\"\nten = \"A\"\ntep = \"a.glb\"\n";
        assert!(loi(hoa).contains("không hợp lệ"), "{}", loi(hoa));
    }

    #[test]
    fn duong_sai() {
        assert!(loi(&mot("tep = \"xuong/a.obj\"")).contains(".glb"));
        assert!(loi(&mot("tep = \"xuong/../a.glb\"")).contains(".."));
        assert!(loi(&mot("tep = \"a.glb\"\nanh = \"..\\\\a.png\"")).contains(".."));
        assert!(loi(&mot("tep = \"C:/a.glb\"")).contains("tương đối"));
        assert!(loi(&mot("tep = \"a.glb\"\ndau_mau = \"dau.obj\"")).contains("dau_mau"));
        assert!(loi(&mot("tep = \"a.glb\"\ndau_mau = \"x/../dau.glb\"")).contains(".."));
    }

    #[test]
    fn thieu_ten_hoac_tep() {
        let e = loi("[[toc]]\nid = \"mh_a\"\ntep = \"a.glb\"\n");
        assert!(e.contains("ten") && !e.contains('\n'), "{e}");
        assert!(loi("[[toc]]\nid = \"mh_a\"\nten = \"A\"\n").contains("tep"));
        assert!(loi("[[toc]]\nid = \"mh_a\"\nten = \"  \"\ntep = \"a.glb\"\n").contains("ten"));
    }

    #[test]
    fn doc_tep_thieu_va_hong() {
        let d = std::env::temp_dir().join(format!("xuong_toc_tep_unit_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(doc_tep(&d.join("khong_co.toml")), (BangTocTep::default(), None));
        let p = d.join("hong.toml");
        std::fs::write(&p, "an = [").unwrap();
        let (b, e) = doc_tep(&p);
        assert_eq!(b, BangTocTep::default());
        let e = e.expect("phải có lỗi");
        assert!(e.contains("hong.toml") && !e.contains('\n'), "{e}");
        std::fs::write(&p, HOP_LE).unwrap();
        assert_eq!(doc_tep(&p).0.toc.len(), 2);
        std::fs::remove_dir_all(&d).ok();
    }
}
