//! Phần D + E: điểm đề xuất `PROP` ở 4 cấu hình: độ nhạy (nhiễu góc, đổi bán kính, f32 so với đường ống thật), bảng ô /30.
use crate::ca_cau_hinh;
use crate::do_diem::*;
use crate::thuoc::*;
use crate::tim::{Tay, P};
use crate::tim_doc_lap::Rng;

pub fn chay(nhan: &str, p: &P) {
    println!("=== D/E điểm [{nhan}] p = {p:.4?} (tay trái; phải = gương)");
    for i in 0..4 {
        let ca = ca_cau_hinh(i);
        println!("--- cấu hình {}", cac_cau_hinh()[i].0);
        let t = dung_tu_p(&ca, p);
        in_day_du(nhan, &ca, &t);
        let tg = ca.dang(&ca.tt_nam).tg;
        // so Tay::cham (f32 ma trận cổng) với đường ống thật
        let tay = [Tay::moi(&ca, &tg, 0), Tay::moi(&ca, &tg, 1)];
        let ho_t = |s: usize, q: &P| { let c = tay[s].cham(q); c.ho.iter().cloned().fold(f64::INFINITY, f64::min) * 1e3 };
        let tp = ho_t(0, p).min(ho_t(1, &crate::tim_kiem::guong(p)));
        println!("  [{nhan}] hở min theo Tay::cham (tv+p75) {tp:+.3} mm");
        // nhiễu góc ±0,25° / ±0,5° (độ nhạy)
        for sd in [0.1, 0.25, 0.5] {
            let mut rng = Rng(99);
            let (mut m, mut mx) = (f64::INFINITY, f64::NEG_INFINITY);
            let bk = &ca.bk;
            let ts = [Tay::moi_voi(&ca, &tg, 0, &[("tv".into(), bk.clone())], 0.0), Tay::moi_voi(&ca, &tg, 1, &[("tv".into(), bk.clone())], 0.0)];
            for _ in 0..300 {
                let mut q = *p;
                for x in q.iter_mut() { *x += sd * rng.n() }
                let h = ts[0].cham(&q).ho.iter().cloned().fold(f64::INFINITY, f64::min) * 1e3;
                m = m.min(h);
                mx = mx.max(h);
            }
            println!("  [{nhan}] nhiễu góc σ={sd}°: hở tv min cái trên 300 mẫu: nhỏ nhất {m:+.3}, lớn nhất {mx:+.3} mm");
        }
        in_bang(nhan, &ca, &t);
    }
}
