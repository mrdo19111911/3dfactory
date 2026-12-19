//! Lưới trọng số trung gian của combo + sinh hình sửa phối hợp THEO MỐC (MAT-6.3, giãn ≤ 2× chấm cả ở w trung gian).
//!
//! - Nhóm núm: A = núm đầu của combo + núm gương của nó (nếu có trong combo), B = các núm còn lại. Điểm lưới (a, b) ∈
//!   `MOC`² (combo một nhóm: chỉ a): núm nhóm A = giá trị combo × a, nhóm B = giá trị combo × b.
//! - Hình sửa ở điểm (a, b) có mốc kích = chính giá trị các núm ở điểm đó: kích = Π min(w/mốc, 1) (`tron::kich_hoat`).
//!   Hình một mốc (a = b = 1) với kích tích w_a·w_b chỉ còn 25 % ở (0,5; 0,5), nên lỗi giữa hành trình không được
//!   sửa; dựng tuần tự theo a + b tăng, mỗi điểm trên dáng đã cộng mọi hình trước đó → ở đúng điểm lưới mọi hình có
//!   mốc ≤ điểm đều kích đủ.
//! - Lưới sinh và lưới kiểm của bộ sinh là lưới DÀY (`moc_day`: mốc + trung điểm): điểm trung gian hỏng được sinh
//!   hình riêng với mốc kích ở chính điểm đó (kiểu in-between).
//! - Luật nhận: chỉ giữ hình sửa khi vi phạm của CẢ lưới giảm (có biên; thứ tự: cặp cắt thêm sâu > `sau_cham`, số
//!   cạnh > `gian_toi_da`, phần giãn vượt) và không điểm nào sâu hơn đầu vào quá ngưỡng; lõi sinh ở `phoi_sinh`.

use crate::kieu::{CapLech, HinhSua, NutArkit, Vec3};
use crate::phoi_do::BoDoPhoi;
use crate::phoi_ghep::MatGhep;
use crate::phoi_kieu::ThamSoPhoiHop;
use crate::phoi_sinh::{chuan_bi, sinh_tu_dau_vao};
use xuong_mat::bang_arkit::doi_ben;

/// Mốc trung gian của lưới (kế hoạch: {0,25; 0,5; 0,75; 1}).
pub const MOC: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

/// Một điểm lưới: (a, b) và trọng số các núm.
#[derive(Clone, Debug, PartialEq)]
pub struct DiemLuoi {
    pub a: f32,
    pub b: f32,
    pub nut: Vec<(NutArkit, f32)>,
}

/// `true` = núm thuộc nhóm A (núm đầu + gương của nó).
pub fn nhom_a(combo: &[(NutArkit, f32)]) -> Vec<bool> {
    let dau = combo.first().map(|x| x.0);
    combo.iter().map(|(n, _)| dau.is_some_and(|d| *n == d || *n == doi_ben(d))).collect()
}

/// Mốc lưới DÀY: `MOC` và trung điểm mỗi khoảng (0, MOC₀), (MOCᵢ, MOCᵢ₊₁) — lời 6.3 chấm cả ở w trung gian; đo đợt 16:
/// giữa hai mốc giãn / xuyên vượt ngưỡng dù mọi mốc đạt (kích tuyến tính từng đoạn giữa mốc, dáng vùng thì không).
pub fn moc_day() -> Vec<f32> {
    let mut v = Vec::with_capacity(2 * MOC.len());
    let mut truoc = 0.0f32;
    for &m in &MOC {
        v.extend([0.5 * (truoc + m), m]);
        truoc = m;
    }
    v
}

/// Các điểm lưới mốc `MOC` của combo, thứ tự a + b tăng rồi a tăng (tất định).
pub fn diem_luoi(combo: &[(NutArkit, f32)]) -> Vec<DiemLuoi> {
    diem_tren(combo, &MOC)
}

/// Các điểm lưới DÀY (`moc_day`) của combo — lưới sinh và lưới kiểm của bộ sinh; cùng thứ tự như `diem_luoi`.
pub fn diem_luoi_day(combo: &[(NutArkit, f32)]) -> Vec<DiemLuoi> {
    diem_tren(combo, &moc_day())
}

