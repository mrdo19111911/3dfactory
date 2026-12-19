//! Kiểm độc lập GD-3.4 (chon_toc.rs, chon_do.rs): bấm ô 3 → ChonToc đúng id; mặc 2 món cùng lớp → cảnh báo, không lệnh.
//! Ca biên: ảnh nhỏ sai cỡ (kể cả tràn số), id trùng/rỗng, bấm giữa lúc rê ra ngoài, nhấp đúp, dữ liệu đổi giữa chừng.
mod chung;
use chung::*;
use egui::{pos2, Event};
use std::time::Instant;
use xuong_bang::chay_thu::{chuot, keo};
use xuong_bang::kieu::*;
use xuong_bang::{chon_do::BangChonDo, chon_do::XungDot, chon_toc::BangChonToc, gia};

fn kt(id: &str, ten: &str, anh: Option<AnhRgba8>) -> KieuTocXem {
    KieuTocXem { id: id.into(), ten: ten.into(), anh_nho: anh }
}
fn mon(id: &str, lop: &str, mac: bool) -> MonDoXem {
    MonDoXem { id: id.into(), ten: format!("ten {id}"), lop: lop.into(), dang_mac: mac }
}

/// Lưới ô nằm trong vùng cuộn cao có hạn (P-5): ô nằm ngoài tầm nhìn thì cuộn chuột tới nó rồi mới bấm.
fn cuon_toi<B: Bang<Xem = XemChonToc>>(p: &mut Phien, b: &mut B, o: impl Fn(&B) -> egui::Rect, xem: &XemChonToc) -> egui::Rect {
    let y = o(b).center().y;
    if y > 330.0 {
        let tren = egui::pos2(o(b).center().x, 150.0);
        let mut khung = vec![vec![egui::Event::PointerMoved(tren)]];
        khung.push(vec![egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -(y - 150.0)), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Default::default() }]);
        khung.extend(vec![vec![]; 20]);
        p.nhieu(b, xem, khung);
    }
    o(b)
}

#[test]
fn bam_tung_o_trong_8_o_ca_hai_kieu_khung() {
    let xem = gia::chon_toc();
    for rong in [1280.0f32, 240.0] {
        for trong_dai in [false, true] {
            for k in 0..8usize {
                let mut p = Phien::moi(rong, 800.0);
                let (l, chon) = if trong_dai {
                    let mut b = TrongDai(BangChonToc::default());
                    p.khung(&mut b, &xem, vec![]);
                    let o = cuon_toi(&mut p, &mut b, |b| b.0.o[k], &xem);
                    (p.bam(&mut b, &xem, o.center()), k == 1)
                } else {
                    let mut b = BangChonToc::default();
                    p.khung(&mut b, &xem, vec![]);
                    let o = cuon_toi(&mut p, &mut b, |b| b.o[k], &xem);
                    (p.bam(&mut b, &xem, o.center()), k == 1)
                };
                let mong = if chon { vec![] } else { vec![Lenh::ChonToc { cu: Some("toc_1".into()), moi: Some(format!("toc_{k}")) }] };
                assert_eq!(l, mong, "rộng {rong} dải {trong_dai} ô {k}");
            }
        }
    }
    println!("[GD-3.4] bấm từng ô 0..7 (cửa sổ 1280 & 240, có/không dải trái): đúng id, ô đang chọn không phát");
}

