//! Kiểm độc lập GD-3.2 (tao_than, loc, thanh_keo, nhom_thanh, vi_tri): kéo "Chiều cao" → BatDauKeo, ≥ 1 DatThanh,
//! KetThucKeo; 60 thanh ≤ 2 ms. Vòng UI giả có CẬP NHẬT dữ liệu xem theo lệnh (như app thật), ca biên khoảng giá trị.
mod chung;
use chung::*;
use egui::{pos2, Event};
use std::time::Instant;
use xuong_bang::chay_thu::{keo, chuot};
use xuong_bang::kieu::*;
use xuong_bang::{gia, tao_than::BangTaoThan};

fn thanh(ten: &str, nhom: &str, min: f32, max: f32, md: f32, v: f32) -> ThanhXem {
    ThanhXem { ten: ten.into(), nhom: nhom.into(), min, max, mac_dinh: md, gia_tri: v }
}

/// Chạy các khung, sau mỗi khung áp `DatThanh` vào `xem` (như app: dữ liệu xem phản ánh lệnh).
fn chay_ap(p: &mut Phien, b: &mut BangTaoThan, xem: &mut XemTaoThan, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
    let mut tat_ca = vec![];
    for sk in khung {
        let kq = p.khung(b, xem, sk);
        for l in &kq.lenh {
            if let Lenh::DatThanh { ten, moi, .. } = l {
                if let Some(t) = xem.thanh.iter_mut().find(|t| &t.ten == ten) {
                    t.gia_tri = moi.unwrap_or(t.mac_dinh);
                }
            }
        }
        tat_ca.extend(kq.lenh);
    }
    tat_ca
}

#[test]
fn keo_chieu_cao_dang_chuan_khi_du_lieu_xem_cap_nhat_theo() {
    let goc = gia::tao_than();
    for (tu_x, toi_x) in [(0.5f32, 1.0f32), (0.9, 0.0), (0.5, 3000.0), (0.5, -3000.0)] {
        let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 800.0), BangTaoThan::default(), goc.clone());
        chay_ap(&mut p, &mut b, &mut xem, vec![vec![]]);
        let o = b.ds.o_hang(0).unwrap();
        let (tu, toi_mac_dinh) = diem_keo(o);
        let (tu, toi) = if toi_x.abs() > 2.0 { (tu, pos2(toi_x, tu.y)) } else { (pos2(o.left() + o.width() * tu_x, o.center().y), pos2(o.left() + o.width() * toi_x - 40.0, o.center().y)) };
        let _ = toi_mac_dinh;
        let v0 = xem.thanh[0].gia_tri;
        let l = chay_ap(&mut p, &mut b, &mut xem, keo(tu, toi, 8));
        assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatThanh { tang: TangId::Than, ten, .. } if ten == "Chiều cao")), "kéo {tu:?}→{toi:?}: {l:?}");
        let moi: Vec<f32> = l.iter().filter_map(|x| if let Lenh::DatThanh { moi: Some(v), .. } = x { Some(*v) } else { None }).collect();
        assert!(!moi.is_empty() && moi.iter().all(|v| v.is_finite() && (-2.0..=2.0).contains(v)), "{moi:?}"); // vượt mức: tối đa 2 lần mức thường
        if let Some(Lenh::DatThanh { cu, .. }) = l.get(1) {
            assert_eq!(*cu, Some(v0), "cu của lệnh đầu phải là giá trị lúc bắt đầu kéo");
        }
        if toi_x > 2.0 {
            assert!((moi.last().unwrap() - 2.0).abs() < 1e-5, "kéo vượt biên phải kẹp ở 2 lần max: {moi:?}");
        }
        if toi_x < -2.0 {
            assert!((moi.last().unwrap() + 2.0).abs() < 1e-5, "kéo vượt biên trái phải kẹp ở 2 lần min: {moi:?}");
        }
        // thả rồi chờ: không phát thêm gì (không kẹt trạng thái kéo)
        let them = chay_ap(&mut p, &mut b, &mut xem, vec![vec![]; 5]);
        assert!(them.is_empty(), "sau khi thả vẫn phát {them:?}");
        println!("[GD-3.2] kéo {tu:?}→{toi:?}: {} lệnh, giá trị cuối {:.3}", l.len(), moi.last().unwrap());
    }
}

