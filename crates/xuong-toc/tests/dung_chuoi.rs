//! TOC-3.4: dựng chuỗi xương. Tiêu chí: mỗi chuỗi nằm trong hộp bao cụm; độ dài đốt đều ±10 %; khung xếp
//! cha trước con (BoKhung::moi nhận khung gộp). Thêm: tổng dây ≥ 70 % độ sâu max của cụm (uốn trong mặt
//! phẳng R = 10 cm, rộng 5 cm: mép ngoài dài hơn đường giữa 25 %, cụm lệch ngoài còn hơn); lặp lại bit;
//! ca ngẫu nhiên có hạt giống (toc_gia_voi) + 6 dạng dải giả × 3 hướng chéo × tách cụm.

mod chung_toc;
use chung_toc::*;
use xuong_toc::dung_chuoi::{chia_deu, ten_xuong};
use xuong_toc::gia::*;
use xuong_toc::kieu::*;
use xuong_kieu::kieu::DVec3;

/// Kiểm một kết quả; trả (lệch đốt max, tỉ lệ dây/độ sâu min).
fn kiem(t: &LuoiToc, k: &KetQua, so_dot: u32, ten: &str, kiem_phu: bool) -> (f32, f32) {
    let ds: Vec<usize> = (0..k.cum.len()).filter(|&i| !k.cum[i].dinh.is_empty()).collect();
    assert_eq!(k.chuoi.len(), ds.len(), "{ten}: số chuỗi");
    assert_eq!(k.xuong.len(), ds.len() * so_dot.max(1) as usize, "{ten}: số xương");
    let than = xuong_toc::gia::than_toc_gia();
    let mut gop = than.khung.xuong.clone();
    gop.extend(k.xuong.iter().cloned());
    BoKhung::moi(gop, vec![]).unwrap_or_else(|e| panic!("{ten}: khung gộp lỗi {e:?}"));
    let (mut lech_max, mut phu_min) = (0.0f32, f32::INFINITY);
    for (j, &ci) in ds.iter().enumerate() {
        let c = &k.cum[ci];
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for &v in &c.dinh {
            if k.sau[v as usize].is_finite() {
                lo = lo.min(t.dinh[v as usize]);
                hi = hi.max(t.dinh[v as usize]);
            }
        }
        let xs = &k.chuoi[j];
        assert_eq!(xs.len(), so_dot.max(1) as usize);
        let mut tong = 0.0f32;
        for (kk, &b) in xs.iter().enumerate() {
            let x = &k.xuong[b - SO_XUONG_THAN];
            assert_eq!(x.ten, ten_xuong(ci, kk));
            assert_eq!(x.cha, Some(if kk == 0 { GOC } else { b - 1 }), "{ten}: cha sai");
            assert!(x.cha.unwrap() < b);
            let dau = x.nghi.w_axis.truncate();
            let duoi = dau + x.nghi.y_axis.truncate() * x.dai;
            for p in [dau, duoi] {
                assert!(p.cmpge(lo - 1e-5).all() && p.cmple(hi + 1e-5).all(), "{ten}: cụm {ci} khớp {p} ngoài hộp {lo}..{hi}");
            }
            assert!((x.nghi.y_axis.truncate().length() - 1.0).abs() < 1e-5);
            tong += x.dai;
        }
        let tb = tong / xs.len() as f32;
        if tb > 1e-6 {
            for &b in xs {
                lech_max = lech_max.max((k.xuong[b - SO_XUONG_THAN].dai - tb).abs() / tb);
            }
        }
        if kiem_phu && c.do_sau_max > 0.01 {
            phu_min = phu_min.min(tong / c.do_sau_max);
        }
    }
    assert!(lech_max <= 0.10, "{ten}: lệch đốt {:.3} %", lech_max * 100.0);
    if kiem_phu {
        assert!(phu_min >= 0.70, "{ten}: dây/độ sâu {phu_min}");
    }
    (lech_max, phu_min)
}

