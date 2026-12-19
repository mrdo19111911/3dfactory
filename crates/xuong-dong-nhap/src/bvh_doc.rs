//! Đọc BVH: tách từ (giữ số dòng), dựng cây HIERARCHY và đọc MOTION; lỗi nêu đúng số dòng.
//! Chịu được CRLF, tab, End Site, kênh 3/6 theo thứ tự bất kỳ. Một lượt, không cấp phát theo từng từ.
//! Giới hạn: file chỉ xuống dòng bằng `\r` (Mac cổ) vẫn đọc được nhưng số dòng báo lỗi sẽ sai
//! (`\r` bị coi là khoảng trắng, cả file thành một dòng). Lồng khớp tối đa `SAU_TOI_DA` tầng.

#[path = "bvh_doc_khop.rs"]
mod khop;
use crate::kieu::{Bvh, KenhBvh, LoiDong, NutBvh, V3};
use khop::doc_khop;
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