#[test]
fn hai_lan_keo_lien_tiep_va_keo_hai_thanh() {
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 800.0), BangTaoThan::default(), gia::tao_than());
    chay_ap(&mut p, &mut b, &mut xem, vec![vec![]]);
    let (o0, o1) = (b.ds.o_hang(0).unwrap(), b.ds.o_hang(1).unwrap());
    let (t0, d0) = diem_keo(o0);
    let (t1, d1) = diem_keo(o1);
    let l0 = chay_ap(&mut p, &mut b, &mut xem, keo(t0, d0, 5));
    let l1 = chay_ap(&mut p, &mut b, &mut xem, keo(t1, d1, 5));
    assert!(dung_mot_lan_keo(&l0, |_| true) && dung_mot_lan_keo(&l1, |_| true), "{l0:?} / {l1:?}");
    // nhấn thanh 0, kéo lệch sang hàng 1 rồi nhả (chuột rời hàng khi đang giữ) → vẫn MỘT lần kéo của thanh 0
    let mut khung = vec![vec![Event::PointerMoved(t0)], vec![chuot(t0, true)], vec![Event::PointerMoved(pos2(t0.x + 50.0, o1.center().y))]];
    khung.push(vec![Event::PointerMoved(pos2(t0.x + 80.0, o1.center().y))]);
    khung.push(vec![chuot(pos2(t0.x + 80.0, o1.center().y), false)]);
    khung.push(vec![]);
    let l = chay_ap(&mut p, &mut b, &mut xem, khung);
    assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatThanh { ten, .. } if ten == &xem.thanh[0].ten)), "kéo lệch hàng: {l:?}");
}

#[test]
fn khoang_gia_tri_ky_la_khong_panic_khong_phat_nan() {
    let ca = [
        ("min=max", 0.5, 0.5),
        ("đảo", 1.0, -1.0),
        ("nan_min", f32::NAN, 1.0),
        ("nan_max", 0.0, f32::NAN),
        ("vô cực", f32::NEG_INFINITY, f32::INFINITY),
        ("khổng lồ", -1e30, 1e30),
        ("rất hẹp", 0.0, 1e-30),
        ("bằng 0", 0.0, 0.0),
    ];
    for (ten, mn, mx) in ca {
        for v in [0.0f32, f32::NAN, f32::INFINITY, -1e38] {
            let xem0 = XemTaoThan { thanh: vec![thanh("a", "n", mn, mx, 0.0, v), thanh("b", "n", -1.0, 1.0, 0.0, 0.2)], ..Default::default() };
            let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 800.0), BangTaoThan::default(), xem0);
            let kq = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                chay_ap(&mut p, &mut b, &mut xem, vec![vec![]]);
                let o = b.ds.o_hang(0).unwrap();
                let (tu, toi) = diem_keo(o);
                let mut l = chay_ap(&mut p, &mut b, &mut xem, keo(tu, toi, 6));
                // và bấm "Về mặc định"
                let n = b.ds.nut_mac_dinh[0].1;
                l.extend(p.bam(&mut b, &xem, n.center()));
                l
            }));
            let l = kq.unwrap_or_else(|_| panic!("khoảng {ten} giá trị {v}: PANIC"));
            for x in &l {
                if let Lenh::DatThanh { moi: Some(m), .. } = x {
                    assert!(m.is_finite(), "khoảng {ten} giá trị {v}: phát giá trị mới không hữu hạn {m}");
                    if mn.is_finite() && mx.is_finite() && mn <= mx {
                        assert!(*m >= mn && *m <= mx, "khoảng {ten}: {m} ngoài [{mn}, {mx}]");
                    }
                }
            }
        }
    }
}

