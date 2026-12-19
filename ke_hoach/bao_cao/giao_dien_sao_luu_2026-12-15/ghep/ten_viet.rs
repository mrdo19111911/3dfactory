//! Tên tiếng Việt + nhóm của thanh/núm/clip/bộ đồ/kiểu tóc và biểu cảm dựng sẵn. Dữ liệu là hai tệp TSV nhúng
//! (`du_lieu/ten_viet.tsv`, `du_lieu/bieu_cam.tsv`; `xuong-bang` không có serde), đọc MỘT lần qua `OnceLock`.
//!
//! `ten_viet.tsv` (cột cách tab, dòng `#` = chú thích):
//! - `chinh <nhóm>`: nhóm CHÍNH, theo thứ tự hiện (nhóm không có dòng `chinh` → "Nâng cao");
//! - `nhom <tiền tố> <nhóm>`: tên thanh bắt đầu bằng tiền tố → nhóm (tiền tố DÀI NHẤT thắng);
//! - `ten <khoá> <tên hiện>`: tên hiện của thanh/núm/clip/bộ đồ/kiểu tóc (khoá = tên/id thật);
//! - `tu <từ> <thay>`: thay từ (nguyên từ) cho tên "MR …" chưa có dòng `ten` (vd. `L` → `trái`).
//!
//! `bieu_cam.tsv`: `<tên> <vrm preset | -> <núm=giá,…>` (cột 3 rỗng = biểu cảm trung tính).
use crate::kieu::ThanhXem;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const TEN_VIET: &str = include_str!("../du_lieu/ten_viet.tsv");
const BIEU_CAM: &str = include_str!("../du_lieu/bieu_cam.tsv");

/// Một biểu cảm dựng sẵn: tên hiện, preset VRM (nếu có), các núm ARKit + giá trị.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BieuCamSan {
    pub ten: String,
    pub vrm: Option<String>,
    pub num: Vec<(String, f32)>,
}

#[derive(Default)]
struct Bang {
    ten: HashMap<&'static str, &'static str>,
    nhom: Vec<(&'static str, &'static str)>,
    chinh: Vec<&'static str>,
    tu: Vec<(String, String)>,
    bieu_cam: Vec<BieuCamSan>,
}

/// Các dòng dữ liệu (bỏ dòng trống / `#`), tách cột theo tab. KHÔNG cắt khoảng trắng: tiền tố "MR " có dấu cách.
fn dong(s: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    s.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect())
}

fn doc() -> Bang {
    let mut b = Bang::default();
    for c in dong(TEN_VIET) {
        match c.as_slice() {
            ["chinh", n, ..] => b.chinh.push(n),
            ["nhom", t, n, ..] => b.nhom.push((t, n)),
            ["ten", k, v, ..] => {
                b.ten.insert(k, v);
            }
            ["tu", a, v, ..] => b.tu.push((format!(" {a} "), format!(" {v} "))),
            _ => {}
        }
    }
    for c in dong(BIEU_CAM) {
        let vrm = c.get(1).filter(|v| !v.is_empty() && **v != "-").map(|v| v.to_string());
        let num = c.get(2).copied().unwrap_or("").split(',').filter_map(|p| {
            let (k, v) = p.split_once('=')?;
            Some((k.trim().to_string(), v.trim().parse().ok()?))
        });
        b.bieu_cam.push(BieuCamSan { ten: c[0].to_string(), vrm, num: num.collect() });
    }
    b
}

fn bang() -> &'static Bang {
    static B: OnceLock<Bang> = OnceLock::new();
    B.get_or_init(doc)
}

/// Tên "MR …" sinh bằng luật `tu` (bỏ "MR ", thay từng từ, viết hoa chữ đầu). `None` = không có từ nào thay.
fn sinh_mr(khoa: &str) -> Option<String> {
    let goc = format!(" {} ", khoa.strip_prefix("MR ")?);
    let mut s = goc.clone();
    for (a, v) in &bang().tu {
        s = s.replace(a.as_str(), v);
    }
    if s == goc {
        return None;
    }
    let s = s.trim();
    let mut c = s.chars();
    c.next().map(|d| d.to_uppercase().chain(c).collect())
}

