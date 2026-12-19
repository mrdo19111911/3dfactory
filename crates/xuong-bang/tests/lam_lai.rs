//! Nút "Làm lại": có mặt ngay sau "Hoàn tác", mờ khi `so_buoc_toi` = 0, bấm ra `LenhXem::LamLai`.
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::thanh_tren::BangThanhTren;

#[test]
fn nut_lam_lai_bam_duoc_va_mo_khi_het_buoc() {
    let bam = |n: usize| {
        let mut x = XemBoCuc::default();
        x.thong_tin.so_buoc_toi = n;
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangThanhTren::default();
        p.khung(&mut b, &x, vec![]);
        p.khung(&mut b, &x, vec![]);
        let o = b.vi_tri.lay("Làm lại").expect("thiếu nút Làm lại");
        assert!(o.left() > b.vi_tri.lay("Hoàn tác").unwrap().right(), "Làm lại phải đứng ngay sau Hoàn tác");
        p.bam(&mut b, &x, o.center())
    };
    assert_eq!(bam(2), [Lenh::Xem(LenhXem::LamLai)]);
    assert!(bam(0).is_empty(), "hết bước thì bấm không phát lệnh");
}
