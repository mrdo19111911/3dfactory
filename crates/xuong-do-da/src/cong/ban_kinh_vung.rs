//! Bán kính vùng đếm R và bán kính mỏm R_mỏm của một vùng khớp — LUẬT CHUNG theo loại khớp × cỡ người.
//! Cùng định nghĩa với bản Python `xuong/vang_py/_sinh_da_do_nen_thuoc.py` (`ban_kinh`, `ti_le_co`).
//!
//! - Cỡ người = chiều cao lưới nghỉ theo trục lên (y glTF) = max y − min y (f32). Tỉ lệ s = cao / `CAO_THAM_CHIEU`
//!   (chiều cao Antonia mặc định — nhân vật bảng dưới được định nghĩa trên; Antonia ra s = 1 đúng từng bit nên R
//!   trùng số cũ đã kiểm).
//! - Bảng (cỡ tham chiếu, m): khuỷu (LowerArm) 0,12 / mỏm 0,07; gối (LowerLeg) 0,16 / 0,10; háng (UpperLeg) 0,22 /
//!   0,16; vai (UpperArm, Shoulder) 0,18 / 0,12 (vùng: thước người kiểm `tu_the.py`; mỏm: quy ước nền SOI_DA);
//!   cổ/đầu 0,17 (hộp SOI_DA) / 0,07. Khớp khác: R = max(dài xương, dài xương cha) (đã theo cỡ), mỏm 0,07 × s.
//! - Thước v4 (DA-2.10 vòng 2), CHỈ khớp NGÓN (`la_khop_ngon`): R_mỏm = `C_MOM_NGON` × dài đốt của vùng (tự theo cỡ).
//!   0,07·s cũ (≈ 3 đốt ngón) bao cả mu các khớp kế bên đang gập, nên da cứng cũng đo lồi > 2 mm.

use xuong_kieu::kieu::*;

/// Chiều cao (m, trục y, lưới nghỉ f32) của Antonia mặc định.
pub const CAO_THAM_CHIEU: f32 = 1.746_813_4;

/// (chuỗi con của tên VRM, R vùng, R mỏm) ở cỡ tham chiếu; xét theo thứ tự.
pub const BANG_BAN_KINH: [(&str, f32, f32); 5] =
    [("LowerArm", 0.12, 0.07), ("LowerLeg", 0.16, 0.10), ("UpperLeg", 0.22, 0.16), ("UpperArm", 0.18, 0.12), ("Shoulder", 0.18, 0.12)];
/// Cổ / đầu: (R vùng, R mỏm).
pub const CO_DAU: (f32, f32) = (0.17, 0.07);
/// R mỏm cho khớp không có trong bảng (cỡ tham chiếu).
pub const BAN_KINH_MOM_KHAC: f32 = 0.07;
/// Chuỗi con tên VRM của khớp ngón (cùng tập với Python `KHOP_NGON`).
pub const KHOP_NGON: [&str; 5] = ["Thumb", "Index", "Middle", "Ring", "Little"];
/// R mỏm khớp ngón = `C_MOM_NGON` × dài đốt. Khớp kế sau cách tâm đúng 1 dài đốt, nên với 0,5 vùng mỏm của hai khớp
/// liền nhau chỉ chạm ở trung điểm đốt, không bao mu khớp kế bên. Chọn theo hình học một lần, không dò theo số đo.
pub const C_MOM_NGON: f32 = 0.5;

/// Xương `i` là đốt ngón (tên VRM chứa một chuỗi của `KHOP_NGON`).
pub fn la_khop_ngon(k: &BoKhung, i: usize) -> bool {
    let ten = k.vrm_cua(i).map(|t| t.ten()).unwrap_or("");
    KHOP_NGON.iter().any(|s| ten.contains(s))
}

/// Chiều cao lưới (max y − min y), f32; lưới rỗng → 0.
pub fn cao(dinh: &[Vec3]) -> f32 {
    if dinh.is_empty() {
        return 0.0;
    }
    let (lo, hi) = dinh.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.y), b.max(p.y)));
    hi - lo
}

/// Tỉ lệ cỡ người s = cao / `CAO_THAM_CHIEU`.
pub fn ti_le_co(dinh: &[Vec3]) -> f32 {
    cao(dinh) / CAO_THAM_CHIEU
}

/// (R vùng, R mỏm) của xương `i` ở tỉ lệ cỡ `s`.
pub fn ban_kinh(k: &BoKhung, i: usize, s: f32) -> (f32, f32) {
    let ten = k.vrm_cua(i).map(|t| t.ten()).unwrap_or("");
    if let Some(&(_, r, rm)) = BANG_BAN_KINH.iter().find(|(c, _, _)| ten.contains(c)) {
        return (r * s, rm * s);
    }
    if ten == "neck" || ten == "head" {
        return (CO_DAU.0 * s, CO_DAU.1 * s);
    }
    let cha = k.xuong[i].cha.map(|c| k.xuong[c].dai).unwrap_or(0.0);
    let rm = if la_khop_ngon(k, i) { C_MOM_NGON * k.xuong[i].dai } else { BAN_KINH_MOM_KHAC * s };
    (k.xuong[i].dai.max(cha), rm)
}
