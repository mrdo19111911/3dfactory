//! Thân các phép thử dài của `kiem_gd_3_5.rs` (hàm `#[test]` ở tệp gốc chỉ gọi sang đây).

use crate::chung::*;
use crate::tro_giup::*;
use egui::pos2;
use xuong_bang::kieu::*;
use xuong_bang::thoi_gian::{bat_khung, buoc_vach, CuaSo, PHONG_MAX};
use xuong_bang::{chuyen_dong::BangChuyenDong, gia};

pub fn cua_so_nhin_bat_bien_ngau_nhien() {
    let mut ng = Ngau(5);
    for _ in 0..20000 {
        let dai = [0.0f32, 0.01, 1.2, 100.0, 5e4][(ng.f() * 5.0) as usize % 5];
        let mut cs = CuaSo { dau: ng.f() * 200.0 - 50.0, phong: ng.f() * 100.0 - 10.0 };
        if ng.f() < 0.05 { cs.dau = f32::NAN; }
        cs.ep(dai);
        assert!((1.0..=PHONG_MAX).contains(&cs.phong) && cs.dau >= 0.0 && cs.dau <= (dai - cs.tam(dai)).max(0.0) + 1e-3, "{cs:?} dai {dai}");
        let neo = ng.f() * dai;
        let moi = ng.f() * 100.0;
        let (x0, t0) = (cs.x_cua(neo, 10.0, 800.0, dai), cs.tam(dai));
        let truoc = cs;
        cs.phong_quanh(moi, neo, dai);
        assert!((1.0..=PHONG_MAX).contains(&cs.phong) && cs.dau >= -1e-3 && cs.dau <= (dai - cs.tam(dai)).max(0.0) + 1e-3, "{cs:?}");
        // neo còn trong tầm nhìn cũ và mới → vẫn đứng yên trên màn hình (sai số điểm ảnh)
        let x1 = cs.x_cua(neo, 10.0, 800.0, dai);
        if dai > 0.01 && (10.0..=810.0).contains(&x0) && (10.0..=810.0).contains(&x1) && t0 > 0.0 {
            let ky_vong_trong = neo >= truoc.dau && neo <= truoc.dau + t0;
            if ky_vong_trong && (cs.dau > 1e-3 && cs.dau < dai - cs.tam(dai) - 1e-3) {
                assert!((x1 - x0).abs() < 0.5 + 1e-4 * x0.abs(), "neo trôi {x0} → {x1} ({truoc:?} → {cs:?}, dai {dai})");
            }
        }
        let t = cs.giay_tai(ng.f() * 1600.0 - 400.0, 10.0, 800.0, dai, [0.0, 24.0, 60.0][(ng.f() * 3.0) as usize % 3]);
        assert!(t.is_finite() && t >= 0.0 && t <= dai, "giay_tai {t} dai {dai}");
    }
    // bắt khung: bội của 1/fps hoặc đúng dai; không vượt dai; giá trị hỏng về 0
    for fps in [24.0f32, 30.0, 59.94, 144.0] {
        for _ in 0..2000 {
            let dai = ng.f() * 100.0;
            let t = ng.f() * 120.0 - 10.0;
            let r = bat_khung(t, dai, fps);
            assert!(r >= 0.0 && r <= dai + 1e-6, "{r} {dai}");
            let k = r * fps;
            assert!((k - k.round()).abs() < 1e-3 || (r - dai).abs() < 1e-6, "{r} không phải khung (fps {fps})");
            assert!((r - t.clamp(0.0, dai)).abs() <= 0.5 / fps + 1e-3 + 1e-6 * dai.max(1.0), "bắt khung lệch: t {t} → {r}");
        }
    }
    assert_eq!(bat_khung(f32::NAN, 5.0, 30.0), 0.0);
    assert_eq!(bat_khung(1.0, -5.0, 30.0), 0.0);
    // bước vạch: luôn dương, hữu hạn, không sinh quá nhiều vạch
    for tam in [1e-6f32, 0.01, 1.0, 60.0, 1e6, 1e30] {
        for rong in [60.0f32, 800.0, 1e4] {
            let bv = buoc_vach(tam, rong, 60.0);
            assert!(bv > 0.0 && bv.is_finite());
            assert!(tam / bv <= rong / 60.0 + 1.5 || bv >= tam, "quá nhiều vạch: tam {tam} rong {rong} buoc {bv}");
        }
    }
}

pub fn bang_chuyen_dong_chon_clip_toc_do_va_nut() {
    let mut xem = gia::chuyen_dong(); // dang_chon di_bo, giay 0.3, đang phát
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangChuyenDong::default());
    p.khung(&mut b, &xem, vec![]);
    for k in 0..5 {
        let c = b.o[k].center();
        let l = p.bam(&mut b, &xem, c);
        let mong = if xem.clip[k].ten == "di_bo" { vec![] } else { vec![Lenh::ChonClip { cu: Some("di_bo".into()), moi: Some(xem.clip[k].ten.clone()) }] };
        assert_eq!(l, mong, "clip {k}");
    }
    let o = b.vi_tri.lay("Không clip").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::ChonClip { cu: Some("di_bo".into()), moi: None }]);
    let o = b.vi_tri.lay("Về đầu").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::DatGiay(0.0)]);
    let o = b.vi_tri.lay("Phát").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::Phat(false)], "đang phát → Dừng");
    // tốc độ: kéo ra [0.1, 3], không bọc BatDauKeo
    let r = b.vi_tri.lay("Tốc độ").unwrap();
    let (tu, toi) = diem_keo(r);
    let l = p.nhieu(&mut b, &xem, xuong_bang::chay_thu::keo(tu, pos2(toi.x + 500.0, toi.y), 6));
    assert!(!l.is_empty() && l.iter().all(|x| matches!(x, Lenh::Xem(LenhXem::TocDo(v)) if v.is_finite() && (0.1..=3.0).contains(v))), "{l:?}");
    // dữ liệu xấu: toc_do NaN/0/âm/vô cực, clip dài NaN, không clip, danh sách rỗng, dang_chon lạ
    for toc in [f32::NAN, 0.0, -1.0, f32::INFINITY, 1e30] {
        for (dang_chon, dai) in [(Some("x"), f32::NAN), (Some("x"), f32::INFINITY), (None, 0.0), (Some("khong_co"), 1.0)] {
            xem = XemChuyenDong { clip: vec![ClipXem { ten: "x".into(), dai }, ClipXem { ten: "x".into(), dai: 1.0 }], dang_chon: dang_chon.map(String::from), giay: f32::NAN, dang_phat: true, toc_do: toc };
            let (mut p, mut b) = (Phien::moi(300.0, 200.0), BangChuyenDong::default());
            assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
            for k in ["Phát", "Về đầu", "Không clip", "Tốc độ"] {
                let o = b.vi_tri.lay(k).unwrap();
                p.bam(&mut b, &xem, o.center());
            }
        }
    }
    let (mut p, mut b) = (Phien::moi(300.0, 200.0), BangChuyenDong::default());
    assert!(p.khung(&mut b, &XemChuyenDong::default(), vec![]).so_hinh > 0);
}
