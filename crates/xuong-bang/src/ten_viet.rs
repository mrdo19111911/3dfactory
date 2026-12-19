//! Tên tiếng Việt + nhóm của thanh/núm/clip/bộ đồ/kiểu tóc và biểu cảm dựng sẵn. Dữ liệu là hai tệp TSV nhúng
//! (`du_lieu/ten_viet.tsv`, `du_lieu/bieu_cam.tsv`; `xuong-bang` không có serde), đọc MỘT lần qua `OnceLock`.
//!
//! `ten_viet.tsv` (cột cách tab, dòng `#` = chú thích):
//! - `chinh <nhóm>`: VÙNG cơ thể (nhóm) theo thứ tự hiện (thẻ Dáng người: 6 vùng, đóng sẵn);
//! - `phan <vùng> <phần> <tiền tố>`: chia vùng thành phần nhỏ (đóng/mở); tiền tố dài nhất trong vùng thắng, `-` = chỉ khai tên
//!   phần; thanh không khớp rơi vào phần khai CUỐI của vùng;
//! - `thanh_chinh <khoá>`: thanh CHÍNH hiện ngay đầu thẻ (không lặp lại trong vùng), theo thứ tự tệp;
//! - `giu_muc <khoá>`: thanh KHÔNG cho kéo vượt mức thường (mặc định mọi thanh thân vượt được tới `MUC_VUOT` lần);
//! - `gop <tên hiện> <khoá,khoá,…>`: thanh GỘP của thanh chính (`thanh_chinh` ghi tên hiện thay cho khoá thật): đặt chung cho mọi thành phần;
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
    thanh_chinh: Vec<&'static str>,
    giu_muc: Vec<&'static str>,
    /// (tên hiện của thanh gộp, khoá thật các thành phần).
    gop: Vec<(&'static str, Vec<&'static str>)>,
    /// (vùng, danh sách phần theo thứ tự khai).
    phan: Vec<(&'static str, Vec<&'static str>)>,
    /// (vùng, chỉ số phần, tiền tố).
    phan_tt: Vec<(&'static str, usize, &'static str)>,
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
            ["thanh_chinh", k, ..] => b.thanh_chinh.push(k),
            ["giu_muc", k, ..] => b.giu_muc.push(k),
            ["gop", n, ds, ..] => b.gop.push((n, ds.split(',').collect())),
            ["phan", v, p, t, ..] => {
                let i = b.phan.iter().position(|(x, _)| x == v).unwrap_or_else(|| {
                    b.phan.push((v, vec![]));
                    b.phan.len() - 1
                });
                let k = b.phan[i].1.iter().position(|x| x == p).unwrap_or_else(|| {
                    b.phan[i].1.push(p);
                    b.phan[i].1.len() - 1
                });
                if *t != "-" {
                    b.phan_tt.push((v, k, t));
                }
            }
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

/// `nhom` có phải một vùng (dòng `chinh`) không.
pub fn la_nhom_chinh(nhom: &str) -> bool {
    bang().chinh.iter().any(|c| *c == nhom)
}

/// Các phần của `vung` theo thứ tự khai (rỗng nếu vùng không chia phần).
pub fn phan(vung: &str) -> &'static [&'static str] {
    bang().phan.iter().find(|(v, _)| *v == vung).map_or(&[], |(_, p)| p.as_slice())
}

/// Chỉ số (trong `phan(vung)`) của phần chứa thanh `ten`: tiền tố dài nhất; không khớp → phần cuối.
pub fn phan_cua(vung: &str, ten: &str) -> usize {
    let khop = bang().phan_tt.iter().filter(|(v, _, t)| *v == vung && ten.starts_with(t));
    khop.max_by_key(|(_, _, t)| t.len()).map_or(phan(vung).len().saturating_sub(1), |(_, k, _)| *k)
}

/// Tên vùng thứ `i` (theo thứ tự hiện).
pub fn vung(i: usize) -> Option<&'static str> {
    bang().chinh.get(i).copied()
}

/// Các thanh chính (khoá thật) theo thứ tự hiện.
pub fn thanh_chinh() -> &'static [&'static str] {
    &bang().thanh_chinh
}

/// Mức kéo vượt tối đa (lần mức thường) của thanh thân `ten`.
pub const MUC_VUOT: f32 = 2.0;

/// Số lần mức thường mà thanh thân `ten` được kéo tới: `MUC_VUOT`, hoặc 1,0 nếu có dòng `giu_muc`. Thanh gộp lấy
/// nhỏ nhất của các thành phần. Nguồn DUY NHẤT: bảng (kéo) và app (kẹp khi áp) cùng gọi hàm này.
pub fn muc_vuot(ten: &str) -> f32 {
    match gop(ten) {
        Some(ds) => ds.iter().map(|k| muc_vuot(k)).fold(f32::INFINITY, f32::min),
        None if bang().giu_muc.contains(&ten) => 1.0,
        None => MUC_VUOT,
    }
}

/// Khoá thật các thành phần của thanh gộp tên `ten` (`None` = không phải thanh gộp).
pub fn gop(ten: &str) -> Option<&'static [&'static str]> {
    bang().gop.iter().find(|(n, _)| *n == ten).map(|(_, d)| d.as_slice())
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
        assert_eq!(nhom_cua("MR chu vi dui L"), Some("Chân"));
        assert_eq!(nhom_cua("MR dai dui L"), Some("Chân"));
        assert_eq!(nhom_cua("Thigh full"), Some("Chân"));
        assert!(la_nhom_chinh("Thân trên") && !la_nhom_chinh("Vòng từng đoạn"));
        assert_eq!(thanh_chinh().len(), 10);
        let mut t: Vec<ThanhXem> = ["NM x", "Hip wide", "dai_tay", "Athletic"].iter().map(|s| ThanhXem { ten: s.to_string(), nhom: "cu".into(), ..Default::default() }).collect();
        xep_thanh(&mut t);
        let ra: Vec<_> = t.iter().map(|x| (x.ten.as_str(), x.nhom.as_str())).collect();
        assert_eq!(ra, [("NM x", "Đầu và mặt"), ("Hip wide", "Eo và hông"), ("Athletic", "Khác"), ("dai_tay", "cu")]);
        let b = bieu_cam();
        assert_eq!(b[0], BieuCamSan { ten: "Mặt nghỉ".into(), vrm: Some("neutral".into()), num: vec![] });
        assert!(b.iter().any(|x| x.vrm.is_none() && x.num.contains(&("eyeBlinkLeft".to_string(), 1.0))));
    }
}
