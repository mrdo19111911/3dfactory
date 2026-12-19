//! Từ khoá trong tên mảnh (VAI-2.2, phần luật theo tên). Tên kho dạng "node|vật liệu": xét node trước, không
//! khớp mới xét vật liệu. Tách từ: theo ký tự không phải chữ/số, và thêm từ tách theo chữ hoa kiểu
//! camelCase ("AoNen" → "aonen", "ao", "nen"). Từ khoá ≥ 4 ký tự khớp khi là chuỗi con của một từ; ngắn hơn
//! phải khớp nguyên từ. Thứ tự nhóm = ưu tiên (Cung > Rong > đồ lót > phụ kiện ôm > đồ ngoài ôm). Từ bổ nghĩa
//! `BO_NGHIA_TRONG` trong cùng đoạn đổi lớp đồ mềm thành Trong.

use crate::kieu::{LoaiManh, LopDo};

/// (từ khoá, loại, lớp) theo thứ tự ưu tiên.
const LUAT: &[(&[&str], LoaiManh, LopDo)] = &[
    (&["shoe", "giay", "boot", "heel", "sandal", "dep"], LoaiManh::Cung, LopDo::Giay),
    (&["glass", "kinh", "earring", "earing", "khuyen", "hat", "mu", "mao", "helmet", "necklace"], LoaiManh::Cung, LopDo::PhuKien),
    (&["skirt", "skart", "vay", "choang", "pifeng", "cape", "cloak"], LoaiManh::Rong, LopDo::Ngoai),
    (&["bra", "pantie", "underwear", "stocking", "lingerie", "tat", "lot", "bikini"], LoaiManh::Om, LopDo::Trong),
    (&["glove", "gang", "guard", "guird"], LoaiManh::Om, LopDo::PhuKien),
    (&["top", "shirt", "pants", "jean", "quan", "ao", "jacket", "khoac"], LoaiManh::Om, LopDo::Ngoai),
];

/// Tách từ (chữ thường) của một đoạn tên; thứ tự xác định, có thể lặp.
pub fn tach_tu(s: &str) -> Vec<String> {
    let mut ra = Vec::new();
    for tu in s.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()) {
        ra.push(tu.to_lowercase());
        let mut cur = String::new();
        let mut truoc_thuong = false;
        for c in tu.chars() {
            if c.is_uppercase() && truoc_thuong && !cur.is_empty() {
                ra.push(std::mem::take(&mut cur).to_lowercase());
            }
            truoc_thuong = c.is_lowercase();
            cur.push(c);
        }
        if !cur.is_empty() && cur.len() < tu.len() {
            ra.push(cur.to_lowercase());
        }
    }
    ra
}

/// Từ bổ nghĩa "lớp trong" (khớp NGUYÊN từ): "vay_trong", "vay_lot", "inner_skirt", "UnderShirt" → lớp Trong
/// (váy lót ≠ váy ngoài). Chỉ đổi lớp của đồ mềm (Om/Rong); giày/phụ kiện cứng giữ lớp của nhóm.
const BO_NGHIA_TRONG: &[&str] = &["trong", "lot", "inner", "under", "lining", "petticoat", "slip"];

/// Một đoạn tên khớp nhóm luật nào (đầu tiên theo ưu tiên), kèm bổ nghĩa lớp trong.
fn khop_doan(s: &str) -> Option<(LoaiManh, LopDo)> {
    let tu = tach_tu(s);
    let (loai, lop) = LUAT
        .iter()
        .find(|(kw, _, _)| kw.iter().any(|k| tu.iter().any(|t| t == k || (k.len() >= 4 && t.contains(k)))))
        .map(|&(_, loai, lop)| (loai, lop))?;
    let trong = loai != LoaiManh::Cung && tu.iter().any(|t| BO_NGHIA_TRONG.contains(&t.as_str()));
    Some((loai, if trong { LopDo::Trong } else { lop }))
}

/// (loại, lớp) theo tên; None = tên không nói gì.
pub fn theo_ten(ten: &str) -> (Option<LoaiManh>, Option<LopDo>) {
    match ten.split('|').find_map(khop_doan) {
        Some((loai, lop)) => (Some(loai), Some(lop)),
        None => (None, None),
    }
}

/// Bộ/model thuộc diện LOẠI CỨNG của dự án (học sinh / trẻ vị thành niên; danh sách bỏ hẳn theo tên ở
/// `nguoi3d/vi_du/_thong_ke_ds.py`): không phân loại, không đo, không ghi báo cáo. So không phân biệt hoa thường;
/// "huyen" chỉ khớp ở đầu tên hoặc sau / \ _ . - khoảng trắng ("chuyen" không khớp).
pub fn bo_loai_tru(ten: &str) -> bool {
    let t = ten.to_lowercase();
    const CHUA: [&str; 4] = ["school", "student", "hoc_sinh", "vi_thanh_nien"];
    if CHUA.iter().any(|k| t.contains(k)) {
        return true;
    }
    t.match_indices("huyen").any(|(i, _)| i == 0 || matches!(t.as_bytes()[i - 1], b'/' | b'\\' | b'_' | b' ' | b'.' | b'-'))
}
