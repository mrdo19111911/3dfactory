//! Bộ đọc JSON tối thiểu (không serde): đối tượng, mảng, chuỗi (escape cơ bản + \uXXXX), số, true/false/null.
//! Chỉ để đọc lại JSON do `bao_cao::json` ghi.

use std::collections::BTreeMap;

/// Giá trị JSON.
#[derive(Clone, Debug, PartialEq)]
pub enum Gt {
    Null,
    Bool(bool),
    So(f64),
    Chuoi(String),
    Mang(Vec<Gt>),
    Doi(BTreeMap<String, Gt>),
}

impl Gt {
    pub fn lay(&self, k: &str) -> Option<&Gt> {
        match self {
            Gt::Doi(m) => m.get(k),
            _ => None,
        }
    }
    /// Số; `null` → NaN (số không hữu hạn được ghi thành null).
    pub fn so(&self) -> Option<f64> {
        match self {
            Gt::So(x) => Some(*x),
            Gt::Null => Some(f64::NAN),
            _ => None,
        }
    }
    pub fn chuoi(&self) -> Option<&str> {
        if let Gt::Chuoi(s) = self { Some(s) } else { None }
    }
    pub fn mang(&self) -> Option<&[Gt]> {
        if let Gt::Mang(v) = self { Some(v) } else { None }
    }
}

struct Doc<'a> {
    b: &'a [u8],
    i: usize,
}

impl Doc<'_> {
    fn bo_trang(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn gap(&mut self, s: &str) -> Option<()> {
        self.b[self.i..].starts_with(s.as_bytes()).then(|| self.i += s.len())
    }
    fn gia_tri(&mut self, sau: usize) -> Option<Gt> {
        if sau > 64 {
            return None;
        }
        self.bo_trang();
        match *self.b.get(self.i)? {
            b'{' => self.doi(sau),
            b'[' => self.mang(sau),
            b'"' => self.chuoi().map(Gt::Chuoi),
            b't' => self.gap("true").map(|_| Gt::Bool(true)),
            b'f' => self.gap("false").map(|_| Gt::Bool(false)),
            b'n' => self.gap("null").map(|_| Gt::Null),
            _ => self.so(),
        }
    }
    fn so(&mut self) -> Option<Gt> {
        let d = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
            self.i += 1;
        }
        std::str::from_utf8(&self.b[d..self.i]).ok()?.parse().ok().map(Gt::So)
    }
    fn chuoi(&mut self) -> Option<String> {
        self.gap("\"")?;
        let mut ra = Vec::new();
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return String::from_utf8(ra).ok(),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    let ky = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'u' => {
                            let h = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?;
                            self.i += 4;
                            char::from_u32(u32::from_str_radix(h, 16).ok()?)?
                        }
                        x => x as char,
                    };
                    ra.extend_from_slice(ky.encode_utf8(&mut [0; 4]).as_bytes());
                }
                x => ra.push(x),
            }
        }
    }
    fn mang(&mut self, sau: usize) -> Option<Gt> {
        self.gap("[")?;
        let mut v = Vec::new();
        self.bo_trang();
        if self.gap("]").is_some() {
            return Some(Gt::Mang(v));
        }
        loop {
            v.push(self.gia_tri(sau + 1)?);
            self.bo_trang();
            if self.gap("]").is_some() {
                return Some(Gt::Mang(v));
            }
            self.gap(",")?;
        }
    }
    fn doi(&mut self, sau: usize) -> Option<Gt> {
        self.gap("{")?;
        let mut m = BTreeMap::new();
        self.bo_trang();
        if self.gap("}").is_some() {
            return Some(Gt::Doi(m));
        }
        loop {
            self.bo_trang();
            let k = self.chuoi()?;
            self.bo_trang();
            self.gap(":")?;
            m.insert(k, self.gia_tri(sau + 1)?);
            self.bo_trang();
            if self.gap("}").is_some() {
                return Some(Gt::Doi(m));
            }
            self.gap(",")?;
        }
    }
}

/// Đọc cả chuỗi thành một giá trị; thừa ký tự sau giá trị → None.
pub fn doc(s: &str) -> Option<Gt> {
    let mut d = Doc { b: s.as_bytes(), i: 0 };
    let g = d.gia_tri(0)?;
    d.bo_trang();
    (d.i == d.b.len()).then_some(g)
}

/// Chuỗi JSON có escape.
pub fn chuoi_json(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            c if (c as u32) < 0x20 => r.push_str(&format!("\\u{:04x}", c as u32)),
            c => r.push(c),
        }
    }
    r.push('"');
    r
}
