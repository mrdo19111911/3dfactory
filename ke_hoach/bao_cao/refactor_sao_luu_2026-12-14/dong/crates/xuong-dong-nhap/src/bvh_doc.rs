//! Đọc BVH: tách từ (giữ số dòng), dựng cây HIERARCHY và đọc MOTION; lỗi nêu đúng số dòng.
//! Chịu được CRLF, tab, End Site, kênh 3/6 theo thứ tự bất kỳ. Một lượt, không cấp phát theo từng từ.
//! Giới hạn: file chỉ xuống dòng bằng `\r` (Mac cổ) vẫn đọc được nhưng số dòng báo lỗi sẽ sai
//! (`\r` bị coi là khoảng trắng, cả file thành một dòng). Lồng khớp tối đa `SAU_TOI_DA` tầng.

use crate::kieu::{Bvh, KenhBvh, LoiDong, NutBvh, V3};
use std::iter::Enumerate;
use std::str::{Lines, SplitAsciiWhitespace};

/// Tách văn bản thành (số dòng đếm từ 1, từ).
pub fn tach_tu(chu: &str) -> Vec<(usize, &str)> {
    chu.lines()
        .enumerate()
        .flat_map(|(i, d)| d.split_ascii_whitespace().map(move |t| (i + 1, t)))
        .collect()
}

fn loi(dong: usize, ly_do: impl Into<String>) -> LoiDong {
    LoiDong::BvhHong { dong, ly_do: ly_do.into() }
}

/// So từ khoá không phân biệt hoa/thường.
fn la(w: &str, tu_khoa: &str) -> bool {
    w.eq_ignore_ascii_case(tu_khoa)
}

/// Nếu `w` mở đầu bằng `nhan` (không phân biệt hoa/thường) → phần còn lại (có thể rỗng).
fn bo_nhan<'a>(w: &'a str, nhan: &str) -> Option<&'a str> {
    let n = nhan.len();
    w.get(..n).filter(|p| p.eq_ignore_ascii_case(nhan)).map(|_| &w[n..])
}

