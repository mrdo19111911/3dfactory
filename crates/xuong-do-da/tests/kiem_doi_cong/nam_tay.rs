//! (3) Tư thế `nam_tay` mới: dựng ĐỘC LẬP từ 9 góc (thước `goc_bang`) = tư thế cổng; đo ngược lại đúng 9 góc, trong giới
//! hạn bảng, gương; 4 ngón dài trùng bit tư thế cũ; capsule không xuyên (3 bộ bán kính), 0 cặp da cái × ngón xuyên.

use crate::ctx::Ca;
use crate::do_diem::{bo_bk, ho5};
use crate::goc_bang::{goc_bang, q_tu_truc, truc_bang, vuot, GH_CAI};
use crate::thuoc::{lech_guong, xuyen_cai};
use xuong_do_da::tu_the_chuan::{bo_ten, CachVai};
use xuong_phu::ngon::CauHinhNgon;

/// 9 góc (xoắn, gập, dạng) độ của CMC, MCP, IP ngón cái TRÁI do tác giả công bố; phải = gương (đổi dấu xoắn).
const TRAI: [[f64; 3]; 3] = [[11.6926, -0.1880, -38.8203], [-0.1100, 30.9677, 0.0352], [-8.1891, 47.2693, -6.8634]];

fn ca() -> Ca {
    Ca::moi(&xuong_phu::cau_hinh::them_mac_dinh(&crate::chung_cong::antonia()).unwrap(), &CauHinhNgon::default())
}

fn goc(s: usize, i: usize) -> [f64; 3] {
    let g = TRAI[i];
    if s == 1 { [-g[0], g[1], g[2]] } else { g }
}

#[test]
fn nam_tay_moi_dung_doc_lap_trong_gioi_han_guong_khong_xuyen() {
    let ca = ca();
    let moi = &ca.tt_nam;
    let cu = bo_ten(&ca.nv, &["nam_tay_cu"], CachVai::KhongChiaDon).unwrap().remove(0);
    let (mut lech_q, mut lech_goc, mut vuot_max) = (0f64, 0f64, 0f64);
    for s in 0..2 {
        assert_eq!(ca.dai[s][1].len(), 3, "ngón cái tay {s} phải 3 xương");
        for i in 0..3 {
            let b = ca.dai[s][1][i];
            let q = q_tu_truc(&truc_bang(&ca, b, true), goc(s, i));
            let (x, y) = (moi.xoay[b].to_array(), q.to_array());
            lech_q = lech_q.max((0..4).map(|j| (x[j] - y[j]).abs() as f64).fold(0.0, f64::max));
            let m = goc_bang(&ca, b, moi.xoay[b], true);
            lech_goc = lech_goc.max((0..3).map(|j| (m[j] - goc(s, i)[j]).abs()).fold(0.0, f64::max));
            vuot_max = vuot_max.max(vuot(m, GH_CAI[i]));
            println!("  tay {s} khớp {i}: đo ngược {:+.4}/{:+.4}/{:+.4}", m[0], m[1], m[2]);
        }
    }
    println!("DO nam_tay_lech_q={lech_q:.2e} lech_goc={lech_goc:.2e} vuot_gh={vuot_max:.4}");
    assert!(lech_q <= 3e-7 && lech_goc <= 2e-3, "dựng độc lập ≠ tư thế cổng: {lech_q} / {lech_goc}°");
    assert!(vuot_max <= 1e-3, "ngoài giới hạn bảng {vuot_max}°");
    // 4 ngón dài và mọi xương khác ngón cái: trùng bit tư thế cũ
    let cai: Vec<usize> = (0..2).flat_map(|s| ca.dai[s][1].clone()).collect();
    for b in 0..ca.nv.khung.so_xuong() {
        let (a, c) = (moi.xoay[b].to_array().map(f32::to_bits), cu.xoay[b].to_array().map(f32::to_bits));
        assert_eq!(cai.contains(&b), a != c, "xương {b} ({}): đổi ≠ là ngón cái", ca.nv.khung.xuong[b].ten);
    }
    // gương + capsule + da
    let (dm, dc) = (ca.dang(moi), ca.dang(&cu));
    let lg = lech_guong(&ca, &dm);
    println!("DO nam_tay_lech_guong_mm={lg:.5}");
    assert!(lg <= 1e-3, "lệch gương {lg} mm");
    for (ten, bk) in bo_bk(&ca) {
        let (hm, hc) = (ho5(&ca, &dm.tg, &bk), ho5(&ca, &dc.tg, &bk));
        let (mm, mc) = (hm.iter().cloned().fold(f64::INFINITY, f64::min), hc.iter().cloned().fold(f64::INFINITY, f64::min));
        println!("DO nam_tay_ho_{ten}_mm moi={mm:+.3} cu={mc:+.3}");
        assert!(mm > 0.0, "capsule xuyên ở bk {ten}: {mm} mm");
        if ten == "tv" {
            assert!(mc < 0.0, "tư thế cũ phải xuyên để so (đã báo −17 mm): {mc}");
        }
    }
    for s in 0..2 {
        let (n_moi, n_cu) = (xuyen_cai(&ca, &dm, s), xuyen_cai(&ca, &dc, s));
        println!("DO nam_tay_xuyen_da_cai_tay{s} moi={n_moi} cu={n_cu}");
        assert_eq!(n_moi, 0, "da cái xuyên da ngón khác (tay {s})");
        assert!(n_cu > 0);
    }
}
