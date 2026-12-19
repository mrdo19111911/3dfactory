//! DA-3.7: BVH — truy vấn cặp hộp chồng nhau trùng vét cạn 100 % trên 10 lưới ngẫu nhiên (cả suy biến).

mod chung_xuyen;

use chung_xuyen::luoi_ngau;
use xuong_do_da::bvh::*;
use xuong_kieu::kieu::*;

/// (tên, hạt, số tam giác, kiểu, cỡ).
const LUOI: [(&str, u64, usize, u32, f32); 10] = [
    ("thuong_nho", 1, 60, 0, 0.3),
    ("thuong_vua", 2, 2000, 0, 0.05),
    ("thuong_lon_song_song", 3, 6000, 0, 0.03),
    ("dien_tich_0", 4, 800, 1, 0.1),
    ("hop_det_z", 5, 1500, 2, 0.1),
    ("toa_do_nguyen_cham_bien", 6, 3000, 3, 0.2),
    ("trung_lap", 7, 600, 4, 0.1),
    ("diem", 8, 2500, 5, 0.3),
    ("kim", 9, 1200, 6, 0.2),
    ("tron_lon", 10, 5000, 7, 0.05),
];

/// Bất biến cây: mỗi tam giác đúng một lần ở lá, hộp nút chứa hộp con/hộp tam giác.
fn kiem_cay(b: &Bvh) {
    let n = b.hop_tam.len();
    let mut thay = vec![0u32; n];
    let chua = |a: &Hop, c: &Hop| a.min.cmple(c.min).all() && a.max.cmpge(c.max).all();
    for nd in &b.nut {
        if nd.so == 0 {
            assert!(chua(&nd.hop, &b.nut[nd.trai as usize].hop) && chua(&nd.hop, &b.nut[nd.phai as usize].hop));
        } else {
            assert!(nd.so as usize <= LA_TOI_DA);
            for &j in &b.thu_tu[nd.dau as usize..(nd.dau + nd.so) as usize] {
                thay[j as usize] += 1;
                assert!(chua(&nd.hop, &b.hop_tam[j as usize]));
            }
        }
    }
    assert!(thay.iter().all(|&c| c == 1), "tam giác thiếu/lặp ở lá");
}

#[test]
fn trung_vet_can_10_luoi() {
    for (ten, hat, n, kieu, co) in LUOI {
        let (d, t) = luoi_ngau(hat, n, kieu, co);
        let b = Bvh::dung(&d, &t);
        kiem_cay(&b);
        assert_eq!(b, Bvh::dung(&d, &t), "{ten}: dựng không tất định");
        let (cay, vc) = (b.cap_chong(), cap_chong_vet_can(&d, &t));
        println!("{ten}: {} tam giác, {} nút, {} cặp chồng (vét cạn {})", t.len(), b.nut.len(), cay.len(), vc.len());
        assert!(!vc.is_empty() || ten == "thuong_nho");
        assert_eq!(cay, vc, "{ten}: BVH khác vét cạn");
    }
}

#[test]
fn luoi_rong_va_mot_tam() {
    let b = Bvh::dung(&[], &[]);
    assert!(b.cap_chong().is_empty() && b.nut.is_empty());
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::Y];
    let b = Bvh::dung(&d, &[[0, 1, 2]]);
    assert_eq!(b.nut.len(), 1);
    assert!(b.cap_chong().is_empty());
    // hai tam giác chỉ chạm biên hộp tại x = 1 → vẫn tính chồng (như `lo <= hi`)
    let d = vec![Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::X, Vec3::new(2.0, 0.0, 0.0), Vec3::new(1.5, 1.0, 0.0)];
    assert_eq!(Bvh::dung(&d, &[[0, 1, 2], [3, 4, 5]]).cap_chong(), vec![(0, 1)]);
}

#[test]
fn hop_bao_f64_boc_ngoai() {
    let (a, b) = (DVec3::new(0.1, -0.3, 1e-9), DVec3::new(0.7, 1.0 / 3.0, 2.0));
    let h = Hop::bao_f64(a, b);
    for k in 0..3 {
        assert!((h.min[k] as f64) <= a[k] && (h.max[k] as f64) >= b[k]);
    }
}