/// Điểm lưới trên các mốc `moc` (tăng dần; combo một nhóm: chỉ a, b = a).
fn diem_tren(combo: &[(NutArkit, f32)], moc: &[f32]) -> Vec<DiemLuoi> {
    let a_ = nhom_a(combo);
    let co_b = a_.iter().any(|x| !x);
    let mut ds = Vec::new();
    let cuoi = moc.len().saturating_sub(1);
    for &a in moc {
        for &b in if co_b { moc } else { &moc[cuoi..] } {
            let nut = combo.iter().zip(&a_).map(|(&(n, w), &la)| (n, w * if la { a } else { b })).collect();
            ds.push(DiemLuoi { a, b: if co_b { b } else { a }, nut });
        }
    }
    ds.sort_by(|x, y| (x.a + x.b).total_cmp(&(y.a + y.b)).then(x.a.total_cmp(&y.a)));
    ds
}

/// Hình sửa phối hợp theo mốc lưới cho `combo`. `giu` = cặp (trên, dưới) cần giữ lệch hiện tại khi sửa (vd hai môi
/// mà chính combo khép — mouthClose); rỗng nếu không có. Trả các hình đã nhận (có thể rỗng). Nhiều combo: dùng
/// `phoi_sinh::sinh_nhieu` (song song).
pub fn sinh_luoi(mat: &MatGhep, bo: &BoDoPhoi, dong: &[bool], combo: &[(NutArkit, f32)], giu: &CapLech, ts: &ThamSoPhoiHop) -> Vec<HinhSua> {
    sinh_luoi_voi(&|n: &[(NutArkit, f32)], s: &[HinhSua]| mat.dang_doi(n, s), bo, dong, combo, giu, ts)
}

/// Hàm dáng: (núm, hình sửa phối hợp đã có) → lưới.
pub type HamDang<'a> = dyn Fn(&[(NutArkit, f32)], &[HinhSua]) -> Vec<Vec3> + 'a;

/// Như `sinh_luoi` với hàm dáng tuỳ chọn (vd `MatGhep::dang` hay bản qua `BoTron` — đo độ nhạy).
pub fn sinh_luoi_voi(dang: &HamDang, bo: &BoDoPhoi, dong: &[bool], combo: &[(NutArkit, f32)], giu: &CapLech, ts: &ThamSoPhoiHop) -> Vec<HinhSua> {
    sinh_diem(dang, bo, dong, &diem_luoi_day(combo), giu, ts)
}

/// Sinh trên các điểm `ds` (đã xếp thứ tự): dáng tính một lần bằng `dang` rồi lõi thuần `phoi_sinh::sinh_tu_dau_vao`
/// (luật nhận theo CẢ lưới, có biên; hai ứng viên; `SO_LUOT` lượt).
pub fn sinh_diem(dang: &HamDang, bo: &BoDoPhoi, dong: &[bool], ds: &[DiemLuoi], giu: &CapLech, ts: &ThamSoPhoiHop) -> Vec<HinhSua> {
    sinh_tu_dau_vao(bo, dong, &chuan_bi(dang, bo, ds, giu), ts)
}

#[cfg(test)]
mod thu {
    use super::*;
    use NutArkit::*;

    #[test]
    fn luoi_hai_nhom_va_mot_nhom() {
        let c = [(MouthSmileLeft, 1.0), (MouthSmileRight, 1.0), (EyeSquintLeft, 1.0), (EyeSquintRight, 1.0)];
        assert_eq!(nhom_a(&c), vec![true, true, false, false]);
        let d = diem_luoi(&c);
        assert_eq!(d.len(), 16);
        assert_eq!((d[0].a, d[0].b), (0.25, 0.25));
        assert_eq!((d[15].a, d[15].b), (1.0, 1.0));
        assert_eq!(d[1].nut[0].1, 0.25);
        assert!(d.windows(2).all(|w| w[0].a + w[0].b <= w[1].a + w[1].b));
        let m = diem_luoi(&[(EyeBlinkLeft, 1.0), (EyeBlinkRight, 1.0)]);
        assert_eq!(m.iter().map(|x| x.a).collect::<Vec<_>>(), MOC.to_vec());
        assert_eq!(moc_day(), vec![0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0]);
        let dd = diem_luoi_day(&c);
        assert_eq!(dd.len(), 64);
        assert!(d.iter().all(|x| dd.contains(x)), "lưới dày chứa lưới mốc");
        assert_eq!(diem_luoi_day(&[(EyeBlinkLeft, 1.0), (EyeBlinkRight, 1.0)]).len(), 8);
    }
}
