//! Kiểm đầu vào chung cho mọi bộ đồ (VAI-2.3): chỉ bắt mảnh ÔM bị LỆCH CỨNG — cả mảnh đặt sai chỗ trong tệp — để
//! loại khỏi vừa dáng/mô phỏng và BÁO (tên, trung vị, độ dời, trung vị sau dời, nhóm), không im lặng.
//!
//! Vì sao: kho `quan_ao/` có tệp mà vài mảnh bị đặt lệch cứng 0,1–0,3 m so với thân (vết của bước tách: xem
//! `tests/chan_doan_vua.rs`). Co/nở theo pháp tuyến không cứu được (kéo về nhầm chi), bước sau hỏng theo. Đồ ôm thật
//! sau co giãn theo chiều cao có trung vị |kc| tới thân cỡ 1–4 cm; trên 5 cm (`NGUONG_XA_THAN`) mới đáng nghi.
//! Nhưng xa thân chưa chắc là đầu vào hỏng: mảnh lệch TĂNG DẦN dọc chi (tư thế nghỉ của tệp khác thân A, ví dụ găng
//! tay) là việc của bước vừa dáng. Nên mảnh bị loại CHỈ khi thêm: tồn tại phép dời cứng (`lech_cung`) ≥ 5 cm đưa
//! trung vị về < 2 cm. Phép dời chỉ để PHÂN LOẠI, không bao giờ áp lên mảnh. Mảnh xa thân mà không lệch cứng được giữ
//! lại và in cảnh báo kèm số. Chỉ xét mảnh Om; Rong/Cung vốn được phép xa thân (váy, giày) nên chỉ được ĐO.
//! Tuần tự, không HashMap → lặp lại bit.

use crate::kieu::{BoDo, LoaiManh, TruongKc};
use crate::lech_cung::uoc_doi_cung;

/// Trung vị |khoảng cách| tới thân (m) của mảnh ôm vượt mức này → mảnh nghi không nằm trên thân.
pub const NGUONG_XA_THAN: f32 = 0.05;

/// Mảnh xa thân bị coi là "không nằm trên thân" khi CẢ phần gần thân nhất của nó cũng xa: phân vị 10 của |kc| > mức
/// này (m). Đo trên do_chien: nhóm đặt lệch cứng p10 = 6,1 / 10,6 / 16,5 / 19,6 cm; găng tay (lệch do tư thế, còn
/// sát thân ở cổ tay) p10 = 1,8 cm; mảnh ôm bình thường ≤ 0,4 cm → khe ≥ 3 lần, đặt ngưỡng 5 cm (cùng số với
/// `NGUONG_XA_THAN`). Thay điều kiện "dời cứng" cũ: tịnh tiến thuần không tách được găng khỏi nhóm đặt lệch.
pub const NGUONG_P10: f32 = 0.05;

/// Nhóm của một mảnh sau kiểm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NhomLech {
    /// Không phải mảnh ôm, hoặc không đo được: không kết luận.
    BoQua,
    /// Mảnh ôm trong ngưỡng (≤ `NGUONG_XA_THAN`).
    Sat,
    /// Xa thân nhưng KHÔNG lệch cứng (lệch dần/không đều): giữ lại, đi tiếp vừa dáng, có cảnh báo.
    XaKhongCung,
    /// Xa thân và cả phần gần nhất (p10) cũng xa: đặt lệch cứng → đầu vào hỏng, loại.
    LechCung,
}

impl NhomLech {
    pub fn ten(self) -> &'static str {
        match self {
            NhomLech::BoQua => "bỏ qua",
            NhomLech::Sat => "sát",
            NhomLech::XaKhongCung => "xa-không-cứng",
            NhomLech::LechCung => "LỆCH CỨNG",
        }
    }
}

