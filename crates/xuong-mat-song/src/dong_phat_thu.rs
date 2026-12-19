//! Test MAT-8.4 trên dữ liệu giả (không cần mặt): đạt đỉnh, đạo hàm, tốc độ, tất định.

use super::*;
use crate::dong_phat_do::{dat_dinh, dao_ham_max};
use crate::gia::{cau_40ms, cau_dong_phat, cau_mau, thoai};
use crate::kieu::NutArkit;
use crate::viseme::viseme;

const DAT: f32 = 0.7;
const DAO_HAM: f32 = 25.0;
const FPS: [f32; 3] = [24.0, 30.0, 60.0];

/// (mức đạt thấp nhất trên âm ≤ 40 ms không sil, thấp nhất trên PP, đạo hàm max); in số âm 40 ms dưới 70 % / tổng.
fn cham(am: &[(AmVi, f32, f32)], fps: f32) -> (f32, f32, f32) {
    let k = dong_phat_am_vi(am, fps, &ThamSoDongPhat::MAC_DINH);
    assert_eq!(k.len(), viseme(am, fps).len());
    let d = dat_dinh(&k, am, fps);
    let ngan: Vec<f32> = d.iter().zip(am).filter(|(x, a)| x.vis != Viseme::Sil && a.2 - a.1 <= 0.0401).map(|(x, _)| x.muc).collect();
    let duoi = ngan.iter().filter(|m| **m < DAT).count();
    if duoi > 0 {
        println!("  {fps} fps: {duoi}/{} âm 40 ms dưới {DAT}", ngan.len());
    }
    let pp = d.iter().filter(|x| x.vis == Viseme::Pp).map(|x| x.muc);
    (ngan.iter().copied().fold(1.0, f32::min), pp.fold(1.0, f32::min), dao_ham_max(&k, fps).0)
}

#[test]
fn cau_thu_dat_dinh_va_khong_giat() {
    for fps in FPS {
        let (ngan, pp, dh) = cham(&cau_dong_phat(), fps);
        println!("câu thử {fps} fps: âm 40 ms min {ngan:.3}, PP min {pp:.3}, đạo hàm {dh:.2}/s");
        assert!(ngan >= DAT && dh <= DAO_HAM, "{fps}: {ngan} {dh}");
        assert!(pp >= 0.99, "PP phải giữ đủ đỉnh khi kề nguyên âm: {pp}");
    }
}

/// Ca khó nhất: MỌI âm vị 40 ms liền nhau (12 chuỗi × 60 âm vị).
#[test]
fn moi_am_40ms() {
    for fps in FPS {
        let (mut ngan, mut pp, mut dh) = (1.0f32, 1.0f32, 0.0f32);
        for seed in 0..12 {
            let c = cham(&cau_40ms(60, seed), fps);
            (ngan, pp, dh) = (ngan.min(c.0), pp.min(c.1), dh.max(c.2));
        }
        println!("toàn 40 ms {fps} fps: min {ngan:.3}, PP min {pp:.3}, đạo hàm {dh:.2}/s");
        assert!(dh <= DAO_HAM, "{fps}: {dh}");
        // 24 fps: 25 âm vị/s > 24 khung/s → theo nguyên lý chuồng bồ câu có âm vị không có khung riêng; chỉ in.
        if fps >= 25.0 {
            assert!(ngan >= DAT, "{fps}: {ngan}");
        }
    }
}

#[test]
fn thoai_ngau_nhien() {
    for fps in FPS {
        let (mut ngan, mut dh) = (1.0f32, 0.0f32);
        for seed in 0..5 {
            let c = cham(&thoai(20.0, seed), fps);
            (ngan, dh) = (ngan.min(c.0), dh.max(c.2));
        }
        println!("thoại giả 5 × 20 s {fps} fps: âm 40 ms min {ngan:.3}, đạo hàm {dh:.2}/s");
        assert!(dh <= DAO_HAM, "{fps}: {dh}");
        if fps >= 25.0 {
            assert!(ngan >= DAT, "{fps}: {ngan}");
        }
    }
}

/// Âm dài giữ đúng bảng viseme ở khung gần tâm (bình nguyên), không cộng hàm hai lần.
#[test]
fn am_dai_giu_dung_bang() {
    let am = cau_mau();
    let k = dong_phat_am_vi(&am, 60.0, &ThamSoDongPhat::MAC_DINH);
    for &(a, s, e) in &am {
        let f = (0.5 * (s + e) * 60.0).round() as usize;
        assert_eq!(k[f], trong_nut_viseme(sang_viseme(a)), "{a:?}");
    }
    let j = NutArkit::JawOpen.chi_so();
    assert!(k.iter().all(|w| w[j] <= 0.6 + 1e-6), "jawOpen không vượt bảng aa");
}

#[test]
fn bien_va_tat_dinh() {
    assert_eq!(dong_phat_am_vi(&[], 30.0, &ThamSoDongPhat::MAC_DINH), vec![[0.0; 52]]);
    let am = thoai(10.0, 9);
    let a = dong_phat_am_vi(&am, 60.0, &ThamSoDongPhat::MAC_DINH);
    // Đảo thứ tự danh sách (không chồng lấn) → cùng kết quả.
    let mut b_am = am.clone();
    b_am.reverse();
    assert_eq!(a, dong_phat_am_vi(&b_am, 60.0, &ThamSoDongPhat::MAC_DINH));
}

/// 1 phút thoại → khung đồng phát âm ≤ 5 ms (chỉ chấm ở bản release).
#[test]
fn mot_phut_nhanh() {
    let am = thoai(60.0, 1);
    for fps in [30.0, 60.0] {
        let mut tot = f64::MAX;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let k = dong_phat_am_vi(&am, fps, &ThamSoDongPhat::MAC_DINH);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            assert!(k.len() > 1);
            tot = tot.min(ms);
            println!("1 phút ({} âm vị) {fps} fps: {ms:.3} ms", am.len());
        }
        if !cfg!(debug_assertions) {
            assert!(tot <= 5.0, "{fps} fps: {tot} ms");
        }
    }
}

#[test]
fn bo_loc_cu_khong_giat() {
    let mut k = vec![[0.0f32; 52]; 10];
    k[3][17] = 1.0;
    dong_phat(&mut k, 30.0, 25.0);
    for f in 1..k.len() {
        assert!((k[f][17] - k[f - 1][17]).abs() * 30.0 <= 25.0 + 1e-4);
    }
    assert!(k[3][17] > 0.8);
}


#[test]
fn toc_do_xau_khong_panic() {
    let am = cau_dong_phat();
    for toc_do in [-5.0, f32::NAN, 0.0] {
        let ts = ThamSoDongPhat { toc_do, ..ThamSoDongPhat::MAC_DINH };
        let k = dong_phat_am_vi(&am, 30.0, &ts);
        assert!(k.iter().flatten().all(|x| x.is_finite()), "toc_do {toc_do}");
        let mut kh = k.clone();
        dong_phat(&mut kh, 30.0, toc_do);
    }
}
