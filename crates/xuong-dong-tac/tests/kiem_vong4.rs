//! Kiểm độc lập DONG-4.4 vòng 4: lưới fps 24/30/60 × 7 góc × 5 giây × 3 số bước × mọi khung giả (đủ, không ngón, thiếu tuỳ chọn, roll khác).
//! Đo: đầu dẫn 2–6, hông cuối lệch, trượt, chìm, gia tốc góc hông/đầu, khung vượt giới hạn khớp, gai, thời lượng thực vs xin, meta.
use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong::huong::xoay_nghi;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::gia_toc::do_gia_toc;
use xuong_dong_do::kieu::{do_chim, do_truot};
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::quay_nguoi::quay_nguoi;

fn yaw(k: &BoKhung, cd: &ChuyenDong, t: TenVrm) -> Vec<f64> {
    let i = k.vrm_xuong(t).unwrap();
    let r0 = xoay_nghi(k, i);
    let mut ra: Vec<f64> = vec![];
    for f in 0..cd.so_khung {
        let v = M3::from_mat4(the_gioi_d(k, cd, f)[i]) * r0.transpose() * TRUOC;
        let mut y = v.x.atan2(v.z).to_degrees();
        if let Some(&p) = ra.last() { y += ((p - y) / 360.0).round() * 360.0; }
        ra.push(y);
    }
    ra
}
fn qua(y: &[f64], g: f64) -> usize { y.iter().position(|v| v.abs() >= g.abs() * 0.5 - 1e-9 && v.signum() == g.signum()).unwrap_or(0) }
fn gia_toc_goc(y: &[f64], fps: f64) -> f64 { (1..y.len() - 1).map(|f| ((y[f + 1] - 2.0 * y[f] + y[f - 1]) * fps * fps).abs()).fold(0.0, f64::max) }

#[test]
fn luoi_day_du_vong4() {
    let bang = bang_gioi_han();
    let (mut n, mut dau_min, mut dau_max, mut lech, mut truot, mut chim) = (0usize, i64::MAX, i64::MIN, 0f64, 0f64, 0f64);
    let (mut a_hong, mut a_dau, mut vuot_to_hop, mut vuot_khung, mut gai_max, mut sai_meta) = (0f64, 0f64, 0usize, 0usize, 0f64, 0usize);
    let (mut ti_max, mut ti_ten, mut ti_thieu_max, mut ti_thieu_ten) = (0f64, String::new(), 0f64, String::new());
    let (mut vuot_max, mut gai_ten) = (0f64, String::new());
    let mut xau: Vec<String> = vec![];
    for (ten, k) in cac_khung_gia() {
        for fps in [24.0, 30.0, 60.0] {
            for goc in [180.0, -180.0, 135.0, 90.0, -90.0, 45.0, 10.0] {
                for giay in [0.6, 0.8, 1.0, 1.5, 4.0] {
                    for buoc in [1.0, 3.0, 6.0] {
                        let ra = quay_nguoi(&k, &ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay)).unwrap();
                        let (h, d) = (yaw(&k, &ra.cd, TenVrm::Hips), yaw(&k, &ra.cd, TenVrm::Head));
                        let dan = qua(&h, goc) as i64 - qua(&d, goc) as i64;
                        let id = format!("{ten} fps{fps} goc{goc} giay{giay} buoc{buoc}");
                        n += 1;
                        dau_min = dau_min.min(dan);
                        dau_max = dau_max.max(dan);
                        if !(2..=6).contains(&dan) { xau.push(format!("{id}: đầu dẫn {dan}")); }
                        lech = lech.max((h.last().unwrap() - h[0] - goc).abs());
                        truot = truot.max(do_truot(&k, &ra));
                        chim = chim.min(do_chim(&k, &ra.cd));
                        let (ah, ad) = (gia_toc_goc(&h, fps), gia_toc_goc(&d, fps));
                        a_hong = a_hong.max(ah);
                        a_dau = a_dau.max(ad);
                        if ah > 2400.0 + 1.0 { xau.push(format!("{id}: a hông {ah:.0}")); }
                        let v = kiem_chuyen_dong(&k, &ra.cd, &bang);
                        if !v.is_empty() {
                            vuot_to_hop += 1;
                            vuot_khung += v.len();
                            let m = v.iter().map(|x| x.do_vuot).fold(0.0, f64::max);
                            if m > vuot_max { vuot_max = m; xau.push(format!("{id}: vượt {} ô, max {m:.3}°", v.len())); }
                        }
                        let (_, gai) = do_gia_toc(&k, &ra.cd);
                        if gai > gai_max { gai_max = gai; gai_ten = id.clone(); }
                        let thuc = (ra.cd.so_khung - 1) as f64 / fps;
                        let doc = |kh: &str| ra.cd.meta.get(kh).and_then(|s| s.parse::<f64>().ok());
                        if doc("giay_xin") != Some(giay) || doc("giay_thuc").map_or(true, |t| (t - thuc).abs() > 1e-9) { sai_meta += 1; }
                        if doc("so_buoc_xin") != Some(buoc) || doc("so_buoc").map_or(true, |b| !(2.0..=64.0).contains(&b)) { sai_meta += 1; }
                        let ti = thuc / giay;
                        if ten.starts_with("thieu") { if ti > ti_thieu_max { ti_thieu_max = ti; ti_thieu_ten = format!("{id}: {giay}s -> {thuc:.3}s"); } }
                        else if ti > ti_max { ti_max = ti; ti_ten = format!("{id}: {giay}s -> {thuc:.3}s"); }
                    }
                }
            }
        }
    }
    println!("{n} clip: đầu dẫn [{dau_min}, {dau_max}] khung; hông cuối lệch {lech:.4}°; trượt {truot:.4} mm; chìm {chim:.4} mm");
    println!("gia tốc góc max: hông {a_hong:.0}, đầu {a_dau:.0} °/s²; vượt giới hạn khớp: {vuot_to_hop} clip / {vuot_khung} ô (max {vuot_max:.3}°); gai max {gai_max:.3} ({gai_ten}); sai meta {sai_meta}");
    println!("kéo dài tệ nhất: khung đủ {ti_max:.2}x ({ti_ten}); khung thiếu tuỳ chọn {ti_thieu_max:.2}x ({ti_thieu_ten})");
    for x in xau.iter().take(15) { println!("  {x}"); }
    assert!(xau.iter().all(|x| x.contains("vượt")) || xau.is_empty(), "đầu dẫn/gia tốc ngoài ngưỡng: {xau:?}");
    assert!(dau_min >= 2 && dau_max <= 6);
    assert!(lech <= 1.0 && truot <= 2.0 && chim >= -0.5 && a_hong <= 2401.0);
    assert_eq!(vuot_khung, 0, "vượt giới hạn khớp");
    assert!(gai_max <= 4.0, "gai {gai_max}");
    assert_eq!(sai_meta, 0);
}

