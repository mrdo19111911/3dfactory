//! Dải giả nhiều dạng (`gia_dai`): hợp lệ (chỉ số, vật liệu, dạng kín không có cạnh biên dọc), lặp lại bit;
//! lệch độ sâu TOC-3.2 ≤ 2 % trên 3 dạng mới (ống kín / thuôn nhọn / hình khuyên) × 3 hướng chéo.

use xuong_toc::chan_toc::chan_va_do_sau;
use xuong_toc::gia::*;

fn ts(dang: DangDai, rong: f32, cheo: HuongCheo) -> ThongSoDai {
    ThongSoDai { dang, so_cot: 8, rong, so_hang: 14, buoc: 0.015, lech_chan: 0.0, cheo, nhac_len: 0.0 }
}

#[test]
fn hop_le_va_lech_do_sau() {
    let ca = [("ong kin r1cm", DangDai::OngKin(0.01), 0.0), ("thuon nhon 4cm→0.8cm", DangDai::ThuonNhon(0.2), 0.04),
        ("khuyen r0 2cm", DangDai::QuatTron(0.02), 0.0)];
    for (ten, d, rong) in ca {
        let mut dong = Vec::new();
        for cheo in [HuongCheo::Xuoi, HuongCheo::Nguoc, HuongCheo::XenKe] {
            let g = dai_gia(&ts(d, rong, cheo));
            let n = g.luoi.dinh.len();
            assert_eq!(n, 8 * 14);
            assert_eq!(g.luoi.tam.len(), g.luoi.vat_lieu.len());
            assert_eq!(g.luoi.tam.len(), 2 * 13 * if d.kin() { 8 } else { 7 });
            assert!(g.luoi.tam.iter().flatten().all(|&i| (i as usize) < n));
            assert_eq!(g, dai_gia(&ts(d, rong, cheo)));
            let (chan, sau) = chan_va_do_sau(&g.luoi, &g.kc_da, 0.005);
            assert!((0..n).all(|i| chan[i] == (i < 8)));
            let lech = (0..n).filter(|&i| g.do_sau_that[i] > 0.01)
                .map(|i| (sau[i] - g.do_sau_that[i]).abs() / g.do_sau_that[i]).fold(0.0f32, f32::max);
            assert!(lech <= 0.02, "{ten} {cheo:?}: lệch độ sâu {lech}");
            dong.push(format!("{:>7.3}", lech * 100.0));
        }
        println!("{ten:<24} lệch độ sâu max % (xuoi/nguoc/xen_ke): {}", dong.join(" "));
    }
}