fn doc_so(w: &str) -> Option<f64> {
    w.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn kenh_tu(w: &str) -> Option<KenhBvh> {
    const BANG: [(&str, KenhBvh); 6] = [
        ("Xposition", KenhBvh::Xpos),
        ("Yposition", KenhBvh::Ypos),
        ("Zposition", KenhBvh::Zpos),
        ("Xrotation", KenhBvh::Xrot),
        ("Yrotation", KenhBvh::Yrot),
        ("Zrotation", KenhBvh::Zrot),
    ];
    BANG.iter().find(|(t, _)| la(w, t)).map(|&(_, k)| k)
}

/// Bộ tách từ lười: duyệt dòng, mỗi dòng `split_ascii_whitespace`, có một ô xem trước.
struct BoTach<'a> {
    dong: Enumerate<Lines<'a>>,
    hien: SplitAsciiWhitespace<'a>,
    so_dong: usize,
    cho: Option<(usize, &'a str)>,
}

impl<'a> BoTach<'a> {
    fn moi(chu: &'a str) -> Self {
        BoTach { dong: chu.lines().enumerate(), hien: "".split_ascii_whitespace(), so_dong: 1, cho: None }
    }
    fn lay(&mut self) -> Option<(usize, &'a str)> {
        loop {
            if let Some(w) = self.hien.next() {
                return Some((self.so_dong, w));
            }
            let (i, d) = self.dong.next()?;
            self.so_dong = i + 1;
            self.hien = d.split_ascii_whitespace();
        }
    }
    fn xem(&mut self) -> Option<(usize, &'a str)> {
        if self.cho.is_none() {
            self.cho = self.lay();
        }
        self.cho
    }
    fn tiep(&mut self) -> Option<(usize, &'a str)> {
        self.cho.take().or_else(|| self.lay())
    }
    fn can(&mut self, mo_ta: &str) -> Result<(usize, &'a str), LoiDong> {
        self.tiep().ok_or_else(|| loi(self.so_dong, format!("hết file, thiếu {mo_ta}")))
    }
    fn so(&mut self, mo_ta: &str) -> Result<f64, LoiDong> {
        let (d, w) = self.can(mo_ta)?;
        doc_so(w).ok_or_else(|| loi(d, format!("số hỏng '{w}' ({mo_ta})")))
    }
    fn v3(&mut self) -> Result<V3, LoiDong> {
        Ok(V3::new(self.so("OFFSET x")?, self.so("OFFSET y")?, self.so("OFFSET z")?))
    }
    /// Đòi đúng một từ khoá.
    fn doi(&mut self, tu_khoa: &str) -> Result<usize, LoiDong> {
        let (d, w) = self.can(&format!("'{tu_khoa}'"))?;
        if la(w, tu_khoa) { Ok(d) } else { Err(loi(d, format!("cần '{tu_khoa}', gặp '{w}'"))) }
    }
}

/// CHANNELS n k1..kn (các kênh nằm cùng dòng với CHANNELS).
fn doc_kenh(t: &mut BoTach, d: usize) -> Result<Vec<KenhBvh>, LoiDong> {
    let (dn, w) = t.can("số kênh")?;
    let n: usize = w.parse().map_err(|_| loi(dn, format!("số kênh hỏng '{w}'")))?;
    if n > 6 {
        return Err(loi(dn, format!("số kênh {n} > 6")));
    }
    let mut kenh = Vec::with_capacity(n);
    for i in 0..n {
        match t.xem() {
            Some((dw, w)) if dw == d => match kenh_tu(w) {
                Some(k) => {
                    kenh.push(k);
                    t.tiep();
                }
                None => return Err(loi(dw, format!("kênh lạ '{w}'"))),
            },
            _ => return Err(loi(d, format!("CHANNELS khai {n} kênh nhưng chỉ có {i}"))),
        }
    }
    if let Some((dw, w)) = t.xem() {
        if dw == d && kenh_tu(w).is_some() {
            return Err(loi(d, format!("CHANNELS khai {n} kênh nhưng có nhiều hơn")));
        }
    }
    Ok(kenh)
}

/// End Site { OFFSET x y z }
fn doc_cuoi(t: &mut BoTach) -> Result<V3, LoiDong> {
    t.doi("Site")?;
    t.doi("{")?;
    t.doi("OFFSET")?;
    let v = t.v3()?;
    t.doi("}")?;
    Ok(v)
}

/// Độ sâu lồng khớp tối đa (chặn tràn ngăn xếp do đệ quy; bộ xương thật chỉ vài chục tầng).
const SAU_TOI_DA: usize = 256;

/// Đọc một khớp sau từ ROOT/JOINT ở dòng `dong_tu`: tên (các từ còn lại cùng dòng), `{`, thân, `}`.
/// `sau` = độ sâu của khớp này (ROOT = 1).
fn doc_khop(t: &mut BoTach, ds: &mut Vec<NutBvh>, cha: Option<usize>, dong_tu: usize, sau: usize) -> Result<(), LoiDong> {
    let mut ten = String::new();
    while let Some((d, w)) = t.xem() {
        if d != dong_tu || w == "{" {
            break;
        }
        if !ten.is_empty() {
            ten.push(' ');
        }
        ten.push_str(w);
        t.tiep();
    }
    if ten.is_empty() {
        return Err(loi(dong_tu, "khớp thiếu tên"));
    }
    match t.tiep() {
        Some((_, "{")) => {}
        Some((d, w)) => return Err(loi(d, format!("thiếu '{{' sau khớp '{ten}', gặp '{w}'"))),
        None => return Err(loi(t.so_dong, format!("hết file, thiếu '{{' sau khớp '{ten}'"))),
    }
    let so = ds.len();
    ds.push(NutBvh { ten, cha, lech: V3::ZERO, kenh: Vec::new(), cuoi: None });
    loop {
        let (d, w) = t.tiep().ok_or_else(|| loi(t.so_dong, format!("hết file, thiếu '}}' đóng khớp '{}'", ds[so].ten)))?;
        if w == "}" {
            return Ok(());
        } else if la(w, "OFFSET") {
            ds[so].lech = t.v3()?;
        } else if la(w, "CHANNELS") {
            ds[so].kenh = doc_kenh(t, d)?;
        } else if la(w, "JOINT") {
            if sau >= SAU_TOI_DA {
                return Err(loi(d, format!("JOINT lồng quá {SAU_TOI_DA} tầng")));
            }
            doc_khop(t, ds, Some(so), d, sau + 1)?;
        } else if la(w, "End") {
            ds[so].cuoi = Some(doc_cuoi(t)?);
        } else if la(w, "MOTION") {
            return Err(loi(d, format!("thiếu '}}' đóng khớp '{}' trước MOTION", ds[so].ten)));
        } else {
            return Err(loi(d, format!("từ lạ '{w}' trong khớp '{}'", ds[so].ten)));
        }
    }
}

/// Đọc "<nhan> giá_trị" (giá trị có thể dính liền nhãn, vd "Frames:10").
fn doc_nhan<'a>(t: &mut BoTach<'a>, nhan: &str) -> Result<(usize, &'a str), LoiDong> {
    let (d, w) = t.can(&format!("'{nhan}'"))?;
    let con = bo_nhan(w, nhan).ok_or_else(|| loi(d, format!("cần '{nhan}', gặp '{w}'")))?;
    if con.is_empty() { t.can(&format!("giá trị sau '{nhan}'")) } else { Ok((d, con)) }
}

