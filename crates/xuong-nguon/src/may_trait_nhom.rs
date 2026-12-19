//! Nhóm hiển thị của thanh trượt — bản Rust của `newcharmorph/blender/nhom.py::ten_nhom` (con của `may_trait`).
//!
//! Chỉ phần `ten_nhom` (mỗi thanh một nhóm); bước gom nhóm một thanh vào "Khác" của `chia_nhom` là việc của GD.

use crate::kieu::NGUON_CHARMORPH;

const NHOM_KHAC: &str = "Khác";
const NHOM_MO_RONG_KHAC: &str = "Mở rộng khác";
const TIEN_TO_NET: &str = "NM ";
const NHOM_NET: &str = "Nét · ";
const NHOM_NET_KHOI: &str = "Nét · khối (tầng thô)";

/// (tiền tố tên thanh mở rộng, tên nhóm) — xét theo thứ tự như `_MO_RONG`.
const MO_RONG: [(&str, &str); 6] = [
    ("MR dai ", "Dài đoạn xương"),
    ("MR chu vi ", "Chu vi"),
    ("MR ngang ", "Bề ngang / độ dày thân"),
    ("MR day truoc ", "Bề ngang / độ dày thân"),
    ("MR day sau ", "Bề ngang / độ dày thân"),
    ("MR mat ", "Mặt (mở rộng)"),
];

/// Vùng của thanh "nét mặt" (`_VUNG_NET`, giữ thứ tự dict Python).
const VUNG_NET: [(&str, &str); 16] = [
    ("mui", "mũi"),
    ("moi", "môi"),
    ("nhan trung", "nhân trung"),
    ("mat", "mắt"),
    ("mi", "mí mắt"),
    ("may", "lông mày"),
    ("ma", "má"),
    ("cam", "cằm"),
    ("ham", "hàm"),
    ("tran", "trán"),
    ("tai", "tai"),
    ("so", "sọ"),
    ("co", "cổ"),
    ("thai duong", "thái dương"),
    ("gay", "gáy"),
    ("dau", "đầu"),
];

/// `_THEO_NGUON`: thanh mở rộng không theo quy ước tên.
fn theo_nguon(nguon: &str) -> &'static str {
    match nguon {
        "doan_xuong" => "Dài đoạn xương",
        "chu_vi" => "Chu vi",
        "mat" => "Mặt (mở rộng)",
        _ => NHOM_MO_RONG_KHAC,
    }
}

fn mo_rong(ten: &str) -> Option<&'static str> {
    MO_RONG.iter().find(|(t, _)| ten.starts_with(t)).map(|&(_, n)| n)
}

/// `_tach(ten)[0]`: phần trước `_` đầu tiên; không có `_` thì từ đầu tiên (tách ở dấu cách); một từ → chính nó.
fn dau_ten(ten: &str) -> &str {
    if let Some((dau, duoi)) = ten.split_once('_') {
        if !dau.is_empty() && !duoi.is_empty() {
            return dau;
        }
    }
    let gon = ten.trim();
    match gon.split_once(' ') {
        Some((dau, duoi)) if !dau.is_empty() && !duoi.trim().is_empty() => dau,
        _ => ten,
    }
}

/// `_net(ten)[0]`: nhóm của thanh "NM …"; None nếu tên không theo quy ước.
fn nhom_net(ten: &str) -> Option<String> {
    let than = ten.strip_prefix(TIEN_TO_NET)?.trim();
    if than.is_empty() {
        return None;
    }
    if than.starts_with("khoi ") {
        return Some(NHOM_NET_KHOI.to_string());
    }
    // Vùng dài nhất khớp đầu tên (max của Python trả mục đầu tiên khi bằng độ dài).
    let mut khop: Option<(&str, &str)> = None;
    for &(v, chu) in &VUNG_NET {
        let trung = than == v || than.strip_prefix(v).is_some_and(|r| r.starts_with(' '));
        if trung && khop.is_none_or(|(k, _)| v.len() > k.len()) {
            khop = Some((v, chu));
        }
    }
    let chu = match khop {
        Some((_, chu)) => chu.to_string(),
        None => {
            let tu = than.split(' ').next().unwrap_or(than);
            VUNG_NET.iter().find(|(v, _)| *v == tu).map_or(tu, |&(_, c)| c).to_string()
        }
    };
    Some(format!("{NHOM_NET}{chu}"))
}

/// Nhóm của thanh `ten` có nguồn `nguon` (đúng `ten_nhom(ten, nguon)` của Python).
pub fn nhom_thanh_nguon(ten: &str, nguon: &str) -> String {
    let la_cm = nguon == NGUON_CHARMORPH;
    if let Some(n) = mo_rong(ten) {
        if !la_cm || ten.starts_with("MR ") {
            return n.to_string();
        }
    }
    if !la_cm {
        return nhom_net(ten).unwrap_or_else(|| theo_nguon(nguon).to_string());
    }
    let d = dau_ten(ten).trim();
    if d.is_empty() { NHOM_KHAC.to_string() } else { d.to_string() }
}
