//! Sửa nhỏ: `SoDoXuyen::so_dinh_khong_huu_han` — đỉnh/kc NaN, vô cực được đếm, không bỏ qua im lặng.

use xuong_kieu::kieu::Vec3;
use xuong_va_cham::gia::{XorShift, SEED};
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::do_xuyen::{do_xuyen, do_xuyen_dem};
use xuong_vai::gia::{self, TruGiai, R_THAN};

/// Trường kc trả NaN cho điểm có x > 0.12 (giả lập trường hỏng).
struct KcHong;
impl TruongKc for KcHong {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        if p.x > 0.104 { (f32::NAN, Vec3::Y) } else { TruGiai::than().kc(p) }
    }
}

#[test]
fn dem_dinh_khong_huu_han() {
    let mut d = gia::ao_tru().dinh;
    let goc = do_xuyen(&d, &TruGiai::than(), &[]);
    assert_eq!(goc.so_dinh_khong_huu_han, 0);
    let mut r = XorShift::moi(SEED);
    let mut hong = std::collections::BTreeSet::new();
    for k in 0..25 {
        let i = r.chi_so(d.len());
        d[i] = if k % 2 == 0 { Vec3::new(f32::NAN, 1.2, 0.0) } else { Vec3::new(0.0, f32::INFINITY, 0.0) };
        hong.insert(i);
    }
    // Lún 2 mm một đỉnh còn tốt để có xuyên.
    let tot = (0..d.len()).find(|i| !hong.contains(i)).unwrap();
    let n = Vec3::new(d[tot].x, 0.0, d[tot].z).normalize();
    d[tot] = Vec3::new(0.0, d[tot].y, 0.0) + n * (R_THAN - 0.002);
    let s = do_xuyen_dem(&d, &TruGiai::than(), &[]);
    assert_eq!(s.so_dinh_khong_huu_han, hong.len() as u32);
    assert_eq!(s.so_dinh_xuyen, 1);
    assert!((s.xuyen_max_mm - 2.0).abs() < 0.01);
    let s2 = do_xuyen_dem(&gia::ao_tru().dinh, &KcHong, &[]);
    let mong = gia::ao_tru().dinh.iter().filter(|p| p.x > 0.104).count() as u32;
    assert!(mong > 0);
    assert_eq!(s2.so_dinh_khong_huu_han, mong);
}