/// Phần MOTION (từ ngay sau từ khoá MOTION).
/// `so_byte` = độ dài văn bản, dùng chặn cấp phát trước (mỗi số chiếm ≥ 2 byte kể cả dấu cách).
fn doc_motion(mut t: BoTach, nut: Vec<NutBvh>, so_byte: usize) -> Result<Bvh, LoiDong> {
    let (d, w) = doc_nhan(&mut t, "Frames:")?;
    let so_khung: usize = w.parse().map_err(|_| loi(d, format!("số khung hỏng '{w}'")))?;
    t.doi("Frame")?;
    let (d, w) = doc_nhan(&mut t, "Time:")?;
    let giay = doc_so(w).ok_or_else(|| loi(d, format!("Frame Time hỏng '{w}'")))?;
    if giay <= 0.0 {
        return Err(loi(d, format!("Frame Time phải > 0, gặp {w}")));
    }
    if let Some(w) = t.hien.next() {
        return Err(loi(t.so_dong, format!("thừa '{w}' sau Frame Time")));
    }
    let tong: usize = nut.iter().map(|n| n.kenh.len()).sum();
    let mut du_lieu = Vec::with_capacity(so_khung.saturating_mul(tong).min(so_byte / 2));
    let (mut khung, mut cuoi) = (0usize, t.so_dong);
    for (i, dong) in t.dong {
        cuoi = i + 1;
        let truoc = du_lieu.len();
        for w in dong.split_ascii_whitespace() {
            du_lieu.push(doc_so(w).ok_or_else(|| loi(cuoi, format!("số hỏng '{w}'")))?);
        }
        let n = du_lieu.len() - truoc;
        if n == 0 {
            continue; // dòng trống
        }
        if khung == so_khung {
            return Err(loi(cuoi, format!("nhiều khung hơn Frames: {so_khung}")));
        }
        if n != tong {
            return Err(loi(cuoi, format!("khung có {n} số, cần {tong} (tổng kênh)")));
        }
        khung += 1;
    }
    if khung < so_khung {
        return Err(loi(cuoi, format!("chỉ có {khung} khung, Frames khai {so_khung}")));
    }
    Ok(Bvh { nut, so_khung, giay_moi_khung: giay, du_lieu })
}

/// Đọc cả file BVH. Hỏng → `LoiDong::BvhHong { dong, ly_do }`.
pub fn doc_bvh(chu: &str) -> Result<Bvh, LoiDong> {
    let mut t = BoTach::moi(chu);
    let (d, w) = t.tiep().ok_or_else(|| loi(1, "file rỗng"))?;
    if !la(w, "HIERARCHY") {
        return Err(loi(d, format!("phải mở đầu bằng HIERARCHY, gặp '{w}'")));
    }
    let mut nut = Vec::new();
    loop {
        let (d, w) = t.tiep().ok_or_else(|| loi(t.so_dong, "thiếu MOTION"))?;
        if la(w, "ROOT") {
            doc_khop(&mut t, &mut nut, None, d, 1)?;
        } else if la(w, "MOTION") {
            if nut.is_empty() {
                return Err(loi(d, "không có ROOT trước MOTION"));
            }
            break;
        } else {
            return Err(loi(d, format!("từ lạ '{w}' ngoài khớp")));
        }
    }
    doc_motion(t, nut, chu.len())
}
