//! Test của BoKhung (phần dựng/tra đã viết thật).

use super::*;

fn x(ten: &str, cha: Option<usize>, y: f32) -> Xuong {
    Xuong { ten: ten.into(), cha, nghi: Mat4::from_translation(Vec3::new(0.0, y, 0.0)), dai: 0.1, lop: LopXuong::Chinh }
}

fn khung3() -> BoKhung {
    BoKhung::moi(vec![x("a", None, 0.0), x("b", Some(0), 0.1), x("c", Some(0), 0.2)], vec![(TenVrm::Hips, 0)])
        .unwrap()
}

#[test]
fn tra_ten_va_vrm() {
    let k = khung3();
    assert_eq!(k.so_xuong(), 3);
    assert_eq!(k.vi_tri("c"), Some(2));
    assert_eq!(k.vi_tri("z"), None);
    assert_eq!(k.vrm("hips"), Some(0));
    assert_eq!(k.vrm_xuong(TenVrm::Hips), Some(0));
    assert_eq!(k.vrm_cua(0), Some(TenVrm::Hips));
    assert_eq!(k.vrm_cua(1), None);
    assert_eq!(k.con(0).collect::<Vec<_>>(), vec![1, 2]);
    assert!(k.duoi(1).abs_diff_eq(Vec3::new(0.0, 0.2, 0.0), 1e-6));
    assert!(k.nghich_gan_cua(2).abs_diff_eq(Mat4::from_translation(Vec3::new(0.0, -0.2, 0.0)), 1e-6));
}

#[test]
fn tu_choi_sai() {
    assert!(matches!(BoKhung::moi(vec![x("a", None, 0.0), x("a", Some(0), 0.0)], vec![]), Err(LoiKieu::TenTrung(_))));
    assert!(matches!(BoKhung::moi(vec![x("a", Some(0), 0.0)], vec![]), Err(LoiKieu::ChaSau { .. })));
    assert!(BoKhung::moi(vec![x("a", None, 0.0)], vec![(TenVrm::Hips, 3)]).is_err());
    assert!(BoKhung::moi(vec![x("a", None, 0.0)], vec![(TenVrm::Hips, 0), (TenVrm::Hips, 0)]).is_err());
    let mut nan = x("a", None, 0.0);
    nan.dai = f32::NAN;
    assert!(BoKhung::moi(vec![nan], vec![]).is_err());
    let mut am = x("a", None, 0.0);
    am.dai = -1.0;
    assert!(BoKhung::moi(vec![am], vec![]).is_err());
    assert!(BoKhung::moi(vec![], vec![]).is_ok());
    assert_eq!(BoKhung::rong().so_xuong(), 0);
}

/// Cổng LOI-1.3: `vi_tri` trên 800 xương ≤ 1 µs/lần (chạy: `cargo test -p xuong-kieu --release -- --ignored
/// do_vi_tri_800 --nocapture`). Người kiểm đo 35,3 ns ở release.
#[test]
#[ignore]
fn do_vi_tri_800() {
    let ten: Vec<String> = (0..800).map(|i| format!("DEF-xuong.{i:03}.L")).collect();
    let xs = (0..800).map(|i| x(&ten[i], i.checked_sub(1), i as f32 * 0.01)).collect();
    let k = BoKhung::moi(xs, vec![]).unwrap();
    for (i, t) in ten.iter().enumerate() {
        assert_eq!(k.vi_tri(t), Some(i));
    }
    let lan = 200_000usize;
    let bd = std::time::Instant::now();
    let mut tong = 0usize;
    for j in 0..lan {
        tong += std::hint::black_box(&k).vi_tri(std::hint::black_box(&ten[j % 800])).unwrap_or(0);
    }
    let ns = bd.elapsed().as_secs_f64() * 1e9 / lan as f64;
    std::hint::black_box(tong);
    println!("ĐO vi_tri 800 xương: {ns:.1} ns/lần (ngưỡng ≤ 1000 ns)");
    assert!(ns <= 1000.0, "vi_tri {ns:.1} ns > 1 µs");
}

#[test]
fn lop_xuong_ten() {
    assert_eq!(LopXuong::tu_ten("mem"), Some(LopXuong::Mem));
    assert_eq!(LopXuong::Xoan.ten(), "xoan");
    assert_eq!(LopXuong::tu_ten("la"), None);
}
