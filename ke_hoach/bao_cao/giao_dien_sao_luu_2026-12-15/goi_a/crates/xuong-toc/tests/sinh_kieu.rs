//! Tóc sinh bằng code trên thân A thật: tất định, không chui vào da, phủ kín sọ, các kiểu khác hẳn nhau.
mod chung_than;
use chung_than::{bat_buoc, hop_dau, nap_than_a};
use xuong_kieu::kieu::Vec3;
use xuong_toc::sinh_anh::anh_soi;
use xuong_toc::sinh_kieu::{kieu, sinh, KIEU_SINH};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;

#[test]
fn moi_kieu_dung_tren_dau_that() {
    let Some(nv) = bat_buoc(nap_than_a(), "thân A") else { return };
    let (kc, hop) = (KcHop::moi(&nv.dinh, &nv.tam, 1e-6), hop_dau(&nv));
    let cao = hop.1.y - hop.0.y;
    let mut day = Vec::new();
    for k in &KIEU_SINH {
        let t = sinh(k, hop, &kc);
        let n = t.luoi.dinh.len();
        println!("{}: {n} đỉnh, {} tam giác", k.id, t.luoi.tam.len());
        assert!(t.uv.len() == n && t.phap.len() == n && n < 40_000, "{}: {n} đỉnh", k.id);
        assert!(t.luoi.dinh.iter().chain(&t.phap).all(|p| p.is_finite()));
        assert!(t.luoi.tam.iter().flatten().all(|&i| (i as usize) < n));
        assert!(t.uv.iter().all(|u| (0.0..=1.0).contains(&u.x) && (0.0..=1.0).contains(&u.y)));
        assert_eq!(t.luoi.dinh, sinh(k, hop, &kc).luoi.dinh, "{}: hai lần dựng phải trùng", k.id);
        let trong = t.luoi.dinh.iter().filter(|p| kc.kc(**p).0 < -2e-3).count();
        assert!(trong * 200 < n, "{}: {trong}/{n} đỉnh lún trong da quá 2 mm", k.id);
        // nhìn từ trên và từ sau xuống sọ: điểm da nào cũng có tóc che ngay phía ngoài
        let tam = (hop.0 + hop.1) * 0.5;
        for huong in [Vec3::Y, Vec3::new(0.0, 0.5, -1.0), Vec3::new(0.8, 0.8, -0.3), Vec3::new(-0.8, 0.8, -0.3)] {
            let h = huong.normalize();
            let gan = t.luoi.dinh.iter().filter(|p| (**p - tam).normalize_or(Vec3::ZERO).dot(h) > 0.985).count();
            assert!(gan > 8, "{}: hở da đầu ở hướng {h}", k.id);
        }
        day.push((t.luoi.dinh.iter().fold(f32::INFINITY, |a, p| a.min(p.y)) - hop.0.y) / cao);
    }
    println!("ngọn thấp nhất (lần chiều cao đầu, 0 = cằm): {day:?}");
    assert!(day[0] > -0.4 && day[1] < day[0] - 0.1 && day[2] < -0.9 && day[3] < -0.7 && day[4] > -0.2);
}

#[test]
fn bang_kieu_va_anh_soi() {
    let mut ids: Vec<_> = KIEU_SINH.iter().map(|k| k.id).collect();
    ids.dedup();
    assert!(ids.len() == KIEU_SINH.len() && ids.len() >= 4 && kieu("khong_co").is_none());
    let a = anh_soi();
    let mo = a.anh.dl.chunks_exact(4).map(|p| p[3]);
    let (dac, ho) = (mo.clone().filter(|x| *x > 200).count(), mo.filter(|x| *x < 30).count());
    let n = a.anh.dl.len() / 4;
    assert!(dac * 10 > n && ho * 10 > n, "ảnh sợi phải có cả sợi đặc lẫn khe hở: {dac}, {ho} / {n}");
}
