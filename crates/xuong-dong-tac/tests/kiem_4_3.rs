//! Kiểm độc lập DONG-4.3 (agent kiểm): `ngoi` — đáy chậu chạm mặt ghế h ± 5 mm (h 0,40–0,55; đáy chậu = định nghĩa của tác giả `day_chau`,
//! đối chiếu thêm khớp háng Hips), bàn chân trượt ≤ 1 mm, trọng tâm (trong_tam 7.4) trong bao lồi hai bàn chân tới lúc chạm ghế, gối/háng
//! trong giới hạn (bảng 1.4), biến thể giữ T-lặp, ca xấu. Lưới cao ghế × thời gian.
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::chim::{diem_ti, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_do::trong_tam::trong_tam;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::ngoi::{day_chau, ngoi};

const NUA_RONG: f64 = 0.035;
fn bao_loi(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    p.dedup();
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut h: Vec<(f64, f64)> = vec![];
    for pass in 0..2 {
        let st = h.len();
        for &q in if pass == 0 { p.clone() } else { p.iter().rev().copied().collect() }.iter() {
            while h.len() >= st + 2 && cross(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 { h.pop(); }
            h.push(q);
        }
        h.pop();
    }
    h
}
fn trong(h: &[(f64, f64)], p: (f64, f64)) -> bool {
    (0..h.len()).all(|i| { let (a, b) = (h[i], h[(i + 1) % h.len()]); (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) >= -1e-9 })
}
fn ts(cao: f64, xuong: f64, giu: f64, len: f64, lap: f64) -> ThamSo {
    ThamSo::moi(30.0).dat("cao_ghe", cao).dat("giay_xuong", xuong).dat("giay_giu", giu).dat("giay_len", len).dat("giu_lap", lap)
}

#[test]
fn luoi_cao_ghe_tieu_chuan() {
    let k = khung_gia(0, true, &[]);
    let bang = bang_gioi_han();
    let (mut cham_max, mut giu_max, mut duoi_ghe, mut trong_tong, mut trong_ok) = (0f64, 0f64, f64::MAX, 0usize, 0usize);
    let (mut truot, mut chim, mut vuot_goi_hang) = (0f64, 0f64, 0usize);
    for cao in [0.40, 0.45, 0.50, 0.55] {
        for (xx, gg, ll) in [(1.5, 1.0, 1.5), (0.8, 0.0, 0.8), (3.0, 5.0, 3.0)] {
            let ra = ngoi(&k, &ts(cao, xx, gg, ll, 0.0)).unwrap();
            let n = ra.cd.so_khung;
            let y: Vec<f64> = (0..n).map(|f| day_chau(&k, &ra.cd, f).unwrap().y).collect();
            let thap = y.iter().copied().fold(f64::MAX, f64::min);
            // Mốc theo THAM SỐ (không tự khép kín): chạm ghế ở giây `giay_xuong`, giữ tới giây `giay_xuong + giay_giu`.
            let fc = (xx * 30.0).round() as usize;
            let fr = ((xx + gg) * 30.0).round() as usize;
            cham_max = cham_max.max((y[fc] - cao).abs());
            giu_max = giu_max.max((fc..=fr).map(|f| (y[f] - cao).abs()).fold(0.0, f64::max));
            duoi_ghe = duoi_ghe.min(thap - cao);
            // Trọng tâm trong bao lồi hai bàn chân tới lúc chạm ghế (từ khung 0).
            let tg = the_gioi_moi_khung(&k, &ra.cd);
            let diem: Vec<Vec<V3>> = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(&k, b)).map(|d| quy_dao(&tg, &d)).collect();
            for f in 0..=fc {
                let hull = bao_loi(diem.iter().flat_map(|q| [(q[f].x - NUA_RONG, q[f].z), (q[f].x + NUA_RONG, q[f].z)]).collect());
                let c = trong_tam(&k, &ra.cd, f);
                trong_tong += 1;
                trong_ok += trong(&hull, (c.x, c.z)) as usize;
            }
            truot = truot.max(do_truot(&k, &ra));
            chim = chim.min(do_chim(&k, &ra.cd));
            let v = kiem_chuyen_dong(&k, &ra.cd, &bang);
            vuot_goi_hang += v.iter().filter(|x| x.do_vuot > 1e-4 && matches!(k.vrm_cua(x.xuong), Some(TenVrm::LeftUpperLeg | TenVrm::RightUpperLeg | TenVrm::LeftLowerLeg | TenVrm::RightLowerLeg))).count();
            println!("h {cao:.2} ({xx}/{gg}/{ll} s): F={n}, chạm ghế khung {fc} (lệch {:.2} mm), giữ lệch ≤ {:.2} mm, thấp nhất − h = {:.2} mm; trượt {:.3} mm; vượt toàn bộ {:?}", (y[fc] - cao) * 1e3, (fc..=fr).map(|f| (y[f] - cao).abs()).fold(0.0, f64::max) * 1e3, (thap - cao) * 1e3, do_truot(&k, &ra), v.iter().map(|x| (k.vrm_cua(x.xuong).unwrap().ten(), (x.do_vuot * 100.0).round() / 100.0)).collect::<std::collections::BTreeMap<_, _>>());
        }
    }
    println!("lưới 4 cao ghế × 3 thời gian: chạm ghế lệch lớn nhất {:.3} mm, giữ {:.3} mm, thấp hơn ghế {:.3} mm; trọng tâm trong đế {trong_ok}/{trong_tong}; trượt {truot:.4} mm; chìm {chim:.3} mm; gối/háng vượt {vuot_goi_hang} ô", cham_max * 1e3, giu_max * 1e3, duoi_ghe * 1e3);
    assert!(cham_max <= 0.005 && giu_max <= 0.005 && duoi_ghe >= -0.005, "đáy chậu chạm ghế ± 5 mm");
    assert!(truot <= 1.0 && chim >= -0.5);
    assert_eq!(trong_ok, trong_tong, "trọng tâm trên đế tới lúc chạm ghế");
    assert_eq!(vuot_goi_hang, 0, "gối/háng trong giới hạn");
}

#[test]
fn bien_the_giu_lap_va_ca_xau() {
    let k = khung_gia(1, true, &[]);
    let ra = ngoi(&k, &ts(0.45, 1.5, 1.0, 1.5, 1.0)).unwrap();
    let l = do_lap(&k, &ra.cd);
    println!("biến thể giữ (giu_lap = 1): lap {}, T-lặp {l:.3}", ra.cd.lap);
    assert!(ra.cd.lap && l <= 1.5);
    let khong = ngoi(&k, &ts(0.45, 1.5, 1.0, 1.5, 0.0)).unwrap();
    assert!(!khong.cd.lap);
    for (n, v) in [("cao_ghe", 0.2), ("cao_ghe", 0.7), ("giay_xuong", 0.1), ("giay_len", 9.0), ("giay_giu", -1.0), ("giu_lap", 2.0), ("cao_ghe", f64::NAN)] {
        assert!(ngoi(&k, &ThamSo::moi(30.0).dat(n, v)).is_err(), "{n} = {v}");
    }
    assert!(matches!(ngoi(&khung_gia(0, false, &[TenVrm::LeftUpperLeg]), &ThamSo::moi(30.0)), Err(LoiDong::ThieuXuong(_))));
    assert!(ngoi(&khung_gia(3, false, &[TenVrm::LeftToes, TenVrm::RightToes, TenVrm::UpperChest]), &ThamSo::moi(30.0)).is_ok());
    // Đối chiếu độc lập định nghĩa đáy chậu: khớp háng (trung điểm hai UpperLeg) cũng hạ đúng ≈ h + 0,2 × dài đùi khi chạm ghế.
    let w = the_gioi_d(&k, &ra.cd, ra.cd.so_khung / 2);
    let h = 0.5 * (w[k.vrm_xuong(TenVrm::LeftUpperLeg).unwrap()].w_axis + w[k.vrm_xuong(TenVrm::RightUpperLeg).unwrap()].w_axis).y;
    let dc = day_chau(&k, &ra.cd, ra.cd.so_khung / 2).unwrap().y;
    println!("giữa clip: khớp háng y = {h:.4} m, đáy chậu y = {dc:.4} m (chênh {:.1} mm)", (h - dc) * 1e3);
    assert!((dc - 0.45).abs() <= 0.005 && h > dc);
}