/// Độ lệch của một mảnh so với thân.
#[derive(Clone, Debug, PartialEq)]
pub struct DoLech {
    pub ten: String,
    pub loai: LoaiManh,
    /// Trung vị |kc| (m) của đỉnh hữu hạn sau co giãn theo chiều cao; NaN nếu không đo được.
    pub trung_vi: f32,
    /// Độ dời cứng ước lượng (m) và trung vị |kc| sau dời; NaN khi không phải mảnh ôm xa thân.
    pub doi: f32,
    pub sau_doi: f32,
    pub p90_sau_doi: f32,
    /// Phân vị 10 của |kc| (m).
    pub p10: f32,
    pub nhom: NhomLech,
}

impl DoLech {
    /// Mảnh bị loại: nhóm LỆCH CỨNG.
    pub fn hong(&self) -> bool {
        self.nhom == NhomLech::LechCung
    }
}

/// Trung vị |kc| của các đỉnh `dinh · ti_le`; không có đỉnh đo được → NaN.
pub fn trung_vi_tuyet_doi(dinh: &[crate::kieu::Vec3], ti_le: f32, kc: &dyn TruongKc) -> f32 {
    let mut v: Vec<f32> = dinh.iter().map(|p| *p * ti_le).filter(|p| p.is_finite()).map(|p| kc.kc(p).0.abs()).filter(|d| d.is_finite()).collect();
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

/// Phân vị `q` (0..1) của |kc| các đỉnh `dinh · ti_le`; không đo được → NaN.
pub fn phan_vi_tuyet_doi(dinh: &[crate::kieu::Vec3], ti_le: f32, kc: &dyn TruongKc, q: f32) -> f32 {
    let mut v: Vec<f32> = dinh.iter().map(|p| *p * ti_le).filter(|p| p.is_finite()).map(|p| kc.kc(p).0.abs()).filter(|d| d.is_finite()).collect();
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * q) as usize]
}

/// Đo + phân nhóm mọi mảnh của bộ (đã phân loại) sau co giãn `ti_le` (`vua_dang::ti_le_cao`).
pub fn do_lech(bo: &BoDo, kc: &dyn TruongKc, ti_le: f32) -> Vec<DoLech> {
    bo.manh
        .iter()
        .map(|m| {
            let tv = trung_vi_tuyet_doi(&m.dinh, ti_le, kc);
            let mut l = DoLech { ten: m.ten.clone(), loai: m.loai, trung_vi: tv, doi: f32::NAN, sau_doi: f32::NAN, p90_sau_doi: f32::NAN, p10: f32::NAN, nhom: NhomLech::BoQua };
            if m.loai == LoaiManh::Om && tv.is_finite() {
                l.nhom = NhomLech::Sat;
                if tv > NGUONG_XA_THAN {
                    l.p10 = phan_vi_tuyet_doi(&m.dinh, ti_le, kc, 0.1);
                    l.nhom = if l.p10 > NGUONG_P10 { NhomLech::LechCung } else { NhomLech::XaKhongCung };
                    // Độ dời cứng chỉ để IN kèm (thông tin), không quyết định nhóm.
                    if let Some(d) = uoc_doi_cung(&m.dinh, ti_le, kc) {
                        (l.doi, l.sau_doi, l.p90_sau_doi) = (d.doi.length(), d.trung_vi_sau, d.p90_sau);
                    }
                }
            }
            l
        })
        .collect()
}

