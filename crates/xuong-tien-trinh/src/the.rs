//! Chỗ thế `${...}`: phân tích MỘT LẦN lúc nạp plugin thành [`Mau`]; việc thay lúc chạy nằm ở `thay.rs`.
//!
//! Bảng chỗ thế là bảng trong `plugins/README.md`. Dấu `$` không đi kèm `{` là chữ thường.

/// Một chỗ thế đã nhận ra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChoThe {
    /// `${vao.X}`
    Vao(String),
    /// `${ra.X}`
    Ra(String),
    /// `${cha:vao.X}`: thư mục cha của file vào
    ChaVao(String),
    /// `${cha:ra.X}`: thư mục cha của file ra
    ChaRa(String),
    /// `${ts.X}`
    Ts(String),
    /// `${tep:X}`
    Tep(String),
    /// `${lam_viec}`
    LamViec,
    /// `${plugin}`
    Plugin,
    /// `${env:TEN}` hoặc `${env:TEN|mặc định}`
    Env(String, Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Manh {
    Chu(String),
    The(ChoThe),
}

/// Một chuỗi trong `plugin.toml` đã tách thành các mảnh chữ và chỗ thế.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Mau {
    pub(crate) manh: Vec<Manh>,
}

impl Mau {
    /// Mọi chỗ thế trong mẫu (để kiểm tên cổng/tham số lúc nạp).
    pub(crate) fn cho_the(&self) -> impl Iterator<Item = &ChoThe> {
        self.manh.iter().filter_map(|m| match m {
            Manh::The(c) => Some(c),
            Manh::Chu(_) => None,
        })
    }
}

/// Tách chuỗi thành mẫu. Lỗi (dạng chữ, nêu đúng chỗ thế sai) nếu chỗ thế lạ hoặc thiếu `}`.
pub(crate) fn phan_tich(s: &str) -> Result<Mau, String> {
    let mut manh = Vec::new();
    let mut con = s;
    while let Some(i) = con.find("${") {
        if i > 0 {
            manh.push(Manh::Chu(con[..i].to_string()));
        }
        let sau = &con[i + 2..];
        let j = sau.find('}').ok_or_else(|| format!("chỗ thế `{}` thiếu dấu `}}`", &con[i..]))?;
        manh.push(Manh::The(doc_cho_the(&sau[..j])?));
        con = &sau[j + 1..];
    }
    if !con.is_empty() {
        manh.push(Manh::Chu(con.to_string()));
    }
    Ok(Mau { manh })
}

/// Nhận ra phần nằm giữa `${` và `}`.
fn doc_cho_the(t: &str) -> Result<ChoThe, String> {
    let ten = |x: &str| (!x.is_empty()).then(|| x.to_string());
    let ct = if t == "lam_viec" {
        Some(ChoThe::LamViec)
    } else if t == "plugin" {
        Some(ChoThe::Plugin)
    } else if let Some(x) = t.strip_prefix("cha:vao.") {
        ten(x).map(ChoThe::ChaVao)
    } else if let Some(x) = t.strip_prefix("cha:ra.") {
        ten(x).map(ChoThe::ChaRa)
    } else if let Some(x) = t.strip_prefix("vao.") {
        ten(x).map(ChoThe::Vao)
    } else if let Some(x) = t.strip_prefix("ra.") {
        ten(x).map(ChoThe::Ra)
    } else if let Some(x) = t.strip_prefix("ts.") {
        ten(x).map(ChoThe::Ts)
    } else if let Some(x) = t.strip_prefix("tep:") {
        ten(x).map(ChoThe::Tep)
    } else if let Some(x) = t.strip_prefix("env:") {
        match x.split_once('|') {
            Some((b, md)) => ten(b).map(|b| ChoThe::Env(b, Some(md.to_string()))),
            None => ten(x).map(|b| ChoThe::Env(b, None)),
        }
    } else {
        None
    };
    ct.ok_or_else(|| {
        format!(
            "chỗ thế `${{{t}}}` không có trong bảng \
             (vao.X, ra.X, cha:vao.X, cha:ra.X, ts.X, tep:X, lam_viec, plugin, env:TEN, env:TEN|mặc định)"
        )
    })
}

#[cfg(test)]
mod thu {
    use super::*;

    fn the(s: &str) -> Vec<ChoThe> {
        phan_tich(s).unwrap().cho_the().cloned().collect()
    }

    #[test]
    fn nhan_ra_tung_loai() {
        assert_eq!(the("${vao.a}"), vec![ChoThe::Vao("a".into())]);
        assert_eq!(the("${ra.b}"), vec![ChoThe::Ra("b".into())]);
        assert_eq!(the("${cha:vao.a}"), vec![ChoThe::ChaVao("a".into())]);
        assert_eq!(the("${cha:ra.b}"), vec![ChoThe::ChaRa("b".into())]);
        assert_eq!(the("${ts.c}"), vec![ChoThe::Ts("c".into())]);
        assert_eq!(the("${tep:code}"), vec![ChoThe::Tep("code".into())]);
        assert_eq!(the("${lam_viec}${plugin}"), vec![ChoThe::LamViec, ChoThe::Plugin]);
        assert_eq!(the("${env:A}"), vec![ChoThe::Env("A".into(), None)]);
        assert_eq!(the("${env:A|C:/x y}"), vec![ChoThe::Env("A".into(), Some("C:/x y".into()))]);
        assert_eq!(the("${env:A|}"), vec![ChoThe::Env("A".into(), Some(String::new()))]);
    }

    #[test]
    fn chu_va_cho_the_xen_nhau() {
        let m = phan_tich("--out=${ra.x}.bak gia $5 {khong}").unwrap();
        assert_eq!(
            m.manh,
            vec![
                Manh::Chu("--out=".into()),
                Manh::The(ChoThe::Ra("x".into())),
                Manh::Chu(".bak gia $5 {khong}".into()),
            ]
        );
        assert!(phan_tich("").unwrap().manh.is_empty());
    }

    #[test]
    fn cho_the_sai_thi_bao_ten() {
        for sai in ["${la.x}", "${vao.}", "${tep:}", "${env:}", "${cha:ts.x}", "${}", "${VAO.a}"] {
            let loi = phan_tich(sai).unwrap_err();
            assert!(loi.contains(sai), "{sai}: {loi}");
        }
        assert!(phan_tich("a ${ra.x").unwrap_err().contains("thiếu dấu"));
    }
}
