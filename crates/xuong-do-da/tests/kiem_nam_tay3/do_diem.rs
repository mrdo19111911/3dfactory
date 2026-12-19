//! Dựng tư thế từ 9 góc (tay trái; phải = gương) và đo đầy đủ bằng thước độc lập, qua đường ống thật (`ca.dang`).
use crate::capsule::{ho_cap_bk, TEN_CAP};
use crate::ctx::Ca;
use crate::do_bang;
use crate::thuoc::*;
use crate::tim::{Tay, P};
use crate::tim_kiem::guong;
use xuong_do_da::tu_the_chuan::TuTheChuan;

pub fn dung_tu_p(ca: &Ca, p: &P) -> TuTheChuan {
    let tg = ca.dang(&ca.tt_nam).tg;
    let (l, r) = (Tay::moi(ca, &tg, 0), Tay::moi(ca, &tg, 1));
    let mut t = ca.tt_nam.clone();
    l.ap_dung(&mut t, p);
    r.ap_dung(&mut t, &guong(p));
    t
}

/// Hở 5 cặp cái–(trỏ, giữa, nhẫn, út, lòng bàn) nhỏ nhất của cả hai tay ở bán kính `bk`, mm.
pub fn ho5(ca: &Ca, tg: &[xuong_kieu::kieu::Mat4], bk: &[f64]) -> [f64; 5] {
    let mut m = [f64::INFINITY; 5];
    for s in 0..2 {
        let h = ho_cap_bk(ca, tg, s, bk);
        for j in 0..5 { m[j] = m[j].min(h[j] * 1e3) }
    }
    m
}

pub fn bo_bk(ca: &Ca) -> Vec<(&'static str, Vec<f64>)> {
    vec![("tv", ca.bk.clone()), ("x1,15", ca.bk.iter().map(|x| x * 1.15).collect()), ("p75", bk_phan_vi(ca, 0.75))]
}

/// In góc, hở, hình dạng, đối xứng, 4 ngón, xuyên da của tư thế `t` (tay trái là đại diện).
pub fn in_day_du(ten: &str, ca: &Ca, t: &TuTheChuan) {
    let d = ca.dang(t);
    let mut vmax = 0f64;
    for s in 0..2 {
        let m: Vec<String> = (0..3).map(|i| {
            let b = ca.dai[s][1][i];
            let a = k_goc(ca, b, t.xoay[b]);
            vmax = vmax.max((0..3).map(|j| (K_GH[i][j].0 - a[j]).max(a[j] - K_GH[i][j].1).max(0.0)).fold(0.0, f64::max));
            format!("{:+.1}/{:+.1}/{:+.1}", a[0], a[1], a[2])
        }).collect();
        println!("  [{ten}] góc tay {s} CMC|MCP|IP (xoắn/gập/dạng) {}", m.join(" | "));
    }
    let khac = (0..2).map(|s| (0..ca.nv.khung.so_xuong()).filter(|b| !ca.dai[s][1].contains(b) && t.xoay[*b] != ca.tt_nam.xoay[*b]).count()).sum::<usize>();
    println!("  [{ten}] vượt giới hạn max {vmax:.3}° | xương KHÁC ngón cái đổi so với cổng: {khac} | lệch gương max {:.3} mm", lech_guong(ca, &d));
    for (bt, bk) in bo_bk(ca) {
        let h = ho5(ca, &d.tg, &bk);
        let m = h.iter().cloned().fold(f64::INFINITY, f64::min);
        let v: Vec<String> = (0..5).map(|j| format!("{} {:+.2}", &TEN_CAP[j][4..], h[j])).collect();
        println!("  [{ten}] hở bk {bt:<5}: min {m:+.2} mm | {}", v.join(" | "));
    }
    let g4 = {
        let tc = ca.dang(&ca.tt_nam).tg;
        (0..2).map(|s| (2..6).map(|ch| ca.dai[s][ch].iter().filter(|&&b| tc[b] != d.tg[b]).count()).sum::<usize>()).sum::<usize>()
    };
    println!("  [{ten}] 4 ngón dài: số xương có ma trận thế giới khác cổng = {g4}");
    for s in 0..1 {
        let tay = Tay::moi(ca, &ca.dang(&ca.tt_nam).tg, s);
        let c = &ca.dai[s][1];
        let ht = tay.do_tu_the_gioi(&[d.tg[c[0]], d.tg[c[1]], d.tg[c[2]]]);
        println!("  [{ten}] góc cái–lòng bàn theo ĐỊNH NGHĨA TÁC GIẢ (đầu Metacarpal→đầu cái) {:.1}° | xa tác giả {:.1} mm", ht.goc, ht.xa * 1e3);
        let h = hinh_cai(ca, &d, s);
        println!("  [{ten}] hình tay {s}: góc cái–lòng bàn theo hướng đốt cuối {:.1}° | đầu cái→mặt đốt giữa {:.1} mm | →da ngón khác {:.1} mm | phía lưng {} | cặp da cái×ngón xuyên {}",
                 h[0], h[2], h[3], h[5] > 0.5, xuyen_cai(ca, &d, s));
    }
}

/// Bảng ô nắm tay (đạt/30, lật thực) và danh sách ô đổi trạng thái so với cổng.
pub fn in_bang(ten: &str, ca: &Ca, t: &TuTheChuan) {
    let (kc, ku) = (do_bang::cham(ca, &ca.tt_nam), do_bang::cham(ca, t));
    println!("  [{ten}] ô đạt cổng {} → {} | lật thực L/R cổng {}/{} → {}/{}", kc[0].o_dat + kc[1].o_dat, ku[0].o_dat + ku[1].o_dat, kc[0].lat_thuc, kc[1].lat_thuc, ku[0].lat_thuc, ku[1].lat_thuc);
    for (x, y) in do_bang::trang_thai(ca, &ca.tt_nam).iter().zip(do_bang::trang_thai(ca, t)).filter(|(x, y)| x.2 != y.2) {
        println!("    ĐỔI ô {} (tay {}): cổng {} → {} | {}", x.0, x.1, x.2, y.2, y.3);
    }
}
