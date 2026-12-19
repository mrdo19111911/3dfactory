//! DONG-4.4: quay người tại chỗ — hướng hông cuối = góc ± 1° (90°, 180°, −90°); đầu dẫn trước hông 2–6 khung; chân
//! trụ trượt tại điểm tì ≤ 2 mm; T-chim ≥ −0,5 mm; lỗi tham số.

use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong_do::gia_toc::do_gia_toc;
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;

/// Hướng ngang (độ, đã gỡ vòng theo khung) của xương `b`: góc của delta·TRUOC quanh LEN.
fn huong(k: &BoKhung, cd: &ChuyenDong, b: usize) -> Vec<f64> {
    let mut ra: Vec<f64> = Vec::new();
    for f in 0..cd.so_khung {
        let v = delta(k, cd, f, b) * TRUOC;
        let mut g = v.x.atan2(v.z).to_degrees();
        if let Some(&p) = ra.last() {
            g += 360.0 * ((p - g) / 360.0).round();
        }
        ra.push(g);
    }
    ra
}

/// Độ trễ L (khung) làm max |đầu(f) − hông(f + L)| nhỏ nhất, L ∈ [0, 12].
fn do_tre(dau: &[f64], hong: &[f64]) -> (usize, f64) {
    (0..=12)
        .map(|l| (l, (0..dau.len() - l).map(|f| (dau[f] - hong[f + l]).abs()).fold(0.0, f64::max)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
}

#[test]
fn tieu_chuan() {
    for (ten, k) in cac_khung_gia() {
        for (goc, so_buoc, giay, fps) in [(90.0, 3.0, 1.5, 30.0), (180.0, 4.0, 2.0, 30.0), (-90.0, 3.0, 1.5, 30.0), (90.0, 1.0, 0.8, 24.0), (-180.0, 6.0, 3.0, 60.0)] {
            let ts = ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", so_buoc).dat("giay", giay);
            let ra = quay_nguoi(&k, &ts).unwrap();
            let hong = huong(&k, &ra.cd, bat(&k, TenVrm::Hips).unwrap());
            let dau = huong(&k, &ra.cd, bat(&k, TenVrm::Head).unwrap());
            let cuoi = *hong.last().unwrap() - hong[0];
            let (tre, sai) = do_tre(&dau, &hong);
            let (tr, ch) = (do_truot(&k, &ra), do_chim(&k, &ra.cd));
            println!(
                "{ten:15} góc {goc:6} bước {so_buoc} {giay}s fps {fps}: hông cuối {cuoi:8.3}°, đầu dẫn {tre} khung (sai {sai:.2}°), \
                 trượt {tr:.4} mm, chìm {ch:.4} mm, {} khoảng chạm",
                ra.cham.len()
            );
            assert!((cuoi - goc).abs() <= 1.0, "hông cuối {cuoi}");
            assert!((2..=6).contains(&tre), "đầu dẫn {tre}");
            assert!(tr <= 2.0 && ch >= -0.5, "trượt {tr} chìm {ch}");
        }
    }
}

/// Lưới fps 24/30/60 × 7 góc × 5 giay × 3 bước, khung đủ và khung thiếu cổ: đầu dẫn (độ trễ khớp tốt nhất) ở 2–6
/// khung (không bị bộ giãn thời gian của `nhin_theo` ăn mất); 0 ô vượt giới hạn khớp (xoắn đùi); gai ≤ 4;
/// meta `so_buoc` (thực) ≥ `so_buoc_xin` hoặc bị bớt vì clip ngắn.
#[test]
fn dau_dan_luoi() {
    let (ks, bang) = (cac_khung_gia(), bang_gioi_han());
    for (ten, k) in [&ks[0], &ks[2]] {
        for fps in [24.0, 30.0, 60.0] {
            let (mut lo, mut hi, mut dai, mut vuot, mut gai) = (usize::MAX, 0, 0f64, 0usize, 0f64);
            for goc in [180.0, -180.0, 135.0, 90.0, -90.0, 45.0, 10.0] {
                for giay in [0.6, 0.8, 1.0, 1.5, 4.0] {
                    for buoc in [1.0, 3.0, 6.0] {
                        let ra = quay_nguoi(k, &ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay)).unwrap();
                        let hong = huong(k, &ra.cd, bat(k, TenVrm::Hips).unwrap());
                        let (tre, _) = do_tre(&huong(k, &ra.cd, bat(k, TenVrm::Head).unwrap()), &hong);
                        (lo, hi) = (lo.min(tre), hi.max(tre));
                        vuot += kiem_chuyen_dong(k, &ra.cd, &bang).len();
                        gai = gai.max(do_gia_toc(k, &ra.cd).1);
                        let sb = |kh: &str| ra.cd.meta[kh].parse::<f64>().unwrap();
                        assert!(sb("so_buoc_xin") == buoc && sb("so_buoc") >= 2.0);
                        if giay == 0.6 && goc == 180.0 { dai = dai.max((ra.cd.so_khung - 1) as f64 / fps); }
                    }
                }
            }
            println!("{ten:15} fps {fps}: đầu dẫn [{lo}, {hi}] khung; vượt {vuot} ô; gai max {gai:.2}; giay 0,6 × 180° → thực {dai:.3} s");
            assert!(lo >= 2 && hi <= 6, "{ten} fps {fps}: đầu dẫn [{lo}, {hi}]");
            assert!(vuot == 0 && gai <= 4.0, "{ten} fps {fps}: vượt {vuot} ô, gai {gai}");
        }
    }
}

#[test]
fn loi() {
    let k = &cac_khung_gia()[0].1;
    assert!(matches!(quay_nguoi(k, &ThamSo::moi(30.0).dat("goc", 270.0)), Err(LoiDong::ThamSoSai(_))));
    assert!(matches!(quay_nguoi(k, &ThamSo::moi(f64::NAN)), Err(LoiDong::ThamSoSai(_))));
    let thieu = xuong_dong_tac::gia::khung_thieu_bat_buoc();
    assert!(matches!(quay_nguoi(&thieu, &ThamSo::moi(30.0)), Err(LoiDong::ThieuXuong(_))));
    let ra = QuayNguoi.sinh(k, &ThamSo::moi(30.0)).unwrap();
    assert!(!ra.cd.lap && !ra.cham.is_empty());
}

/// Meta ghi thời lượng xin (`giay_xin`) và thực (`giay_thuc` = (số khung − 1)/fps), kể cả khi clip tự kéo dài.
#[test]
fn meta_thoi_luong_xin_va_thuc() {
    let k = &cac_khung_gia()[0].1;
    for (goc, giay, dai_ra) in [(180.0, 0.6, true), (90.0, 3.0, false)] {
        let ts = ThamSo::moi(30.0).dat("goc", goc).dat("giay", giay);
        let ra = quay_nguoi(k, &ts).unwrap();
        let doc = |kh: &str| ra.cd.meta.get(kh).unwrap_or_else(|| panic!("thiếu meta {kh}")).parse::<f64>().unwrap();
        let thuc = (ra.cd.so_khung - 1) as f64 / 30.0;
        assert_eq!(doc("giay_xin"), giay);
        assert!((doc("giay_thuc") - thuc).abs() < 1e-12, "giay_thuc {} vs {thuc}", doc("giay_thuc"));
        assert_eq!(thuc > giay + 1.0 / 30.0, dai_ra, "góc {goc} xin {giay} s thực {thuc} s");
    }
}
