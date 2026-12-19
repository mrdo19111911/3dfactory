//! Hình sửa phối hợp: kích hoạt = tích trọng số của hai (hay nhiều) núm (vd jawOpen × mouthClose).
//! MAT-6.3: `sinh_phoi_hop` dựng hình sửa cho một combo trên mặt ghép (`phoi_ghep`) bằng `phoi_sua` (cạnh giãn
//! ≤ đích, tách cặp cắt thêm); kích hoạt đủ khi mọi núm của combo đạt giá trị trong combo.

use crate::kieu::{CapLech, HinhKhung, HinhSua, KhungDinh, LoiMat, NutArkit, TrongNut, Vec3};
use crate::phoi_do::BoDoPhoi;
use crate::phoi_ghep::MatGhep;
use crate::phoi_khep::{khep_dang, KhepVao};
use xuong_mat_hinh::khung_dinh::khung_dinh;
use crate::phoi_kieu::ThamSoPhoiHop;
use crate::phoi_sua::sua_dang_combo_giu;
use crate::sua::ap_hinh_sua;
use xuong_mat::tron::kich_hoat;

/// Hình sửa phối hợp của hai núm, tên `<a>_<b>`, kích hoạt đủ khi cả hai đạt trọng số 1.
pub fn tao_phoi_hop(a: NutArkit, b: NutArkit, hinh: HinhKhung) -> HinhSua {
    HinhSua { ten: format!("{}_{}", a.ten(), b.ten()), kich: vec![(a, 1.0), (b, 1.0)], hinh }
}

/// Hình sửa từ delta (đỉnh, dời m; hệ thế giới như `tron`), kích = (núm, giá trị combo); tên `phoi.<a>_<b>…`.
pub fn hinh_phoi_hop(combo: &[(NutArkit, f32)], delta: &[(u32, Vec3)]) -> HinhSua {
    let ten = combo.iter().map(|(n, _)| n.ten()).collect::<Vec<_>>().join("_");
    let hinh = HinhKhung { chi_so: delta.iter().map(|d| d.0).collect(), delta_khung: delta.iter().map(|d| d.1.to_array()).collect() };
    HinhSua { ten: format!("phoi.{ten}"), kich: combo.to_vec(), hinh }
}

/// Hình sửa phối hợp của `combo` trên mặt `mat` (đã cộng các hình phối hợp `san`): hình cuối (mốc = giá trị combo)
/// của bộ sinh theo mốc lưới (`phoi_luoi`); None nếu không cần / không nhận hình nào. Để đủ lưới trung gian dùng
/// `sinh_luoi` (nhiều hình, mỗi mốc một hình).
pub fn sinh_phoi_hop(mat: &MatGhep, bo: &BoDoPhoi, dong: &[bool], combo: &[(NutArkit, f32)], san: &[HinhSua], ts: &ThamSoPhoiHop) -> Option<HinhSua> {
    sinh_phoi_hop_giu_san(mat, bo, dong, combo, &CapLech::default(), san, ts)
}

/// Như `sinh_phoi_hop` nhưng giữ nguyên lệch hiện tại của các cặp `cap` (vd hai môi mà chính combo đã khép) khi sửa
/// giãn/cắt — không thì nới cạnh kéo hai môi mở lại.
pub fn sinh_phoi_hop_giu(mat: &MatGhep, bo: &BoDoPhoi, dong: &[bool], combo: &[(NutArkit, f32)], cap: &CapLech, ts: &ThamSoPhoiHop) -> Option<HinhSua> {
    sinh_phoi_hop_giu_san(mat, bo, dong, combo, cap, &[], ts)
}

