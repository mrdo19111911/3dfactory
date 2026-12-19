//! Đổi thẻ bố cục → máy quay đặt một lần: Biểu cảm → cận mặt, Tóc → cận đầu, thẻ khác → toàn thân.
use std::time::Duration;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::bo_cuc::The;
use xuong_bang::chay_thu::dau_vao;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::{LenhCam, UngDung};

#[test]
fn doi_the_dat_may_quay_can_mat_roi_ve_toan_than() {
    let mut u = UngDungXuong::gia(0);
    assert!(u.cho_tinh_xong(Duration::from_secs(5)));
    let (mut bv, ctx) = (BoVeGia::default(), egui::Context::default());
    let mut lenh = |u: &mut UngDungXuong, the: Option<The>, t: f64| {
        if let Some(the) = the {
            u.bang.the = the;
        }
        ctx.run_pass(dau_vao(1280.0, 800.0, Vec::new(), t), |c| u.giao_dien(c)).drop_without_applying_deltas();
        u.khung(1.0 / 60.0, &mut bv).lenh_cam
    };
    assert_eq!(lenh(&mut u, None, 0.0), None, "chưa đổi thẻ → không đụng máy");
    assert_eq!(lenh(&mut u, Some(The::BieuCam), 0.1), Some(LenhCam::CanMat));
    assert_eq!(lenh(&mut u, None, 0.2), None, "chỉ đặt lúc chuyển thẻ, không ép mỗi khung");
    assert_eq!(lenh(&mut u, Some(The::Toc), 0.3), Some(LenhCam::CanDau));
    assert_eq!(lenh(&mut u, Some(The::Tao), 0.4), Some(LenhCam::VuaKhung));
}