/// Bộ chỉ còn mảnh hợp lệ + danh sách mảnh hỏng (tên, trung vị m) theo thứ tự mảnh; số mảnh gốc = `bo.manh.len()`.
/// Mảnh xa thân nhưng không lệch cứng được GIỮ và in cảnh báo (stderr) kèm số.
pub fn loc_manh_hong(bo: &BoDo, kc: &dyn TruongKc, ti_le: f32) -> (BoDo, Vec<(String, f32)>) {
    let lech = do_lech(bo, kc, ti_le);
    for l in lech.iter().filter(|l| l.nhom == NhomLech::XaKhongCung) {
        eprintln!(
            "CẢNH BÁO kiểm đầu vào [{}] {}: trung vị {:.1} cm, p10 {:.1} cm (còn sát thân một phần), dời cứng tham khảo {:.1} cm còn {:.1} cm → không lệch cứng, giữ lại cho vừa dáng",
            bo.ten, l.ten, l.trung_vi * 100.0, l.p10 * 100.0, l.doi * 100.0, l.sau_doi * 100.0
        );
    }
    let hong: Vec<(String, f32)> = lech.iter().filter(|l| l.hong()).map(|l| (l.ten.clone(), l.trung_vi)).collect();
    let mut ra = bo.clone();
    let mut i = 0;
    ra.manh.retain(|_| (i += 1, !lech[i - 1].hong()).1);
    (ra, hong)
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::kieu::{Manh, Vec3};

    /// Thân giả: mặt phẳng y = 0 (kc = y), pháp tuyến +y.
    struct Phang;
    impl TruongKc for Phang {
        fn kc(&self, p: Vec3) -> (f32, Vec3) {
            (p.y, Vec3::Y)
        }
    }

    fn manh(ten: &str, loai: LoaiManh, y: f32) -> Manh {
        Manh { ten: ten.into(), loai, dinh: vec![Vec3::new(0.0, y, 0.0); 5], ..Default::default() }
    }

    #[test]
    fn chi_mieng_om_lech_cung_xa_hon_5cm_bi_loai_va_duoc_bao() {
        let bo = BoDo {
            manh: vec![manh("sat", LoaiManh::Om, 0.02), manh("xa", LoaiManh::Om, 0.12), manh("vay", LoaiManh::Rong, 0.30), manh("trong", LoaiManh::Om, -0.03)],
            ..Default::default()
        };
        let (ra, hong) = loc_manh_hong(&bo, &Phang, 1.0);
        assert_eq!(hong.len(), 1);
        assert_eq!(hong[0].0, "xa");
        assert!((hong[0].1 - 0.12).abs() < 1e-6);
        let con: Vec<&str> = ra.manh.iter().map(|m| m.ten.as_str()).collect();
        assert_eq!(con, ["sat", "vay", "trong"], "mảnh rộng xa thân vẫn giữ; mảnh ôm lõm vào thân (|kc| 3 cm) giữ");
    }

    /// Mảnh nhiều đỉnh lệch tăng dần 1–25 cm (phần gần nhất còn sát thân): xa thân nhưng không dời cứng được → KHÔNG loại.
    #[test]
    fn xa_nhung_lech_dan_khong_bi_loai() {
        let dinh: Vec<Vec3> = (0..9).map(|k| Vec3::new(k as f32 * 0.01, 0.01 + 0.03 * k as f32, 0.0)).collect();
        let bo = BoDo { manh: vec![Manh { ten: "gang".into(), loai: LoaiManh::Om, dinh, ..Default::default() }], ..Default::default() };
        let (ra, hong) = loc_manh_hong(&bo, &Phang, 1.0);
        assert!(hong.is_empty() && ra.manh.len() == 1);
        assert_eq!(do_lech(&bo, &Phang, 1.0)[0].nhom, NhomLech::XaKhongCung);
    }

    #[test]
    fn co_gian_theo_chieu_cao_va_khong_do_duoc_khong_ket_luan() {
        let bo = BoDo { manh: vec![manh("a", LoaiManh::Om, 0.08), Manh { ten: "rong".into(), loai: LoaiManh::Om, ..Default::default() }], ..Default::default() };
        assert!(loc_manh_hong(&bo, &Phang, 1.0).1.iter().any(|h| h.0 == "a"));
        assert!(loc_manh_hong(&bo, &Phang, 0.5).1.is_empty(), "co 0,5 → 4 cm ≤ 5 cm");
        assert!(do_lech(&bo, &Phang, 1.0)[1].trung_vi.is_nan());
        assert!(!do_lech(&bo, &Phang, 1.0)[1].hong());
    }
}
