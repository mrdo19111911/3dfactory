//! Thân các phép thử dài của `kiem_gd_3_6.rs` (hàm `#[test]` ở tệp gốc chỉ gọi sang đây).

use crate::chung::*;
use crate::tro_giup::*;
use std::time::Instant;
use xuong_bang::bao_loi::{BangBaoLoi, TOI_DA};
use xuong_bang::gia;
use xuong_bang::kieu::*;

pub fn bao_loi_cuc_doan() {
    // gộp: 20 000 dòng trùng + lan cực đại → bão hoà, 1 nhóm
    let mut b = BangBaoLoi::default();
    let mut loi: Vec<DongLoi> = (0..20_000).map(|_| dong(Some(TangId::Da), "boom", 1)).collect();
    loi.push(dong(Some(TangId::Da), "boom", u32::MAX));
    b.gop(&loi);
    assert_eq!(b.nhom.len(), 1);
    assert_eq!(b.nhom[0].lan, u32::MAX, "bão hoà, không tràn");
    assert_eq!(b.nhom[0].moi_nhat, 20_000);
    // cùng chữ khác tầng tách nhóm; lan 0 tính là 1; thứ tự mới → cũ
    b.gop(&[dong(None, "a", 0), dong(Some(TangId::Than), "a", 0), dong(None, "a", 2), dong(None, "b", 1)]);
    let t: Vec<_> = b.nhom.iter().map(|n| (n.moi_nhat, n.lan)).collect();
    assert_eq!(t, [(3, 1), (2, 3), (1, 1)], "{t:?}");
    // rỗng
    b.gop(&[]);
    assert!(b.nhom.is_empty());
    // nhiều nhóm khác nhau: 100 000 nhóm, đo thời gian gộp + vẽ
    let nhieu: Vec<DongLoi> = (0..100_000).map(|k| dong(None, &format!("lỗi số {k}"), 1)).collect();
    let t0 = Instant::now();
    b.gop(&nhieu);
    let gop_ms = t0.elapsed().as_secs_f64() * 1e3;
    assert_eq!(b.nhom.len(), 100_000);
    assert!(b.nhom.windows(2).all(|w| w[0].moi_nhat > w[1].moi_nhat), "mới nhất trước");
    println!("[GD-3.6] bao_loi.gop 100 000 nhóm khác nhau: {gop_ms:.1} ms (debug)");
    let (mut p, mut bang) = (Phien::moi(800.0, 600.0), TrongDai(BangBaoLoi::default()));
    let xem = XemBaoLoi { loi: nhieu };
    p.khung(&mut bang, &xem, vec![]);
    let t0 = Instant::now();
    for _ in 0..3 {
        p.khung(&mut bang, &xem, vec![]);
    }
    println!("[GD-3.6] bao_loi vẽ 100 000 dòng: {:.1} ms/khung (debug)", t0.elapsed().as_secs_f64() * 1e3 / 3.0);
    assert_eq!(bang.0.nhom.len(), 100_000);
    // giới hạn TOI_DA hiển thị: bảng không panic với đúng TOI_DA, TOI_DA+1; chữ khổng lồ
    for n in [TOI_DA - 1, TOI_DA, TOI_DA + 1] {
        let xem = XemBaoLoi { loi: (0..n).map(|k| dong(None, &format!("e{k}"), 1)).collect() };
        let mut bang = BangBaoLoi::default();
        assert!(p.khung(&mut bang, &xem, vec![]).so_hinh > 0);
    }
    let xem = XemBaoLoi { loi: vec![dong(None, &"x".repeat(300_000), 5), dong(None, "a\nb\r\nc\0d\u{200b}😀", 1)] };
    let mut bang = BangBaoLoi::default();
    assert!(p.khung(&mut bang, &xem, vec![]).so_hinh > 0);
    // nút xoá: bấm khi có lỗi → đúng 1 lệnh; khi rỗng → khoá
    let xem = gia::bao_loi();
    let mut bang = BangBaoLoi::default();
    p.khung(&mut bang, &xem, vec![]);
    let o = bang.o_xoa;
    assert_eq!(p.bam(&mut bang, &xem, o.center()), vec![Lenh::Xem(LenhXem::XoaLoi)]);
    let rong = XemBaoLoi::default();
    p.khung(&mut bang, &rong, vec![]);
    let o = bang.o_xoa;
    assert!(p.bam(&mut bang, &rong, o.center()).is_empty());
}