#[test]
fn phan_tich_vuot_gioi_han() {
    let bang = bang_gioi_han();
    let mut dem: std::collections::BTreeMap<String, (usize, f64)> = Default::default();
    let mut theo_goc: std::collections::BTreeMap<String, usize> = Default::default();
    for (_, k) in cac_khung_gia() {
        for goc in [180.0, 135.0, 90.0, 45.0, 10.0] {
            for buoc in [1.0, 3.0, 6.0] {
                let ra = quay_nguoi(&k, &ThamSo::moi(30.0).dat("goc", goc).dat("so_buoc", buoc).dat("giay", 1.5)).unwrap();
                for v in kiem_chuyen_dong(&k, &ra.cd, &bang) {
                    let e = dem.entry(k.vrm_cua(v.xuong).unwrap().ten().to_string()).or_insert((0, 0.0));
                    e.0 += 1; e.1 = e.1.max(v.do_vuot);
                    *theo_goc.entry(format!("goc{goc} buoc{buoc}")).or_default() += 1;
                }
            }
        }
    }
    println!("theo xương (ô, max°): {dem:?}\ntheo góc/bước: {theo_goc:?}");
}

#[test]
fn phan_tich_gai() {
    let mut mang: std::collections::BTreeMap<String, (usize, usize, f64)> = Default::default();
    let mut mac_dinh = vec![];
    let mut theo: std::collections::BTreeMap<String, usize> = Default::default();
    for (ten, k) in cac_khung_gia() {
        for fps in [24.0, 30.0, 60.0] {
            for goc in [180.0, -180.0, 135.0, 90.0, -90.0, 45.0, 10.0] {
                for giay in [0.6, 0.8, 1.0, 1.5, 4.0] {
                    for buoc in [1.0, 3.0, 6.0] {
                        let ra = quay_nguoi(&k, &ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay)).unwrap();
                        let (a, g) = do_gia_toc(&k, &ra.cd);
                        let e = mang.entry(ten.to_string()).or_default();
                        e.0 += 1; if g > 4.0 { e.1 += 1; *theo.entry(format!("goc{goc} buoc{buoc}")).or_default() += 1; } e.2 = e.2.max(g);
                        if fps == 30.0 && goc == 90.0 && giay == 1.5 && buoc == 3.0 { mac_dinh.push((ten, a, g)); }
                    }
                }
            }
        }
    }
    println!("gai theo khung (tổng, >4, max): {mang:?}\nmặc định 90°/3/1,5s/30: {mac_dinh:?}\ngai>4 theo góc/bước: {theo:?}");
}

#[test]
fn ngoai_luoi_vong5() {
    let bang = bang_gioi_han();
    for (ten, k) in cac_khung_gia() {
        for (goc, fps, buoc, giay) in [(170.0, 30.0, 2.0, 1.5), (-135.0, 24.0, 2.0, 0.7), (60.0, 120.0, 2.0, 1.2), (170.0, 120.0, 1.0, 0.6), (-135.0, 120.0, 2.0, 3.3), (60.0, 24.0, 5.0, 0.9)] {
            let ra = quay_nguoi(&k, &ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay)).unwrap();
            let (h, d) = (yaw(&k, &ra.cd, TenVrm::Hips), yaw(&k, &ra.cd, TenVrm::Head));
            let dan = qua(&h, goc) as i64 - qua(&d, goc) as i64;
            let v = kiem_chuyen_dong(&k, &ra.cd, &bang).len();
            let (_, gai) = do_gia_toc(&k, &ra.cd);
            let thuc = (ra.cd.so_khung - 1) as f64 / fps;
            println!("{ten} goc{goc} fps{fps} buoc{buoc} giay{giay}: dan {dan} lech {:.4} truot {:.4} chim {:.4} vuot {v} gai {gai:.2} aH {:.0} aD {:.0} thuc {thuc:.3} ({:.2}x) so_buoc {:?}", h.last().unwrap() - h[0] - goc, do_truot(&k, &ra), do_chim(&k, &ra.cd), gia_toc_goc(&h, fps), gia_toc_goc(&d, fps), thuc / giay, ra.cd.meta.get("so_buoc"));
            assert!((2..=6).contains(&dan) && (h.last().unwrap() - h[0] - goc).abs() <= 1.0 && do_truot(&k, &ra) <= 2.0 && v == 0 && gai <= 4.0);
        }
    }
}
