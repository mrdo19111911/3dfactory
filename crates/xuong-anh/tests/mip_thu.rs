//! Mipmap: số mức, mức cuối = trung bình toàn ảnh, cạnh lẻ; thu nhỏ.

use xuong_anh::gia::{ban_co, dai_mau, nhieu};
use xuong_anh::mip::{mipmap, thu_nho};
use xuong_kieu::vat_lieu::AnhRgba8;

fn trung_binh(a: &AnhRgba8) -> [f64; 4] {
    let mut t = [0f64; 4];
    for p in a.dl.as_chunks::<4>().0 {
        for k in 0..4 {
            t[k] += p[k] as f64;
        }
    }
    let n = (a.rong * a.cao) as f64;
    t.map(|v| v / n)
}

#[test]
fn so_muc_va_muc_cuoi() {
    for (w, h, a) in [
        (256, 256, nhieu(256, 256, 1)),
        (257, 129, nhieu(257, 129, 2)),
        (37, 5, dai_mau(37, 5)),
        (1, 9, nhieu(1, 9, 3)),
        (300, 7, ban_co(300, 7, 3)),
        (1, 1, nhieu(1, 1, 4)),
    ] {
        let m = mipmap(&a);
        let mong = (w.max(h) as f64).log2().floor() as usize + 1;
        let cuoi = m.last().unwrap();
        let tb = trung_binh(&a);
        let lech = (0..4).map(|k| (cuoi.dl[k] as f64 - tb[k]).abs()).fold(0.0, f64::max);
        println!("{w}×{h}: {} mức (mong {mong}), 1×1 = {:?}, trung bình = {:.3?}, lệch lớn nhất = {lech:.3}/255",
            m.len(), cuoi.dl, tb);
        assert_eq!(m.len(), mong);
        assert_eq!((cuoi.rong, cuoi.cao), (1, 1));
        assert!(lech <= 1.0);
        assert_eq!(m[0], a);
        for (i, mi) in m.iter().enumerate().skip(1) {
            assert_eq!(mi.rong, (m[i - 1].rong / 2).max(1));
            assert_eq!(mi.cao, (m[i - 1].cao / 2).max(1));
            assert_eq!(mi.dl.len(), (mi.rong * mi.cao * 4) as usize);
        }
    }
}

#[test]
fn hop_2x2_dung() {
    let a = AnhRgba8 { rong: 2, cao: 2, dl: vec![0, 0, 0, 0, 100, 0, 0, 0, 0, 200, 0, 0, 0, 0, 40, 255], srgb: true };
    let m = mipmap(&a);
    assert_eq!(m[1].dl, vec![25, 50, 10, 64]);
}

#[test]
fn canh_le_dung_trong_so() {
    // 3×1: [0, 90, 180] → 1×1 = trung bình 90 (cạnh lẻ không bỏ cột cuối)
    let a = AnhRgba8 { rong: 3, cao: 1, dl: [0u8, 90, 180].iter().flat_map(|&v| [v, v, v, 255]).collect(), srgb: true };
    let m = mipmap(&a);
    assert_eq!(m.len(), 2);
    assert_eq!(m[1].dl, vec![90, 90, 90, 255]);
}

#[test]
fn thu_nho_giu_ti_le() {
    let a = nhieu(1000, 250, 9);
    let b = thu_nho(&a, 256);
    println!("thu nhỏ 1000×250 → {}×{}", b.rong, b.cao);
    assert_eq!((b.rong, b.cao), (256, 64));
    let (ta, tb) = (trung_binh(&a), trung_binh(&b));
    assert!((0..4).all(|k| (ta[k] - tb[k]).abs() <= 1.0));
    assert_eq!(thu_nho(&a, 4096), a);
    assert_eq!((thu_nho(&nhieu(3, 1000, 1), 10).rong, thu_nho(&nhieu(3, 1000, 1), 10).cao), (1, 10));
}
