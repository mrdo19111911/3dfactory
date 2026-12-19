//! Luật cho TÊN FILE RA của các bước: nằm trong thư mục kết quả, không vào `_nhap`, không hai bước ghi cùng một file.

use std::collections::BTreeMap;
use std::path::{Component, Path};

use xuong_loi::{Loi, Luong};

use crate::kiem::BuocKiem;

/// Thư mục nháp nằm trong thư mục kết quả; file ra không được đặt vào đây.
pub(crate) const THU_MUC_NHAP: &str = "_nhap";

/// Tên file ra phải là đường dẫn tương đối nằm trong thư mục kết quả, không vào `_nhap`.
pub(crate) fn kiem_ten_tep(cong: &str, ten: &str) -> Result<(), Loi> {
    let sai = |vi_sao: &str| Err(Loi::MoTaSai(format!("cổng ra `{cong}`: tên file `{ten}` {vi_sao}")));
    if ten.trim().is_empty() {
        return sai("rỗng");
    }
    if ten.starts_with('/') || ten.starts_with('\\') || ten.contains(':') || Path::new(ten).is_absolute() {
        return sai("không được là đường dẫn tuyệt đối");
    }
    let phan: Vec<&str> = ten.split(['/', '\\']).collect();
    if phan.contains(&"..") || Path::new(ten).components().any(|c| matches!(c, Component::ParentDir)) {
        return sai("không được chứa `..`");
    }
    if phan.iter().find(|p| !p.is_empty() && **p != ".").is_some_and(|p| p.eq_ignore_ascii_case(THU_MUC_NHAP)) {
        return sai("không được nằm trong thư mục nháp `_nhap`");
    }
    Ok(())
}

/// Dạng chuẩn để so hai tên file: gạch xuôi, bỏ `.` và phần rỗng, không phân biệt hoa thường (Windows).
fn chuan_ten(ten: &str) -> String {
    let phan: Vec<String> = ten.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".").map(|p| p.to_lowercase()).collect();
    phan.join("/")
}

pub(crate) fn kiem_trung_tep(luong: &Luong, buoc: &[BuocKiem]) -> Result<(), Loi> {
    let mut da_co: BTreeMap<String, String> = BTreeMap::new();
    for (b, k) in luong.buoc.iter().zip(buoc) {
        for (cong, ten) in &k.ra {
            let day = format!("{}.{cong}", b.id);
            if let Some(truoc) = da_co.insert(chuan_ten(ten), day.clone()) {
                return Err(Loi::MoTaSai(format!("`{truoc}` và `{day}` cùng ghi ra file `{ten}`")));
            }
        }
    }
    Ok(())
}
