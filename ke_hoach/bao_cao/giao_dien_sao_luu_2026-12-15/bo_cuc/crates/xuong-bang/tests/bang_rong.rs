//! Lỗi 5 cũ (XEM-0.4, `xuong-xem/tests/bang_rong.rs`) viết lại cho các bảng mới: đặt trong dải trái mặc định
//! 300 điểm, hàng thanh / ô lọc / nút KHÔNG được đẩy dải nở ra (≤ 320 điểm sau 3 và 10 khung, cửa sổ 1280 và 2560).
mod chung;
use chung::*;
use xuong_bang::kieu::Bang;
use xuong_bang::{cay_xuong, gia, goc_nhin, nut_gat, tao_mat, tao_than, thong_tin};

/// Bề rộng dải sau `so` khung (mép trái phần còn trống).
fn rong<B: Bang + Default>(xem: &B::Xem, cua_so: f32, so: usize) -> f32 {
    let mut p = Phien::moi(cua_so, 1600.0);
    let mut b = TrongDai(B::default());
    let mut r = 0.0;
    for _ in 0..so {
        r = p.khung(&mut b, xem, vec![]).con_trong.min.x;
    }
    r
}

fn kiem<B: Bang + Default>(xem: B::Xem) {
    let ten = B::default().ten();
    for cua_so in [1280.0, 2560.0] {
        let (r3, r10) = (rong::<B>(&xem, cua_so, 3), rong::<B>(&xem, cua_so, 10));
        println!("[loi5] {ten}, cửa sổ {cua_so}: {r3:.1} sau 3 khung, {r10:.1} sau 10 khung");
        assert!(r3 > 200.0, "{ten}: đo sai, dải rộng {r3}");
        assert!(r3 <= 320.0 && r10 <= 320.0, "{ten}: dải tự nở {r3} / {r10} điểm");
    }
}

#[test]
fn loi5_cac_bang_giu_rong_mac_dinh() {
    kiem::<thong_tin::BangThongTin>(gia::thong_tin());
    kiem::<goc_nhin::BangGocNhin>(gia::goc_nhin());
    kiem::<nut_gat::BangNutGat>(gia::nut_gat());
    kiem::<cay_xuong::BangCayXuong>(gia::cay_xuong()); // có chọn xương → hiện 3 thanh xoay
    kiem::<cay_xuong::BangCayXuong>(cay_lon(250, &[7], Some(200)));
    kiem::<tao_than::BangTaoThan>(gia::tao_than());
    kiem::<tao_mat::BangTaoMat>(gia::tao_mat());
}