#[test]
fn ro_ra_ngoai_nhap_dup_va_id_la() {
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 800.0), BangChonToc::default(), gia::chon_toc());
    p.khung(&mut b, &xem, vec![]);
    let (o3, o4) = (b.o[3].center(), b.o[4].center());
    // nhấn ô 3, nhả ở ô 4 → không phải bấm
    let l = p.nhieu(&mut b, &xem, vec![vec![Event::PointerMoved(o3)], vec![chuot(o3, true)], vec![Event::PointerMoved(o4)], vec![chuot(o4, false)], vec![]]);
    assert!(l.is_empty(), "nhấn ô này nhả ô khác không được chọn: {l:?}");
    // nhấn ngoài rồi nhả trong ô 3
    let l = p.nhieu(&mut b, &xem, keo(pos2(5.0, 700.0), o3, 4));
    assert!(l.is_empty(), "{l:?}");
    // nhấp đúp ô 3 khi dữ liệu cập nhật theo lệnh: chỉ 1 lệnh
    let mut tat = vec![];
    for sk in [vec![Event::PointerMoved(o3)], vec![chuot(o3, true)], vec![chuot(o3, false)], vec![chuot(o3, true)], vec![chuot(o3, false)], vec![], vec![]] {
        let kq = p.khung(&mut b, &xem, sk);
        for x in &kq.lenh {
            if let Lenh::ChonToc { moi, .. } = x {
                xem.dang_chon = moi.clone();
            }
        }
        tat.extend(kq.lenh);
    }
    assert_eq!(tat.len(), 1, "nhấp đúp → {tat:?}");
    // id đặc biệt, trùng id, id rỗng, dang_chon không có trong danh sách
    let xem = XemChonToc { kieu: vec![kt("", "rỗng", None), kt("a", "a", None), kt("a", "a trùng", None), kt("😀\0\n", "😀", None), kt("Đầu", "", None)], dang_chon: Some("không có".into()), ..Default::default() };
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangChonToc::default());
    p.khung(&mut b, &xem, vec![]);
    for k in 0..5 {
        let c = b.o[k].center();
        let l = p.bam(&mut b, &xem, c);
        assert_eq!(l, vec![Lenh::ChonToc { cu: Some("không có".into()), moi: Some(xem.kieu[k].id.clone()) }], "ô {k}");
    }
    // danh sách rỗng, 600 kiểu
    for xem in [XemChonToc::default(), XemChonToc { kieu: (0..600).map(|k| kt(&format!("t{k}"), &format!("T{k}"), None)).collect(), dang_chon: None, ..Default::default() }] {
        let (mut p, mut b) = (Phien::moi(300.0, 200.0), BangChonToc::default());
        assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
        p.khung(&mut b, &xem, vec![]);
    }
}

#[test]
fn anh_nho_sai_co_va_tran_so() {
    let ca = [
        ("0×0 rỗng", AnhRgba8 { rong: 0, cao: 0, dl: vec![], srgb: true }),
        ("rộng 0", AnhRgba8 { rong: 0, cao: 5, dl: vec![0; 20], srgb: true }),
        ("thiếu dữ liệu", AnhRgba8 { rong: 8, cao: 8, dl: vec![0; 10], srgb: true }),
        ("thừa dữ liệu", AnhRgba8 { rong: 2, cao: 2, dl: vec![9; 100], srgb: false }),
        ("1×1", AnhRgba8 { rong: 1, cao: 1, dl: vec![1, 2, 3, 4], srgb: true }),
        ("lẻ 3 byte/điểm", AnhRgba8 { rong: 2, cao: 2, dl: vec![0; 12], srgb: true }),
        ("tới 4096²", AnhRgba8 { rong: 1024, cao: 1024, dl: vec![128; 1024 * 1024 * 4], srgb: true }),
    ];
    for (ten, a) in ca {
        let xem = XemChonToc { kieu: vec![kt("a", "a", Some(a))], dang_chon: None, ..Default::default() };
        let (mut p, mut b) = (Phien::moi(800.0, 600.0), BangChonToc::default());
        assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0, "{ten}");
        let c = b.o[0].center();
        let l = p.bam(&mut b, &xem, c);
        assert_eq!(l.len(), 1, "{ten}");
    }
}

/// Tràn số khi tính rong*cao*4 (debug: panic số học; release: quấn về 0 rồi dl rỗng "khớp").
#[test]
fn anh_nho_tran_so_khong_panic() {
    let r = std::panic::catch_unwind(|| {
        for (r, c) in [(u32::MAX, u32::MAX), (1u32 << 31, 1u32 << 31), (1 << 30, 1 << 30)] {
            let xem = XemChonToc { kieu: vec![kt("a", "a", Some(AnhRgba8 { rong: r, cao: c, dl: vec![], srgb: true }))], dang_chon: None, ..Default::default() };
            let (mut p, mut b) = (Phien::moi(800.0, 600.0), BangChonToc::default());
            p.khung(&mut b, &xem, vec![]);
        }
    });
    println!("[GD-3.4] ảnh nhỏ rong×cao tràn số (u32::MAX, 2^31, 2^30): {}", if r.is_ok() { "không panic" } else { "PANIC" });
    assert!(r.is_ok(), "ảnh nhỏ khai báo cỡ khổng lồ làm panic bảng chọn tóc (chon_toc.rs:37)");
}

