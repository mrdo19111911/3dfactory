//! Tên tệp của thư viện mẫu (phần của `thu_vien.rs`, GD-5.1): suy tên tệp an toàn từ tên hiển thị và nhận đuôi
//! tệp không phân biệt hoa thường. Dùng qua `thu_vien::{ten_tep, TOI_DA_TEN_TEP}`.

/// Số ký tự tối đa của tên tệp suy từ tên hiển thị (chừa chỗ cho hậu tố `_k`, `.json` và đường dẫn thư mục).
pub const TOI_DA_TEN_TEP: usize = 100;

/// Tên thiết bị dành riêng của Windows (so sau khi đã chữ thường; `con.json` cũng bị Windows coi là thiết bị).
const TEN_THIET_BI: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Tên tệp an toàn từ tên hiển thị: chữ thường a-z, số, `-`, `_`; ký tự khác → `_`; rỗng → "mau";
/// cắt còn `TOI_DA_TEN_TEP` ký tự (theo ký tự, không cắt giữa ký tự); tên thiết bị Windows (`CON`, `nul`,
/// `com1`, `LPT1`…) → thêm hậu tố `_mau`. Kết quả luôn dùng được làm tên tệp trên Windows/Linux/macOS.
pub fn ten_tep(ten: &str) -> String {
    let mut s: String = ten
        .trim()
        .chars()
        .take(TOI_DA_TEN_TEP)
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '_' })
        .collect();
    if s.is_empty() {
        s.push_str("mau");
    } else if TEN_THIET_BI.contains(&s.as_str()) {
        s.push_str("_mau");
    }
    s
}

/// `ten` bỏ đuôi `duoi` (so ASCII không phân biệt hoa thường). None = không mang đuôi đó.
pub(crate) fn cat_duoi<'a>(ten: &'a str, duoi: &str) -> Option<&'a str> {
    let k = ten.len().checked_sub(duoi.len())?;
    (ten.is_char_boundary(k) && ten[k..].eq_ignore_ascii_case(duoi)).then(|| &ten[..k])
}
