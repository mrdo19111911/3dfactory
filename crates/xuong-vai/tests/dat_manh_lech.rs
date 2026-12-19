//! Test nhanh (dữ liệu giả, không cần model) của `dat_manh_lech`: cụm mảnh lệch cứng được dời cứng về thân cùng nhau,
//! không mất tam giác; mảnh không khớp dáng thân thì không nhận và giữ chỗ; mảnh sát thân không bị động.

use xuong_vai::dat_manh_lech::dat_lai_manh_lech;
use xuong_vai::kieu::{BoDo, LoaiManh, Manh, TruongKc, Vec3};
use xuong_vai::lech_cung::SAU_DOI_MAX;


/// Thân giả: cầu bán kính 0,2 m tâm (0; 1; 0).
struct Cau;
impl TruongKc for Cau {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let v = p - Vec3::new(0.0, 1.0, 0.0);
        (v.length() - 0.2, v.normalize_or_zero())
    }
}

/// Chỏm cầu bán kính `r` (lưới tam giác), phía +z, dời `t`.
fn chom(ten: &str, r: f32, t: Vec3, n: usize) -> Manh {
    let mut dinh = Vec::new();
    for i in 0..=n {
        for j in 0..=n {
            let (a, b) = (-0.6 + 1.2 * i as f32 / n as f32, -0.6 + 1.2 * j as f32 / n as f32);
            dinh.push(Vec3::new(0.0, 1.0, 0.0) + r * Vec3::new(a.sin() * b.cos(), b.sin(), a.cos() * b.cos()) + t);
        }
    }
    let k = |i: usize, j: usize| (i * (n + 1) + j) as u32;
    let tam = (0..n).flat_map(|i| (0..n).flat_map(move |j| [[k(i, j), k(i + 1, j), k(i + 1, j + 1)], [k(i, j), k(i + 1, j + 1), k(i, j + 1)]])).collect();
    Manh { ten: ten.into(), loai: LoaiManh::Om, dinh, tam, ..Default::default() }
}

fn than() -> Vec<Vec3> {
    vec![Vec3::new(-0.2, 0.8, -0.2), Vec3::new(0.2, 1.2, 0.2)]
}

#[test]
fn cum_lech_cung_duoc_doi_ve_than_cung_nhau_khong_doi_tam_giac() {
    let t = Vec3::new(0.45, 0.05, 0.0);
    let mut bo = BoDo { manh: vec![chom("ao", 0.203, t, 12), chom("khoa", 0.204, t + Vec3::new(0.0, 0.0, 0.001), 3)], ..Default::default() };
    let tam0: Vec<usize> = bo.manh.iter().map(|m| m.tam.len()).collect();
    let r = dat_lai_manh_lech(&mut bo, &than(), &Cau);
    assert_eq!(r.len(), 1, "một cụm: {r:?}");
    assert!(r[0].nhan && r[0].sau < 0.01 && (r[0].doi + t).length() < 0.02, "{r:?}");
    assert!(bo.manh.iter().flat_map(|m| &m.dinh).all(|p| Cau.kc(*p).0.abs() < 0.02), "về sát thân");
    assert_eq!(bo.manh.iter().map(|m| m.tam.len()).collect::<Vec<_>>(), tam0, "không mất tam giác");
}

#[test]
fn manh_khong_khop_dang_than_thi_khong_nhan_va_giu_cho() {
    // Chỏm cầu bán kính 0,6 m (dẹt hơn hẳn thân 0,2 m): không phép tịnh tiến nào đưa trung vị |kc| < 2 cm.
    let mut bo = BoDo { manh: vec![chom("tam", 0.6, Vec3::new(0.0, 0.0, 0.2), 12)], ..Default::default() };
    let goc = bo.manh[0].dinh.clone();
    let r = dat_lai_manh_lech(&mut bo, &than(), &Cau);
    assert!(r.len() == 1 && !r[0].nhan && r[0].sau >= SAU_DOI_MAX, "{r:?}");
    assert_eq!(bo.manh[0].dinh, goc, "không nhận → giữ nguyên chỗ");
}

#[test]
fn manh_sat_than_khong_bi_dong() {
    let mut bo = BoDo { manh: vec![chom("sat", 0.205, Vec3::ZERO, 8)], ..Default::default() };
    assert!(dat_lai_manh_lech(&mut bo, &than(), &Cau).is_empty());
}
