//! Tóc sinh bằng code trên thân A thật: tất định, không chui vào da, phủ kín sọ, các kiểu khác hẳn nhau.
mod chung_than;
use chung_than::{bat_buoc, hop_dau, nap_than_a};
use xuong_kieu::kieu::Vec3;
use xuong_toc::sinh_anh::anh_soi;
use xuong_toc::goi::{doc, MAC_DINH};
use xuong_toc::sinh_kieu::{sinh, KieuSinh};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

/// 5 kiểu từ gói mặc định, theo mã cố định (mã nằm ở gói, không ở `KieuSinh`).
const MA: [&str; 5] = ["sinh_ngang_cam", "sinh_mai_ngang", "sinh_dai_thang", "sinh_dai_song", "sinh_bui_cao"];

fn kieu_goi(ma: &str) -> Option<KieuSinh> {
    MAC_DINH.iter().find(|(m, _)| *m == ma).map(|(m, nd)| doc(m, nd).expect("gói mặc định hợp lệ").kieu)
}

#[test]
fn moi_kieu_dung_tren_dau_that() {
    let Some(nv) = bat_buoc(nap_than_a(), "thân A") else { return };
    let (kc, hop) = (KcHop::moi(&nv.dinh, &nv.tam, 1e-6), hop_dau(&nv));
    let cao = hop.1.y - hop.0.y;
    let mut day = Vec::new();
    for ma in MA {
        let k = &kieu_goi(ma).expect(ma);
        let t = sinh(k, hop, &kc);
        let n = t.luoi.dinh.len();
        println!("{}: {n} đỉnh, {} tam giác", ma, t.luoi.tam.len());
        assert!(t.uv.len() == n && t.phap.len() == n && n < 40_000, "{}: {n} đỉnh", ma);
        assert!(t.luoi.dinh.iter().chain(&t.phap).all(|p| p.is_finite()));
        assert!(t.luoi.tam.iter().flatten().all(|&i| (i as usize) < n));
        assert!(t.uv.iter().all(|u| (0.0..=1.0).contains(&u.x) && (0.0..=1.0).contains(&u.y)));
        assert_eq!(t.luoi.dinh, sinh(k, hop, &kc).luoi.dinh, "{}: hai lần dựng phải trùng", ma);
        let trong = t.luoi.dinh.iter().filter(|p| kc.kc(**p).0 < -2e-3).count();
        assert!(trong * 200 < n, "{}: {trong}/{n} đỉnh lún trong da quá 2 mm", ma);
        // nhìn từ trên và từ sau xuống sọ: điểm da nào cũng có tóc che ngay phía ngoài
        let tam = (hop.0 + hop.1) * 0.5;
        for huong in [Vec3::Y, Vec3::new(0.0, 0.5, -1.0), Vec3::new(0.8, 0.8, -0.3), Vec3::new(-0.8, 0.8, -0.3)] {
            let h = huong.normalize();
            let gan = t.luoi.dinh.iter().filter(|p| (**p - tam).normalize_or(Vec3::ZERO).dot(h) > 0.985).count();
            assert!(gan > 8, "{}: hở da đầu ở hướng {h}", ma);
        }
        day.push((t.luoi.dinh.iter().fold(f32::INFINITY, |a, p| a.min(p.y)) - hop.0.y) / cao);
    }
    println!("ngọn thấp nhất (lần chiều cao đầu, 0 = cằm): {day:?}");
    assert!(day[0] > -0.4 && day[1] < day[0] - 0.1 && day[2] < -0.9 && day[3] < -0.7 && day[4] > -0.2);
}

#[test]
fn bang_kieu_va_anh_soi() {
    let mut ids: Vec<_> = MA.iter().filter_map(|m| kieu_goi(m).map(|_| *m)).collect();
    ids.dedup();
    assert!(ids.len() == MA.len() && ids.len() >= 4 && kieu_goi("khong_co").is_none());
    let a = anh_soi();
    let mo = a.anh.dl.chunks_exact(4).map(|p| p[3]);
    let (dac, ho) = (mo.clone().filter(|x| *x > 200).count(), mo.filter(|x| *x < 30).count());
    let n = a.anh.dl.len() / 4;
    assert!(dac * 10 > n && ho * 10 > n, "ảnh sợi phải có cả sợi đặc lẫn khe hở: {dac}, {ho} / {n}");
}

/// Đo thời gian `sinh` trên đầu thật: kiểu lớn nhất hôm nay và góc trên của khoảng cho phép. Chạy: `-- --ignored --nocapture`.
#[test]
#[ignore]
fn do_thoi_gian_sinh() {
    let Some(nv) = bat_buoc(nap_than_a(), "thân A") else { return };
    let (kc, hop) = (KcHop::moi(&nv.dinh, &nv.tam, 1e-6), hop_dau(&nv));
    let lon_nhat = kieu_goi("sinh_dai_song").expect("gói");
    let goc_tren = KieuSinh { so_lon: 1000, so_doan: 40, ..lon_nhat };
    for (ten, k) in [("320 x 28", lon_nhat), ("1000 x 40", goc_tren)] {
        let _ = sinh(&k, hop, &kc); // lần đầu nạp bộ nhớ đệm
        let bd = std::time::Instant::now();
        let t = sinh(&k, hop, &kc);
        let ms = bd.elapsed().as_secs_f64() * 1e3;
        println!("DO_SINH {ten}: {ms:.1} ms, {} đỉnh, {} tam giác", t.luoi.dinh.len(), t.luoi.tam.len());
    }
}