#[test]
fn ve_mac_dinh_nhom_va_loc() {
    let mut xem = XemTaoThan {
        thanh: vec![
            thanh("Đầu to", "Đầu", -1.0, 1.0, 0.0, 0.5),
            thanh("đầu nhỏ", "Đầu", -1.0, 1.0, 0.0, 0.5),
            thanh("ĐẦU HOA", "Đầu", -1.0, 1.0, 0.0, 0.0),
            thanh("Chân dài", "Chân", -1.0, 1.0, 0.0, 0.0),
            thanh("Tay", "", -1.0, 1.0, 0.0, 0.3), // nhóm tên rỗng
        ],
        ..Default::default()
    };
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.ds.so_nhom(), 3);
    // nhóm "Chân": không lệch → nút khoá
    let (_, o_chan) = b.ds.nut_mac_dinh[1];
    assert!(p.bam(&mut b, &xem, o_chan.center()).is_empty(), "nhóm không lệch mà nút vẫn phát");
    // nhóm "Đầu": 2 lệch → 1 bước gồm đúng 2 lệnh moi None
    let (_, o_dau) = b.ds.nut_mac_dinh[0];
    let l = p.bam(&mut b, &xem, o_dau.center());
    assert!(dung_mot_lan_keo(&l, |x| matches!(x, Lenh::DatThanh { moi: None, cu: Some(c), .. } if *c == 0.5)) && l.len() == 4, "{l:?}");
    // lọc không phân biệt hoa thường kể cả chữ Việt
    let o = b.loc.o;
    assert!(p.go(&mut b, &xem, o, "đầu").is_empty());
    let hien: Vec<_> = b.ds.da_ve.iter().map(|(i, _)| xem.thanh[*i as usize].ten.clone()).collect();
    println!("[GD-3.2] lọc 'đầu' còn: {hien:?}");
    assert_eq!(hien.len(), 3, "lọc 'đầu' phải khớp Đầu to / đầu nhỏ / ĐẦU HOA: {hien:?}");
    // lọc hẹp: "to"; nút "Về mặc định" của nhóm khi đang lọc có đặt lại cả thanh bị ẩn không? (ghi nhận)
    b.loc.dat("to");
    p.khung(&mut b, &xem, vec![]);
    let vh: Vec<_> = b.ds.da_ve.iter().map(|(i, _)| xem.thanh[*i as usize].ten.clone()).collect();
    assert_eq!(vh, vec!["Đầu to"]);
    let (_, n) = b.ds.nut_mac_dinh[0];
    let l = p.bam(&mut b, &xem, n.center());
    println!("[GD-3.2] đang lọc 'to' (1 thanh thấy), bấm Về mặc định của nhóm → {} lệnh đặt lại: {l:?}", l.len().saturating_sub(2));
    // lọc kỳ quặc: không panic, không lệnh
    for chu in ["", " ", "(", "\\", "*", "💥", &"a".repeat(10_000), "\u{0}", "İ", "ß"] {
        b.loc.dat(chu);
        for k in &p.nhieu(&mut b, &xem, vec![vec![]; 2]) {
            panic!("lọc {chu:?} phát lệnh {k:?}");
        }
    }
    xem.thanh.clear();
    assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
}

#[test]
fn thanh_trung_ten_ten_rong_nhom_nhieu() {
    // tên trùng ở hai nhóm; tên rỗng; 500 nhóm mỗi nhóm 1 thanh: không panic, kéo không lẫn
    let mut v: Vec<ThanhXem> = (0..500).map(|i| thanh("trung", &format!("n{i}"), -1.0, 1.0, 0.0, 0.1)).collect();
    v.push(thanh("", "n0", -1.0, 1.0, 0.0, 0.0));
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 800.0), BangTaoThan::default(), XemTaoThan { thanh: v, ..Default::default() });
    let t = Instant::now();
    for _ in 0..5 {
        p.khung(&mut b, &xem, vec![]);
    }
    let ms = t.elapsed().as_secs_f64() * 200.0;
    println!("[GD-3.2] 501 thanh/500 nhóm: {ms:.2} ms/khung (debug)");
    assert!(ms < 1000.0, "501 thanh quá chậm: {ms} ms");
    let _ = &mut xem;
}

#[test]
fn toc_do_60_thanh_va_nhieu_hon() {
    let mut do_duoc = vec![];
    for (ten, xem) in [("60 thanh (gia::tao_than)", gia::tao_than()), ("600 thanh", {
        let g = gia::tao_than();
        XemTaoThan { thanh: (0..10).flat_map(|k| g.thanh.iter().map(move |t| ThanhXem { ten: format!("{}{k}", t.ten), ..t.clone() })).collect(), ..Default::default() }
    })] {
        for trong_dai in [false, true] {
            let mut p = Phien::moi(1280.0, 800.0);
            let (mut b, mut d) = (BangTaoThan::default(), TrongDai(BangTaoThan::default()));
            let mut khung = |p: &mut Phien| if trong_dai { p.khung(&mut d, &xem, vec![]) } else { p.khung(&mut b, &xem, vec![]) };
            for _ in 0..30 {
                khung(&mut p); // làm nóng
            }
            let mut ms: Vec<f64> = (0..300)
                .map(|_| {
                    let t = Instant::now();
                    khung(&mut p);
                    t.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let (p50, p99) = (ms[150], ms[297]);
            println!("[GD-3.2] {ten}{}: p50 {p50:.3} ms, p99 {p99:.3} ms/khung (debug)", if trong_dai { " trong dải" } else { "" });
            if ten.starts_with("60") {
                do_duoc.push(p50);
            }
            assert!(p99 < 50.0, "{ten}: p99 {p99} ms quá chậm");
        }
    }
    println!("[GD-3.2] 60 thanh p50 (debug): {do_duoc:?} — ngưỡng 2 ms {}", if do_duoc.iter().all(|&x| x <= 2.0) { "ĐẠT ngay ở debug" } else { "KHÔNG đạt ở debug (chưa xác nhận được ở bản tối ưu)" });
}
