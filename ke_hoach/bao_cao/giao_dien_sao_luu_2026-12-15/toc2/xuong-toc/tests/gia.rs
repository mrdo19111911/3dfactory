//! TOC-0.3: dữ liệu giả — 30 dải, mỗi dải ≥ 8 đỉnh, chân cách mặt cầu < 1 mm; thân giả hợp lệ; lặp lại bit.

use xuong_kieu::kieu::bam_f32;
use xuong_toc::gia::*;
use xuong_toc::kieu::*;

#[test]
fn ba_muoi_dai_hop_le() {
    let g = toc_gia();
    let n = g.luoi.dinh.len();
    assert_eq!(g.nhan_dai.len(), n);
    assert_eq!(g.do_sau_that.len(), n);
    assert_eq!(g.do_dai.len(), SO_DAI);
    assert_eq!(g.luoi.vat_lieu.len(), g.luoi.tam.len());
    assert!(g.luoi.tam.iter().flatten().all(|&i| (i as usize) < n));
    for d in 0..SO_DAI as u32 {
        let dinh: Vec<usize> = (0..n).filter(|&i| g.nhan_dai[i] == d).collect();
        assert!(dinh.len() >= 8, "dải {d} chỉ {} đỉnh", dinh.len());
        let chan: Vec<usize> = dinh.iter().copied().filter(|&i| g.do_sau_that[i] == 0.0).collect();
        assert_eq!(chan.len(), 2, "dải {d} phải có 2 đỉnh chân");
        for &i in &chan {
            let kc = (g.luoi.dinh[i].distance(g.tam_dau) - g.r_dau).abs();
            assert!(kc < 1e-3, "chân dải {d} cách mặt cầu {kc} m");
        }
        // Đỉnh không phải chân ở ngoài đầu và độ sâu dương.
        for &i in &dinh {
            if g.do_sau_that[i] > 0.0 {
                assert!(g.luoi.dinh[i].distance(g.tam_dau) > g.r_dau + 5e-3);
            }
        }
        let max_sau = dinh.iter().map(|&i| g.do_sau_that[i]).fold(0.0f32, f32::max);
        let l = g.do_dai[d as usize];
        assert!(l > 0.1 && (max_sau - l).abs() / l < 0.02, "dải {d}: sâu {max_sau} vs dài {l}");
    }
    assert!((g.r_dau - 0.09).abs() < 1e-9);
}

#[test]
fn lap_lai_bit() {
    let (a, b) = (toc_gia(), toc_gia());
    let phang = |g: &TocGia| g.luoi.dinh.iter().flat_map(|p| p.to_array()).collect::<Vec<f32>>();
    assert_eq!(bam_f32(&phang(&a)), bam_f32(&phang(&b)));
    assert_eq!(a, b);
}

#[test]
fn than_toc_gia_hop_le() {
    let t = than_toc_gia();
    let n = t.dinh.len();
    assert_eq!(t.da.con_tro.len(), n + 1);
    assert_eq!(*t.da.con_tro.last().unwrap() as usize, t.da.xuong.len());
    for i in 0..n {
        let (x, w) = t.da.hang(i);
        assert!(x.iter().all(|&b| (b as usize) < t.khung.so_xuong()));
        assert!((w.iter().sum::<f32>() - 1.0).abs() <= 1e-5);
    }
    assert!(t.tam.iter().flatten().all(|&i| (i as usize) < n));
    assert_eq!(t.khung.vrm_xuong(TenVrm::Head), Some(2));
    assert_eq!(t.moc.len(), 4);
    let ch = cau_hinh_gia();
    assert_eq!(ch.so_cum, 30);
}

#[test]
fn khung_ghep_chay_duoc() {
    // Hàm ghép chạy trên thân khung (thân giả của module) không panic, da đúng số đỉnh tóc.
    let (g, t) = (toc_gia(), than_toc_gia());
    let kq = xuong_toc::dung_toc::dung_toc(&g.luoi, &t.xem(), &cau_hinh_gia());
    assert_eq!(kq.da.con_tro.len(), g.luoi.dinh.len() + 1);
    let x = xuong_toc::xuat_lo_xo::xuat(&kq, &t.khung).unwrap();
    let k2 = xuong_toc::xuat_lo_xo::nhap(&x, t.khung.so_xuong(), kq.da.clone());
    assert_eq!(k2, kq);
}
