//! DONG-4.3: ngồi xuống / đứng lên — đáy chậu chạm mặt ghế h ± 5 mm (h = 0,40–0,55 m) và không xuống dưới ghế; bàn chân
//! trượt ≤ 1 mm; trọng tâm (de Leva) chiếu trong đế hai chân tới lúc chạm ghế (và từ lúc rời ghế); gối/háng trong giới
//! hạn; biến thể giữ: T-lap. Đế hai chân = bao lồi các điểm tì ± `NUA_RONG` ngang.

use xuong_dong_do::chim::{diem_ti, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::kieu::{do_chim, do_lap, do_truot};
use xuong_dong_do::trong_tam::trong_tam;
use xuong_dong_tac::gia::cac_khung_gia;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::ngoi::day_chau;

const NUA_RONG: f64 = 0.035;

/// Bao lồi (x, z) — chuỗi đơn điệu; trả đỉnh ngược chiều kim đồng hồ.
fn bao_loi(mut p: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let cheo = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut h: Vec<(f64, f64)> = Vec::new();
    for pass in 0..2 {
        let start = h.len();
        let it: Box<dyn Iterator<Item = &(f64, f64)>> = if pass == 0 { Box::new(p.iter()) } else { Box::new(p.iter().rev()) };
        for &q in it {
            while h.len() >= start + 2 && cheo(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
                h.pop();
            }
            h.push(q);
        }
        h.pop();
    }
    h
}

/// Khoảng (m) điểm `c` nằm trong bao lồi (dương = trong, âm = ngoài).
fn trong(h: &[(f64, f64)], c: (f64, f64)) -> f64 {
    (0..h.len())
        .map(|i| {
            let (a, b) = (h[i], h[(i + 1) % h.len()]);
            let (ex, ez) = (b.0 - a.0, b.1 - a.1);
            ((c.1 - a.1) * ex - (c.0 - a.0) * ez) / ex.hypot(ez)
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn tieu_chuan() {
    let bang = bang_gioi_han();
    for (ten, k) in cac_khung_gia() {
        for cao in [0.40, 0.45, 0.55] {
            let ts = ThamSo::moi(30.0).dat("cao_ghe", cao).dat("giay_xuong", 1.5).dat("giay_giu", 1.0).dat("giay_len", 1.2);
            let ra = ngoi(&k, &ts).unwrap();
            let (fc, fr) = ((ra.moc[0].1 * 30.0).round() as usize, (ra.moc[1].1 * 30.0).round() as usize);
            let tg = the_gioi_moi_khung(&k, &ra.cd);
            let qd: Vec<Vec<V3>> = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(&k, b)).map(|d| quy_dao(&tg, &d)).collect();
            let (mut tt_min, mut duoi_ghe) = (f64::INFINITY, f64::INFINITY);
            for f in (0..=fc).chain(fr..ra.cd.so_khung) {
                let h = bao_loi(qd.iter().flat_map(|q| [(q[f].x - NUA_RONG, q[f].z), (q[f].x + NUA_RONG, q[f].z)]).collect());
                let c = trong_tam(&k, &ra.cd, f);
                tt_min = tt_min.min(trong(&h, (c.x, c.z)));
            }
            for f in 0..ra.cd.so_khung {
                duoi_ghe = duoi_ghe.min(day_chau(&k, &ra.cd, f).unwrap().y - cao);
            }
            let cham = day_chau(&k, &ra.cd, fc).unwrap().y - cao;
            let giu = (fc..=fr).map(|f| (day_chau(&k, &ra.cd, f).unwrap().y - cao).abs()).fold(0.0, f64::max);
            let ds = xuong_dong_do::gioi_han_do::ds_vuot(&k, &ra.cd, &bang, 0.5);
            let chan: Vec<_> = ds.iter().filter(|v| matches!(k.vrm_cua(v.xuong), Some(TenVrm::LeftUpperLeg | TenVrm::RightUpperLeg | TenVrm::LeftLowerLeg | TenVrm::RightLowerLeg))).collect();
            let mut khac: Vec<(TenVrm, f64)> = Vec::new();
            for v in &ds {
                let t = k.vrm_cua(v.xuong).unwrap();
                match khac.iter_mut().find(|x| x.0 == t) { Some(x) => x.1 = x.1.max(v.do_vuot), None => khac.push((t, v.do_vuot)) }
            }
            let (tr, ch) = (do_truot(&k, &ra), do_chim(&k, &ra.cd));
            println!("{ten:15} h {cao}: chạm ghế {:.3} mm (giữ ≤ {:.3}), thấp nhất so ghế {:.3} mm; TT trong đế ≥ {:.1} mm; trượt {tr:.4} mm, \
                chìm {ch:.3}; gối/háng vượt {} ô; xương vượt (ngoài tiêu chuẩn) {khac:.1?}", cham * 1e3, giu * 1e3, duoi_ghe * 1e3, tt_min * 1e3, chan.len());
            assert!(cham.abs() <= 0.005 && giu <= 0.005 && duoi_ghe >= -0.005, "chạm ghế");
            assert!(tt_min >= 0.0, "trọng tâm ra ngoài đế {} mm", tt_min * 1e3);
            assert!(tr <= 1.0 && ch >= -0.5, "trượt {tr} chìm {ch}");
            assert!(chan.is_empty(), "gối/háng vượt giới hạn: {chan:?}");
        }
    }
}

#[test]
fn bien_the_giu_lap_kin() {
    for (ten, k) in cac_khung_gia() {
        let ra = ngoi(&k, &ThamSo::moi(30.0).dat("giu_lap", 1.0).dat("giay_giu", 3.0)).unwrap();
        let lap = do_lap(&k, &ra.cd);
        let lech = (0..ra.cd.so_khung).map(|f| (day_chau(&k, &ra.cd, f).unwrap().y - 0.45).abs()).fold(0.0, f64::max);
        println!("{ten}: giữ lặp {} khung, T-lap {lap:.3}, đáy chậu lệch ghế ≤ {:.3} mm", ra.cd.so_khung, lech * 1e3);
        assert!(ra.cd.lap && lap <= 1.5 && lech <= 0.005);
    }
}

#[test]
fn loi() {
    let k = &cac_khung_gia()[0].1;
    assert!(matches!(ngoi(k, &ThamSo::moi(30.0).dat("cao_ghe", 0.2)), Err(LoiDong::ThamSoSai(_))));
    let thieu = xuong_dong_tac::gia::khung_thieu_bat_buoc();
    assert!(matches!(ngoi(&thieu, &ThamSo::moi(30.0)), Err(LoiDong::ThieuXuong(_))));
}
