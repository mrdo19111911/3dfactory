//! Nướng chưa hỗ trợ ghi kẽ ngón: `nuong_chuoi_kiem` phải báo lỗi rõ ràng thay vì nướng lệch im lặng.
use xuong_kieu::kieu::ChuyenDong;
use xuong_phu::chuoi::nuong_chuoi_kiem;
use xuong_phu::kieu::LoiPhu;
use xuong_phu::ngon::ke_gia::tay_ke_gia;

#[test]
fn nuong_ghi_ke_bi_chan() {
    let nv = tay_ke_gia();
    let ra = xuong_phu::ngon::them_ke_vao(&nv, [1, 1], 1.0, 6).unwrap();
    let so = nv.khung.so_xuong();
    let cd = ChuyenDong { ten: "t".into(), fps: 30.0, so_khung: 1, so_xuong: so,
        xoay: vec![glam::Quat::IDENTITY; so], tinh_tien: vec![glam::Vec3::ZERO; so], ..Default::default() };
    match nuong_chuoi_kiem(&ra, &cd) {
        Err(LoiPhu::Khac(m)) => assert!(m.contains("kẽ"), "{m}"),
        o => panic!("phải lỗi Khac về kẽ, được {:?}", o.map(|c| c.so_khung)),
    }
}

/// Đợt 12: bản trần `nuong_chuoi` và `kieu::nuong` cũng không còn nướng lệch im lặng: panic có thông báo rõ.
#[test]
fn nuong_tran_ghi_ke_panic_ro() {
    let nv = tay_ke_gia();
    let ra = xuong_phu::ngon::them_ke_vao(&nv, [1, 1], 1.0, 6).unwrap();
    let so = nv.khung.so_xuong();
    let cd = ChuyenDong { ten: "t".into(), fps: 30.0, so_khung: 1, so_xuong: so,
        xoay: vec![glam::Quat::IDENTITY; so], tinh_tien: vec![glam::Vec3::ZERO; so], ..Default::default() };
    for tran in [xuong_phu::chuoi::nuong_chuoi, xuong_phu::kieu::nuong] {
        let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tran(&ra, &cd))).expect_err("phải panic");
        let m = e.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(m.contains("kẽ"), "{m}");
    }
    // không ghi kẽ: bản trần và bản kiểm trùng từng bit
    let a = xuong_phu::chuoi::nuong_chuoi(&nv, &cd);
    let b = nuong_chuoi_kiem(&nv, &cd).unwrap();
    assert!(a.xoay == b.xoay && a.tinh_tien == b.tinh_tien);
}