#[test]
fn anh_nho_tai_mot_lan_va_giai_phong() {
    let (mut p, mut b, mut xem) = (Phien::moi(1280.0, 800.0), BangChonToc::default(), gia::chon_toc());
    p.khung(&mut b, &xem, vec![]);
    let n0 = p.ctx.tex_manager().read().num_allocated();
    for _ in 0..50 {
        p.khung(&mut b, &xem, vec![]);
    }
    assert_eq!(p.ctx.tex_manager().read().num_allocated(), n0, "50 khung: không cấp texture mới");
    // đổi ảnh (cùng id) nhiều lần: số texture không phình
    for v in 0..30u8 {
        xem.kieu[0].anh_nho = Some(AnhRgba8 { rong: 4, cao: 4, dl: vec![v; 64], srgb: true });
        p.khung(&mut b, &xem, vec![]);
    }
    assert_eq!(p.ctx.tex_manager().read().num_allocated(), n0, "đổi ảnh 30 lần: texture cũ phải được giải phóng");
    // thêm 10 kiểu có ảnh rồi bỏ hết: giải phóng
    xem.kieu = (0..10).map(|k| kt(&format!("n{k}"), "n", Some(AnhRgba8 { rong: 2, cao: 2, dl: vec![k as u8; 16], srgb: true }))).collect();
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    let n10 = p.ctx.tex_manager().read().num_allocated();
    xem.kieu.truncate(1);
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    let n1 = p.ctx.tex_manager().read().num_allocated();
    println!("[GD-3.4] texture: {n0} (gia) → {n10} (10 ảnh) → {n1} (còn 1 kiểu)");
    assert!(n1 < n10, "bỏ kiểu tóc mà texture không được giải phóng: {n10} → {n1}");
}

fn bam_mon(p: &mut Phien, b: &mut BangChonDo, xem: &XemChonDo, i: usize) -> Vec<Lenh> {
    let o = b.o[i];
    p.bam(b, xem, o.center())
}

#[test]
fn mac_xung_dot_thay_huy_va_canh_bao_tu_tat() {
    let mut xem = gia::chon_do(); // do_00 (trong) và do_05 (ngoai) đang mặc
    let (mut p, mut b) = (Phien::moi(1280.0, 1200.0), BangChonDo::default());
    p.khung(&mut b, &xem, vec![]);
    for k in [4usize, 8] {
        assert!(bam_mon(&mut p, &mut b, &xem, k).is_empty(), "mặc đồ {k} cùng lớp 'trong': không lệnh");
        assert_eq!(b.xung_dot, Some(XungDot { moi: format!("do_{k:02}"), cu: "do_00".into() }));
    }
    // bấm liên tục 5 lần: không bao giờ phát lệnh
    for _ in 0..5 {
        assert!(bam_mon(&mut p, &mut b, &xem, 4).is_empty());
    }
    // món lớp khác còn trống → mặc luôn
    let l = bam_mon(&mut p, &mut b, &xem, 2);
    assert_eq!(l, vec![Lenh::MacDo { id: "do_02".into(), mac: true }], "lớp giày trống");
    // lớp ngoài đang mặc do_05: mặc do_01 xung đột (cảnh báo chuyển sang do_01/do_05)
    assert!(bam_mon(&mut p, &mut b, &xem, 1).is_empty());
    assert_eq!(b.xung_dot, Some(XungDot { moi: "do_01".into(), cu: "do_05".into() }), "chỉ một cảnh báo, cái mới nhất");
    p.khung(&mut b, &xem, vec![]);
    let o = b.vi_tri.lay("Huỷ").expect("nút Huỷ");
    assert!(p.bam(&mut b, &xem, o.center()).is_empty());
    assert_eq!(b.xung_dot, None);
    // Thay: đúng 4 lệnh gộp 1 bước
    bam_mon(&mut p, &mut b, &xem, 4);
    p.khung(&mut b, &xem, vec![]);
    let o = b.vi_tri.lay("Thay").unwrap();
    let l = p.bam(&mut b, &xem, o.center());
    assert_eq!(l, vec![Lenh::BatDauKeo, Lenh::MacDo { id: "do_00".into(), mac: false }, Lenh::MacDo { id: "do_04".into(), mac: true }, Lenh::KetThucKeo]);
    assert_eq!(b.xung_dot, None);
    // cảnh báo tự tắt khi món cũ bị cởi từ nơi khác (dữ liệu đổi)
    bam_mon(&mut p, &mut b, &xem, 8);
    assert!(b.xung_dot.is_some());
    xem.mon[0].dang_mac = false;
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.xung_dot, None, "món cũ đã cởi → hết xung đột");
    assert!(b.vi_tri.lay("Thay").is_none());
    // cởi món đang mặc: lệnh mac false
    assert_eq!(bam_mon(&mut p, &mut b, &xem, 5), vec![Lenh::MacDo { id: "do_05".into(), mac: false }]);
    println!("[GD-3.4] chon_do: xung đột/Thay/Huỷ/tự tắt đúng");
}

