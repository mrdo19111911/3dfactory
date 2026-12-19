//! Phân loại mảnh (VAI-2.2): Om / Rong / Cung + lớp đồ. Thứ tự: từ khoá trong tên mảnh ("node|vật liệu", node
//! xét trước; bổ nghĩa "trong/lot/inner/under" → lớp Trong) → luật hình học `lop_hinh` (giày, cỡ hộp bao, tỉ lệ
//! sát thân, nằm dưới mảnh khác của bộ → Trong) → mặc định Om/Ngoai; cuối cùng ghi đè tay
//! `phan_loai_manh.json` (ghi đè THẮNG luật).
//!
//! Định dạng ghi đè: `[{"bo": "...", "manh": "...", "loai": "om|rong|cung", "lop": "trong|ngoai|giay|phu_kien"}]`
//! (`loai`, `lop` tuỳ chọn).

use crate::kieu::{BoDo, GhiDeManh, LoaiManh, LopDo, Manh, NguonPhanLoai, PhanLoai, ThanMac, TruongKc};
use crate::lop_hinh::suy_hinh;
use crate::tu_khoa_manh::theo_ten;

/// Hộp bao có đường chéo < mức này (m) → Cung (kính, khuyên, mũ nhỏ).
pub const CHEO_CUNG: f32 = 0.25;
/// Đỉnh có |kc| tới thân ≤ mức này (m) là "sát thân".
pub const SAT_THAN: f32 = 0.03;
/// Tỉ lệ đỉnh sát thân ≥ mức này → Om; dưới → Rong.
pub const TI_LE_OM: f32 = 0.8;
/// Số đỉnh lấy mẫu tối đa khi đo hình học (bước đều, xác định).
pub const MAU_TOI_DA: usize = 4096;

/// Luật hình học của MỘT mảnh lẻ (không bộ, không thân: bỏ luật giày và lớp Trong) — chỉ trả loại; xem
/// `lop_hinh::suy_hinh`. None khi mảnh không có đỉnh. Kc không hữu hạn tính là KHÔNG sát thân (tỉ lệ giảm →
/// thiên về Rong, và được đếm ở `ti_le_sat_than`).
pub fn theo_hinh(m: &Manh, than_kc: &dyn TruongKc) -> Option<LoaiManh> {
    suy_hinh(std::slice::from_ref(m), 0, None, than_kc).map(|x| x.0)
}

/// (tỉ lệ đỉnh mẫu có |kc| ≤ `SAT_THAN`, số đỉnh mẫu có kc không hữu hạn).
pub fn ti_le_sat_than(m: &Manh, than_kc: &dyn TruongKc) -> (f32, u32) {
    let buoc = m.dinh.len().div_ceil(MAU_TOI_DA).max(1);
    let (mut sat, mut tong, mut hong) = (0u32, 0u32, 0u32);
    for &p in m.dinh.iter().step_by(buoc) {
        let d = than_kc.kc(p).0;
        hong += (!d.is_finite()) as u32;
        sat += (d.abs() <= SAT_THAN) as u32;
        tong += 1;
    }
    (if tong == 0 { 0.0 } else { sat as f32 / tong as f32 }, hong)
}

/// Phân loại một mảnh lẻ, có lý do. `than_kc` = None (chưa có thân) → chỉ dùng tên, còn lại mặc định.
pub fn phan_loai_chi_tiet(m: &Manh, than_kc: Option<&dyn TruongKc>) -> PhanLoai {
    phan_loai_trong_bo(std::slice::from_ref(m), 0, None, than_kc)
}

/// Phân loại mảnh `i` trong ngữ cảnh cả bộ (cần cho lớp Trong: mảnh nằm dưới mảnh khác) và thân (luật giày).
/// Tên nói được → theo tên; tên im → `lop_hinh::suy_hinh`; không có thân → mặc định Om/Ngoai.
pub fn phan_loai_trong_bo(bo: &[Manh], i: usize, than: Option<&ThanMac>, than_kc: Option<&dyn TruongKc>) -> PhanLoai {
    if let (Some(loai), Some(lop)) = theo_ten(&bo[i].ten) {
        return PhanLoai { loai, lop, nguon: NguonPhanLoai::Ten };
    }
    match than_kc.and_then(|k| suy_hinh(bo, i, than, k)) {
        Some((loai, lop)) => PhanLoai { loai, lop, nguon: NguonPhanLoai::HinhHoc },
        None => PhanLoai { loai: LoaiManh::Om, lop: LopDo::Ngoai, nguon: NguonPhanLoai::MacDinh },
    }
}

/// Phân loại MỘT mảnh lẻ theo luật (tên → hình học có luật giày → mặc định).
pub fn phan_loai(m: &Manh, than: &ThanMac, than_kc: &dyn TruongKc) -> (LoaiManh, LopDo) {
    let p = phan_loai_trong_bo(std::slice::from_ref(m), 0, Some(than), Some(than_kc));
    (p.loai, p.lop)
}

/// Đọc nội dung `phan_loai_manh.json`. Lỗi: JSON sai, thiếu `bo`/`manh`, `loai`/`lop` lạ.
pub fn doc_ghi_de(json: &str) -> Result<Vec<GhiDeManh>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("phan_loai_manh.json: {e}"))?;
    let ds = v.as_array().ok_or("phan_loai_manh.json: gốc phải là mảng")?;
    ds.iter()
        .enumerate()
        .map(|(i, o)| {
            let chuoi = |k: &str| o.get(k).and_then(|x| x.as_str());
            let bat_buoc = |k: &str| chuoi(k).map(str::to_string).ok_or_else(|| format!("mục {i}: thiếu `{k}`"));
            let loai = match chuoi("loai") {
                Some(s) => Some(LoaiManh::tu_ten(s).ok_or_else(|| format!("mục {i}: loai lạ `{s}`"))?),
                None => None,
            };
            let lop = match chuoi("lop") {
                Some(s) => Some(LopDo::tu_ten(s).ok_or_else(|| format!("mục {i}: lop lạ `{s}`"))?),
                None => None,
            };
            Ok(GhiDeManh { bo: bat_buoc("bo")?, manh: bat_buoc("manh")?, loai, lop })
        })
        .collect()
}

/// Áp ghi đè cho các mảnh của `bo` (khớp `bo.ten` + `manh.ten`; nhiều mục cùng khớp → mục SAU thắng).
pub fn ap_ghi_de(bo: &mut BoDo, gd: &[GhiDeManh]) {
    for g in gd.iter().filter(|g| g.bo == bo.ten) {
        for m in bo.manh.iter_mut().filter(|m| m.ten == g.manh) {
            if let Some(l) = g.loai {
                m.loai = l;
            }
            if let Some(l) = g.lop {
                m.lop = l;
            }
        }
    }
}

/// Phân loại cả bộ: luật (ngữ cảnh cả bộ) cho mọi mảnh trên hình học GỐC, rồi `ap_ghi_de` (ghi đè thắng).
pub fn phan_loai_bo(bo: &mut BoDo, than: &ThanMac, than_kc: &dyn TruongKc, gd: &[GhiDeManh]) {
    let kq: Vec<PhanLoai> = (0..bo.manh.len()).map(|i| phan_loai_trong_bo(&bo.manh, i, Some(than), Some(than_kc))).collect();
    for (m, p) in bo.manh.iter_mut().zip(kq) {
        m.loai = p.loai;
        m.lop = p.lop;
    }
    ap_ghi_de(bo, gd);
}