/// Một hình ở mốc = giá trị combo, luật nhận như `phoi_luoi` (chỉ nhận khi giảm vi phạm).
fn sinh_phoi_hop_giu_san(mat: &MatGhep, bo: &BoDoPhoi, dong: &[bool], combo: &[(NutArkit, f32)], cap: &CapLech, san: &[HinhSua], ts: &ThamSoPhoiHop) -> Option<HinhSua> {
    let dang = |n: &[(NutArkit, f32)], s: &[HinhSua]| {
        let mut tat = san.to_vec();
        tat.extend_from_slice(s);
        mat.dang(n, &tat)
    };
    let mot = [crate::phoi_luoi::DiemLuoi { a: 1.0, b: 1.0, nut: combo.to_vec() }];
    let mut h = crate::phoi_luoi::sinh_diem(&dang, bo, dong, &mot, cap, ts).pop()?;
    h.ten = hinh_phoi_hop(combo, &[]).ten;
    Some(h)
}

/// Khép theo dáng thiết kế của vùng (`phoi_khep`) trước khi sửa giãn/cắt. Delta = phần khép (chỉ đỉnh `dong`) +
/// phần sửa giãn/cắt.
pub fn sinh_phoi_hop_khep(mat: &MatGhep, bo: &BoDoPhoi, dong: &[bool], combo: &[(NutArkit, f32)], khep: &KhepVao, ts: &ThamSoPhoiHop) -> Result<Option<HinhSua>, LoiMat> {
    let ts = &ts.cho_combo(combo);
    let p = mat.dang(combo, &[]);
    let khung = khung_dinh(&p, khep.tam, khep.ke);
    let mut q = khep_dang(&p, khep.cap, &khung, khep.ke)?;
    q.iter_mut().zip(&p).zip(dong).filter(|(_, &d)| !d).for_each(|((a, b), _)| *a = *b);
    // Sửa giãn/cắt nhưng giữ các cặp đã khép đúng lệch (không thì nới cạnh kéo hai môi mở lại).
    let c = khep.cap;
    let giu: Vec<(u32, u32, Vec3)> = c.tren.iter().zip(&c.duoi).zip(&c.lech_khung).map(|((&a, &b), l)| (a, b, khung[b as usize].vao_the_gioi(*l))).collect();
    for (i, v) in sua_dang_combo_giu(bo, dong, &q, &giu, ts) {
        q[i as usize] += v;
    }
    let bo_nho = ts.bo_ty_le * bo.canh_tv;
    let d: Vec<(u32, Vec3)> = q.iter().zip(&p).enumerate().map(|(i, (a, b))| (i as u32, *a - *b)).filter(|(_, v)| v.length() > bo_nho).collect();
    Ok((!d.is_empty()).then(|| hinh_phoi_hop(combo, &d)))
}

/// Cộng mọi hình sửa theo kích hoạt hiện tại.
pub fn ap_tat_ca(sua: &[HinhSua], w: &TrongNut, khung: &[KhungDinh], out: &mut [Vec3]) {
    for s in sua {
        let k = kich_hoat(s, w);
        if k > 0.0 {
            ap_hinh_sua(s, k, khung, out);
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn kich_hoat_bang_tich() {
        let k = KhungDinh { t: Vec3::X, b: Vec3::Y, n: Vec3::Z };
        let h = HinhKhung { chi_so: vec![0], delta_khung: vec![[0.0, 0.0, 0.002]] };
        let s = tao_phoi_hop(NutArkit::JawOpen, NutArkit::MouthClose, h);
        assert_eq!(s.ten, "jawOpen_mouthClose");
        let mut w = [0.0; 52];
        w[NutArkit::JawOpen.chi_so()] = 1.0;
        let mut out = vec![Vec3::ZERO];
        ap_tat_ca(std::slice::from_ref(&s), &w, &[k], &mut out);
        assert_eq!(out[0], Vec3::ZERO, "một núm thì chưa kích hoạt");
        w[NutArkit::MouthClose.chi_so()] = 0.5;
        ap_tat_ca(std::slice::from_ref(&s), &w, &[k], &mut out);
        assert!((out[0].z - 0.001).abs() < 1e-7);
    }
}
