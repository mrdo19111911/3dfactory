//! Phần phụ của `cong.rs`: cắt đuôi đầu ra, thay `{goc}` trong biến môi trường, chuỗi ngưỡng để in.

use std::path::Path;

use crate::kieu::{CachDoc, Cong, LoiKiem, Tang, TepCong};

/// 30 dòng cuối của một luồng (stderr/stdout), cắt còn ≤ 4096 byte (giữ phần đuôi, cắt đúng ranh giới ký tự).
pub fn duoi_stderr(loi: &str) -> String {
    let dong: Vec<&str> = loi.lines().collect();
    let mut s = dong[dong.len().saturating_sub(30)..].join("\n");
    if s.len() > 4096 {
        let mut i = s.len() - 4096;
        while !s.is_char_boundary(i) {
            i += 1;
        }
        s = s[i..].to_string();
    }
    s
}

/// Thay `{goc}` trong giá trị biến môi trường bằng đường dẫn tuyệt đối của `goc` (dấu `\\` Windows giữ nguyên).
pub fn env_da_thay(env: &[(String, String)], goc: &Path) -> Vec<(String, String)> {
    if env.is_empty() {
        return Vec::new();
    }
    let tuyet_doi = std::path::absolute(goc).unwrap_or_else(|_| goc.to_path_buf());
    let g = tuyet_doi.to_string_lossy();
    env.iter().map(|(k, v)| (k.clone(), v.replace("{goc}", &g))).collect()
}

/// KIEM-1.9: chuỗi ngưỡng để in, vd `"mã thoát 0"`, `"x ≤ 2"`, `"0.5 ≤ y ≤ 1"`.
pub fn chuoi_nguong(cong: &Cong) -> String {
    match &cong.doc {
        CachDoc::MaThoat => "mã thoát 0".into(),
        CachDoc::DoSo { ten, toi_da, toi_thieu } => match (toi_thieu, toi_da) {
            (Some(a), Some(b)) => format!("{a} ≤ {ten} ≤ {b}"),
            (Some(a), None) => format!("{a} ≤ {ten}"),
            (None, Some(b)) => format!("{ten} ≤ {b}"),
            (None, None) => format!("{ten} (chỉ ghi số)"),
        },
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn duoi_stderr_cat_dong_va_byte() {
        let nhieu: String = (0..100).map(|i| format!("d{i}\n")).collect();
        let d = duoi_stderr(&nhieu);
        assert_eq!(d.lines().count(), 30);
        assert!(d.ends_with("d99"));
        let dai = "é".repeat(5000);
        assert!(duoi_stderr(&dai).len() <= 4096);
        assert_eq!(duoi_stderr(""), "");
    }
}

/// KIEM-4.2: giữ lại cổng đúng tầng. `"tat-ca"` (mặc định) giữ hết; `"nhanh"`/`"cham"` lọc; chuỗi khác -> lỗi tham số.
pub fn loc_tang(tep: Vec<TepCong>, tang: &str) -> Result<Vec<TepCong>, LoiKiem> {
    let can = match tang {
        "tat-ca" => return Ok(tep),
        t => Tang::tu_chuoi(t).ok_or_else(|| LoiKiem::ThamSo(format!("--tang '{t}': cần nhanh, cham hoặc tat-ca")))?,
    };
    Ok(tep.into_iter().map(|t| TepCong { cong: t.cong.into_iter().filter(|c| c.tang == can).collect(), ..t }).collect())
}
