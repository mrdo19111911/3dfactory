//! Đọc một file `.npy` trong bộ nhớ: magic, header (v1/v2/v3), rồi giải mã dữ liệu (xem `giai_ma`).

use crate::giai_ma::giai_ma;
use crate::kieu::{LoiNpz, MangNd};

/// Thông tin trong header npy.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderNpy {
    pub descr: String,
    pub fortran: bool,
    pub hinh: Vec<usize>,
}

/// Đọc toàn bộ một file npy. Byte order `<`/`|`; `fortran_order: True`, `>f8`, header hỏng → lỗi.
pub fn doc_npy(b: &[u8]) -> Result<MangNd, LoiNpz> {
    let (h, dau) = doc_header(b)?;
    if h.fortran {
        return Err(LoiNpz::Fortran);
    }
    let n: usize = h.hinh.iter().product();
    let du_lieu = giai_ma(&h.descr, n, &b[dau..])?;
    Ok(MangNd { hinh: h.hinh, du_lieu })
}

/// Đọc header; trả thêm vị trí byte bắt đầu dữ liệu.
pub fn doc_header(b: &[u8]) -> Result<(HeaderNpy, usize), LoiNpz> {
    let hong = |m: &str| LoiNpz::Header(m.to_string());
    if b.len() < 10 || &b[..6] != b"\x93NUMPY" {
        return Err(hong("thiếu chữ ký \\x93NUMPY ở đầu"));
    }
    let (dai, dau): (usize, usize) = match b[6] {
        1 => (u16::from_le_bytes([b[8], b[9]]) as usize, 10),
        2 | 3 if b.len() >= 12 => (u32::from_le_bytes([b[8], b[9], b[10], b[11]]) as usize, 12),
        2 | 3 => return Err(hong("file quá ngắn, thiếu độ dài header")),
        v => return Err(LoiNpz::Header(format!("phiên bản định dạng {v} không hỗ trợ (chỉ 1, 2, 3)"))),
    };
    let cuoi = dau.checked_add(dai).filter(|&c| c <= b.len()).ok_or_else(|| {
        LoiNpz::Header(format!("header dài {dai} byte vượt quá file {} byte", b.len()))
    })?;
    let chu = std::str::from_utf8(&b[dau..cuoi]).map_err(|_| hong("header không phải văn bản UTF-8"))?;
    Ok((phan_tich(chu)?, cuoi))
}

/// Giá trị trong dict header (tập con của cú pháp Python).
enum GiaTri {
    Chuoi(String),
    Bool(bool),
    Bo(Vec<usize>),
}

/// Bộ đọc dict Python kiểu `{'descr': '<f8', 'fortran_order': False, 'shape': (3, 4), }`.
struct BoDoc<'a> {
    s: &'a [u8],
    i: usize,
}

impl BoDoc<'_> {
    fn loi(&self, m: &str) -> LoiNpz {
        LoiNpz::Header(format!("{m} (vị trí {} trong header)", self.i))
    }

    fn bo_trang(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    /// Ký tự kế tiếp (sau khoảng trắng), không tiêu thụ.
    fn nhin(&mut self) -> Option<u8> {
        self.bo_trang();
        self.s.get(self.i).copied()
    }

    fn mong(&mut self, c: u8) -> Result<(), LoiNpz> {
        if self.nhin() != Some(c) {
            return Err(self.loi(&format!("thiếu '{}'", c as char)));
        }
        self.i += 1;
        Ok(())
    }

    fn chuoi(&mut self) -> Result<String, LoiNpz> {
        let q = self.nhin().filter(|c| *c == b'\'' || *c == b'"').ok_or_else(|| self.loi("thiếu chuỗi"))?;
        let dau = self.i + 1;
        let dai = self.s[dau..].iter().position(|&c| c == q).ok_or_else(|| self.loi("chuỗi không đóng"))?;
        self.i = dau + dai + 1;
        Ok(String::from_utf8_lossy(&self.s[dau..dau + dai]).into_owned())
    }

    fn so(&mut self) -> Result<usize, LoiNpz> {
        self.bo_trang();
        let dau = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
            self.i += 1;
        }
        let chu = std::str::from_utf8(&self.s[dau..self.i]).unwrap_or("");
        let n = chu.parse().map_err(|_| self.loi("kích thước trong shape không phải số nguyên không âm"))?;
        if self.s.get(self.i) == Some(&b'L') {
            self.i += 1; // Python 2 ghi 3L
        }
        Ok(n)
    }

    fn gia_tri(&mut self) -> Result<GiaTri, LoiNpz> {
        match self.nhin() {
            Some(b'\'') | Some(b'"') => Ok(GiaTri::Chuoi(self.chuoi()?)),
            Some(b'T') if self.s[self.i..].starts_with(b"True") => {
                self.i += 4;
                Ok(GiaTri::Bool(true))
            }
            Some(b'F') if self.s[self.i..].starts_with(b"False") => {
                self.i += 5;
                Ok(GiaTri::Bool(false))
            }
            Some(b'(') => {
                self.i += 1;
                let mut v = Vec::new();
                while self.nhin() != Some(b')') {
                    v.push(self.so()?);
                    if self.nhin() == Some(b',') {
                        self.i += 1;
                    } else if self.nhin() != Some(b')') {
                        return Err(self.loi("shape thiếu ',' hoặc ')'"));
                    }
                }
                self.i += 1;
                Ok(GiaTri::Bo(v))
            }
            Some(b'[') => Err(LoiNpz::Dtype("[...]".into(), "dtype có cấu trúc (structured) không hỗ trợ".into())),
            _ => Err(self.loi("giá trị không nhận ra")),
        }
    }
}

/// Phân tích dict header → `HeaderNpy`; thiếu khoá hoặc sai kiểu → lỗi nêu tên khoá.
fn phan_tich(chu: &str) -> Result<HeaderNpy, LoiNpz> {
    let mut d = BoDoc { s: chu.as_bytes(), i: 0 };
    let (mut descr, mut fortran, mut hinh) = (None, None, None);
    d.mong(b'{')?;
    while d.nhin() != Some(b'}') {
        let khoa = d.chuoi()?;
        d.mong(b':')?;
        match (khoa.as_str(), d.gia_tri()?) {
            ("descr", GiaTri::Chuoi(s)) => descr = Some(s),
            ("fortran_order", GiaTri::Bool(b)) => fortran = Some(b),
            ("shape", GiaTri::Bo(v)) => hinh = Some(v),
            ("descr" | "fortran_order" | "shape", _) => {
                return Err(LoiNpz::Header(format!("khoá '{khoa}' có giá trị sai kiểu")))
            }
            _ => {} // khoá lạ: bỏ qua
        }
        if d.nhin() == Some(b',') {
            d.i += 1;
        } else if d.nhin() != Some(b'}') {
            return Err(d.loi("thiếu ',' hoặc '}'"));
        }
    }
    let thieu = |k: &str| LoiNpz::Header(format!("thiếu khoá '{k}'"));
    Ok(HeaderNpy {
        descr: descr.ok_or_else(|| thieu("descr"))?,
        fortran: fortran.ok_or_else(|| thieu("fortran_order"))?,
        hinh: hinh.ok_or_else(|| thieu("shape"))?,
    })
}
