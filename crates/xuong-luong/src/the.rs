//! Thế biến `${ten}` vào chuỗi tham số. `$${` là `${` nguyên văn (để mã nguồn nhúng không bị thay).

use std::collections::BTreeMap;

/// Vì sao không thế được.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LoiThe {
    /// biến không có trong bảng
    ThieuBien(String),
    /// có `${` mà không có `}` đóng
    ThieuDong,
}

/// Thay mọi `${ten}` trong `chuoi` bằng `bien[ten]`. Giá trị đã thế KHÔNG bị quét lại.
pub(crate) fn the_bien(chuoi: &str, bien: &BTreeMap<String, String>) -> Result<String, LoiThe> {
    let mut ra = String::with_capacity(chuoi.len());
    let mut con = chuoi;
    while let Some(vt) = con.find("${") {
        let truoc = &con[..vt];
        let sau = &con[vt + 2..];
        if let Some(giu) = truoc.strip_suffix('$') {
            // `$${` → `${` nguyên văn
            ra.push_str(giu);
            ra.push_str("${");
            con = sau;
            continue;
        }
        ra.push_str(truoc);
        let dong = sau.find('}').ok_or(LoiThe::ThieuDong)?;
        let ten = sau[..dong].trim();
        let gia_tri = bien.get(ten).ok_or_else(|| LoiThe::ThieuBien(ten.to_string()))?;
        ra.push_str(gia_tri);
        con = &sau[dong + 1..];
    }
    ra.push_str(con);
    Ok(ra)
}

#[cfg(test)]
mod thu {
    use super::*;

    fn bang(cap: &[(&str, &str)]) -> BTreeMap<String, String> {
        cap.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn the_va_giu_nguyen() {
        let b = bang(&[("a", "1"), ("b", "${a}")]);
        assert_eq!(the_bien("x=${a}, y=${ b }", &b).unwrap(), "x=1, y=${a}");
        assert_eq!(the_bien("f\"$${a}\" ${a}", &b).unwrap(), "f\"${a}\" 1");
        assert_eq!(the_bien("không có gì $ { }", &b).unwrap(), "không có gì $ { }");
    }

    #[test]
    fn bao_loi() {
        let b = bang(&[]);
        assert_eq!(the_bien("${thieu}", &b), Err(LoiThe::ThieuBien("thieu".into())));
        assert_eq!(the_bien("${chua_dong", &b), Err(LoiThe::ThieuDong));
    }
}
