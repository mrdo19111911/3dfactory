//! T-8 (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_THAY_NHAN_VAT.md`): tầng đang lỗi KHÔNG bị gửi lại mỗi khung khi tầng khác
//! (mắt sống) bẩn liên tục; chỉ gửi lại khi chính nó bẩn lại (có lệnh mới).
use crate::gia::{bo_tang_gia, TangGia};
use crate::kieu::{MayTang, TangId};
use crate::ung_dung::UngDungXuong;
use std::time::{Duration, Instant};

fn app_hong(hong: TangId) -> (UngDungXuong, TangGia) {
    let gia = bo_tang_gia(0);
    let t = gia[hong as usize].clone();
    t.dat_hong(true);
    let may = gia.into_iter().map(|g| Box::new(g) as Box<dyn MayTang>).collect();
    let mut u = UngDungXuong::moi_voi_may(may, None);
    let dau = Instant::now();
    while !u.bi_loi.contains(&hong) {
        assert!(dau.elapsed() < Duration::from_secs(10), "tầng giả hỏng không báo lỗi");
        u.cho_tinh_xong(Duration::from_millis(50));
    }
    (u, t)
}

/// Một khung có mắt sống: Mat bẩn, gửi, nhận hết.
fn khung_mat(u: &mut UngDungXuong) {
    u.do_thi.danh_dau_tang(TangId::Mat);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
}

fn ca(hong: TangId) {
    let (mut u, t) = app_hong(hong);
    assert_eq!(t.so_lan(), 1, "{hong:?}: lượt đầu");
    for _ in 0..300 {
        khung_mat(&mut u);
    }
    assert_eq!(t.so_lan(), 1, "{hong:?}: 300 khung mắt sống, không lệnh ⇒ không gửi lại");
    assert!(u.bi_loi.contains(&hong), "{hong:?}: vẫn đánh dấu lỗi");
    u.do_thi.danh_dau_tang(hong); // lệnh mới chạm tầng lỗi
    let dau = Instant::now();
    while t.so_lan() < 2 {
        assert!(dau.elapsed() < Duration::from_secs(10), "{hong:?}: có lệnh mới mà không gửi lại");
        u.cho_tinh_xong(Duration::from_millis(50));
    }
    for _ in 0..20 {
        khung_mat(&mut u);
    }
    assert_eq!(t.so_lan(), 2, "{hong:?}: có lệnh mới ⇒ gửi lại đúng 1 lần");
}

#[test]
fn tang_rieng_loi_khong_gui_lai_moi_khung() {
    ca(TangId::Toc);
}

#[test]
fn tang_chinh_loi_khong_gui_lai_moi_khung() {
    ca(TangId::Xuong);
}
