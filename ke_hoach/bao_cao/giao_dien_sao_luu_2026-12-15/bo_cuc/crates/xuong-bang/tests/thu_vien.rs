//! GD-5.1: bảng Thư viện — thẻ theo loại, lưới ô; bấm ô → đúng 1 `ApMau` với `cu` lấy từ `hien_tai`.
mod chung;
use chung::*;
use std::collections::BTreeMap;
use xuong_bang::kieu::*;
use xuong_bang::{gia, thu_vien::BangThuVien, thu_vien::LOAI};

/// Mở thẻ có chữ `chu` (bấm), trả bảng đã vẽ lại ở thẻ đó.
fn mo_the(p: &mut Phien, b: &mut BangThuVien, xem: &XemThuVien, chu: &str) {
    p.khung(b, xem, vec![]);
    let o = b.vi_tri.lay(chu).expect("thẻ phải được vẽ");
    assert!(p.bam(b, xem, o.center()).is_empty(), "bấm thẻ không phát lệnh");
    p.khung(b, xem, vec![]);
}

#[test]
fn moi_the_bam_o_phat_dung_mot_ap_mau() {
    let xem = gia::thu_vien(); // 5 mẫu, mỗi loại 1; hiện tại: tóc toc_1
    for (k, (_, chu)) in LOAI.iter().enumerate() {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangThuVien::default();
        mo_the(&mut p, &mut b, &xem, chu);
        assert_eq!(b.the, k);
        let ve: Vec<usize> = (0..b.o.len()).filter(|&i| b.o[i].is_positive()).collect();
        assert_eq!(ve, vec![k], "thẻ {chu}: chỉ vẽ mẫu đúng loại");
        let o = b.o[k];
        let l = p.bam(&mut b, &xem, o.center());
        let m = &xem.mau[k].noi_dung;
        assert_eq!(l.len(), 1, "thẻ {chu}: {l:?}");
        let Lenh::ApMau { cu, moi } = &l[0] else { panic!("không phải ApMau: {l:?}") };
        assert_eq!(**moi, *m);
        // cu chỉ có đúng các phần mẫu thay
        assert_eq!(cu.than.is_some(), m.than.is_some());
        assert_eq!(cu.mat.is_some(), m.mat.is_some());
        assert_eq!(cu.toc.is_some(), m.toc.is_some());
        assert_eq!(cu.do_mac.is_some(), m.do_mac.is_some());
        assert_eq!(cu.clip.is_some(), m.clip.is_some());
        if m.toc.is_some() {
            assert_eq!(cu.toc, Some(Some("toc_1".into())), "cu lấy từ hien_tai");
        }
    }
}

#[test]
fn trong_dai_anh_nho_va_rong() {
    let mut xem = gia::thu_vien();
    xem.hien_tai = DuAnTomTat { than: Some(BTreeMap::from([("Chiều cao".into(), 0.1)])), ..Default::default() };
    // ảnh nhỏ đúng cỡ + ảnh sai cỡ: không panic
    xem.mau[0].anh_nho = Some(AnhRgba8 { rong: 4, cao: 4, dl: vec![200; 64], srgb: true });
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = TrongDai(BangThuVien::default());
    p.khung(&mut b, &xem, vec![]);
    let o = b.0.o[0];
    assert!(o.is_positive());
    let l = p.bam(&mut b, &xem, o.center());
    let mong_cu = DuAnTomTat { than: Some(BTreeMap::from([("Chiều cao".into(), 0.1)])), ..Default::default() };
    assert_eq!(l, vec![Lenh::ApMau { cu: Box::new(mong_cu), moi: Box::new(xem.mau[0].noi_dung.clone()) }]);
    xem.mau[0].anh_nho = Some(AnhRgba8 { rong: 8, cao: 8, dl: vec![0; 10], srgb: true });
    assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
    // thư viện rỗng: vẽ, không lệnh, không panic
    let rong = XemThuVien::default();
    let kq = p.khung(&mut b, &rong, vec![]);
    assert!(kq.so_hinh > 0 && kq.lenh.is_empty());
}
