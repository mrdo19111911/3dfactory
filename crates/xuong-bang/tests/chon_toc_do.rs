//! GD-3.4: bảng Chọn tóc (lưới ảnh nhỏ) và Chọn đồ (theo lớp, báo xung đột).
//! Bấm ô 3 → `ChonToc` đúng id; mặc 2 món cùng lớp → hiện cảnh báo, KHÔNG phát lệnh.
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::{chon_do::BangChonDo, chon_do::XungDot, chon_toc::BangChonToc, gia};

#[test]
fn bam_o_3_chon_dung_toc() {
    let xem = gia::chon_toc();
    for trong_dai in [false, true] {
        let mut p = Phien::moi(1280.0, 800.0);
        let l = if trong_dai {
            let mut b = TrongDai(BangChonToc::default());
            p.khung(&mut b, &xem, vec![]);
            let o = b.0.o[3];
            p.bam(&mut b, &xem, o.center())
        } else {
            let mut b = BangChonToc::default();
            p.khung(&mut b, &xem, vec![]);
            assert_eq!(b.o.len(), 8);
            assert!(b.o.iter().all(|o| o.is_positive()), "đủ 8 ô được vẽ: {:?}", b.o);
            let o = b.o[3];
            p.bam(&mut b, &xem, o.center())
        };
        assert_eq!(l, vec![Lenh::ChonToc { cu: Some("toc_1".into()), moi: Some("toc_3".into()) }], "trong dải: {trong_dai}");
    }
}

#[test]
fn bam_o_dang_chon_va_bo_toc() {
    let mut xem = gia::chon_toc();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangChonToc::default();
    p.khung(&mut b, &xem, vec![]);
    let o = b.o[1];
    assert!(p.bam(&mut b, &xem, o.center()).is_empty(), "bấm ô đang chọn: không phát");
    let o = b.vi_tri.lay("Bỏ tóc").unwrap();
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::ChonToc { cu: Some("toc_1".into()), moi: None }]);
    // chưa có tóc: bấm ô 0 (ô có ảnh nhỏ) → cu None; "Bỏ tóc" tắt
    xem.dang_chon = None;
    p.khung(&mut b, &xem, vec![]);
    let o = b.o[0];
    assert_eq!(p.bam(&mut b, &xem, o.center()), vec![Lenh::ChonToc { cu: None, moi: Some("toc_0".into()) }]);
    let o = b.vi_tri.lay("Bỏ tóc").unwrap();
    assert!(p.bam(&mut b, &xem, o.center()).is_empty());
    // ảnh nhỏ sai cỡ không panic (vẽ ô xám)
    xem.kieu[2].anh_nho = Some(AnhRgba8 { rong: 8, cao: 8, dl: vec![0; 10], srgb: true });
    assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
}

/// Bấm ô của món `id`.
fn bam_mon(p: &mut Phien, b: &mut BangChonDo, xem: &XemChonDo, id: &str) -> Vec<Lenh> {
    p.khung(b, xem, vec![]);
    let i = xem.mon.iter().position(|m| m.id == id).unwrap();
    let o = b.o[i];
    assert!(o.is_positive(), "món {id} không được vẽ");
    p.bam(b, xem, o.center())
}

#[test]
fn mac_hai_mon_cung_lop_canh_bao_khong_lenh() {
    let xem = gia::chon_do(); // do_05 (lớp ngoai) đang mặc
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangChonDo::default();
    let l = bam_mon(&mut p, &mut b, &xem, "do_01");
    assert!(l.is_empty(), "xung đột không được phát lệnh: {l:?}");
    assert_eq!(b.xung_dot, Some(XungDot { moi: "do_01".into(), cu: "do_05".into() }));
    assert!(b.vi_tri.lay("Thay").is_some() && b.vi_tri.lay("Huỷ").is_some(), "cảnh báo phải hiện");
    // Huỷ → không lệnh, hết cảnh báo
    let o = b.vi_tri.lay("Huỷ").unwrap();
    assert!(p.bam(&mut b, &xem, o.center()).is_empty());
    assert_eq!(b.xung_dot, None);
    assert!(b.vi_tri.lay("Thay").is_none());
    // Thay → một bước: cởi món cũ, mặc món mới
    assert!(bam_mon(&mut p, &mut b, &xem, "do_09").is_empty());
    let o = b.vi_tri.lay("Thay").unwrap();
    let mong = vec![
        Lenh::BatDauKeo,
        Lenh::MacDo { id: "do_05".into(), mac: false },
        Lenh::MacDo { id: "do_09".into(), mac: true },
        Lenh::KetThucKeo,
    ];
    assert_eq!(p.bam(&mut b, &xem, o.center()), mong);
    assert_eq!(b.xung_dot, None);
}

#[test]
fn mac_coi_khong_xung_dot() {
    let mut xem = gia::chon_do();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangChonDo::default();
    // lớp giày trống → mặc ngay
    assert_eq!(bam_mon(&mut p, &mut b, &xem, "do_02"), vec![Lenh::MacDo { id: "do_02".into(), mac: true }]);
    // cởi món đang mặc
    assert_eq!(bam_mon(&mut p, &mut b, &xem, "do_00"), vec![Lenh::MacDo { id: "do_00".into(), mac: false }]);
    assert_eq!(b.xung_dot, None);
    // cảnh báo tự bỏ khi app đã cởi món cũ
    assert!(bam_mon(&mut p, &mut b, &xem, "do_04").is_empty());
    assert!(b.xung_dot.is_some());
    xem.mon[0].dang_mac = false;
    p.khung(&mut b, &xem, vec![]);
    assert_eq!(b.xung_dot, None);
    // rỗng: không panic, không lệnh
    assert!(p.khung(&mut b, &XemChonDo::default(), vec![]).lenh.is_empty());
}

#[test]
fn phu_kien_mac_nhieu_mon() {
    // gia::chon_do: do_03, do_07 thuộc lớp phu_kien → mặc cả hai không cảnh báo
    let mut xem = gia::chon_do();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangChonDo::default();
    assert_eq!(bam_mon(&mut p, &mut b, &xem, "do_03"), vec![Lenh::MacDo { id: "do_03".into(), mac: true }]);
    xem.mon[3].dang_mac = true;
    assert_eq!(bam_mon(&mut p, &mut b, &xem, "do_07"), vec![Lenh::MacDo { id: "do_07".into(), mac: true }]);
    assert_eq!(b.xung_dot, None);
}
