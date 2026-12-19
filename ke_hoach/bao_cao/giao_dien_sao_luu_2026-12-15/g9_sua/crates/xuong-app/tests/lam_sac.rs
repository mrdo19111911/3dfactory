//! G-6: bảng làm sắc alpha + chọn theo cờ. Giá trị mong đợi tính tay: a'·255 = 8·byte − 586,5, kẹp 0..255, tròn nửa lên.
use std::borrow::Cow;
use xuong_app::lam_sac::{bang_tra, chon, lam_sac};
use xuong_kieu::vat_lieu::AnhRgba8;

fn anh(dl: Vec<u8>, r: u32, c: u32) -> AnhRgba8 {
    AnhRgba8 { rong: r, cao: c, dl, srgb: true }
}

#[test]
fn bang_tra_dung() {
    let b = bang_tra();
    // 0 → −586,5 → 0; 0,29·255≈74 → 5,5 → 6; 0,35·255≈89 → 125,5 → 126; 0,41·255≈105 → 253,5 → 254; 255 → kẹp 255
    for (vao, ra) in [(0usize, 0u8), (74, 6), (89, 126), (105, 254), (255, 255)] {
        assert_eq!(b[vao], ra, "alpha {vao}");
    }
    assert!(b.windows(2).all(|w| w[0] <= w[1]), "đơn điệu");
}

#[test]
fn rgb_giu_va_anh_vao_khong_doi() {
    let dl: Vec<u8> = (0..4 * 16).map(|i| (i * 37 % 256) as u8).collect();
    let g = anh(dl.clone(), 4, 4);
    let ra = lam_sac(&g);
    assert_eq!(g.dl, dl, "ảnh vào không bị sửa");
    let b = bang_tra();
    for (p, q) in dl.chunks_exact(4).zip(ra.dl.chunks_exact(4)) {
        assert_eq!(p[..3], q[..3]);
        assert_eq!(q[3], b[p[3] as usize]);
    }
    assert_eq!((ra.rong, ra.cao, ra.srgb), (4, 4, true));
}

#[test]
fn co_tat_tra_anh_goc() {
    let g = anh(vec![1, 2, 3, 100, 9, 8, 7, 200], 2, 1);
    match chon(&g, false) {
        Cow::Borrowed(r) => assert!(std::ptr::eq(r, &g)),
        Cow::Owned(_) => panic!("cờ tắt không được sao chép"),
    }
    let bat = chon(&g, true);
    assert!(matches!(bat, Cow::Owned(_)));
    assert_eq!(bat.dl, lam_sac(&g).dl);
    assert_eq!(g.dl[3], 100);
}

#[test]
fn thoi_gian_2048() {
    let g = anh((0..2048 * 2048 * 4).map(|i| (i % 251) as u8).collect(), 2048, 2048);
    let t = std::time::Instant::now();
    let r = lam_sac(&g);
    println!("làm sắc 2048²: {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    assert_eq!(r.dl.len(), g.dl.len());
}