#[test]
fn du_lieu_la_cua_chon_do() {
    // mất món trong lúc cảnh báo → không panic, cảnh báo tắt
    let mut xem = XemChonDo { mon: vec![mon("a", "x", true), mon("b", "x", false)] };
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangChonDo::default());
    p.khung(&mut b, &xem, vec![]);
    assert!(bam_mon(&mut p, &mut b, &xem, 1).is_empty());
    xem.mon.remove(0);
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.xung_dot, None);
    xem.mon.clear();
    p.khung(&mut b, &xem, vec![]);
    // hai món cùng lớp đều đang mặc (dữ liệu không nhất quán), lớp rỗng, lớp trùng chữ khác hoa thường, id trùng
    for xem in [
        XemChonDo { mon: vec![mon("a", "x", true), mon("b", "x", true), mon("c", "x", false)] },
        XemChonDo { mon: vec![mon("a", "", false), mon("b", "", true), mon("c", "X", false), mon("c", "x", false)] },
        XemChonDo { mon: vec![mon("", "😀", true), mon("", "😀", false)] },
    ] {
        let (mut p, mut b) = (Phien::moi(800.0, 600.0), BangChonDo::default());
        p.khung(&mut b, &xem, vec![]);
        for i in 0..xem.mon.len() {
            let l = bam_mon(&mut p, &mut b, &xem, i);
            let m = &xem.mon[i];
            let xung = !m.dang_mac && xem.mon.iter().any(|k| k.dang_mac && k.lop == m.lop);
            assert_eq!(l.is_empty(), xung, "món {i}: {l:?}");
        }
    }
    // cảnh báo hiện trên bảng hẹp (dải 220) không panic, nút Thay bấm được
    let xem = gia::chon_do();
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), TrongDai(BangChonDo::default()));
    p.khung(&mut b, &xem, vec![]);
    let o = b.0.o[4];
    p.bam(&mut b, &xem, o.center());
    p.khung(&mut b, &xem, vec![]);
    let o = b.0.vi_tri.lay("Thay").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()).len(), 4);
}

#[test]
fn toc_do_nhieu_mon_lop_khac_nhau() {
    // 2000 món, mỗi món một lớp riêng (ca xấu cho xep_lop O(n × lớp)); chỉ đo và báo, không nới ngưỡng
    let xem = XemChonDo { mon: (0..2000).map(|k| mon(&format!("m{k}"), &format!("lop{k}"), k % 3 == 0)).collect() };
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangChonDo::default());
    p.khung(&mut b, &xem, vec![]);
    let t = Instant::now();
    for _ in 0..5 {
        p.khung(&mut b, &xem, vec![]);
    }
    println!("[GD-3.4] chon_do 2000 món 2000 lớp: {:.1} ms/khung (debug)", t.elapsed().as_secs_f64() * 200.0);
    // 60 món 4 lớp: khung nhanh
    let xem = gia::chon_do();
    let mut b = BangChonDo::default();
    p.khung(&mut b, &xem, vec![]);
    let t = Instant::now();
    for _ in 0..100 {
        p.khung(&mut b, &xem, vec![]);
    }
    println!("[GD-3.4] chon_do 12 món: {:.3} ms/khung (debug)", t.elapsed().as_secs_f64() * 10.0);
}

/// Quyết định mới: lớp `phu_kien` được mặc NHIỀU món cùng lúc (không cảnh báo); các lớp khác mỗi lớp một món.
#[test]
fn phu_kien_duoc_mac_nhieu_mon() {
    let xem = XemChonDo { mon: vec![mon("pk1", "phu_kien", true), mon("pk2", "phu_kien", false), mon("pk3", "phu_kien", false), mon("ao", "trong", true), mon("ao2", "trong", false)] };
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangChonDo::default());
    p.khung(&mut b, &xem, vec![]);
    let l = bam_mon(&mut p, &mut b, &xem, 1);
    println!("[GD-3.4] mặc phụ kiện thứ 2 khi đã mặc 1 → lệnh {l:?}, cảnh báo {:?}", b.xung_dot);
    assert!(bam_mon(&mut p, &mut b, &xem, 4).is_empty(), "lớp thường vẫn xung đột");
    b.xung_dot = None;
    assert_eq!(l, vec![Lenh::MacDo { id: "pk2".into(), mac: true }], "phu_kien phải mặc được nhiều món, không cảnh báo");
}
