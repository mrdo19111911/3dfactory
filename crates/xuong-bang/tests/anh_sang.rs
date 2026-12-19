//! Hộp chọn gói đèn trên dải Góc nhìn: dữ liệu giả mặc định "Đều"; mở hộp rồi chọn gói khác → đúng MỘT
//! `LenhXem::AnhSang(mã)`; chọn gói đang dùng → không lệnh; danh sách dài bao nhiêu cũng vẽ đủ; hộp và các ô của dải
//! nằm trong bề rộng màn hình kể cả khi hẹp (dải tự xuống dòng).
mod chung;
use chung::*;
use xuong_bang::gia;
use xuong_bang::goc_nhin::BangGocNhin;
use xuong_bang::kieu::*;

#[test]
fn mac_dinh_la_deu() {
    let x = gia::goc_nhin();
    assert_eq!(x.anh_sang, "deu");
    let chu: Vec<_> = x.ds_anh_sang.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(chu, ["Đều", "1 đèn", "2 đèn"]);
}

/// Mọi cặp (đang dùng, chọn) của danh sách `ds`: đúng một lệnh mang mã khi chọn gói khác, không lệnh khi chọn lại.
fn kiem_chon(ds: Vec<(String, String)>) {
    for (dang, _) in &ds {
        for (moi, ten) in &ds {
            let mut p = Phien::moi(1280.0, 800.0);
            let mut b = BangGocNhin::default();
            let xem = XemGocNhin { anh_sang: dang.clone(), ds_anh_sang: ds.clone(), ..gia::goc_nhin() };
            assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
            assert!(b.lay_anh_sang(ten).is_none(), "hộp đang đóng thì chưa có ô gói");
            let hop = b.vi_tri.lay("Ánh sáng").expect("hộp chọn Ánh sáng");
            assert!(p.bam(&mut b, &xem, hop.center()).is_empty(), "mở hộp không phát lệnh");
            assert_eq!(b.o_anh_sang.len(), ds.len(), "hộp mở vẽ đủ mọi gói");
            let o = b.lay_anh_sang(ten).expect(ten);
            let l = p.bam(&mut b, &xem, o.center());
            let mong = if moi == dang { vec![] } else { vec![Lenh::Xem(LenhXem::AnhSang(moi.clone()))] };
            assert_eq!(l, mong, "đang {dang}, chọn {ten}");
        }
    }
}

#[test]
fn chon_che_do_phat_dung_lenh() {
    kiem_chon(gia::ds_anh_sang());
}

#[test]
fn danh_sach_4_ten() {
    let mut ds = gia::ds_anh_sang();
    ds.push(("toi".into(), "Tối".into()));
    kiem_chon(ds);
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
        for chu in ["Trước", "Vừa khung", "Ánh sáng", "Khung dây", "Hiện xương", "Lệch pháp tuyến", "Tách tam giác"] {
            let o = b.vi_tri.lay(chu).expect(chu);
            assert!(o.left() >= -0.5 && o.right() <= rong + 0.5, "rộng {rong}: {chu} tràn {o:?}");
            phai = phai.max(o.right());
        }
        println!("rộng {rong}: mép phải xa nhất {phai:.1}, hộp Ánh sáng {:?}", b.vi_tri.lay("Ánh sáng").unwrap());
    }
}