/// Tên hiện của `khoa` (tên/id thật); không có trong bảng → chính `khoa`. Tên "MR …" sinh bằng luật `tu` được
/// giữ lại (một lần mỗi khoá, tập khoá hữu hạn) nên các lần gọi sau chỉ tra bảng.
pub fn ten<'a>(khoa: &'a str) -> &'a str {
    let b = bang();
    if let Some(v) = b.ten.get(khoa) {
        return *v;
    }
    if !khoa.starts_with("MR ") || b.tu.is_empty() {
        return khoa;
    }
    static SINH: OnceLock<Mutex<HashMap<String, Option<&'static str>>>> = OnceLock::new();
    let mut m = SINH.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let v = *m.entry(khoa.to_string()).or_insert_with(|| sinh_mr(khoa).map(|s| &*Box::leak(s.into_boxed_str())));
    v.unwrap_or(khoa)
}

/// Nhóm (tên Việt) của thanh tên `ten` theo tiền tố dài nhất; `None` = không tiền tố nào khớp.
pub fn nhom_cua(ten: &str) -> Option<&'static str> {
    bang().nhom.iter().filter(|(t, _)| ten.starts_with(t)).max_by_key(|(t, _)| t.len()).map(|(_, n)| *n)
}

/// `nhom` có phải nhóm chính không (nhóm không chính hiện trong "Nâng cao").
pub fn la_nhom_chinh(nhom: &str) -> bool {
    bang().chinh.iter().any(|c| *c == nhom)
}

/// Đổi `nhom` của từng thanh sang nhóm Việt (thanh không khớp tiền tố giữ nhóm cũ) rồi xếp ỔN ĐỊNH: nhóm chính
/// theo thứ tự `chinh`, còn lại giữ thứ tự cũ ở cuối.
pub fn xep_thanh(t: &mut Vec<ThanhXem>) {
    for x in t.iter_mut() {
        if let Some(n) = nhom_cua(&x.ten) {
            x.nhom = n.to_string();
        }
    }
    let chinh = &bang().chinh;
    t.sort_by_key(|x| chinh.iter().position(|c| *c == x.nhom).unwrap_or(usize::MAX));
}

/// Các biểu cảm dựng sẵn (theo thứ tự tệp).
pub fn bieu_cam() -> &'static [BieuCamSan] {
    &bang().bieu_cam
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn doc_bang_mau() {
        assert_eq!(ten("Belly flat"), "Bụng phẳng");
        assert_eq!(ten("khong_co"), "khong_co");
        assert_eq!(ten("MR chu vi dui L"), "Vòng dui trái");
        assert_eq!(nhom_cua("MR chu vi dui L"), Some("Vòng từng đoạn"));
        assert_eq!(nhom_cua("MR dai dui L"), Some("Chiều dài & tỉ lệ"));
        assert_eq!(nhom_cua("Thigh full"), Some("Tay & chân"));
        assert!(la_nhom_chinh("Ngực") && !la_nhom_chinh("Vòng từng đoạn"));
        let mut t: Vec<ThanhXem> = ["NM x", "Hip wide", "dai_tay", "Athletic"].iter().map(|s| ThanhXem { ten: s.to_string(), nhom: "cu".into(), ..Default::default() }).collect();
        xep_thanh(&mut t);
        let ra: Vec<_> = t.iter().map(|x| (x.ten.as_str(), x.nhom.as_str())).collect();
        assert_eq!(ra, [("Athletic", "Toàn thân"), ("Hip wide", "Hông & mông"), ("NM x", "Nét mặt chi tiết"), ("dai_tay", "cu")]);
        let b = bieu_cam();
        assert_eq!(b[0], BieuCamSan { ten: "Bình thường".into(), vrm: Some("neutral".into()), num: vec![] });
        assert!(b.iter().any(|x| x.vrm.is_none() && x.num.contains(&("eyeBlinkLeft".to_string(), 1.0))));
    }
}