#[test]
fn toc_gia_30_cum() {
    let g = toc_gia();
    let k = chay(&g.luoi, &kc_cau(&g), SO_DAI as u32, 4, 7);
    let (l, p) = kiem(&g.luoi, &k, 4, "toc_gia", true);
    println!("30 dải: lệch đốt max {:.4} %, dây/độ sâu min {p:.3}", l * 100.0);
}

#[test]
fn ngau_nhien_co_hat_giong() {
    for seed in 1..=6u64 {
        for so_dot in [1u32, 2, 3, 6, 8] {
            let g = toc_gia_voi(12 + 5 * seed as usize, seed);
            let k = chay(&g.luoi, &kc_cau(&g), 0, so_dot, seed);
            let ten = format!("seed {seed} dot {so_dot}");
            kiem(&g.luoi, &k, so_dot, &ten, true);
            let k2 = chay(&g.luoi, &kc_cau(&g), 0, so_dot, seed);
            assert_eq!(bit(&k), bit(&k2), "{ten}: không lặp lại bit");
        }
    }
}

#[test]
fn sau_dang_dai_gia() {
    let dang = [
        ("thang", DangDai::Thang, 0.03),
        ("uon ngoai", DangDai::UonNgoai(0.08), 0.03),
        ("uon trong", DangDai::UonTrong(0.1), 0.05),
        ("ong kin", DangDai::OngKin(0.01), 0.0),
        ("thuon nhon", DangDai::ThuonNhon(0.2), 0.04),
        ("quat tron", DangDai::QuatTron(0.02), 0.0),
    ];
    for (ten, d, rong) in dang {
        for cheo in [HuongCheo::Xuoi, HuongCheo::Nguoc, HuongCheo::XenKe] {
            let ts = ThongSoDai { dang: d, so_cot: 8, rong, so_hang: 14, buoc: 0.015, lech_chan: 0.0, cheo, nhac_len: 0.0 };
            let g = dai_gia(&ts);
            for so_cum in [0u32, 3] {
                let k = chay(&g.luoi, &g.kc_da, so_cum, 5, 3);
                // Hình khuyên kín 1 cụm: đường giữa = tâm vòng → cụm suy biến, `bo_cum_suy_bien` loại (không kiểm phủ).
                let phu = !(matches!(d, DangDai::QuatTron(_)) && so_cum == 0);
                let (l, p) = kiem(&g.luoi, &k, 5, &format!("{ten} {cheo:?} cum {so_cum}"), phu);
                println!("{ten:<11} {cheo:?} cụm {so_cum}: lệch đốt {:.3} %, dây/sâu {p:.3}", l * 100.0);
            }
        }
    }
}

#[test]
fn chia_deu_cung_tron() {
    // Đường gấp khúc 200 đoạn trên 3/4 vòng tròn r = 0,1 → 5 dây bằng nhau, điểm cuối đúng cuối cung.
    let q: Vec<DVec3> = (0..=200).map(|i| {
        let a = 1.5 * std::f64::consts::PI * i as f64 / 200.0;
        DVec3::new(0.1 * a.cos(), 0.1 * a.sin(), 0.0)
    }).collect();
    let p = chia_deu(&q, 5);
    assert_eq!(p.len(), 6);
    let d: Vec<f64> = p.windows(2).map(|w| w[0].distance(w[1])).collect();
    let tb = d.iter().sum::<f64>() / 5.0;
    assert!(d.iter().all(|x| (x - tb).abs() / tb < 1e-6), "{d:?}");
    assert!(p[5].distance(q[200]) < 1e-9);
}

#[test]
fn cum_suy_bien_khong_nan() {
    let g = toc_gia_voi(3, 2);
    let sau = vec![f32::INFINITY; g.luoi.dinh.len()];
    let cum = xuong_toc::cum_soi::tom_cum(&vec![0; sau.len()], &sau, &vec![false; sau.len()]);
    let (x, c) = xuong_toc::dung_chuoi::dung_chuoi(&g.luoi.dinh, &sau, &cum, 3, GOC, SO_XUONG_THAN);
    assert_eq!((x.len(), c.len()), (3, 1));
    assert!(x.iter().all(|x| x.nghi.is_finite() && x.dai == 0.0));
}
