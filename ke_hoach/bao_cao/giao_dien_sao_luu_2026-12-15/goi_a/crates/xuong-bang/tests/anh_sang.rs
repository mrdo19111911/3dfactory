//! Hộp chọn chế độ ánh sáng trên dải Góc nhìn: mặc định "Đều"; mở hộp rồi chọn chế độ khác → đúng MỘT
//! `LenhXem::AnhSang`; chọn chế độ đang dùng → không lệnh; hộp và các ô của dải nằm trong bề rộng màn hình kể cả khi
//! hẹp (dải tự xuống dòng).
mod chung;
use chung::*;
use xuong_bang::gia;
use xuong_bang::goc_nhin::BangGocNhin;
use xuong_bang::kieu::*;

#[test]
fn mac_dinh_la_deu() {
    assert_eq!(CheDoAnhSang::default(), CheDoAnhSang::Deu);
    assert_eq!(XemGocNhin::default().anh_sang, CheDoAnhSang::Deu);
    assert_eq!(gia::goc_nhin().anh_sang, CheDoAnhSang::Deu);
    let chu: Vec<_> = CheDoAnhSang::TAT_CA.iter().map(|c| c.chu()).collect();
    assert_eq!(chu, ["Đều", "1 đèn", "2 đèn"]);
}

#[test]
fn chon_che_do_phat_dung_lenh() {
    for dang in CheDoAnhSang::TAT_CA {
        for moi in CheDoAnhSang::TAT_CA {
            let mut p = Phien::moi(1280.0, 800.0);
            let mut b = BangGocNhin::default();
            let xem = XemGocNhin { anh_sang: dang, ..gia::goc_nhin() };
            assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
            assert!(b.vi_tri.lay(moi.chu()).is_none(), "hộp đang đóng thì chưa có ô chế độ");
            let hop = b.vi_tri.lay("Ánh sáng").expect("hộp chọn Ánh sáng");
            assert!(p.bam(&mut b, &xem, hop.center()).is_empty(), "mở hộp không phát lệnh");
            let o = b.vi_tri.lay(moi.chu()).expect(moi.chu());
            let l = p.bam(&mut b, &xem, o.center());
            let mong = if moi == dang { vec![] } else { vec![Lenh::Xem(LenhXem::AnhSang(moi))] };
            assert_eq!(l, mong, "đang {dang:?}, chọn {}", moi.chu());
        }
    }
}

#[test]
fn dai_khong_tran_khi_hep() {
    for rong in [1280.0, 480.0, 360.0, 240.0] {
        let mut p = Phien::moi(rong, 800.0);
        let mut b = BangGocNhin::default();
        let xem = gia::goc_nhin();
        p.khung(&mut b, &xem, vec![]);
        p.khung(&mut b, &xem, vec![]);
        let mut phai = 0.0f32;
        for chu in ["Trước", "Vừa khung", "Ánh sáng", "Khung dây", "Hiện xương", "Lệch pháp tuyến"] {
            let o = b.vi_tri.lay(chu).expect(chu);
            assert!(o.left() >= -0.5 && o.right() <= rong + 0.5, "rộng {rong}: {chu} tràn {o:?}");
            phai = phai.max(o.right());
        }
        println!("rộng {rong}: mép phải xa nhất {phai:.1}, hộp Ánh sáng {:?}", b.vi_tri.lay("Ánh sáng").unwrap());
    }
}
